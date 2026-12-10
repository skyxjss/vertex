import { invoke, isTauri } from '@tauri-apps/api/core';

export type Store = 'steam' | 'epic';
export type LibrarySort = 'name' | 'recent' | 'playtime' | 'size';

export interface Game {
  id: string; // "steam:<appid>" or "epic:<app name>"
  title: string;
  store: Store;
  installDir: string;
  cover?: string;
  sizeBytes?: number;
  lastPlayed?: number; // unix seconds, nur Steam
  playtimeMinutes?: number; // nur Steam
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

export const formatBytes = (b?: number) => {
  if (!b) return '–';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.min(Math.floor(Math.log(b) / Math.log(1024)), units.length - 1);
  const v = b / 1024 ** i;
  return `${v >= 100 || i === 0 ? Math.round(v) : v.toFixed(1)} ${units[i]}`;
};

export const formatPlaytime = (m?: number) => {
  if (!m) return '–';
  if (m < 60) return `${m} min`;
  const h = m / 60;
  return `${h >= 10 ? Math.round(h) : h.toFixed(1)} h`;
};

const byName = (a: Game, b: Game) => a.title.localeCompare(b.title, undefined, { sensitivity: 'base' });
/** Sorts a copy; games without the value go last, by name. */
export function sortGames(games: Game[], sort: LibrarySort) {
  const key: Record<LibrarySort, (g: Game) => number | undefined> = {
    name: () => 0,
    recent: (g) => g.lastPlayed,
    playtime: (g) => g.playtimeMinutes,
    size: (g) => g.sizeBytes
  };
  const k = key[sort];
  return [...games].sort((a, b) => (k(b) ?? -1) - (k(a) ?? -1) || byName(a, b));
}

// Dummy-Daten für den Browser (npm run dev ohne Tauri).
const now = Math.floor(Date.now() / 1000);
const GB = 1024 ** 3;
const dummy = (id: string, title: string, store: Store, extra: Partial<Game> = {}): Game => ({ id, title, store, installDir: `C:\\Games\\${title}`, ...extra });
export const dummyGames: Game[] = [
  dummy('steam:730', 'Counter-Strike 2', 'steam', { sizeBytes: 34 * GB, lastPlayed: now - 3 * 3600, playtimeMinutes: 18720 }),
  dummy('steam:1245620', 'Elden Ring', 'steam', { sizeBytes: 48 * GB, lastPlayed: now - 26 * 3600, playtimeMinutes: 5280 }),
  dummy('steam:1145360', 'Hades', 'steam', { sizeBytes: 15 * GB, lastPlayed: now - 7 * 86400, playtimeMinutes: 3060 }),
  dummy('steam:1091500', 'Cyberpunk 2077', 'steam', { sizeBytes: 70 * GB, lastPlayed: now - 3600, playtimeMinutes: 2520 }),
  dummy('steam:413150', 'Stardew Valley', 'steam', { sizeBytes: 1 * GB }),
  dummy('steam:1086940', "Baldur's Gate 3", 'steam', { sizeBytes: 150 * GB }),
  dummy('steam:620', 'Portal 2', 'steam', { sizeBytes: 12 * GB }),
  dummy('epic:fortnite', 'Fortnite', 'epic', { sizeBytes: 32 * GB, lastPlayed: now - 2 * 86400 }),
  dummy('epic:rocketleague', 'Rocket League', 'epic', { sizeBytes: 27 * GB }),
  dummy('epic:alanwake2', 'Alan Wake 2', 'epic', { sizeBytes: 90 * GB }),
  dummy('epic:control', 'Control', 'epic', { sizeBytes: 42 * GB }),
  dummy('epic:fallguys', 'Fall Guys', 'epic', { sizeBytes: 4 * GB })
];

/** Installierte Spiele vom Rust-Scanner (Steam + Epic); im Browser die Dummy-Daten. */
export const loadGames = (): Promise<Game[]> => (isTauri() ? invoke<Game[]>('scan_games') : Promise.resolve(dummyGames));
