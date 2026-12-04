import { prisma } from "@/lib/db";

export const DEFAULT_GEMINI_MODEL = "gemini-3.8-flash";

export const DEFAULT_GEMINI_CANDIDATE_MODELS = [
  "gemini-3.8-flash",
  "gemini-4-hydrogen",
  "gemini-3.6-flash",
  "gemini-3.5-flash-lite",
  "gemini-3.5-flash",
  "gemini-flash-latest"
] as const;

export interface GeminiKeyStatus {
  blockedUntil: number;
  reason: string;
  permanentFail: boolean;
  failCount: number;
}

export interface GeminiFailoverAttempt {
  keyNumber: number;
  keyMasked: string;
  model: string;
  status?: number;
  ok: boolean;
  reason?: string;
}

export interface GeminiFailoverResult {
  success: boolean;
  rawText?: string;
  data?: any;
  modelUsed?: string;
  keyNumber?: number;
  keyMasked?: string;
  totalKeysConfigured?: number;
  attempts?: GeminiFailoverAttempt[];
  errorMsg?: string;
}

const globalForGeminiKeys = globalThis as unknown as {
  __geminiKeyHealth?: Map<string, GeminiKeyStatus>;
};

function getHealthMap(): Map<string, GeminiKeyStatus> {
  if (!globalForGeminiKeys.__geminiKeyHealth) {
    globalForGeminiKeys.__geminiKeyHealth = new Map<string, GeminiKeyStatus>();
  }
  return globalForGeminiKeys.__geminiKeyHealth;
}

export function resetGeminiKeyCooldowns(): void {
  getHealthMap().clear();
}

export function maskApiKey(key: string): string {
  const k = String(key || "").trim();
  if (!k) return "";
  if (k.length <= 10) return "••••••••";
  return `${k.slice(0, 8)}...${k.slice(-4)}`;
}

/**
 * Parse 1 atau banyak Gemini API Key dari string (dipisah baris baru, koma, atau titik koma)
 * maupun format bernomor seperti "1. API1 = AQ....".
 */
