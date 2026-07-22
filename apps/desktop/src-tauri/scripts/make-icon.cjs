// Build a minimal 16x16 32bpp ICO with a solid accent color. The icon
// exists so `tauri build` and `cargo build` don't fail when the real
// branding assets are missing; replace with `tauri icon` output before
// the first public release.
const fs = require('node:fs');

const w = 16;
const h = 16;
const pixelDataSize = w * h * 4;
const maskSize = (w * h) / 8;
const imgSize = 40 + pixelDataSize + maskSize;
const buf = Buffer.alloc(6 + 16 + imgSize);

let o = 0;
// ICONDIR
buf.writeUInt16LE(0, o); o += 2;
buf.writeUInt16LE(1, o); o += 2;
buf.writeUInt16LE(1, o); o += 2;
// ICONDIRENTRY
buf.writeUInt8(w, o++);
buf.writeUInt8(h, o++);
buf.writeUInt8(0, o++);
buf.writeUInt8(0, o++);
buf.writeUInt16LE(1, o); o += 2;
buf.writeUInt16LE(32, o); o += 2;
buf.writeUInt32LE(imgSize, o); o += 4;
buf.writeUInt32LE(22, o); o += 4;
// BITMAPINFOHEADER
buf.writeUInt32LE(40, o); o += 4;
buf.writeInt32LE(w, o); o += 4;
buf.writeInt32LE(h * 2, o); o += 4;
buf.writeUInt16LE(1, o); o += 2;
buf.writeUInt16LE(32, o); o += 2;
buf.writeUInt32LE(0, o); o += 4;
buf.writeUInt32LE(pixelDataSize, o); o += 4;
buf.writeInt32LE(0, o); o += 4;
buf.writeInt32LE(0, o); o += 4;
buf.writeUInt32LE(0, o); o += 4;
buf.writeUInt32LE(0, o); o += 4;
// Pixel data: BGRA bottom-up.
for (let i = 0; i < w * h; i++) {
  buf.writeUInt8(0x24, o++);
  buf.writeUInt8(0x14, o++);
  buf.writeUInt8(0x14, o++);
  buf.writeUInt8(0xff, o++);
}
// AND mask (all transparent).
buf.fill(0, o, o + maskSize);

const out = process.argv[2] || 'icon.ico';
fs.writeFileSync(out, buf);
process.stdout.write('wrote ' + out + ' (' + buf.length + ' bytes)\n');
