// Renders dopet's icon set in pure Node (no dependencies):
//   rounded-square amber->coral gradient plate + white paw print,
//   supersampled per-pixel for clean anti-aliasing at every size.
//
// Usage: `node scripts/make-icon.cjs` (from src-tauri/). Output:
//   icons/tray.png    64x64    tray icon, embedded via include_bytes!
//   icons/32x32.png   32x32    referenced by tauri.conf.json bundle.icon
//   icons/128x128.png 128x128  referenced by tauri.conf.json bundle.icon
//   icons/icon.png    512x512  referenced by tauri.conf.json bundle.icon
//   icons/icon.ico    multi    app/installer icon (BMP entries <= 64px
//                              for max compatibility, PNG entries >= 128)
const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');

// ---------------------------------------------------------------- art

const DEG = Math.PI / 180;

// Paw geometry in normalized icon coordinates (0..1, y down).
const PAD = [0.5, 0.645, 0.175, 0.128, 0]; // cx, cy, rx, ry, rotation
const TOES = [
  [0.318, 0.425, 0.06, 0.074, -22],
  [0.422, 0.345, 0.064, 0.08, -7],
  [0.578, 0.345, 0.064, 0.08, 7],
  [0.682, 0.425, 0.06, 0.074, 22],
];
const PAW_CENTER = [0.5, 0.52];
const SHADOW_DY = 0.016;

const PLATE_MARGIN = 0.045;
const PLATE_RADIUS = 0.21;
const GRAD_TOP = [255, 185, 94]; // #FFB95E
const GRAD_BOTTOM = [255, 107, 84]; // #FF6B54

function ellipseHit(x, y, e) {
  const [cx, cy, rx, ry, rotDeg] = e;
  const t = rotDeg * DEG;
  const c = Math.cos(t);
  const s = Math.sin(t);
  const dx = x - cx;
  const dy = y - cy;
  const ux = (c * dx + s * dy) / rx;
  const uy = (-s * dx + c * dy) / ry;
  return ux * ux + uy * uy <= 1;
}

// `scale` grows the whole paw about PAW_CENTER (used for tiny sizes
// where the glyph would otherwise get lost).
function pawHit(x, y, scale) {
  const px = PAW_CENTER[0] + (x - PAW_CENTER[0]) / scale;
  const py = PAW_CENTER[1] + (y - PAW_CENTER[1]) / scale;
  if (ellipseHit(px, py, PAD)) {
    return true;
  }
  for (const toe of TOES) {
    if (ellipseHit(px, py, toe)) {
      return true;
    }
  }
  return false;
}

// Signed distance to the rounded-square plate; negative = inside.
function plateSdf(x, y) {
  const b = 0.5 - PLATE_MARGIN;
  const r = PLATE_RADIUS;
  const qx = Math.abs(x - 0.5) - (b - r);
  const qy = Math.abs(y - 0.5) - (b - r);
  const ax = Math.max(qx, 0);
  const ay = Math.max(qy, 0);
  return Math.hypot(ax, ay) + Math.min(Math.max(qx, qy), 0) - r;
}

function smoothstep(a, b, t) {
  const u = Math.min(1, Math.max(0, (t - a) / (b - a)));
  return u * u * (3 - 2 * u);
}

// Final color for one sub-sample. Returns straight-alpha RGBA.
function scene(x, y, pawScale, shadowAlpha) {
  if (plateSdf(x, y) >= 0) {
    return [0, 0, 0, 0];
  }
  // Vertical gradient.
  let r = GRAD_TOP[0] + (GRAD_BOTTOM[0] - GRAD_TOP[0]) * y;
  let g = GRAD_TOP[1] + (GRAD_BOTTOM[1] - GRAD_TOP[1]) * y;
  let b = GRAD_TOP[2] + (GRAD_BOTTOM[2] - GRAD_TOP[2]) * y;
  // Soft highlight near the top-left.
  const hd = Math.hypot(x - 0.3, y - 0.16);
  const hl = 0.18 * Math.max(0, 1 - hd / 0.75) ** 2;
  r += (255 - r) * hl;
  g += (255 - g) * hl;
  b += (255 - b) * hl;
  // Slight darkening toward the bottom edge for depth.
  const shade = 0.08 * smoothstep(0.55, 1.0, y);
  r *= 1 - shade;
  g *= 1 - shade;
  b *= 1 - shade;
  // Drop shadow first so the paw paints over it.
  if (pawHit(x, y - SHADOW_DY, pawScale)) {
    r *= 1 - shadowAlpha;
    g *= 1 - shadowAlpha;
    b *= 1 - shadowAlpha;
  }
  if (pawHit(x, y, pawScale)) {
    r = 255;
    g = 255;
    b = 255;
  }
  return [r, g, b, 255];
}

// Box-supersampled render. Averaging is done in premultiplied space so
// plate edges keep the gradient hue instead of fringing toward black.
// `pawScaleBoost` enlarges the paw about its center — the glyph would
// otherwise read too small once Windows shrinks the icon to tray size.
function render(size, pawScaleBoost = 1.0) {
  const ss = size < 64 ? 8 : 4;
  const pawScale = (size < 48 ? 1.28 : 1.12) * pawScaleBoost;
  const shadowAlpha = size < 48 ? 0.2 : 0.28;
  const out = Buffer.alloc(size * size * 4);
  const n = ss * ss;
  for (let py = 0; py < size; py++) {
    for (let px = 0; px < size; px++) {
      let r = 0;
      let g = 0;
      let b = 0;
      let a = 0;
      for (let sy = 0; sy < ss; sy++) {
        for (let sx = 0; sx < ss; sx++) {
          const x = (px + (sx + 0.5) / ss) / size;
          const y = (py + (sy + 0.5) / ss) / size;
          const [sr, sg, sb, sa] = scene(x, y, pawScale, shadowAlpha);
          r += sr * sa;
          g += sg * sa;
          b += sb * sa;
          a += sa;
        }
      }
      const o = (py * size + px) * 4;
      if (a === 0) {
        continue; // fully transparent, already zeroed
      }
      out[o] = Math.round(r / a);
      out[o + 1] = Math.round(g / a);
      out[o + 2] = Math.round(b / a);
      out[o + 3] = Math.round(a / n);
    }
  }
  return out;
}

