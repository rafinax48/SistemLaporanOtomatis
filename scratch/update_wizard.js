const fs = require('fs');
const path = require('path');

const targetFile = path.join(__dirname, '../app/components/report-wizard.tsx');
let content = fs.readFileSync(targetFile, 'utf8');

// Normalisasi \r\n ke \n untuk penggantian
const isCrlf = content.includes('\r\n');
if (isCrlf) {
  content = content.replace(/\r\n/g, '\n');
}

// 1. Tambahkan fungsi handleGenerateAllExplanations di OrderedImageSection jika belum ada
if (!content.includes('handleGenerateAllExplanations')) {
  const needleSingleExp = '  const handleGenerateSingleExplanation = async (item: OrderedImage) => {';
  const newAllExp = `  const handleGenerateAllExplanations = async () => {
    if (images.length === 0) return;
    setGeneratingExplanationId("all");
    try {
      const allImgs = images
        .filter((img) => Boolean(img.url))
        .map((img) => ({ url: img.url, caption: img.caption || "", order: img.order }));
      const primaryImage = allImgs[0]?.url || null;
      const codeString = (codes && codes.length > 0)
        ? codes.map((c) => \`// File: \${c.title || \`Program \${c.order}\`}\\n\${c.code}\`).join("\\n\\n")
        : "";

      const res = await fetch("/api/laporan/analyze", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          step: sectionPrefix === "3" ? "posttest" : "laprak",
          materi,
          praktikumNama,
          images: allImgs,
          image: primaryImage,
          kodeProgram: codeString
        })
      });
      const json = await res.json();
      if (json.success && json.data) {
        if (Array.isArray(json.data.imageExplanations) && json.data.imageExplanations.length > 0) {
          const updated = images.map((img, idx) => {
            const matched =
              json.data.imageExplanations.find((item: any) => item.index === idx + 1 || item.order === idx + 1) ||
              json.data.imageExplanations[idx];
            if (matched) {
              return {
                ...img,
                caption: img.caption && img.caption.trim() ? img.caption : (matched.caption || img.caption),
                explanation: matched.explanation || img.explanation
              };
            }
            return img;
          });
          onChange(updated);
        }
      }
    } catch (err) {
      console.error("Gagal analisis semua gambar:", err);
    } finally {
      setGeneratingExplanationId(null);
    }
  };

${needleSingleExp}`;
  content = content.replace(needleSingleExp, newAllExp);
  console.log('1. handleGenerateAllExplanations added');
}

// 2. Tambahkan tombol Analisis Semua Gambar di header OrderedImageSection
const needleImageHeader = `      <div className="flex items-center justify-between">
        <label className="paper-label text-slate-800 flex items-center space-x-2">
          <ImageIcon className="w-4 h-4 text-[#002b66]" />
          <span>{label}</span>
          <span className="text-[11px] font-normal text-slate-500">
            ({images.length} gambar terpasang)
          </span>
        </label>
        <button
          type="button"
          onClick={() => fileInputRef.current?.click()}
          className="inline-flex items-center space-x-1.5 px-3 py-1.5 rounded-lg bg-blue-50 border border-blue-200 text-[#002b66] hover:bg-blue-100 text-xs font-bold transition-colors shadow-2xs"
        >
          <Plus className="w-3.5 h-3.5" />
          <span>Tambah Gambar</span>
        </button>
      </div>`;

const newImageHeader = `      <div className="flex flex-wrap items-center justify-between gap-2">
        <label className="paper-label text-slate-800 flex items-center space-x-2">
          <ImageIcon className="w-4 h-4 text-[#002b66]" />
          <span>{label}</span>
          <span className="text-[11px] font-normal text-slate-500">
            ({images.length} gambar terpasang)
          </span>
        </label>
        <div className="flex items-center space-x-2">
          {enableExplanation && images.length > 0 && (
            <button
              type="button"
              onClick={handleGenerateAllExplanations}
              disabled={generatingExplanationId !== null}
              className="inline-flex items-center space-x-1.5 px-3 py-1.5 rounded-lg bg-amber-50 hover:bg-amber-100 border border-amber-300 text-amber-900 text-xs font-bold transition-all shadow-2xs cursor-pointer disabled:opacity-50"
              title="Analisis semua screenshot sekaligus menggunakan AI Vision untuk mengisi judul dan pembahasan alur & luaran terminal"
            >
              <Sparkles className={\`w-3.5 h-3.5 text-amber-600 \${generatingExplanationId === "all" ? "animate-spin" : "animate-pulse"}\`} />
              <span>{generatingExplanationId === "all" ? "Menganalisis..." : "✨ Analisis Semua Gambar (AI)"}</span>
            </button>
          )}
          <button
            type="button"
            onClick={() => fileInputRef.current?.click()}
            className="inline-flex items-center space-x-1.5 px-3 py-1.5 rounded-lg bg-blue-50 border border-blue-200 text-[#002b66] hover:bg-blue-100 text-xs font-bold transition-colors shadow-2xs"
          >
            <Plus className="w-3.5 h-3.5" />
            <span>Tambah Gambar</span>
          </button>
        </div>
      </div>`;

