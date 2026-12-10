// Controller support: reads the pad and moves focus spatially through the UI.
// Desktop app: the state comes from Rust (gilrs, event "gamepad"), because WebView2's Gamepad API is
// unreliable there. Browser preview: the Gamepad API.
//
// D-pad / left stick: move to the nearest focusable element in that direction.
// A: press · B: back · X: play · Y: favorite · LB/RB: previous/next section.
// Browsers only report gamepads to the focused window, so a running game never steers Vertex.

import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

/** Dev builds only: write to pad-debug.log through the backend. */
const dbg = (msg: string) => {
  if (import.meta.env.DEV && isTauri()) invoke('pad_log', { msg }).catch(() => {});
};

/** One reading of the pad, the same shape from Rust and from the browser. */
interface Snapshot {
  connected: boolean;
  name: string;
  buttons: boolean[];
  axes: number[];
}

function browserSnapshot(): Snapshot | undefined {
  const gp = [...(navigator.getGamepads?.() ?? [])].find((g) => g?.connected);
  return gp ? { connected: true, name: gp.id, buttons: gp.buttons.map((b) => b.pressed), axes: [...gp.axes] } : undefined;
}

/** Standard mapping (Xbox layout; PlayStation pads map the same positions). */
const BTN = { a: 0, b: 1, x: 2, y: 3, lb: 4, rb: 5, view: 8, menu: 9, up: 12, down: 13, left: 14, right: 15 } as const;

export type Dir = 'up' | 'down' | 'left' | 'right';

export interface PadHandlers {
  /** B: close a dialog or go back. */
  back: () => void;
  /** LB / RB. */
  shoulder: (step: -1 | 1) => void;
  /** X / Y on the focused element (or its game); `el` may be null. */
  play: (el: Element | null) => void;
  favorite: (el: Element | null) => void;
  /** Nothing in that direction (e.g. down on Home). Return true if handled. */
  edge: (dir: Dir) => boolean;
}

/** UI state: is a pad connected, and was it the last input? (drives hints and focus ring) */
export const pad = $state({ connected: false, active: false, name: '' });

const FOCUSABLE = 'button:not([disabled]), a[href], input:not([disabled]), [tabindex]:not([tabindex="-1"])';

function visible(el: HTMLElement) {
  if (!el.getClientRects().length) return false;
  if (el.closest('[data-pad-skip], [aria-hidden="true"], [inert]')) return false;
  const s = getComputedStyle(el);
  return s.visibility !== 'hidden' && s.pointerEvents !== 'none';
}

/** Where focus may go: the topmost open dialog, else the whole app. */
function scope(): ParentNode {
  const dialogs = document.querySelectorAll('[role="dialog"]');
  return dialogs.length ? dialogs[dialogs.length - 1] : document;
}

function candidates(): HTMLElement[] {
  return [...scope().querySelectorAll<HTMLElement>(FOCUSABLE)].filter(visible);
}

/** Nearest element in `dir`: distance along the direction, off-axis distance weighs triple. */
function nearest(from: DOMRect, dir: Dir, list: HTMLElement[], current: Element | null) {
  const cx = from.left + from.width / 2;
  const cy = from.top + from.height / 2;
  let best: HTMLElement | undefined;
  let bestScore = Infinity;
  for (const el of list) {
    if (el === current) continue;
    const r = el.getBoundingClientRect();
    const x = r.left + r.width / 2;
    const y = r.top + r.height / 2;
    // Must lie beyond the current element's edge in that direction (small tolerance for overlap).
    let main: number;
    let cross: number;
    switch (dir) {
      case 'right':
        main = r.left - from.right;
        cross = Math.abs(y - cy);
        if (x <= cx || r.left < from.right - from.width / 2) continue;
        break;
      case 'left':
        main = from.left - r.right;
        cross = Math.abs(y - cy);
        if (x >= cx || r.right > from.left + from.width / 2) continue;
        break;
      case 'down':
        main = r.top - from.bottom;
        cross = Math.abs(x - cx);
        if (y <= cy || r.top < from.bottom - from.height / 2) continue;
        break;
      case 'up':
        main = from.top - r.bottom;
        cross = Math.abs(x - cx);
        if (y >= cy || r.bottom > from.top + from.height / 2) continue;
        break;
    }
    // Sideways only to things on the same line (overlapping vertically); down/up may jump across columns.
    if ((dir === 'left' || dir === 'right') && (r.bottom <= from.top || r.top >= from.bottom)) continue;
    const score = Math.max(main, 0) + cross * 3;
    if (score < bestScore) {
      bestScore = score;
      best = el;
    }
  }
  return best;
}

function focusEl(el: HTMLElement) {
  el.focus({ preventScroll: true });
  el.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'smooth' });
}

