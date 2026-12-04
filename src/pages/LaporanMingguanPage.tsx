import { useEffect, useState } from "react";
import { useParams, Link } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import { ReportWizard } from "@/app/components/report-wizard";
import { isTauriRuntime } from "@/src/lib/tauri-bridge";

export function LaporanMingguanPage() {
  const { id, minggu } = useParams<{ id: string; minggu: string }>();
  const mingguKe = parseInt(minggu || "0", 10);

  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [bundle, setBundle] = useState<{
    praktikum: any;
    laporan: any;
    profile: any;
  } | null>(null);

  useEffect(() => {
    if (!id || Number.isNaN(mingguKe) || mingguKe < 1) {
      setError("Parameter praktikum atau minggu tidak valid.");
      setLoading(false);
      return;
    }

    (async () => {
      setLoading(true);
      setError(null);
      try {
        if (isTauriRuntime()) {
          const data = await invoke<{ praktikum: any; laporan: any; profile: any }>(
            "get_or_create_laporan_bundle",
            { praktikumId: id, mingguKe }
          );
          setBundle(data);
        } else {
          const [prakRes, lapRes, profRes] = await Promise.all([
            fetch(`/api/praktikum/${id}`),
            fetch(`/api/laporan?praktikumId=${id}&mingguKe=${mingguKe}`),
            fetch("/api/profile"),
          ]);
          setBundle({
            praktikum: await prakRes.json(),
            laporan: await lapRes.json(),
            profile: await profRes.json(),
          });
        }
      } catch (err) {
        setError(err instanceof Error ? err.message : "Gagal memuat editor laporan.");
      } finally {
        setLoading(false);
      }
    })();
  }, [id, mingguKe]);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-slate-50">
        <p className="text-xs font-bold text-[#002b66]">Menyiapkan Editor Laporan Minggu Ke-{mingguKe}...</p>
      </div>
    );
  }

  if (error || !bundle?.praktikum || !bundle?.laporan) {
    return (
      <div className="min-h-screen flex items-center justify-center p-6">
        <div className="paper-card max-w-md w-full p-6 text-center space-y-3">
          <h2 className="font-bold text-slate-900">Laporan Tidak Dapat Dibuka</h2>
          <p className="text-xs text-slate-500">{error || "Data praktikum tidak ditemukan."}</p>
          <Link to="/" className="btn-primary py-2 px-4 text-xs inline-block">
            Kembali ke Dashboard
          </Link>
        </div>
      </div>
    );
  }

  return (
    <ReportWizard
      praktikum={bundle.praktikum}
      mingguKe={mingguKe}
      initialData={bundle.laporan}
      profile={bundle.profile}
    />
  );
}