if (content.includes(needleImageHeader)) {
  content = content.replace(needleImageHeader, newImageHeader);
  console.log('2. Image header updated with AI button');
}

// 3. Tambahkan runGenerateIntroAI dan pembaruan laprakIntro di runLaprakAI
if (!content.includes('runGenerateIntroAI')) {
  const needleRunLaprakAI = `  // AI Analyzer: Laprak\n  const runLaprakAI = async () => {`;
  const newIntroFunction = `  // Dedicated AI Generator: Kalimat Pengantar Hasil Praktikum (2.1)
  const runGenerateIntroAI = () => {
    const topic = materi || praktikum?.nama || "praktikum ini";
    const templates = [
      \`Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi "\${topic}", mencakup perancangan arsitektur kode program serta evaluasi hasil eksekusi terminal di laboratorium:\`,
      \`Berikut disajikan hasil perancangan algoritma, kompilasi kode program, serta pembuktian luaran eksekusi terminal untuk materi "\${topic}":\`,
      \`Berikut merupakan dokumentasi implementasi kode program serta verifikasi fungsionalitas luaran eksekusi praktikum pada topik "\${topic}":\`,
      \`Berikut merupakan implementasi teknis kode program dan evaluasi alur eksekusi komputasi pada materi "\${topic}" di lingkungan laboratorium:\`
    ];
    const filtered = templates.filter((t) => t !== laprakIntro);
    const chosen = filtered[Math.floor(Math.random() * filtered.length)] || templates[0];
    setLaprakIntro(chosen);
    setLaprakApproved(false);
  };

${needleRunLaprakAI}`;
  content = content.replace(needleRunLaprakAI, newIntroFunction);
  console.log('3. runGenerateIntroAI added');
}

// 4. Pastikan runLaprakAI mengupdate laprakIntro
const needleLaprakUlasanInAi = `        if (json.data.laprakUlasan) {
          setLaprakUlasan(json.data.laprakUlasan);
        }`;

const newLaprakUlasanInAi = `        if (json.data.laprakUlasan) {
          setLaprakUlasan(json.data.laprakUlasan);
        }
        if (!laprakIntro || laprakIntro.trim().length === 0 || laprakIntro.includes("Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi Minggu") || laprakIntro.includes("Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada modul ini")) {
          setLaprakIntro(\`Berikut merupakan hasil implementasi kode program serta verifikasi luaran eksekusi terminal pada materi \${materi || praktikum.nama}:\`);
        }`;

if (content.includes(needleLaprakUlasanInAi)) {
  content = content.replace(needleLaprakUlasanInAi, newLaprakUlasanInAi);
  console.log('4. laprakIntro auto-update in runLaprakAI added');
}

// 5. Ganti seluruh blok Step 2 lama ke format Sub-Bab 2.1 & 2.2
const step2OldRegex = /\{\/\* STEP 2: LAPRAK \*\/\}[\s\S]*?\{\/\* STEP 3: POSTTEST \*\/\}/;