export function parseApiKeys(raw?: string | string[] | null): string[] {
  if (!raw) return [];
  const rawTokens = Array.isArray(raw)
    ? raw.flatMap((item) => String(item || "").split(/[\r\n,;]+/))
    : String(raw).split(/[\r\n,;]+/);

  const result: string[] = [];
  const seen = new Set<string>();

  for (const rawToken of rawTokens) {
    let token = rawToken.trim().replace(/^["']|["']$/g, "").trim();
    if (!token) continue;

    // Izinkan tempelan daftar bernomor: "1. API1 = AQ..." atau "API1=AQ..."
    token = token.replace(/^\d+\s*[.)]\s*/, "").trim();
    const labelMatch = token.match(/^[A-Za-z0-9_\s-]{1,24}\s*[:=]\s*(.+)$/);
    if (labelMatch && labelMatch[1]) {
      token = labelMatch[1].trim().replace(/^["']|["']$/g, "").trim();
    }

    const lower = token.toLowerCase();
    if (
      token.length < 12 ||
      lower === "your_gemini_api_key_here" ||
      lower === "undefined" ||
      lower === "null"
    ) {
      continue;
    }

    if (!seen.has(token)) {
      seen.add(token);
      result.push(token);
    }
  }

  return result;
}

export function getEnvGeminiKeys(): string[] {
  const candidates: string[] = [];

  if (process.env.GEMINI_API_KEYS) {
    candidates.push(...parseApiKeys(process.env.GEMINI_API_KEYS));
  }
  if (process.env.GEMINI_API_KEY) {
    candidates.push(...parseApiKeys(process.env.GEMINI_API_KEY));
  }

  // Dukungan opsional GEMINI_API_KEY_1 .. GEMINI_API_KEY_20
  for (let i = 1; i <= 20; i++) {
    const val = process.env[`GEMINI_API_KEY_${i}`];
    if (val) {
      candidates.push(...parseApiKeys(val));
    }
  }

  return parseApiKeys(candidates);
}

export async function getGeminiConfig(): Promise<{
  keys: string[];
  customKeys: string[];
  envKeys: string[];
  modelName: string;
}> {
  let customRaw: string | null = null;
  let modelName = "gemini-3.8-flash";

  try {
    const rows: any[] = await prisma.$queryRawUnsafe(
      `SELECT apiKey, selectedModel FROM Settings WHERE id = 'singleton' LIMIT 1`
    );
    if (rows && rows.length > 0) {
      if (rows[0].apiKey && String(rows[0].apiKey).trim()) {
        customRaw = String(rows[0].apiKey).trim();
      }
      if (rows[0].selectedModel && String(rows[0].selectedModel).trim()) {
        modelName = String(rows[0].selectedModel).trim();
      }
    }
  } catch {
    // fallback ke env
  }

  const customKeys = parseApiKeys(customRaw);
  const envKeys = getEnvGeminiKeys();
  const keys = parseApiKeys([...customKeys, ...envKeys]);

  return {
    keys,
    customKeys,
    envKeys,
    modelName: modelName || "gemini-3.8-flash"
  };
}

function getOrderedKeys(keys: string[]): { key: string; originalIndex: number }[] {
  const now = Date.now();
  const healthMap = getHealthMap();

  const healthy: { key: string; originalIndex: number }[] = [];
  const tempCooledDown: { key: string; originalIndex: number; blockedUntil: number }[] = [];
  const permFailed: { key: string; originalIndex: number; blockedUntil: number }[] = [];

  keys.forEach((key, idx) => {
    const status = healthMap.get(key);
    if (!status || status.blockedUntil <= now) {
      healthy.push({ key, originalIndex: idx });
    } else if (status.permanentFail) {
      permFailed.push({ key, originalIndex: idx, blockedUntil: status.blockedUntil });
    } else {
      tempCooledDown.push({ key, originalIndex: idx, blockedUntil: status.blockedUntil });
    }
  });

  tempCooledDown.sort((a, b) => a.blockedUntil - b.blockedUntil);
  const activePool = [
    ...healthy,
    ...tempCooledDown.map(({ key, originalIndex }) => ({ key, originalIndex }))
  ];

  if (activePool.length > 0) {
    return activePool;
  }

  permFailed.sort((a, b) => a.blockedUntil - b.blockedUntil);
  return permFailed.map(({ key, originalIndex }) => ({ key, originalIndex }));
}

function markKeyHealthy(key: string): void {
  getHealthMap().delete(key);
}

function markKeyCooldown(
  key: string,
  durationMs: number,
  reason: string,
  permanentFail = false
): void {
  const map = getHealthMap();
  const prev = map.get(key);
  map.set(key, {
    blockedUntil: Date.now() + durationMs,
    reason,
    permanentFail,
    failCount: (prev?.failCount || 0) + 1
  });
}

function classifyGeminiHttpError(status: number, errText: string) {
  const lower = (errText || "").toLowerCase();

  const isAuthOrInvalidKey =
    status === 401 ||
    status === 403 ||
    (status === 400 &&
      (lower.includes("api_key") ||
        lower.includes("api key") ||
        lower.includes("permission") ||
        lower.includes("unauthenticated") ||
        lower.includes("expired") ||
        lower.includes("suspended") ||
        lower.includes("billing")));

  const isRateLimitOrQuota =
    status === 429 ||
    lower.includes("resource_exhausted") ||
    lower.includes("quota") ||
    lower.includes("rate limit") ||
    lower.includes("too many requests");

  const isModelNotFound =
    status === 404 ||
    (status === 400 &&
      (lower.includes("is not found") ||
        lower.includes("not supported for generatecontent")));

  const isServerOrTransient = status >= 500;

  return {
    isAuthOrInvalidKey,
    isRateLimitOrQuota,
    isModelNotFound,
    isServerOrTransient
  };
}

export function extractJsonOrRaw(rawText: string): any {
  let clean = (rawText || "").trim();
  if (clean.includes("```json")) {
    clean = clean.split("```json")[1].split("```")[0].trim();
  } else if (clean.includes("```")) {
    clean = clean.split("```")[1].split("```")[0].trim();
  }

  try {
    return JSON.parse(clean);
  } catch {
    return { raw: rawText };
  }
}

export async function callGeminiWithFailover(options: {
  keys: string[];
  candidateModels: string[];
  contents: any[];
  generationConfig?: Record<string, any>;
  timeoutMs?: number;
  parseJson?: boolean;
}): Promise<GeminiFailoverResult> {
  const {
    keys,
    candidateModels,
    contents,
    generationConfig = { temperature: 0.2, topP: 0.95 },
    timeoutMs = 35000,
    parseJson = true
  } = options;

  if (!keys || keys.length === 0) {
    return {
      success: false,
      totalKeysConfigured: 0,
      errorMsg:
        "Google Gemini API Key belum disetel. Masukkan minimal satu API Key di menu Pengaturan AI (⚙️)."
    };
  }

  const orderedKeys = getOrderedKeys(keys);
  const models = candidateModels.filter((m, i, arr) => Boolean(m) && arr.indexOf(m) === i);
  if (models.length === 0) {
    models.push("gemini-3.8-flash");
  }

  const attempts: GeminiFailoverAttempt[] = [];
  const deadKeys = new Set<string>();
  const modelNotFoundSet = new Set<string>();
  const modelOverloadCount = new Map<string, number>();
  const modelTimeoutCount = new Map<string, number>();
  let lastError = "Gagal memanggil Gemini API.";

  const trySingleCall = async (
    keyObj: { key: string; originalIndex: number },
    model: string
  ): Promise<{
    ok: boolean;
    rawText?: string;
    stopModel?: boolean;
    keyDead?: boolean;
    fatalPayloadError?: boolean;
  }> => {
    const keyNum = keyObj.originalIndex + 1;
    const masked = maskApiKey(keyObj.key);
    const controller = new AbortController();
    const timeoutId = setTimeout(() => controller.abort(), timeoutMs);

    try {
      const url = `https://generativelanguage.googleapis.com/v1beta/models/${model}:generateContent?key=${encodeURIComponent(
        keyObj.key
      )}`;
      const res = await fetch(url, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          contents,
          generationConfig
        }),
        signal: controller.signal
      });

      clearTimeout(timeoutId);

      if (!res.ok) {
        const errText = await res.text();
        const errInfo = classifyGeminiHttpError(res.status, errText);
        const shortErr = `HTTP ${res.status}: ${errText.slice(0, 160)}`;
        lastError = `[Key #${keyNum} ${masked} | ${model}] ${shortErr}`;

        attempts.push({
          keyNumber: keyNum,
          keyMasked: masked,
          model,
          status: res.status,
          ok: false,
          reason: shortErr
        });

        console.warn(`[Gemini Failover] Key #${keyNum} (${masked}) gagal pada ${model}: ${shortErr}`);

        if (errInfo.isAuthOrInvalidKey) {
          markKeyCooldown(keyObj.key, 30 * 60 * 1000, shortErr, true);
          deadKeys.add(keyObj.key);
          return { ok: false, keyDead: true };
        }

        if (errInfo.isRateLimitOrQuota) {
          const isDaily =
            errText.toLowerCase().includes("per day") ||
            errText.toLowerCase().includes("daily");
          markKeyCooldown(keyObj.key, isDaily ? 5 * 60 * 1000 : 65 * 1000, shortErr, false);
          return { ok: false };
        }

        if (errInfo.isModelNotFound) {
          modelNotFoundSet.add(model);
          return { ok: false, stopModel: true };
        }

        if (errInfo.isServerOrTransient) {
          // 503 / 500 biasanya kendala sisi server/beban model Google, bukan API Key.
          // Jangan hukum API key; pindah model cadangan setelah maks 2x 503 pada model yg sama.
          const count = (modelOverloadCount.get(model) || 0) + 1;
          modelOverloadCount.set(model, count);
          if (count >= 2) {
            return { ok: false, stopModel: true };
          }
          return { ok: false };
        }

        // Kesalahan payload non-key (misal 400 gambar korup)
        return { ok: false, fatalPayloadError: true };
      }

      const resJson = await res.json();
      const rawText = resJson?.candidates?.[0]?.content?.parts?.[0]?.text || "";
      if (!rawText) {
        const emptyReason = "Respons Gemini kosong (tidak ada teks kandidat).";
        lastError = `[Key #${keyNum} ${masked} | ${model}] ${emptyReason}`;
        attempts.push({
          keyNumber: keyNum,
          keyMasked: masked,
          model,
          status: 200,
          ok: false,
          reason: emptyReason
        });
        return { ok: false };
      }

      markKeyHealthy(keyObj.key);
      attempts.push({
        keyNumber: keyNum,
        keyMasked: masked,
        model,
        status: 200,
        ok: true
      });
      return { ok: true, rawText };
    } catch (err: any) {
      clearTimeout(timeoutId);
      const isAbort = err?.name === "AbortError";
      const msg = isAbort ? `Timeout (${timeoutMs}ms)` : err?.message || String(err);
      lastError = `[Key #${keyNum} ${masked} | ${model}] ${msg}`;
      attempts.push({
        keyNumber: keyNum,
        keyMasked: masked,
        model,
        ok: false,
        reason: msg
      });
      console.warn(`[Gemini Failover] Key #${keyNum} (${masked}) fetch error pada ${model}: ${msg}`);
      if (isAbort) {
        const tCount = (modelTimeoutCount.get(model) || 0) + 1;
        modelTimeoutCount.set(model, tCount);
        if (tCount >= 2) {
          return { ok: false, stopModel: true };
        }
      }
      return { ok: false };
    }
  };

  // Pass 1: Coba model pilihan utama across seluruh API key (Key 1 -> Key 2 -> ...)
  const primaryModel = models[0];
  for (const keyObj of orderedKeys) {
    const res = await trySingleCall(keyObj, primaryModel);
    if (res.ok && res.rawText !== undefined) {
      return {
        success: true,
        rawText: res.rawText,
        data: parseJson ? extractJsonOrRaw(res.rawText) : res.rawText,
        modelUsed: primaryModel,
        keyNumber: keyObj.originalIndex + 1,
        keyMasked: maskApiKey(keyObj.key),
        totalKeysConfigured: keys.length,
        attempts
      };
    }
    if (res.stopModel) break;
    if (res.fatalPayloadError) {
      return {
        success: false,
        totalKeysConfigured: keys.length,
        attempts,
        errorMsg: lastError
      };
    }
  }

  // Pass 2: Coba model cadangan across semua key yang masih viable (tidak mati auth)
  for (const model of models.slice(1)) {
    if (modelNotFoundSet.has(model)) continue;
    const viableKeys = orderedKeys.filter((k) => !deadKeys.has(k.key));
    if (viableKeys.length === 0) break;

    for (const keyObj of viableKeys) {
      const res = await trySingleCall(keyObj, model);
      if (res.ok && res.rawText !== undefined) {
        return {
          success: true,
          rawText: res.rawText,
          data: parseJson ? extractJsonOrRaw(res.rawText) : res.rawText,
          modelUsed: model,
          keyNumber: keyObj.originalIndex + 1,
          keyMasked: maskApiKey(keyObj.key),
          totalKeysConfigured: keys.length,
          attempts
        };
      }
      if (res.stopModel) break;
      if (res.fatalPayloadError) {
        return {
          success: false,
          totalKeysConfigured: keys.length,
          attempts,
          errorMsg: lastError
        };
      }
    }
  }

  return {
    success: false,
    totalKeysConfigured: keys.length,
    attempts,
    errorMsg: lastError
  };
}
