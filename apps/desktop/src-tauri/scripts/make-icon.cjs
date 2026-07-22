// Build minimal placeholder ICO + PNG assets so `tauri dev` and
// `tauri build` don't fail when real branding is missing. Tauri
// decodes `tray.png` at runtime to build the tray HICON, so it must
// be a valid PNG (a hand-edited stub with the right magic bytes is
// not enough). Replace with `tauri icon <source>` output before the
// first public release.
const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');

// CRC32 (PNG polynomial 0xEDB88320, reflected).
const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) {
      c = (c & 1) ? (0xEDB88320 ^ (c >>> 1)) : (c >>> 1);
    }
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(buf) {
  let crc = 0xFFFFFFFF;
  for (let i = 0; i < buf.length; i++) {
    crc = CRC_TABLE[(crc ^ buf[i]) & 0xFF] ^ (crc >>> 8);
  }
  return (crc ^ 0xFFFFFFFF) >>> 0;
}

function pngChunk(type, data) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length, 0);
  const typeBuf = Buffer.from(type, 'ascii');
  const crcInput = Buffer.concat([typeBuf, data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(crcInput), 0);
  return Buffer.concat([length, typeBuf, data, crc]);
}

// 8-bit RGBA PNG, all filter bytes = 0 (None).
function buildPng(size, [r, g, b, a]) {
  const sig = Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8;   // bit depth
  ihdr[9] = 6;   // color type: RGBA
  ihdr[10] = 0;  // compression method
  ihdr[11] = 0;  // filter method
  ihdr[12] = 0;  // interlace

  const stride = size * 4;
  const raw = Buffer.alloc((stride + 1) * size);
  for (let y = 0; y < size; y++) {
    const off = y * (stride + 1);
    raw[off] = 0; // filter type None
    for (let x = 0; x < size; x++) {
      const p = off + 1 + x * 4;
      raw[p + 0] = r;
      raw[p + 1] = g;
      raw[p + 2] = b;
      raw[p + 3] = a;
    }
  }
  const idat = zlib.deflateSync(raw);

  return Buffer.concat([
    sig,
    pngChunk('IHDR', ihdr),
    pngChunk('IDAT', idat),
    pngChunk('IEND', Buffer.alloc(0)),
  ]);
}

// 16x16 32bpp BMP-format ICO with a solid accent color.
function buildIco() {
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
  return buf;
}

const ICONS_DIR = path.join(__dirname, '..', 'icons');
fs.mkdirSync(ICONS_DIR, { recursive: true });

const accent = [0x24, 0x14, 0x14, 0xff]; // matches ICO

// PNGs: tray + the sizes referenced by `tauri.conf.json::bundle.icon`.
const pngs = [
  ['tray.png', 32],
  ['icon.png', 128],
  ['32x32.png', 32],
  ['128x128.png', 128],
];
for (const [name, size] of pngs) {
  fs.writeFileSync(path.join(ICONS_DIR, name), buildPng(size, accent));
  process.stdout.write('wrote icons/' + name + ' (' + size + 'x' + size + ')\n');
}

// ICO: Windows app icon embedded in the binary.
const icoPath = path.join(ICONS_DIR, 'icon.ico');
fs.writeFileSync(icoPath, buildIco());
process.stdout.write('wrote icons/icon.ico (16x16)\n');