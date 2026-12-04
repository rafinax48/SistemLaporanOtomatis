import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { HomePage } from "@/src/pages/HomePage";
import { PraktikumDetailPage } from "@/src/pages/PraktikumDetailPage";
import { LaporanMingguanPage } from "@/src/pages/LaporanMingguanPage";

export function App() {
  return (
    <div className="min-h-screen font-sans bg-slate-50 text-slate-900 antialiased selection:bg-amber-200 selection:text-[#002b66] relative overflow-x-hidden">
      <div className="fixed inset-0 pointer-events-none z-0 overflow-hidden opacity-60">
        <div className="absolute -top-40 -right-40 w-96 h-96 rounded-full bg-gradient-to-br from-blue-200/40 via-indigo-100/30 to-transparent blur-3xl" />
        <div className="absolute top-1/3 -left-40 w-96 h-96 rounded-full bg-gradient-to-tr from-amber-100/35 via-orange-50/20 to-transparent blur-3xl" />
        <div className="absolute -bottom-40 right-1/4 w-[30rem] h-[30rem] rounded-full bg-gradient-to-tl from-sky-100/40 via-blue-50/20 to-transparent blur-3xl" />
      </div>
      <div className="relative z-10">
        <BrowserRouter>
          <Routes>
            <Route path="/" element={<HomePage />} />
            <Route path="/praktikum/:id" element={<PraktikumDetailPage />} />
            <Route path="/praktikum/:id/laporan/:minggu" element={<LaporanMingguanPage />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        </BrowserRouter>
      </div>
    </div>
  );
}
