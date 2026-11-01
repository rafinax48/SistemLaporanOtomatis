const fs = require('fs');
const path = require('path');

const targetFile = path.join(__dirname, '../app/components/report-wizard.tsx');
let content = fs.readFileSync(targetFile, 'utf8');

const isCrlf = content.includes('\r\n');
if (isCrlf) {
  content = content.replace(/\r\n/g, '\n');
}

// 1. Tambahkan laprakIntro di InitialData
if (!content.includes('laprakIntro?: string | null;')) {
  const needleInit = '  kodeProgram?: string | null;';
  content = content.replace(needleInit, `  kodeProgram?: string | null;\n  laprakIntro?: string | null;`);
  console.log('1. laprakIntro added to InitialData interface');
}

// 2. Tambahkan useState laprakIntro
if (!content.includes('const [laprakIntro, setLaprakIntro]')) {
  const needleState = '  const [laprakAnalisis, setLaprakAnalisis]';
  const introStateCode = `  const [laprakIntro, setLaprakIntro] = useState<string>(() => {
    if (initialData?.laprakIntro) return initialData.laprakIntro;
    return \`Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi \${materi || "modul ini"}:\`;
  });
  const [laprakAnalisis, setLaprakAnalisis]`;
  content = content.replace(needleState, introStateCode);
  console.log('2. useState laprakIntro added');
}

fs.writeFileSync(targetFile, isCrlf ? content.replace(/\n/g, '\r\n') : content, 'utf8');
console.log('Done.');

