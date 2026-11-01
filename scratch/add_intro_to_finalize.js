const fs = require('fs');
const path = require('path');

const targetFile = path.join(__dirname, '../app/components/report-wizard.tsx');
let content = fs.readFileSync(targetFile, 'utf8');

const isCrlf = content.includes('\r\n');
if (isCrlf) content = content.replace(/\r\n/g, '\n');

const needle = `          laprakData: {
            images: laprakImages,
            codes: laprakCodes,`;

const replacement = `          laprakData: {
            images: laprakImages,
            codes: laprakCodes,
            intro: laprakIntro,`;

if (content.includes(needle)) {
  content = content.replace(needle, replacement);
  console.log('laprakIntro added to finalize payload');
}

fs.writeFileSync(targetFile, isCrlf ? content.replace(/\n/g, '\r\n') : content, 'utf8');
console.log('Done');

