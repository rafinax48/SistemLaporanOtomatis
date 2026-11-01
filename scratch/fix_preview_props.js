const fs = require('fs');
const path = require('path');

const targetFile = path.join(__dirname, '../app/components/report-wizard.tsx');
let content = fs.readFileSync(targetFile, 'utf8');

const isCrlf = content.includes('\r\n');
if (isCrlf) content = content.replace(/\r\n/g, '\n');

// 1. Tambahkan laprakIntro di parameter destruktur preview
const needleDestruct = `  laprakCodes,
  laprakImages,`;

const replaceDestruct = `  laprakIntro,
  laprakCodes,
  laprakImages,`;

if (content.includes(needleDestruct)) {
  content = content.replace(needleDestruct, replaceDestruct);
  console.log('1. laprakIntro added to preview props destructure');
}

// 2. Tambahkan laprakIntro?: string di interface props preview
const needlePropsType = `  laprakCodes: OrderedCode[];
  laprakImages: OrderedImage[];`;

const replacePropsType = `  laprakIntro?: string;
  laprakCodes: OrderedCode[];
  laprakImages: OrderedImage[];`;

if (content.includes(needlePropsType)) {
  content = content.replace(needlePropsType, replacePropsType);
  console.log('2. laprakIntro added to preview props type');
}

// 3. Tambahkan laprakIntro={laprakIntro} di pemanggilan preview
const needleInvoke = `                laprakCodes={laprakCodes}
                laprakImages={laprakImages}`;

const replaceInvoke = `                laprakIntro={laprakIntro}
                laprakCodes={laprakCodes}
                laprakImages={laprakImages}`;

if (content.includes(needleInvoke)) {
  content = content.replace(needleInvoke, replaceInvoke);
  console.log('3. laprakIntro passed to preview component invocation');
}

// 4. Perbaiki TypeScript error img.caption optional di runGenerateIntroAI
const needleCaptionFilter = `    const userCaptions = laprakImages
      .filter((img) => Boolean(img.caption && img.caption.trim()))
      .map((img) => img.caption.replace(/#\\s*\\d+/g, "").trim());`;

const replaceCaptionFilter = `    const userCaptions = laprakImages
      .filter((img): img is OrderedImage & { caption: string } => Boolean(img.caption && img.caption.trim()))
      .map((img) => (img.caption || "").replace(/#\\s*\\d+/g, "").trim());`;

if (content.includes(needleCaptionFilter)) {
  content = content.replace(needleCaptionFilter, replaceCaptionFilter);
  console.log('4. userCaptions type guard fixed');
}

fs.writeFileSync(targetFile, isCrlf ? content.replace(/\n/g, '\r\n') : content, 'utf8');
console.log('Done.');

