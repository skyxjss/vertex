// Motion for Svelte transitions, read from the tokens in theme.css so CSS and JS
// animations share one source. Under prefers-reduced-motion the tokens are 0ms.

type Easing = (t: number) => number;

function cubicBezier(x1: number, y1: number, x2: number, y2: number): Easing {
  const bez = (u: number, a: number, b: number) => 3 * (1 - u) ** 2 * u * a + 3 * (1 - u) * u ** 2 * b + u ** 3;
  return (t) => {
    if (t <= 0) return 0;
    if (t >= 1) return 1;
    // x(u) is monotonic for 0 <= x1, x2 <= 1: find u with x(u) = t by bisection.
    let lo = 0;
    let hi = 1;
    let u = t;
    for (let i = 0; i < 24; i++) {
      u = (lo + hi) / 2;
      if (bez(u, x1, x2) < t) lo = u;
      else hi = u;
    }
    return bez(u, y1, y2);
  };
}

const token = (name: string) => getComputedStyle(document.documentElement).getPropertyValue(name).trim();
/** Token as milliseconds. The production CSS minifier rewrites "300ms" to ".3s", so honour both units. */
const ms = (name: string) => {
  const v = token(name);
  const n = parseFloat(v) || 0;
  return v.endsWith('ms') ? n : v.endsWith('s') ? n * 1000 : n;
};

let cachedEase: Easing | undefined;
/** The --ease token as an easing function. */
export function ease(t: number) {
  if (!cachedEase) {
    const n = token('--ease').match(/-?[\d.]+/g)?.map(Number);
    cachedEase = n?.length === 4 ? cubicBezier(n[0], n[1], n[2], n[3]) : (x: number) => x;
  }
  return cachedEase(t);
}

export const dur = {
  fast: () => ms('--dur-fast'),
  base: () => ms('--dur-base'),
  slow: () => ms('--dur-slow'),
  crossfade: () => ms('--dur-crossfade')
};

/** Delay for the i-th element of the hero content. */
export const heroStagger = (i: number) => i * ms('--stagger-hero');

/** Delay for the i-th item of a staggered list, capped so long lists stay snappy. */
export const stagger = (i: number, base = 0) => base + Math.min(i, 10) * ms('--stagger');

/** Parameters for a small "fade and slide up" entrance. */
export const rise = (delay = 0) => ({ y: 8, duration: dur.slow(), delay, easing: ease });
