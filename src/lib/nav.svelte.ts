// Direction of the current view change: 1 = scrolled down (Home → Library), -1 = back up, 0 = plain switch.
// Transitions read it when they start, so the same view can enter by sliding or by fading.
import { cubicOut } from 'svelte/easing';
import { dur, ease } from './motion';

export const nav = $state({ dir: 0 as -1 | 0 | 1 });

/** Length of the Home ↔ Library slide; 0 under reduced motion. */
export const slideMs = () => dur.slow() * 2.2;

/**
 * Whole view: slides in from the side it comes from, else fades.
 * Home only fades here: a transform would pin its fixed backdrop to this box; its pieces move themselves.
 */
export function viewIn(_: Element, { home = false }: { home?: boolean } = {}) {
  if (!nav.dir || home) return { duration: dur.base(), easing: ease, css: (t: number) => `opacity: ${t}` };
  const from = nav.dir * 140;
  return {
    duration: slideMs(),
    delay: slideMs() * 0.3,
    easing: cubicOut,
    css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${from * u}px)`
  };
}

/** Whole view (not Home) leaving while sliding back up to Home. */
export function viewOut(_: Element) {
  if (nav.dir !== -1) return { duration: 0 };
  return {
    duration: slideMs() * 0.7,
    easing: ease,
    css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${140 * u}px)`
  };
}

/**
 * Home pieces (backdrop, hero) moving along with the scroll. `depth` < 1 moves slower: parallax.
 * Home leaves upward when going down, and comes back down from above.
 */
export function homeSlide(_: Element, { depth = 1, out = false }: { depth?: number; out?: boolean } = {}) {
  const active = out ? nav.dir === 1 : nav.dir === -1;
  if (!active) return { duration: 0 };
  const shift = -window.innerHeight * 0.35 * depth;
  return {
    duration: slideMs() * (out ? 0.6 : 1),
    easing: cubicOut,
    css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${shift * u}px) scale(${1 + 0.04 * u * depth})`
  };
}
