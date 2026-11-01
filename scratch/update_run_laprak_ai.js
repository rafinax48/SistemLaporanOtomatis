const fs = require('fs');
const path = require('path');

const targetFile = path.join(__dirname, '../app/components/report-wizard.tsx');
let content = fs.readFileSync(targetFile, 'utf8');

const isCrlf = content.includes('\r\n');
if (isCrlf) content = content.replace(/\r\n/g, '\n');

const needle = `      if (json.success && json.data) {
        if (json.data.laprakBahan) {
          setLaprakBahan(Array.isArray(json.data.laprakBahan) ? json.data.laprakBahan.join(", ") : json.data.laprakBahan);
        }
        if (json.data.laprakLangkah) {
          const rawSteps = Array.isArray(json.data.laprakLangkah)
            ? json.data.laprakLangkah.join("\\n")
            : json.data.laprakLangkah;
          setLaprakLangkah(formatLangkahKerja(rawSteps));
        }
        if (json.data.laprakAnalisis) {
          setLaprakAnalisis(json.data.laprakAnalisis);
        }`;

const replacement = `      if (json.success && json.data) {
        if (json.data.laprakIntro) {
          setLaprakIntro(json.data.laprakIntro);
        } else {
          runGenerateIntroAI();
        }
        if (json.data.laprakUlasan) {
          setLaprakUlasan(json.data.laprakUlasan);
        }
        if (json.data.laprakBahan) {
          setLaprakBahan(Array.isArray(json.data.laprakBahan) ? json.data.laprakBahan.join(", ") : json.data.laprakBahan);
        }
        if (json.data.laprakLangkah) {
          const rawSteps = Array.isArray(json.data.laprakLangkah)
            ? json.data.laprakLangkah.join("\\n")
            : json.data.laprakLangkah;
          setLaprakLangkah(formatLangkahKerja(rawSteps));
        }
        if (json.data.laprakAnalisis) {
          setLaprakAnalisis(json.data.laprakAnalisis);
        }`;

if (content.includes(needle)) {
  content = content.replace(needle, replacement);
  console.log('laprakIntro and laprakUlasan assignment added to runLaprakAI');
}

fs.writeFileSync(targetFile, isCrlf ? content.replace(/\n/g, '\r\n') : content, 'utf8');
console.log('Done.');