const step2NewBlock = `{/* STEP 2: LAPRAK */}
              {currentStep === 2 && (
                <div className="paper-card p-6 sm:p-8 animate-in fade-in duration-200">
                  <div className="flex items-center justify-between pb-4 border-b border-slate-200 mb-6">
                    <div>
                      <span className="text-xs font-bold text-[#002b66] uppercase tracking-wider">Tahap 2 dari 4</span>
                      <h2 className="text-xl font-extrabold text-slate-900 mt-0.5">Bab II: Hasil Praktikum & Ulasan 5 Pilar</h2>
                    </div>
                    {laprakApproved && (
                      <span className="inline-flex items-center space-x-1 px-3 py-1 rounded-full text-xs font-bold bg-emerald-100 text-emerald-700">
                        <CheckCircle2 className="w-3.5 h-3.5" />
                        <span>Laprak Terverifikasi</span>
                      </span>
                    )}
                  </div>

                  <div className="space-y-6">
                    {/* SUB-BAB 2.1: HASIL PRAKTIKUM (KODE & SCREENSHOT) */}
                    <div className="p-5 sm:p-6 rounded-2xl bg-white border border-slate-200 shadow-sm space-y-5">
                      <div className="flex flex-col sm:flex-row sm:items-center justify-between pb-3 border-b border-slate-200 gap-3">
                        <div>
                          <div className="flex items-center space-x-2">
                            <span className="px-2.5 py-0.5 rounded bg-[#002b66] text-amber-300 font-extrabold text-xs shadow-2xs">
                              Sub-Bab 2.1
                            </span>
                            <h3 className="text-base font-extrabold text-slate-900">
                              2.1 Hasil Praktikum
                            </h3>
                          </div>
                          <p className="text-xs text-slate-500 mt-0.5">
                            Memuat kalimat pengantar hasil praktikum, implementasi kode program (Kode Program 2.x), serta tangkapan layar eksekusi (Gambar 2.x) beserta pembahasannya.
                          </p>
                        </div>

                        {/* Tombol AI Utama Hasil Praktikum */}
                        <button
                          type="button"
                          onClick={runLaprakAI}
                          disabled={analyzingLaprak}
                          className="btn-ai-sparkle py-2 px-3.5 text-xs font-bold shadow-sm self-start sm:self-auto shrink-0 cursor-pointer"
                          title="Analisis seluruh kode dan screenshot keluaran menggunakan AI Vision untuk menyusun narasi hasil dan ulasan secara instan"
                        >
                          <Sparkles className={\`w-3.5 h-3.5 text-amber-300 \${analyzingLaprak ? "animate-spin" : "animate-pulse"}\`} />
                          <span>{analyzingLaprak ? "AI Sedang Menganalisis..." : "✨ Analisis AI Hasil Praktikum"}</span>
                        </button>
                      </div>

                      {/* Banner Info Fitur AI */}
                      <div className="p-3.5 rounded-xl bg-blue-50/80 border border-blue-200 flex items-start space-x-3 text-xs text-blue-900">
                        <Sparkles className="w-4 h-4 text-blue-600 mt-0.5 shrink-0" />
                        <div className="leading-relaxed">
                          <span className="font-bold">Bantuan AI Hasil Praktikum Aktif:</span> Klik tombol <strong>"✨ Analisis AI Hasil Praktikum"</strong> di atas atau tombol <strong>"Generate AI"</strong> pada tiap gambar di bawah. AI Vision akan membaca tangkapan layar terminal Anda, menyusun judul formal & pembahasan alur eksekusi per gambar, mengisi kalimat pengantar, serta menyusun ulasan refleksi 5 pilar tanpa AI slop.
                        </div>
                      </div>

                      {/* Input Teks Pengantar 2.1 */}
                      <div className="space-y-1.5">
                        <div className="flex items-center justify-between">
                          <label className="paper-label text-slate-700 text-xs font-bold">
                            Kalimat Pengantar Hasil Praktikum (2.1)
                          </label>
                          <div className="flex items-center space-x-2">
                            <button
                              type="button"
                              onClick={runGenerateIntroAI}
                              className="inline-flex items-center space-x-1 px-2.5 py-1 rounded-md bg-blue-50 hover:bg-blue-100 border border-blue-200 text-[#002b66] text-[11px] font-bold transition-all shadow-2xs cursor-pointer"
                              title="Buat variasi kalimat pembuka akademis dengan AI"
                            >
                              <Sparkles className="w-3 h-3 text-amber-500" />
                              <span>Variasi Pengantar (AI)</span>
                            </button>
                            <button
                              type="button"
                              onClick={() => {
                                setLaprakIntro(\`Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi \${materi || praktikum.nama}:\`);
                                setLaprakApproved(false);
                              }}
                              className="text-[11px] font-semibold text-slate-500 hover:text-slate-800 px-2 py-1 rounded border border-slate-200 bg-slate-50 hover:bg-slate-100 transition-colors"
                              title="Gunakan kalimat pengantar standar"
                            >
                              Default
                            </button>
                          </div>
                        </div>
                        <input
                          type="text"
                          value={laprakIntro}
                          onChange={(e) => {
                            setLaprakIntro(e.target.value);
                            setLaprakApproved(false);
                          }}
                          className="paper-input text-xs"
                          placeholder={\`Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi \${materi || "modul ini"}:\`}
                        />
                      </div>

                      {/* 1. Bagian Urutan Kode Program Laprak */}
                      <OrderedCodeSection
                        codes={laprakCodes}
                        onChange={(newCodes) => {
                          setLaprakCodes(newCodes);
                          setLaprakApproved(false);
                        }}
                        label="Kode Program Praktikum (Kode Program 2.x)"
                        sectionPrefix="2"
                        defaultTemplate={getDefaultCodeTemplate(praktikum.nama, mingguKe, false)}
                      />

                      {/* 2. Bagian Urutan Gambar Screenshot Laprak */}
                      <OrderedImageSection
                        images={laprakImages}
                        onChange={(newImgs) => {
                          setLaprakImages(newImgs);
                          setLaprakApproved(false);
                        }}
                        label="Tangkapan Layar & Pembahasan Eksekusi Program (Gambar 2.x)"
                        sectionPrefix="2"
                        praktikumNama={praktikum.nama}
                        materi={materi}
                        codes={laprakCodes}
                        enableExplanation={true}
                      />
                    </div>

                    {/* SUB-BAB 2.2: ULASAN PRAKTIKUM (5 PILAR REFLEKSI MAHASISWA) */}
                    <div className="p-5 sm:p-6 rounded-2xl bg-white border border-slate-200 shadow-sm space-y-4">
                      <div className="flex flex-col sm:flex-row sm:items-center justify-between pb-3 border-b border-slate-200 gap-2">
                        <div>
                          <div className="flex items-center space-x-2">
                            <span className="px-2.5 py-0.5 rounded bg-[#002b66] text-amber-300 font-extrabold text-xs shadow-2xs">
                              Sub-Bab 2.2
                            </span>
                            <h3 className="text-base font-extrabold text-slate-900">
                              2.2 Ulasan Praktikum (5 Pilar Refleksi Mahasiswa)
                            </h3>
                          </div>
                          <p className="text-xs text-slate-500 mt-0.5">
                            Refleksi personal mahasiswa mencakup 5 Pilar: 1. Pembelajaran, 2. Kendala, 3. Solusi, 4. Hasil, dan 5. Temuan.
                          </p>
                        </div>
                        <button
                          type="button"
                          onClick={() => {
                            setLaprakUlasan(getDefaultUlasan(praktikum.nama, mingguKe, materi));
                            setLaprakApproved(false);
                          }}
                          className="text-[11px] font-bold text-slate-600 hover:text-[#002b66] border border-slate-200 px-2.5 py-1.5 rounded-lg bg-slate-50 hover:bg-slate-100 transition-colors self-start sm:self-auto cursor-pointer"
                          title="Gunakan template panduan 5 pilar resmi"
                        >
                          Template 5 Pilar
                        </button>
                      </div>

                      <textarea
                        rows={8}
                        value={laprakUlasan}
                        onChange={(e) => {
                          setLaprakUlasan(e.target.value);
                          setLaprakApproved(false);
                        }}
                        className="paper-input text-xs leading-relaxed text-justify font-sans"
                        placeholder="1. Pembelajaran: ...&#10;2. Kendala: ...&#10;3. Solusi: ...&#10;4. Hasil: ...&#10;5. Temuan: ..."
                      />
                      <div className="p-3 rounded-xl bg-amber-50/70 border border-amber-200 text-xs text-amber-900 space-y-1">
                        <p className="font-bold">Panduan Rubrik SKOR 5 Ulasan Mahasiswa:</p>
                        <p className="text-amber-800 leading-relaxed">
                          Uraikan kendala riil yang dihadapi saat praktikum (misal galat sintaks, tipe data, konfigurasi pustaka/interpreter) dan solusi teknis konkret yang diambil agar mendapatkan skor maksimal.
                        </p>
                      </div>
                    </div>

                    {/* Pertanyaan Konfirmasi Interaktif */}
                    <div className="p-5 rounded-xl border border-blue-200 bg-blue-50/60 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                      <div>
                        <h4 className="text-sm font-bold text-[#002b66]">
                          Apakah hasil laporan praktikum ini sudah sesuai?
                        </h4>
                        <p className="text-xs text-slate-600 mt-0.5">
                          Periksa pratinjau tabel kode terpisah dan tangkapan layar di samping kanan.
                        </p>
                      </div>

                      <div className="flex items-center space-x-2.5">
                        <button
                          type="button"
                          onClick={handleResetLaprak}
                          className="btn-secondary py-2 px-3 text-xs text-rose-700 hover:bg-rose-50 border-rose-200"
                        >
                          <RotateCcw className="w-3.5 h-3.5 text-rose-600" />
                          <span>Input Ulang</span>
                        </button>

                        <button
                          type="button"
                          onClick={handleConfirmLaprak}
                          className="btn-success py-2 px-4 text-xs shadow-md shadow-emerald-600/20"
                        >
                          <Check className="w-3.5 h-3.5" />
                          <span>Konfirmasi & Lanjut</span>
                        </button>
                      </div>
                    </div>
                  </div>
                </div>
              )}\n\n              {/* STEP 3: POSTTEST */}`;

if (step2OldRegex.test(content)) {
  content = content.replace(step2OldRegex, step2NewBlock);
  console.log('5. Step 2 cleanly replaced with Sub-Bab 2.1 & 2.2 with AI features');
} else {
  console.log('5. Warning: Step 2 regex did not match');
}

fs.writeFileSync(targetFile, isCrlf ? content.replace(/\n/g, '\r\n') : content, 'utf8');
console.log('Done updating report-wizard.tsx');

