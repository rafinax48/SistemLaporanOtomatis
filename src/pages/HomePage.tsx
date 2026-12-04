import { useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { OnboardingView } from "@/app/components/onboarding-view";
import { DashboardView } from "@/app/components/dashboard-view";
import { isTauriRuntime } from "@/src/lib/tauri-bridge";

interface ProfileData {
  id: string;
  nama: string;
  nim: string;
  kelas: string;
  foto?: string | null;
}

interface PraktikumItem {
  id: string;
  nama: string;
  totalMinggu: number;
  jadwal: string;
  completedCount: number;
  progressPercent: number;
}

export function HomePage() {
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [profile, setProfile] = useState<ProfileData | null>(null);
  const [praktikumList, setPraktikumList] = useState<PraktikumItem[]>([]);

  const loadData = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      if (isTauriRuntime()) {
        const [prof, list] = await Promise.all([
          invoke<ProfileData | null>("get_profile"),
          invoke<PraktikumItem[]>("list_praktikum"),
        ]);
        setProfile(prof);
        setPraktikumList(list || []);
      } else {
        const [pRes, lRes] = await Promise.all([fetch("/api/profile"), fetch("/api/praktikum")]);
        setProfile(await pRes.json());
        setPraktikumList(await lRes.json());
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadData();
    const handler = () => loadData();
    window.addEventListener("app:refresh", handler);
    return () => window.removeEventListener("app:refresh", handler);
  }, [loadData]);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-slate-50">
        <div className="text-center space-y-3">
          <img src="/uad_logo.png" alt="Logo UAD" className="w-12 h-12 mx-auto animate-pulse object-contain" />
          <p className="text-xs font-bold text-[#002b66]">Memuat Sistem Laporan Praktikum UAD...</p>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="min-h-screen flex items-center justify-center p-6">
        <div className="paper-card max-w-md w-full p-6 text-center space-y-3 border-t-4 border-t-rose-500">
          <h2 className="font-bold text-rose-700 text-base">Gagal Memuat Database Lokal</h2>
          <p className="text-xs text-slate-600">{error}</p>
          <button onClick={loadData} className="btn-primary py-2 px-4 text-xs">
            Coba Lagi
          </button>
        </div>
      </div>
    );
  }

  if (!profile || praktikumList.length === 0) {
    return <OnboardingView onComplete={loadData} />;
  }

  return (
    <DashboardView
      key={`${profile.id}-${praktikumList.length}`}
      initialProfile={profile}
      initialPraktikumList={praktikumList}
    />
  );
}