// ------------------------------------------------------------- PNG out

const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(buf) {
  let crc = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    crc = CRC_TABLE[(crc ^ buf[i]) & 0xff] ^ (crc >>> 8);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length, 0);
  const typeBuf = Buffer.from(type, 'ascii');
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0);
  return Buffer.concat([length, typeBuf, data, crc]);
}

// 8-bit RGBA PNG, all scanlines filter None.
function encodePng(size, pixels) {
  const sig = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // color type: RGBA
  const stride = size * 4;
  const raw = Buffer.alloc((stride + 1) * size);
  for (let y = 0; y < size; y++) {
    const off = y * (stride + 1);
    raw[off] = 0;
    pixels.copy(raw, off + 1, y * stride, (y + 1) * stride);
  }
  const idat = zlib.deflateSync(raw, { level: 9 });
  return Buffer.concat([
    sig,
    pngChunk('IHDR', ihdr),
    pngChunk('IDAT', idat),
    pngChunk('IEND', Buffer.alloc(0)),
  ]);
}

// ------------------------------------------------------------- ICO out

// BMP-encoded ICO image (BITMAPINFOHEADER + BGRA XOR + 1bpp AND mask).
// Used for entries <= 64px where PNG-in-ICO support is less universal.
function encodeBmpEntry(size, pixels) {
  const xorSize = size * size * 4;
  const maskRow = Math.ceil(size / 32) * 4;
  const maskSize = maskRow * size;
  const img = Buffer.alloc(40 + xorSize + maskSize);
  img.writeUInt32LE(40, 0); // BITMAPINFOHEADER size
  img.writeInt32LE(size, 4);
  img.writeInt32LE(size * 2, 8); // XOR + AND height
  img.writeUInt16LE(1, 12); // planes
  img.writeUInt16LE(32, 14); // bpp
  img.writeUInt32LE(0, 16); // BI_RGB
  img.writeUInt32LE(xorSize + maskSize, 20);
  for (let y = 0; y < size; y++) {
    const srcRow = size - 1 - y; // bottom-up
    for (let x = 0; x < size; x++) {
      const s = (srcRow * size + x) * 4;
      const d = 40 + (y * size + x) * 4;
      img[d] = pixels[s + 2]; // B
      img[d + 1] = pixels[s + 1]; // G
      img[d + 2] = pixels[s]; // R
      img[d + 3] = pixels[s + 3]; // A
      if (pixels[s + 3] < 128) {
        img[40 + xorSize + y * maskRow + (x >> 3)] |= 0x80 >> (x & 7);
      }
    }
  }
  return img;
}

function encodeIco(entries) {
  const headerSize = 6 + 16 * entries.length;
  const dir = Buffer.alloc(headerSize);
  dir.writeUInt16LE(0, 0);
  dir.writeUInt16LE(1, 2);
  dir.writeUInt16LE(entries.length, 4);
  let offset = headerSize;
  entries.forEach((e, i) => {
    const o = 6 + 16 * i;
    const byte = e.size >= 256 ? 0 : e.size;
    dir.writeUInt8(byte, o);
    dir.writeUInt8(byte, o + 1);
    dir.writeUInt8(0, o + 2); // palette
    dir.writeUInt8(0, o + 3); // reserved
    dir.writeUInt16LE(1, o + 4); // planes
    dir.writeUInt16LE(32, o + 6); // bpp
    dir.writeUInt32LE(e.data.length, o + 8);
    dir.writeUInt32LE(offset, o + 12);
    offset += e.data.length;
  });
  return Buffer.concat([dir, ...entries.map((e) => e.data)]);
}

// ---------------------------------------------------------------- main

const ICONS_DIR = path.join(__dirname, '..', 'icons');
fs.mkdirSync(ICONS_DIR, { recursive: true });

const renderCache = new Map();
function renderOnce(size, pawScaleBoost = 1.0) {
  const key = `${size}@${pawScaleBoost}`;
  if (!renderCache.has(key)) {
    renderCache.set(key, render(size, pawScaleBoost));
  }
  return renderCache.get(key);
}

const pngs = [
  // The tray icon is always displayed tiny, so its paw gets an extra
  // boost beyond the size-based default.
  ['tray.png', 64, 1.2],
  ['32x32.png', 32, 1.0],
  ['128x128.png', 128, 1.0],
  ['icon.png', 512, 1.0],
];
for (const [name, size, boost] of pngs) {
  fs.writeFileSync(path.join(ICONS_DIR, name), encodePng(size, renderOnce(size, boost)));
  process.stdout.write(`wrote icons/${name} (${size}x${size})\n`);
}

// Windows app/installer icon: BMP entries for small sizes, PNG for
// large ones (matches what `tauri icon`-style tooling produces).
const icoSizes = [16, 24, 32, 48, 64, 128, 256];
const entries = icoSizes.map((size) => {
  const pixels = renderOnce(size);
  return {
    size,
    data: size >= 128 ? encodePng(size, pixels) : encodeBmpEntry(size, pixels),
  };
});
fs.writeFileSync(path.join(ICONS_DIR, 'icon.ico'), encodeIco(entries));
process.stdout.write(`wrote icons/icon.ico (${icoSizes.join('/')})\n`);
