export interface GeminiModelOption {
  id: string;
  label: string;
  badge: string;
  badgeColor: string;
  activeCardClass: string;
  radioColorClass: string;
  quotaLabel: string;
  description: string;
}

export const GEMINI_MODEL_OPTIONS: GeminiModelOption[] = [
  {
    id: "gemini-3.8-flash",
    label: "Gemini 3.8 Flash",
    badge: "Rekomendasi Utama",
    badgeColor: "bg-emerald-100 text-emerald-800",
    activeCardClass: "bg-amber-50/70 border-amber-400 ring-2 ring-amber-400/20 shadow-xs",
    radioColorClass: "text-amber-600 focus:ring-amber-500",
    quotaLabel: "5 RPM · 250K TPM · 20 RPD",
    description:
      "Multimodal vision cerdas generasi terbaru, akurat membaca screenshot kode & terminal."
  },
  {
    id: "gemini-4-hydrogen",
    label: "Gemini 4 Hydrogen",
    badge: "Generasi 4 (Aktif)",
    badgeColor: "bg-indigo-100 text-indigo-800",
    activeCardClass: "bg-indigo-50/70 border-indigo-400 ring-2 ring-indigo-400/20 shadow-xs",
    radioColorClass: "text-indigo-600 focus:ring-indigo-500",
    quotaLabel: "5 RPM · 250K TPM · 20 RPD",
    description:
      "Model generasi ke-4 dengan penalaran kuat untuk analisis teknis, refleksi, dan kode program."
  },
  {
    id: "gemini-3.6-flash",
    label: "Gemini 3.6 Flash",
    badge: "Alternatif Cepat",
    badgeColor: "bg-blue-100 text-blue-800",
    activeCardClass: "bg-blue-50/70 border-blue-400 ring-2 ring-blue-400/20 shadow-xs",
    radioColorClass: "text-blue-600 focus:ring-blue-500",
    quotaLabel: "5 RPM · 250K TPM · 20 RPD",
    description:
      "Model Flash seimbang untuk analisis modul praktikum serta cadangan saat model lain sibuk."
  },
  {
    id: "gemini-3.5-flash-lite",
    label: "Gemini 3.5 Flash Lite",
    badge: "Kuota Besar (500/hari)",
    badgeColor: "bg-teal-100 text-teal-800",
    activeCardClass: "bg-teal-50/70 border-teal-400 ring-2 ring-teal-400/20 shadow-xs",
    radioColorClass: "text-teal-600 focus:ring-teal-500",
    quotaLabel: "15 RPM · 250K TPM · 500 RPD",
    description:
      "Paling cepat dan memiliki limit harian terbesar (500 request/hari), ideal untuk pemakaian rutin."
  }
];
