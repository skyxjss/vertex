import { invoke, isTauri } from '@tauri-apps/api/core';

export type Store = 'steam' | 'epic';

export interface Game {
  id: string; // "steam:<appid>" or "epic:<app name>"
  title: string;
  store: Store;
  install_dir: string;
  cover?: string;
  lastPlayed?: number; // unix seconds, folgt in Schritt 3
  hours?: number;
}

const steamCdn = 'https://cdn.cloudflare.steamstatic.com/steam/apps';
const steamAppId = (g: Game) => (g.store === 'steam' ? g.id.slice('steam:'.length) : undefined);
const steamImage = (g: Game, file: string) => {
  const id = steamAppId(g);
  return id ? `${steamCdn}/${id}/${file}` : undefined;
};

export const coverUrl = (g: Game) => g.cover ?? steamImage(g, 'library_600x900.jpg');
export const wideUrl = (g: Game) => steamImage(g, 'header.jpg');
export const heroUrl = (g: Game) => steamImage(g, 'library_hero.jpg');
export const storeName = (s: Store) => (s === 'steam' ? 'Steam' : 'Epic Games');

export const ago = (ts?: number) => {
  if (!ts) return '';
  const h = Math.floor((Date.now() / 1000 - ts) / 3600);
  if (h < 1) return 'Just now';
  if (h < 24) return `${h} hour${h > 1 ? 's' : ''} ago`;
  const d = Math.floor(h / 24);
  return d === 1 ? 'Yesterday' : `${d} days ago`;
};

// Dummy-Daten für den Browser (npm run dev ohne Tauri).
const now = Math.floor(Date.now() / 1000);
const dummy = (id: string, title: string, store: Store, extra: Partial<Game> = {}): Game => ({ id, title, store, install_dir: '', ...extra });
export const dummyGames: Game[] = [
  dummy('steam:730', 'Counter-Strike 2', 'steam', { lastPlayed: now - 3 * 3600, hours: 312 }),
  dummy('steam:1245620', 'Elden Ring', 'steam', { lastPlayed: now - 26 * 3600, hours: 88 }),
  dummy('steam:1145360', 'Hades', 'steam', { lastPlayed: now - 7 * 86400, hours: 51 }),
  dummy('steam:1091500', 'Cyberpunk 2077', 'steam', { lastPlayed: now - 3600, hours: 42 }),
  dummy('steam:413150', 'Stardew Valley', 'steam'),
  dummy('steam:1086940', "Baldur's Gate 3", 'steam'),
  dummy('steam:620', 'Portal 2', 'steam'),
  dummy('epic:fortnite', 'Fortnite', 'epic', { lastPlayed: now - 2 * 86400 }),
  dummy('epic:rocketleague', 'Rocket League', 'epic'),
  dummy('epic:alanwake2', 'Alan Wake 2', 'epic'),
  dummy('epic:control', 'Control', 'epic'),
  dummy('epic:fallguys', 'Fall Guys', 'epic')
];

/** Installierte Spiele vom Rust-Scanner (Steam + Epic); im Browser die Dummy-Daten. */
export const loadGames = (): Promise<Game[]> => (isTauri() ? invoke<Game[]>('scan_games') : Promise.resolve(dummyGames));
