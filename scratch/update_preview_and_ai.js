const fs = require('fs');
const path = require('path');

const targetFile = path.join(__dirname, '../app/components/report-wizard.tsx');
let content = fs.readFileSync(targetFile, 'utf8');

const isCrlf = content.includes('\r\n');
if (isCrlf) content = content.replace(/\r\n/g, '\n');

// 1. Ganti renderLaprakPage
const renderLaprakOldRegex = /const renderLaprakPage = \(isMini = false\) => \([\s\S]*?      \{\/\* F\. Ulasan Praktikum BOLD \*\/\}[\s\S]*?      <\/div>\n    <\/div>\n  \);/;

const renderLaprakNew = `const renderLaprakPage = (isMini = false) => (
    <div
      className={\`bg-white text-slate-800 \${isMini ? "p-3 text-[7.5px]" : "p-8 text-[11pt]"} flex flex-col justify-start h-full select-none space-y-2 overflow-hidden\`}
      style={{
        fontFamily: "Calibri, Carlito, 'Segoe UI', sans-serif",
        lineHeight: "1.35",
      }}
    >
      {/* II. Hasil Praktikum (Level 1: Indent 0, Calibri 11 Bold) */}
      <div className={\`font-bold \${isMini ? "text-[9px]" : "text-sm"} text-slate-900\`}>
        II. Hasil Praktikum
      </div>

      {/* 2.1 Hasil Praktikum (Level 2: Indent 0.5 cm, Calibri 11 Bold) */}
      <div className="pl-1 sm:pl-2 space-y-2">
        <div className={\`font-bold \${isMini ? "text-[8px]" : "text-xs"} text-slate-900\`}>
          2.1 Hasil Praktikum
        </div>

        {/* Kalimat Pengantar */}
        <p className={\`font-normal text-slate-800 text-justify \${isMini ? "text-[6.5px]" : "text-xs"} leading-snug\`}>
          {laprakIntro || \`Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi \${materi || praktikum.nama}:\`}
        </p>

        {/* Tabel / Blok Kode Program 2.x */}
        <div className="space-y-1.5">
          {laprakCodes.map((codeItem) => (
            <div key={codeItem.id} className="ml-0 mr-auto" style={{ width: "95%" }}>
              <div className={\`font-bold text-slate-900 mb-0.5 \${isMini ? "text-[7px]" : "text-xs"}\`}>
                Kode Program 2.{codeItem.order} {codeItem.title || \`Program Utama\`}
              </div>
              <div className="border border-slate-300 rounded bg-slate-50 p-1.5 font-mono text-slate-800 overflow-hidden leading-tight" style={{ fontSize: isMini ? "6px" : "10pt", fontFamily: "'Courier New', Courier, monospace" }}>
                <pre className="whitespace-pre overflow-x-hidden text-slate-900 max-h-16" style={{ fontFamily: "'Courier New', Courier, monospace" }}>
                  {codeItem.code.slice(0, isMini ? 120 : 300)}
                  {codeItem.code.length > (isMini ? 120 : 300) ? "\\n..." : ""}
                </pre>
              </div>
            </div>
          ))}
        </div>

        {/* Screenshot Gambar 2.x & Pembahasannya */}
        {laprakImages.length > 0 ? (
          <div className="space-y-1.5 text-center pt-1">
            {laprakImages.map((img, idx) => (
              <div key={img.id} className="mx-auto">
                <img
                  src={img.url}
                  alt={\`Hasil \${idx + 1}\`}
                  className={\`\${isMini ? "max-h-16" : "max-h-36"} max-w-full object-contain mx-auto rounded border border-slate-200\`}
                />
                <p className={\`text-slate-600 italic font-normal mt-0.5 \${isMini ? "text-[6.5px]" : "text-[10pt]"}\`}>
                  Gambar 2.{idx + 1}: {img.caption ? img.caption.replace(/#\\s*\\d+/g, "").trim() : \`Hasil Eksekusi Program \${idx + 1}\`}
                </p>
                {img.explanation && (
                  <p className={\`text-slate-700 text-justify font-normal mt-0.5 pl-1 sm:pl-2 indent-2 sm:indent-3 \${isMini ? "text-[6px] line-clamp-2" : "text-xs"}\`}>
                    {img.explanation}
                  </p>
                )}
              </div>
            ))}
          </div>
        ) : null}

        {/* 2.2 Ulasan Praktikum (Level 2: Indent 0.5 cm, Calibri 11 Bold) */}
        <div className="pt-2">
          <div className={\`font-bold \${isMini ? "text-[8px]" : "text-xs"} text-slate-900 mb-1\`}>
            2.2 Ulasan Praktikum
          </div>
          <div className={\`font-normal text-slate-800 text-justify whitespace-pre-line leading-relaxed \${isMini ? "text-[6px] line-clamp-4" : "text-xs"}\`}>
            {laprakUlasan || getDefaultUlasan(praktikum.nama, mingguKe, materi)}
          </div>
        </div>
      </div>
    </div>
  );`;

