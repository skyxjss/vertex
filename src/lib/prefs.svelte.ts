// App preferences that only the UI needs; kept in localStorage.
const KEY = 'vertex-prefs';

export interface Prefs {
  /** View shown when Vertex starts. */
  startView: 'home' | 'library';
  /** Minimize Vertex after starting a game. */
  minimizeOnLaunch: boolean;
  /** 'system' follows Windows; 'reduced' turns animations off. */
  motion: 'system' | 'reduced';
}

const defaults: Prefs = { startView: 'home', minimizeOnLaunch: false, motion: 'system' };

function load(): Prefs {
  try {
    return { ...defaults, ...JSON.parse(localStorage.getItem(KEY) ?? '{}') };
  } catch {
    return { ...defaults };
  }
}

export const prefs = $state<Prefs>(load());

/** Persist and apply (motion goes onto <html data-motion>). */
export function savePrefs() {
  localStorage.setItem(KEY, JSON.stringify(prefs));
  applyMotion();
}

export function applyMotion() {
  document.documentElement.dataset.motion = prefs.motion;
}
