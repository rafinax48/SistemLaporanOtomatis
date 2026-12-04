import { NextResponse } from "next/server";
import { prisma } from "@/lib/db";
import {
  getEnvGeminiKeys,
  maskApiKey,
  parseApiKeys,
  resetGeminiKeyCooldowns
} from "@/lib/gemini-keys";

export const dynamic = "force-dynamic";

export async function GET() {
  try {
    let settings: any = null;
    try {
      if ((prisma as any).settings) {
        settings = await (prisma as any).settings.findUnique({
          where: { id: "singleton" }
        });
      }
    } catch {
      // fallback
    }

    if (!settings) {
      try {
        const rows: any[] = await prisma.$queryRawUnsafe(
          `SELECT * FROM Settings WHERE id = 'singleton' LIMIT 1`
        );
        settings = rows.length > 0 ? rows[0] : null;
      } catch {
        // jika tabel belum siap
      }
    }

    const defaultModel = "gemini-3.8-flash";
    const customKeys = parseApiKeys(settings?.apiKey || "");
    const envKeys = getEnvGeminiKeys();
    const allKeys = parseApiKeys([...customKeys, ...envKeys]);
    const selectedModel = settings?.selectedModel || defaultModel;

    const maskedKeys = customKeys.map((k, idx) => ({
      index: idx + 1,
      masked: maskApiKey(k)
    }));

    const maskedEnvKeys = envKeys.map((k, idx) => ({
      index: idx + 1,
      masked: maskApiKey(k)
    }));

    const maskedKey =
      customKeys.length === 0
        ? ""
        : customKeys.length === 1
          ? maskApiKey(customKeys[0])
          : `${customKeys.length} API Key (${maskApiKey(customKeys[0])}, ...)`;

    return NextResponse.json({
      success: true,
      hasCustomKey: customKeys.length > 0,
      customKeyCount: customKeys.length,
      envKeyCount: envKeys.length,
      totalActiveKeys: allKeys.length,
      maskedKey,
      maskedKeys,
      maskedEnvKeys,
      selectedModel,
      isEnvKeyPresent: envKeys.length > 0
    });
  } catch (err: any) {
    console.error("GET /api/settings error:", err);
    return NextResponse.json({ error: err.message }, { status: 500 });
  }
}

export async function POST(req: Request) {
  try {
    const body = await req.json();
    const { apiKey, apiKeys, selectedModel, clearCustomKeys, appendKeys } = body;

    const chosenModel = selectedModel ? String(selectedModel).trim() : "gemini-3.8-flash";

    // Ambil row lama jika user tidak mengisi apiKey (misal hanya mengganti model)
    const existingRows = (await prisma.$queryRawUnsafe(
      `SELECT id, apiKey FROM Settings WHERE id = 'singleton' LIMIT 1`
    ).catch(() => [])) as any[];

    const existingRawKey: string | null =
      existingRows.length > 0 && existingRows[0].apiKey ? String(existingRows[0].apiKey) : null;

    let finalApiKeyValue: string | null = existingRawKey;

    if (clearCustomKeys === true) {
      finalApiKeyValue = null;
    } else if (apiKeys !== undefined || (apiKey !== undefined && apiKey !== null && String(apiKey).trim() !== "")) {
      const incomingKeys = parseApiKeys(apiKeys !== undefined ? apiKeys : apiKey);
      if (appendKeys === true && existingRawKey) {
        const merged = parseApiKeys([...parseApiKeys(existingRawKey), ...incomingKeys]);
        finalApiKeyValue = merged.length > 0 ? merged.join("\n") : null;
      } else {
        finalApiKeyValue = incomingKeys.length > 0 ? incomingKeys.join("\n") : null;
      }
    }

    const nowIso = new Date().toISOString();

    if (existingRows.length > 0) {
      await prisma.$executeRawUnsafe(
        `UPDATE Settings SET apiKey = ?, selectedModel = ?, updatedAt = ? WHERE id = 'singleton'`,
        finalApiKeyValue,
        chosenModel,
        nowIso
      );
    } else {
      await prisma.$executeRawUnsafe(
        `INSERT INTO Settings (id, apiKey, selectedModel, updatedAt, createdAt) VALUES ('singleton', ?, ?, ?, ?)`,
        finalApiKeyValue,
        chosenModel,
        nowIso,
        nowIso
      );
    }

    // Reset cooldown seluruh API key agar key baru langsung diaktifkan
    resetGeminiKeyCooldowns();

    const customKeys = parseApiKeys(finalApiKeyValue);
    const envKeys = getEnvGeminiKeys();
    const allKeys = parseApiKeys([...customKeys, ...envKeys]);
    const maskedKeys = customKeys.map((k, idx) => ({
      index: idx + 1,
      masked: maskApiKey(k)
    }));
    const maskedKey =
      customKeys.length === 0
        ? ""
        : customKeys.length === 1
          ? maskApiKey(customKeys[0])
          : `${customKeys.length} API Key (${maskApiKey(customKeys[0])}, ...)`;

    return NextResponse.json({
      success: true,
      message: "Pengaturan model AI dan daftar API Key berhasil disimpan.",
      selectedModel: chosenModel,
      hasCustomKey: customKeys.length > 0,
      customKeyCount: customKeys.length,
      envKeyCount: envKeys.length,
      totalActiveKeys: allKeys.length,
      maskedKey,
      maskedKeys
    });
  } catch (err: any) {
    console.error("POST /api/settings error:", err);
    return NextResponse.json({ error: err.message }, { status: 500 });
  }
}
