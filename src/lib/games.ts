import { invoke, isTauri } from '@tauri-apps/api/core';
import { prefs } from './prefs.svelte';
import { minimizeWindow } from './window';
import { favorites } from './favorites.svelte';

/** 'custom': an .exe added by hand. */
export type Store = 'steam' | 'epic' | 'custom';
export type LibrarySort = 'name' | 'recent' | 'playtime' | 'size';
export type InstallFilter = 'installed' | 'all' | 'uninstalled';
export const matchesInstall = (g: Game, f: InstallFilter) => f === 'all' || g.installed === (f === 'installed');

/** Library filter: everything, favorites only, or one store. */
export type LibraryFilter = 'all' | 'favorites' | Store;
export const matchesFilter = (g: Game, f: LibraryFilter) =>
  f === 'all' || (f === 'favorites' ? favorites.has(g.id) : g.store === f);

export interface Game {
  id: string; // "steam:<appid>" or "epic:<app name>"
  title: string;
  store: Store;
  installDir: string;
  // Bild-URLs aus Steams App-Cache (neuere Spiele haben keine festen Pfade mehr).
  cover?: string;
  header?: string;
  hero?: string;
  logo?: string;
  icon?: string;
  sizeBytes?: number;
  lastPlayed?: number; // unix seconds, nur Steam
  playtimeMinutes?: number; // nur Steam
  installed: boolean; // false: in der Steam-Bibliothek, nicht installiert
}

const steamCdn = 'https://cdn.cloudflare.steamstatic.com/steam/apps';
const steamAppId = (g: Game) => (g.store === 'steam' ? g.id.slice('steam:'.length) : undefined);
const steamImage = (g: Game, file: string) => {
  const id = steamAppId(g);
  return id ? `${steamCdn}/${id}/${file}` : undefined;
};

export const coverUrl = (g: Game) => g.cover ?? steamImage(g, 'library_600x900.jpg');
export const wideUrl = (g: Game) => g.header ?? steamImage(g, 'header.jpg');
export const heroUrl = (g: Game) => g.hero ?? steamImage(g, 'library_hero.jpg');
export const logoUrl = (g: Game) => g.logo ?? steamImage(g, 'logo.png');
/** Small round icon; without a Steam icon the cover is cropped instead. */
export const iconUrl = (g: Game) => g.icon ?? coverUrl(g);
export const storeName = (s: Store) => (s === 'steam' ? 'Steam' : s === 'epic' ? 'Epic Games' : 'Other');

export const ago = (ts?: number) => {
  if (!ts) return '';
  const h = Math.floor((Date.now() / 1000 - ts) / 3600);
  if (h < 1) return 'Just now';
  if (h < 24) return `${h} hour${h > 1 ? 's' : ''} ago`;
  const d = Math.floor(h / 24);
  return d === 1 ? 'Yesterday' : `${d} days ago`;
};

