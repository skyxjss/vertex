// Steam logos often carry wide transparent margins. Crop them away so a logo
// lines up with the text below it. Needs CORS (Steam's CDN sends "*").

const cache = new Map<string, Promise<string>>();

function load(src: string) {
  return new Promise<HTMLImageElement>((resolve, reject) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.decoding = 'async';
    img.onload = () => resolve(img);
    img.onerror = reject;
    img.src = src;
  });
}

async function crop(src: string): Promise<string> {
  const img = await load(src);
  const w = img.naturalWidth;
  const h = img.naturalHeight;
  if (!w || !h) throw new Error('empty image');

  // Find the bounding box of visible pixels.
  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d', { willReadFrequently: true });
  if (!ctx) throw new Error('no canvas');
  ctx.drawImage(img, 0, 0);
  const { data } = ctx.getImageData(0, 0, w, h);
  let top = h, left = w, right = -1, bottom = -1;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (data[(y * w + x) * 4 + 3] > 8) {
        if (x < left) left = x;
        if (x > right) right = x;
        if (y < top) top = y;
        if (y > bottom) bottom = y;
      }
    }
  }
  if (right < 0) throw new Error('fully transparent');
  const cw = right - left + 1;
  const ch = bottom - top + 1;
  // Nothing worth trimming: keep the original URL.
  if (cw > w * 0.97 && ch > h * 0.97) return src;

  const out = document.createElement('canvas');
  out.width = cw;
  out.height = ch;
  out.getContext('2d')!.drawImage(canvas, left, top, cw, ch, 0, 0, cw, ch);
  return out.toDataURL('image/png');
}

/** Resolves to a trimmed data URL, or the original URL if trimming is not possible. Rejects if the image does not load. */
export function trimmedLogo(src: string): Promise<string> {
  let p = cache.get(src);
  if (!p) {
    p = crop(src).catch(async (e) => {
      // Loaded but not readable (no CORS): fall back to the untrimmed image.
      if (e instanceof Event) throw e;
      return src;
    });
    cache.set(src, p);
  }
  return p;
}
