"use client";

import React, { useState, useEffect } from "react";
import { Cpu, X, Key, Check, AlertCircle, ShieldCheck, Trash2 } from "lucide-react";
import { GEMINI_MODEL_OPTIONS } from "@/lib/gemini-models";

interface MaskedKeyEntry {
  index: number;
  masked: string;
}

interface AiSettingsModalProps {
  isOpen: boolean;
  onClose: () => void;
  onSaved?: (model: string) => void;
}

export function AiSettingsModal({ isOpen, onClose, onSaved }: AiSettingsModalProps) {
  const [apiKey, setApiKey] = useState("");
  const [appendMode, setAppendMode] = useState(false);
  const [selectedModel, setSelectedModel] = useState("gemini-3.8-flash");
  const [hasCustomKey, setHasCustomKey] = useState(false);
  const [customKeyCount, setCustomKeyCount] = useState(0);
  const [envKeyCount, setEnvKeyCount] = useState(0);
  const [totalActiveKeys, setTotalActiveKeys] = useState(0);
  const [maskedKey, setMaskedKey] = useState("");
  const [maskedKeys, setMaskedKeys] = useState<MaskedKeyEntry[]>([]);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [successMsg, setSuccessMsg] = useState<string | null>(null);

  const loadSettings = () => {
    fetch("/api/settings")
      .then((res) => res.json())
      .then((data) => {
        setSelectedModel(data.selectedModel || "gemini-3.8-flash");
        setHasCustomKey(Boolean(data.hasCustomKey));
        setCustomKeyCount(data.customKeyCount || 0);
        setEnvKeyCount(data.envKeyCount || 0);
        setTotalActiveKeys(data.totalActiveKeys || 0);
        setMaskedKey(data.maskedKey || "");
        setMaskedKeys(Array.isArray(data.maskedKeys) ? data.maskedKeys : []);
        setApiKey("");
      })
      .catch(() => {});
  };

  useEffect(() => {
    if (isOpen) {
      setError(null);
      setSuccessMsg(null);
      setAppendMode(false);
      loadSettings();
    }
  }, [isOpen]);

  if (!isOpen) return null;

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setIsSaving(true);
    setError(null);
    setSuccessMsg(null);

    try {
      const res = await fetch("/api/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          apiKey: apiKey.trim() ? apiKey.trim() : undefined,
          appendKeys: appendMode,
          selectedModel
        })
      });
      const data = await res.json();
      if (!res.ok) {
        throw new Error(data.error || "Gagal menyimpan pengaturan.");
      }
      setHasCustomKey(data.hasCustomKey);
      setCustomKeyCount(data.customKeyCount || 0);
      setEnvKeyCount(data.envKeyCount || 0);
      setTotalActiveKeys(data.totalActiveKeys || 0);
      setMaskedKey(data.maskedKey || "");
      setMaskedKeys(Array.isArray(data.maskedKeys) ? data.maskedKeys : []);
      setApiKey("");
      setSuccessMsg(
        `Pengaturan AI disimpan (Model: ${selectedModel}, ${data.totalActiveKeys || 0} API Key aktif).`
      );
      if (onSaved) onSaved(selectedModel);
      setTimeout(() => {
        onClose();
      }, 1200);
    } catch (err: any) {
      setError(err.message || "Terjadi kesalahan saat menyimpan pengaturan.");
    } finally {
      setIsSaving(false);
    }
  };

  const handleClearCustomKeys = async () => {
    setIsSaving(true);
    setError(null);
    setSuccessMsg(null);
    try {
      const res = await fetch("/api/settings", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          clearCustomKeys: true,
          selectedModel
        })
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data.error || "Gagal menghapus key kustom.");
      setHasCustomKey(false);
      setCustomKeyCount(0);
      setMaskedKeys([]);
      setMaskedKey("");
      setTotalActiveKeys(data.totalActiveKeys || 0);
      setSuccessMsg(
        data.envKeyCount > 0
          ? `Key kustom dihapus. Menggunakan ${data.envKeyCount} API Key cadangan dari .env.`
          : "Key kustom dihapus."
      );
    } catch (err: any) {
      setError(err.message || "Gagal menghapus API key.");
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-900/60 backdrop-blur-xs animate-in fade-in duration-200 overflow-y-auto">
      <div className="paper-card max-w-lg w-full p-6 shadow-2xl relative animate-in zoom-in-95 duration-200 border-t-4 border-t-[#002b66] my-6">
        <div className="flex items-center justify-between pb-4 mb-4 border-b border-slate-100">
          <div className="flex items-center space-x-2.5">
            <div className="w-9 h-9 rounded-xl bg-gradient-to-br from-[#002b66] to-[#0d47a1] flex items-center justify-center text-amber-300 shadow-sm">
              <Cpu className="w-5 h-5" />
            </div>
            <div>
              <h3 className="font-extrabold text-[#002b66] text-base">Pengaturan Model AI</h3>
              <p className="text-xs text-slate-500">Konfigurasi Google Gemini & Multi-API Key Failover</p>
            </div>
          </div>
          <button
            onClick={onClose}
            type="button"
            className="p-1.5 rounded-lg text-slate-400 hover:text-slate-600 hover:bg-slate-100 transition-colors"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {error && (
          <div className="mb-4 p-3 rounded-xl bg-rose-50 border border-rose-200 text-rose-700 text-xs flex items-center space-x-2">
            <AlertCircle className="w-4 h-4 flex-shrink-0" />
            <span>{error}</span>
          </div>
        )}

        {successMsg && (
          <div className="mb-4 p-3 rounded-xl bg-emerald-50 border border-emerald-200 text-emerald-700 text-xs flex items-center space-x-2">
            <Check className="w-4 h-4 flex-shrink-0" />
            <span>{successMsg}</span>
          </div>
        )}

        <form onSubmit={handleSave} className="space-y-4">
          {/* Pilihan Model AI */}
          <div>
            <label className="paper-label flex items-center justify-between mb-2">
              <span>Pilihan Model AI</span>
              <span className="text-[10px] font-semibold text-amber-700 bg-amber-50 px-2 py-0.5 rounded-full border border-amber-200/60">
                Aktif: {selectedModel}
              </span>
            </label>

            <div className="grid grid-cols-1 gap-2">
              {GEMINI_MODEL_OPTIONS.map((modelOpt) => {
                const isSelected = selectedModel === modelOpt.id;
                return (
                  <label
                    key={modelOpt.id}
                    onClick={() => setSelectedModel(modelOpt.id)}
                    className={`cursor-pointer p-2.5 rounded-xl border text-left transition-all flex items-start space-x-3 ${
                      isSelected
                        ? modelOpt.activeCardClass
                        : "bg-white border-slate-200 hover:border-slate-300"
                    }`}
                  >
                    <input
                      type="radio"
                      name="modalModelTier"
                      value={modelOpt.id}
                      checked={isSelected}
                      onChange={() => setSelectedModel(modelOpt.id)}
                      className={`mt-0.5 ${modelOpt.radioColorClass}`}
                    />
                    <div className="flex-1 min-w-0">
                      <div className="flex items-center justify-between gap-2 flex-wrap">
                        <div className="flex items-center space-x-1.5 flex-wrap">
                          <span className="text-xs font-bold text-slate-900">{modelOpt.label}</span>
                          <span className={`px-1.5 py-0.5 rounded text-[10px] font-extrabold ${modelOpt.badgeColor}`}>
                            {modelOpt.badge}
                          </span>
                        </div>
                        <span className="text-[10px] font-mono text-slate-500">
                          {modelOpt.quotaLabel}
                        </span>
                      </div>
                      <p className="text-[11px] text-slate-500 mt-0.5 leading-snug">
                        {modelOpt.description}
                      </p>
                    </div>
                  </label>
                );
              })}
            </div>
          </div>

          {/* Input Multi-API Key */}
          <div>
            <label className="paper-label flex items-center justify-between mb-1">
              <span className="flex items-center space-x-1.5">
                <Key className="w-3.5 h-3.5 text-slate-500" />
                <span>Daftar Google Gemini API Key (Auto-Failover)</span>
              </span>
              <span className="text-[10px] font-bold text-emerald-700 bg-emerald-50 px-2 py-0.5 rounded-full border border-emerald-200 flex items-center space-x-1">
                <ShieldCheck className="w-3 h-3" />
                <span>{totalActiveKeys} Key Aktif</span>
              </span>
            </label>

            {hasCustomKey && maskedKeys.length > 0 && (
              <div className="mb-2 p-2.5 rounded-xl bg-slate-50 border border-slate-200">
                <div className="flex items-center justify-between mb-1.5">
                  <span className="text-[11px] font-bold text-slate-700">
                    {customKeyCount} Key Kustom Tersimpan {envKeyCount > 0 ? `(+${envKeyCount} cadangan .env)` : ""}:
                  </span>
                  <button
                    type="button"
                    onClick={handleClearCustomKeys}
                    disabled={isSaving}
                    className="text-[10px] text-rose-600 hover:text-rose-700 font-semibold inline-flex items-center space-x-1"
                  >
                    <Trash2 className="w-3 h-3" />
                    <span>Hapus Kustom</span>
                  </button>
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {maskedKeys.map((item) => (
                    <span
                      key={item.index}
                      className="text-[10px] font-mono bg-white border border-slate-200 text-slate-700 px-2 py-0.5 rounded-md"
                    >
                      #{item.index} {item.masked}
                    </span>
                  ))}
                </div>
              </div>
            )}

            <textarea
              rows={3}
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
              placeholder={
                hasCustomKey
                  ? "Kosongkan jika tidak ingin mengubah key. Atau tempel banyak API key (1 key per baris / pisah koma)..."
                  : "Tempel 1 atau banyak API Key (AQ... / AIzaSy...), 1 key per baris atau pisah koma..."
              }
              className="paper-input text-xs font-mono resize-y"
            />

            {hasCustomKey && (
              <label className="mt-1.5 flex items-center space-x-2 text-[11px] text-slate-600 cursor-pointer">
                <input
                  type="checkbox"
                  checked={appendMode}
                  onChange={(e) => setAppendMode(e.target.checked)}
                  className="rounded border-slate-300 text-[#002b66] focus:ring-[#002b66]"
                />
                <span>Tambahkan ke daftar key yang sudah ada (jangan timpa key lama)</span>
              </label>
            )}

            <p className="text-[11px] text-slate-500 mt-1.5">
              Jika API Key #1 terkena limit (429) atau tidak valid, sistem otomatis beralih ke Key #2, #3, dst. Dapatkan key di{" "}
              <a
                href="https://aistudio.google.com/app/apikey"
                target="_blank"
                rel="noreferrer"
                className="text-[#002b66] hover:underline font-bold"
              >
                aistudio.google.com
              </a>
              .
            </p>
          </div>

          {/* Tombol Aksi */}
          <div className="pt-2 flex items-center justify-end space-x-2">
            <button
              type="button"
              onClick={onClose}
              className="btn-secondary py-2 px-3 text-xs"
            >
              Batal
            </button>
            <button
              type="submit"
              disabled={isSaving}
              className="btn-primary py-2 px-4 text-xs font-bold"
            >
              {isSaving ? "Menyimpan..." : "Simpan Pengaturan"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
