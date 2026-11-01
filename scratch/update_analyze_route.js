const fs = require('fs');
const path = require('path');

const targetFile = path.join(__dirname, '../app/api/laporan/analyze/route.ts');
let content = fs.readFileSync(targetFile, 'utf8');

const isCrlf = content.includes('\r\n');
if (isCrlf) content = content.replace(/\r\n/g, '\n');

// 1. Tambahkan laprakIntro di inspectStudentArtifacts
const needleInspectReturn = `  return {
    laprakBahan: tools,
    laprakLangkah: steps,
    laprakAnalisis: analisisTeknisAI,
    laprakUlasan: ulasanMahasiswaDefault,`;

const replaceInspectReturn = `  let introDetails = "";
  if (functions.length > 0 && captions.length > 0) {
    introDetails = \`, mencakup pengujian fungsi \${functions.slice(0, 2).map((f) => \`'\${f}()'\`).join(" dan ")} serta verifikasi keluaran terminal (\${captions[0]})\`;
  } else if (functions.length > 0) {
    introDetails = \`, mencakup perancangan struktur kode program dengan implementasi fungsi \${functions.slice(0, 2).map((f) => \`'\${f}()'\`).join(" dan ")}\`;
  } else if (captions.length > 0) {
    introDetails = \`, mencakup pengujian kode program serta verifikasi hasil eksekusi terminal (\${captions[0]})\`;
  } else {
    introDetails = ", mencakup perancangan arsitektur kode program serta evaluasi hasil eksekusi terminal di laboratorium";
  }

  const laprakIntro = \`Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi "\${materi || praktikumNama}"\${introDetails}:\`;

  return {
    laprakIntro,
    laprakBahan: tools,
    laprakLangkah: steps,
    laprakAnalisis: analisisTeknisAI,
    laprakUlasan: ulasanMahasiswaDefault,`;

if (content.includes(needleInspectReturn)) {
  content = content.replace(needleInspectReturn, replaceInspectReturn);
  console.log('1. inspectStudentArtifacts updated with contextual laprakIntro');
}

// 2. Tambahkan laprakIntro di prompt Gemini dan response
const needlePrompt = `1. PEMBAHASAN SETIAP SCREENSHOT (ALUR & LUARAN TERMINAL):
   - Analisis setiap gambar screenshot yang dilampirkan mahasiswa.
   - Buatkan "imageExplanations": untuk SETIAP gambar screenshot, sertakan "caption" (judul formal ringkas) dan "explanation" (paragraf pembahasan 2-4 kalimat yang WAJIB menguraikan:
     a) Alur Eksekusi Program: inisialisasi lingkungan kerja, logika perintah, fungsi yang dipanggil, atau aksi pada antarmuka.
     b) Luaran Terminal / Output: teks luaran, nilai keluaran, atau perubahan visual pada konsol terminal/aplikasi beserta maknanya).
2. ANALISIS PRAKTIKUM (EKSPLISIT DAN TEKNIS):
   - "laprakAnalisis": Analisis teknis mendalam mengenai arsitektur kode, alur komputasi data, modularitas fungsi, dan validasi fungsionalitas sistem tanpa kata pengantar bertele-tele.
3. REFLEKSI ULASAN MAHASISWA (5 PILAR REALISTIS):`;

const replacePrompt = `1. BACA TERLEBIH DAHULU KODE PROGRAM & KETERANGAN / CAPTION GAMBAR YANG DIINPUTKAN:
   - Amati nama modul, fungsi, variabel, alur perulangan/percabangan, serta pesan luaran terminal pada screenshot yang dilampirkan.
   - "laprakIntro": Susun kalimat pengantar Sub-Bab 2.1 (1-2 kalimat) yang menyebutkan topik praktikum, modul/fungsi kode utama yang diuji, serta verifikasi luaran terminal.
2. PEMBAHASAN SETIAP SCREENSHOT (ALUR & LUARAN TERMINAL):
   - Untuk SETIAP gambar screenshot, buatkan "caption" resmi dan "explanation" (2-4 kalimat) yang WAJIB menguraikan:
     a) Alur Eksekusi Program: pemanggilan fungsi spesifik dari kode, masukan uji, atau proses komputasi yang berlangsung.
     b) Luaran Terminal / Output: nilai keluaran, pesan sukses, atau teks yang tampil di konsol terminal beserta validasinya.
3. REFLEKSI ULASAN MAHASISWA (5 PILAR REALISTIS):`;

if (content.includes(needlePrompt)) {
  content = content.replace(needlePrompt, replacePrompt);
  console.log('2. Gemini prompt updated with mandatory code & caption inspection instruction');
}

// 3. Tambahkan laprakIntro di JSON template prompt
const needleJsonTpl = `  "laprakAnalisis": "Berdasarkan pengujian dan analisis teknis terhadap kode program dan screenshot...",`;
const replaceJsonTpl = `  "laprakIntro": "Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi...",
  "laprakAnalisis": "Berdasarkan pengujian dan analisis teknis terhadap kode program dan screenshot...",`;

if (content.includes(needleJsonTpl)) {
  content = content.replace(needleJsonTpl, replaceJsonTpl);
  console.log('3. laprakIntro added to JSON template in prompt');
}

// 4. Tambahkan laprakIntro di response data object
const needleAiDataResponse = `            laprakAnalisis: finalAnalisis || "Hasil praktikum telah berhasil dieksekusi dan diverifikasi sesuai modul.",
            laprakUlasan: finalUlasan || null,
            imageExplanations: Array.isArray(aiCall.data.imageExplanations) ? aiCall.data.imageExplanations : []`;

const replaceAiDataResponse = `            laprakIntro: aiCall.data.laprakIntro || null,
            laprakAnalisis: finalAnalisis || "Hasil praktikum telah berhasil dieksekusi dan diverifikasi sesuai modul.",
            laprakUlasan: finalUlasan || null,
            imageExplanations: Array.isArray(aiCall.data.imageExplanations) ? aiCall.data.imageExplanations : []`;

if (content.includes(needleAiDataResponse)) {
  content = content.replace(needleAiDataResponse, replaceAiDataResponse);
  console.log('4. laprakIntro added to AI response payload');
}

fs.writeFileSync(targetFile, isCrlf ? content.replace(/\n/g, '\r\n') : content, 'utf8');
console.log('Done.');

