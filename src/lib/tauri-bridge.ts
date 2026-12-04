import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && Boolean((window as unknown as Record<string, unknown>).__TAURI_INTERNALS__);
}

function jsonResponse(data: unknown, status = 200): Response {
  return new Response(JSON.stringify(data), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

function errorResponse(err: unknown, status = 500): Response {
  const message =
    err instanceof Error
      ? err.message
      : typeof err === "string"
        ? err
        : "Terjadi kesalahan internal pada backend Rust.";
  return jsonResponse({ error: message }, status);
}

async function parseJsonBody(init?: RequestInit): Promise<Record<string, unknown>> {
  if (!init?.body) return {};
  if (typeof init.body === "string") {
    try {
      return JSON.parse(init.body);
    } catch {
      return {};
    }
  }
  return {};
}

export async function downloadOrSaveReport(
  reportId: string,
  fileType: "docx" | "pdf",
  suggestedFilename?: string
): Promise<boolean> {
  if (!isTauriRuntime()) {
    window.open(`/api/download/${reportId}?type=${fileType}`, "_blank");
    return true;
  }

  const fallbackName = suggestedFilename || `Laporan_${reportId}.${fileType}`;
  const cleanName = fallbackName.endsWith(`.${fileType}`)
    ? fallbackName
    : `${fallbackName.replace(/\.(docx|pdf)$/i, "")}.${fileType}`;

  const targetPath = await save({
    defaultPath: cleanName,
    filters: [
      {
        name: fileType === "docx" ? "Microsoft Word Document" : "PDF Document",
        extensions: [fileType],
      },
    ],
  });

  if (!targetPath) return false;
  await invoke("export_report_to_path", { id: reportId, fileType, targetPath });
  return true;
}

export async function openReportNative(reportId: string, fileType: "docx" | "pdf"): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(`/api/download/${reportId}?type=${fileType}`, "_blank");
    return;
  }
  await invoke("open_report_native", { id: reportId, fileType });
}

export function installTauriFetchBridge(): void {
  if (typeof window === "undefined" || !isTauriRuntime()) return;
  const win = window as unknown as {
    __tauriFetchInstalled?: boolean;
    fetch: typeof window.fetch;
  };
  if (win.__tauriFetchInstalled) return;
  win.__tauriFetchInstalled = true;

  const originalFetch = window.fetch.bind(window);

  window.fetch = async (input: RequestInfo | URL, init?: RequestInit): Promise<Response> => {
    const rawUrl =
      typeof input === "string"
        ? input
        : input instanceof URL
          ? input.toString()
          : input.url;

    // External URLs pass straight through
    if (
      rawUrl.startsWith("http://") ||
      rawUrl.startsWith("https://") ||
      rawUrl.startsWith("asset:") ||
      rawUrl.startsWith("data:") ||
      rawUrl.startsWith("blob:")
    ) {
      return originalFetch(input, init);
    }

    const method = (init?.method || (input instanceof Request ? input.method : "GET")).toUpperCase();
    const urlObj = new URL(rawUrl, "http://tauri.local");
    const pathname = urlObj.pathname;

    try {
      // /api/profile
      if (pathname === "/api/profile") {
        if (method === "GET") {
          return jsonResponse(await invoke("get_profile"));
        }
        const payload = await parseJsonBody(init);
        if (method === "POST") {
          return jsonResponse(await invoke("save_profile", { payload }));
        }
        if (method === "PUT") {
          return jsonResponse(await invoke("update_profile", { payload }));
        }
      }

      // /api/settings
      if (pathname === "/api/settings") {
        if (method === "GET") {
          return jsonResponse(await invoke("get_settings"));
        }
        if (method === "POST") {
          const payload = await parseJsonBody(init);
          return jsonResponse(await invoke("save_settings", { payload }));
        }
      }

      // /api/praktikum
      if (pathname === "/api/praktikum") {
        if (method === "GET") {
          return jsonResponse(await invoke("list_praktikum"));
        }
        if (method === "POST") {
          const payload = await parseJsonBody(init);
          return jsonResponse(await invoke("create_praktikum", { payload }));
        }
      }

      // /api/praktikum/:id
      if (pathname.startsWith("/api/praktikum/")) {
        const id = decodeURIComponent(pathname.slice("/api/praktikum/".length));
        if (method === "GET") {
          return jsonResponse(await invoke("get_praktikum_detail", { id }));
        }
        if (method === "PATCH") {
          const payload = await parseJsonBody(init);
          return jsonResponse(await invoke("update_praktikum", { id, payload }));
        }
        if (method === "DELETE") {
          return jsonResponse(await invoke("delete_praktikum", { id }));
        }
      }

      // /api/laporan/analyze
      if (pathname === "/api/laporan/analyze" && method === "POST") {
        const payload = await parseJsonBody(init);
        return jsonResponse(await invoke("analyze_laporan", { payload }));
      }

      // /api/laporan
      if (pathname === "/api/laporan") {
        if (method === "GET") {
          const praktikumId = urlObj.searchParams.get("praktikumId") || "";
          const mingguKe = parseInt(urlObj.searchParams.get("mingguKe") || "0", 10);
          return jsonResponse(await invoke("get_laporan", { praktikumId, mingguKe }));
        }
        if (method === "POST") {
          const payload = await parseJsonBody(init);
          return jsonResponse(await invoke("save_or_finalize_laporan", { payload }));
        }
      }

      // /api/reports
      if (pathname === "/api/reports" && method === "GET") {
        return jsonResponse(await invoke("list_legacy_reports"));
      }

      // /api/download/:id
      if (pathname.startsWith("/api/download/")) {
        const id = decodeURIComponent(pathname.slice("/api/download/".length));
        const fileType = urlObj.searchParams.get("type") || "docx";
        const bytes = await invoke<number[]>("read_report_file_bytes", { id, fileType });
        const contentType =
          fileType === "pdf"
            ? "application/pdf"
            : "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
        return new Response(new Uint8Array(bytes), {
          status: 200,
          headers: { "Content-Type": contentType },
        });
      }

      // /uploads/... or /outputs/...
      if (pathname.startsWith("/uploads/") || pathname.startsWith("/outputs/")) {
        const bytes = await invoke<number[]>("read_local_media_bytes", { relPath: pathname });
        const lower = pathname.toLowerCase();
        const contentType = lower.endsWith(".pdf")
          ? "application/pdf"
          : lower.endsWith(".docx")
            ? "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            : lower.endsWith(".jpg") || lower.endsWith(".jpeg")
              ? "image/jpeg"
              : lower.endsWith(".webp")
                ? "image/webp"
                : "image/png";
        return new Response(new Uint8Array(bytes), {
          status: 200,
          headers: { "Content-Type": contentType },
        });
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      const status = msg.includes("tidak ditemukan") ? 404 : msg.includes("wajib") ? 400 : 500;
      return errorResponse(msg, status);
    }

    return originalFetch(input, init);
  };
}