/** "Played today", "Played yesterday", "Played 3 days ago" … */
export const playedAgo = (ts?: number) => {
  if (!ts) return '';
  const day = (t: number) => Math.floor((t - new Date().getTimezoneOffset() * 60) / 86400);
  const days = day(Date.now() / 1000) - day(ts);
  if (days <= 0) return 'Played today';
  if (days === 1) return 'Played yesterday';
  if (days < 30) return `Played ${days} days ago`;
  const months = Math.floor(days / 30);
  if (months < 12) return `Played ${months} month${months > 1 ? 's' : ''} ago`;
  const years = Math.floor(days / 365);
  return `Played ${years} year${years > 1 ? 's' : ''} ago`;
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
const dummy = (id: string, title: string, store: Store, extra: Partial<Game> = {}): Game => ({ id, title, store, installDir: `C:\\Games\\${title}`, installed: true, ...extra });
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

const dummyOwned: Game[] = [
  dummy('steam:292030', 'The Witcher 3: Wild Hunt', 'steam', { installed: false, installDir: '', playtimeMinutes: 4200, lastPlayed: now - 90 * 86400 }),
  dummy('steam:105600', 'Terraria', 'steam', { installed: false, installDir: '', playtimeMinutes: 960 }),
  dummy('steam:367520', 'Hollow Knight', 'steam', { installed: false, installDir: '' })
];

/** Installierte Spiele vom Rust-Scanner (Steam + Epic); im Browser die Dummy-Daten. */
export const loadGames = (): Promise<Game[]> =>
  isTauri() ? invoke<Game[]>('scan_games') : Promise.resolve([...dummyGames, ...browserCustom]);

export interface SteamLibrary {
  games: Game[];
  /** 'api': vollständig über die Web API; 'local': nur, was in den lokalen Steam-Dateien vorkommt. */
  source: 'api' | 'local';
}

/** Steam-Bibliothek: mit API-Key vollständig, sonst die Schätzung aus lokalen Dateien. */
export const loadOwned = (): Promise<SteamLibrary> => {
  if (isTauri()) return invoke<SteamLibrary>('steam_owned');
  const hasKey = JSON.parse(localStorage.getItem('vertex-settings') ?? '{}').hasSteamKey;
  return Promise.resolve(
    hasKey
      ? { games: [...dummyGames.filter((g) => g.store === 'steam'), ...dummyOwned], source: 'api' }
      : { games: dummyOwned.slice(0, 2), source: 'local' }
  );
};

/** Installierte Spiele plus nicht installierte aus der Bibliothek; lokale Werte haben Vorrang. */
export function mergeLibrary(installed: Game[], owned: Game[]): Game[] {
  const web = new Map(owned.map((g) => [g.id, g]));
  const merged = installed.map((g) => {
    const w = web.get(g.id);
    return w ? { ...g, lastPlayed: g.lastPlayed ?? w.lastPlayed, playtimeMinutes: g.playtimeMinutes ?? w.playtimeMinutes } : g;
  });
  const have = new Set(installed.map((g) => g.id));
  return [...merged, ...owned.filter((g) => !have.has(g.id))];
}

/** Startet ein installiertes Spiel über Steam bzw. Epic; nicht installierte öffnen den Installationsdialog. */
export async function launchGame(g: Game) {
  if (!g.installed) return installGame(g);
  if (isTauri()) await invoke('launch_game', { id: g.id });
  else browserRunning.add(g.id);
  if (prefs.minimizeOnLaunch) await minimizeWindow();
}

/** Öffnet den Installationsdialog von Steam. */
export const installGame = (g: Game) =>
  g.store === 'steam' && isTauri() ? invoke('steam_install', { appId: g.id.slice('steam:'.length) }) : Promise.resolve();

// ---------- Game details (info window) ----------

/** Short store info; Steam only (Epic has no public endpoint). */
export interface StoreDetails {
  description: string;
  developers: string[];
  publishers: string[];
  genres: string[];
  release: string;
  metacritic?: number;
  website: string;
}

const detailsCache = new Map<string, Promise<StoreDetails | undefined>>();

/** Store details for a game, cached for the session. Undefined when there are none. */
export function storeDetails(g: Game): Promise<StoreDetails | undefined> {
  const appId = g.id.startsWith('steam:') ? g.id.slice(6) : '';
  if (!appId) return Promise.resolve(undefined);
  let p = detailsCache.get(appId);
  if (!p) {
    p = isTauri()
      ? invoke<StoreDetails>('steam_app_details', { appId }).catch(() => {
          detailsCache.delete(appId); // try again next time
          return undefined;
        })
      : Promise.resolve({
          description: `${g.title} is a game in your library. In the desktop app this text comes from the Steam store.`,
          developers: ['Studio'],
          publishers: ['Publisher'],
          genres: ['Action', 'Adventure'],
          release: '1 Jan, 2020',
          metacritic: 88,
          website: ''
        });
    detailsCache.set(appId, p);
  }
  return p;
}

/** Store page in the browser (Steam only). */
export const storePageUrl = (g: Game) => (g.id.startsWith('steam:') ? `https://store.steampowered.com/app/${g.id.slice(6)}` : '');

export const openInstallDir = (g: Game) => (isTauri() ? invoke<void>('open_install_dir', { id: g.id }) : Promise.resolve());

// ---------- Epic scan diagnostics (Settings > About) ----------

export interface EpicReport {
  /** [Manifest folder, number of manifests or -1 if missing] */
  dataDirs: [string, number][];
  installedList: [string, number][];
  catalogItems: number;
  found: string[];
  skipped: string[];
}

export const epicReport = (): Promise<EpicReport> =>
  isTauri()
    ? invoke<EpicReport>('epic_report')
    : Promise.resolve({
        dataDirs: [['C:\\ProgramData\\Epic\\EpicGamesLauncher\\Data\\Manifests', 2]],
        installedList: [['C:\\ProgramData\\Epic\\UnrealEngineLauncher\\LauncherInstalled.dat', 3]],
        catalogItems: 139,
        found: ['Fortnite', 'Rocket League'],
        skipped: ['UE_5.4: kein Spiel (Engine/Tool)']
      });

/** Plain-text report to paste into a bug report. */
export function formatEpicReport(r: EpicReport) {
  const lines = ['Vertex: Epic Games scan'];
  for (const [p, n] of r.dataDirs) lines.push(`Manifests: ${p} → ${n < 0 ? 'missing' : `${n} files`}`);
  for (const [p, n] of r.installedList) lines.push(`Install list: ${p} → ${n < 0 ? 'unreadable' : `${n} entries`}`);
  if (!r.installedList.length) lines.push('Install list: not found');
  lines.push(`Catalog: ${r.catalogItems} items`);
  lines.push(`Found (${r.found.length}): ${r.found.join(', ') || '–'}`);
  for (const s of r.skipped) lines.push(`Skipped: ${s}`);
  return lines.join('\n');
}

// ---------- Own games (any .exe) ----------

/** Browser preview only: added games live in memory. */
const browserCustom: Game[] = [];

export interface PickedExe {
  path: string;
  /** Suggested from the file name, e.g. "Minecraft Launcher". */
  title: string;
}

/** File dialog for an .exe; undefined when cancelled. */
export const pickExe = async (): Promise<PickedExe | undefined> =>
  isTauri()
    ? ((await invoke<PickedExe | null>('pick_exe')) ?? undefined)
    : { path: 'C:\\Games\\Minecraft\\MinecraftLauncher.exe', title: 'Minecraft Launcher' };

/** File dialog for a cover image; undefined when cancelled. */
export const pickImage = async (): Promise<string | undefined> =>
  isTauri() ? ((await invoke<string | null>('pick_image')) ?? undefined) : undefined;

export async function addCustomGame(exe: string, title: string, cover?: string): Promise<Game> {
  if (isTauri()) return invoke<Game>('custom_add', { exe, title, cover: cover ?? null });
  const g: Game = {
    id: `custom:${browserCustom.length}`,
    title,
    store: 'custom',
    installDir: exe.replace(/\\[^\\]+$/, ''),
    installed: true
  };
  browserCustom.push(g);
  return g;
}

export async function updateCustomGame(id: string, title?: string, cover?: string) {
  if (isTauri()) return invoke<void>('custom_update', { id, title: title ?? null, cover: cover ?? null });
  const g = browserCustom.find((x) => x.id === id);
  if (g && title) g.title = title;
}

export async function removeCustomGame(id: string) {
  if (isTauri()) return invoke<void>('custom_remove', { id });
  const i = browserCustom.findIndex((x) => x.id === id);
  if (i >= 0) browserCustom.splice(i, 1);
}

// ---------- Running games: detect and stop ----------

/** Browser preview only: "running" after Play until stopped. */
const browserRunning = new Set<string>();

/** Is a process of this game running right now (independent of playtime tracking)? */
export const gameRunning = (g: Game): Promise<boolean> =>
  isTauri() ? invoke<boolean>('game_running', { id: g.id }) : Promise.resolve(browserRunning.has(g.id));

/** Ask the game to close (like clicking X); `force` ends it hard. */
export async function stopGame(g: Game, force = false): Promise<void> {
  if (isTauri()) await invoke<number>('stop_game', { id: g.id, force });
  else browserRunning.delete(g.id);
}