if (renderLaprakOldRegex.test(content)) {
  content = content.replace(renderLaprakOldRegex, renderLaprakNew);
  console.log('1. renderLaprakPage successfully replaced with Sub-Bab 2.1 & 2.2 preview (Alat & Bahan removed!)');
} else {
  console.log('1. Warning: renderLaprakOldRegex did not match');
}

// 2. Sempurnakan runGenerateIntroAI agar membaca kode dan caption nyata pengguna
const runGenerateIntroOld = `  // Dedicated AI Generator: Kalimat Pengantar Hasil Praktikum (2.1)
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
  };`;

const runGenerateIntroNew = `  // Dedicated AI Generator: Kalimat Pengantar Hasil Praktikum (2.1) - Membaca Kode & Keterangan Gambar Nyata
  const runGenerateIntroAI = () => {
    const topic = materi || praktikum?.nama || "praktikum ini";

    // Ekstraksi bukti nyata dari kode pengguna
    const userCodes = laprakCodes.filter((c) => c.code && c.code.trim().length > 0);
    const codeSnippet = userCodes.map((c) => c.code).join(" ");
    const foundFns = Array.from(codeSnippet.matchAll(/def\\s+([a-zA-Z0-9_]+)|void\\s+([a-zA-Z0-9_]+)|function\\s+([a-zA-Z0-9_]+)/g))
      .map((m) => m[1] || m[2] || m[3])
      .filter((f) => f && f !== "main")
      .slice(0, 2);

    // Ekstraksi bukti nyata dari keterangan gambar pengguna
    const userCaptions = laprakImages
      .filter((img) => Boolean(img.caption && img.caption.trim()))
      .map((img) => img.caption.replace(/#\\s*\\d+/g, "").trim());

    let specificDetail = "";
    if (foundFns.length > 0 && userCaptions.length > 0) {
      specificDetail = \`, mencakup pengujian fungsi \${foundFns.map((f) => \`'\${f}()'\`).join(" dan ")} serta verifikasi keluaran terminal (\${userCaptions[0]})\`;
    } else if (foundFns.length > 0) {
      specificDetail = \`, mencakup perancangan struktur algoritma dengan implementasi fungsi \${foundFns.map((f) => \`'\${f}()'\`).join(" dan ")}\`;
    } else if (userCaptions.length > 0) {
      specificDetail = \`, mencakup pengujian kode program serta verifikasi hasil eksekusi terminal (\${userCaptions[0]})\`;
    } else {
      specificDetail = ", mencakup perancangan struktur kode program serta evaluasi hasil eksekusi terminal di laboratorium";
    }

    const templates = [
      \`Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi "\${topic}"\${specificDetail}:\`,
      \`Berikut disajikan hasil perancangan kode program serta pembuktian luaran eksekusi terminal untuk materi "\${topic}"\${specificDetail}:\`,
      \`Berikut merupakan dokumentasi implementasi kode program serta verifikasi fungsionalitas luaran eksekusi pada topik "\${topic}"\${specificDetail}:\`,
      \`Berikut merupakan implementasi teknis kode program dan evaluasi alur eksekusi komputasi pada materi "\${topic}"\${specificDetail}:\`
    ];

    const filtered = templates.filter((t) => t !== laprakIntro);
    const chosen = filtered[Math.floor(Math.random() * filtered.length)] || templates[0];
    setLaprakIntro(chosen);
    setLaprakApproved(false);
  };`;

if (content.includes(runGenerateIntroOld)) {
  content = content.replace(runGenerateIntroOld, runGenerateIntroNew);
  console.log('2. runGenerateIntroAI updated to inspect real user code & image captions');
}

// 3. Sempurnakan runLaprakAI agar memberikan feedback jika kode atau gambar dibaca
const needleRunLaprakCodes = `      const allImgs = laprakImages
        .filter((img) => Boolean(img.url))
        .map((img) => ({ url: img.url, caption: img.caption || "", order: img.order }));
      const primaryImage = allImgs[0]?.url || null;
      const combinedCodes = getLaprakCodesForAI();`;

const replacementRunLaprakCodes = `      const allImgs = laprakImages
        .filter((img) => Boolean(img.url))
        .map((img) => ({ url: img.url, caption: img.caption || "", order: img.order }));
      const primaryImage = allImgs[0]?.url || null;
      const combinedCodes = getLaprakCodesForAI();

      // Cek apakah ada kode nyata atau keterangan gambar nyata
      const hasRealCode = Boolean(combinedCodes && combinedCodes.trim().length > 0);
      const hasCaptions = allImgs.some((img) => Boolean(img.caption && img.caption.trim()));`;

if (content.includes(needleRunLaprakCodes)) {
  content = content.replace(needleRunLaprakCodes, replacementRunLaprakCodes);
  console.log('3. Code & caption presence check added in runLaprakAI');
}

fs.writeFileSync(targetFile, isCrlf ? content.replace(/\n/g, '\r\n') : content, 'utf8');
console.log('Done.');