/**
 * Nothing focused yet: the element marked as default (Home: Play), else the first game card,
 * else the first element in reading order outside the top bar and navigation.
 */
export function focusDefault() {
  const s = scope();
  const pick = (sel: string) => [...s.querySelectorAll<HTMLElement>(sel)].find(visible);
  const el =
    pick('[data-pad-default]') ?? pick('main .card .open') ??
    // Never land on Stop by itself: one press of A would end the game.
    candidates().find((e) => !e.closest('.topbar, .rail-wrap, .stop'));
  if (el) focusEl(el);
}

function move(dir: Dir, h: PadHandlers) {
  const current = document.activeElement as HTMLElement | null;
  const inScope = current && current !== document.body && scope().contains(current) && visible(current);
  if (!inScope) return focusDefault();
  const next = nearest(current.getBoundingClientRect(), dir, candidates(), current);
  if (next) focusEl(next);
  else h.edge(dir);
}

function setActive(on: boolean) {
  pad.active = on;
  document.documentElement.dataset.input = on ? 'pad' : 'pointer';
}

/** Starts polling; returns a stop function. */
export function startGamepad(h: PadHandlers): () => void {
  const held = new Map<string, number>(); // key → time of next repeat
  let frame = 0; // 0 = not polling
  let fromRust: Snapshot | undefined; // latest state sent by the backend
  const read = () => (isTauri() ? (fromRust?.connected ? fromRust : undefined) : browserSnapshot());

  const press = (key: string, down: boolean, now: number, repeat: boolean, fire: () => void) => {
    if (!down) {
      held.delete(key);
      return;
    }
    const next = held.get(key);
    if (next === undefined) {
      dbg(`fire ${key} focus=${(document.activeElement as HTMLElement | null)?.className ?? 'none'}`);
      held.set(key, now + 380); // first repeat after a pause
      setActive(true);
      fire();
    } else if (repeat && now >= next) {
      held.set(key, now + 110);
      fire();
    }
  };

  const loop = (now: number) => {
    const gp = read();
    if (gp) {
      pad.connected = true;
      pad.name = gp.name;
      const b = (i: number) => !!gp.buttons[i];
      const [ax = 0, ay = 0] = gp.axes;
      const dz = 0.55;
      const dirs: [Dir, boolean][] = [
        ['up', b(BTN.up) || ay < -dz],
        ['down', b(BTN.down) || ay > dz],
        ['left', b(BTN.left) || ax < -dz],
        ['right', b(BTN.right) || ax > dz]
      ];
      for (const [d, down] of dirs) press(d, down, now, true, () => move(d, h));
      press('a', b(BTN.a), now, false, () => {
        const el = document.activeElement as HTMLElement | null;
        if (el && el !== document.body) el.click();
        else focusDefault();
      });
      press('b', b(BTN.b), now, false, h.back);
      press('x', b(BTN.x), now, false, () => h.play(document.activeElement));
      press('y', b(BTN.y), now, false, () => h.favorite(document.activeElement));
      press('lb', b(BTN.lb), now, false, () => h.shoulder(-1));
      press('rb', b(BTN.rb), now, false, () => h.shoulder(1));
    } else {
      // Last pad gone: stop polling until one connects again.
      pad.connected = false;
      setActive(false);
      held.clear();
      frame = 0;
      return;
    }
    frame = requestAnimationFrame(loop);
  };
  const start = () => {
    if (!frame) frame = requestAnimationFrame(loop);
  };

  // Only run the loop while a pad is connected.
  let unlisten: (() => void) | undefined;
  if (isTauri()) {
    // Rust sends a state on every change (and "released" while Vertex is in the background).
    listen<Snapshot>('gamepad', (e) => {
      fromRust = e.payload;
      dbg(`event connected=${fromRust.connected} buttons=${fromRust.buttons.map((b, i) => (b ? i : '')).filter(String)} frame=${frame}`);
      if (fromRust.connected) start();
    })
      .then((off) => {
        unlisten = off;
        dbg('listening');
      })
      .catch((err) => dbg(`listen failed: ${err}`));
  } else {
    // Browsers announce a pad on its first button press.
    window.addEventListener('gamepadconnected', start);
    if (browserSnapshot()) start();
  }

  // Mouse or keyboard take over again: hide the pad focus ring and hints.
  const pointer = () => pad.active && setActive(false);
  window.addEventListener('mousemove', pointer, { passive: true });
  window.addEventListener('mousedown', pointer, { passive: true });
  return () => {
    cancelAnimationFrame(frame);
    unlisten?.();
    window.removeEventListener('gamepadconnected', start);
    window.removeEventListener('mousemove', pointer);
    window.removeEventListener('mousedown', pointer);
  };
}
