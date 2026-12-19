import { invoke, isTauri } from '@tauri-apps/api/core';

export interface SteamAccount {
  steamId: string;
  persona: string;
  mostRecent: boolean;
}

export interface Settings {
  hasSteamKey: boolean;
  steamId: string; // leer = zuletzt benutztes Konto
  trackPlaytime: boolean;
  /** Record FPS, CPU and memory for every session. */
  trackPerformance: boolean;
  /** Device name of the display games should open on; empty = leave them where they are. */
  gameMonitor: string;
  /** Ordner mit den Spielzeit-Daten. */
  dataDir: string;
}

// Im Browser (ohne Tauri) nur im localStorage, damit sich die Seite ausprobieren lässt.
const LS = 'vertex-settings';
const browserSettings = (): Settings => ({
  hasSteamKey: false,
  steamId: '',
  trackPlaytime: true,
  trackPerformance: true,
  gameMonitor: '',
  dataDir: '%APPDATA%\\dev.vertex.launcher\\playtime',
  ...JSON.parse(localStorage.getItem(LS) ?? '{}')
});

export const getSettings = (): Promise<Settings> =>
  isTauri() ? invoke<Settings>('get_settings') : Promise.resolve(browserSettings());

export const steamAccounts = (): Promise<SteamAccount[]> =>
  isTauri()
    ? invoke<SteamAccount[]>('steam_accounts')
    : Promise.resolve([{ steamId: '76561190000000000', persona: 'Player', mostRecent: true }]);

/** apiKey: undefined = unverändert, '' = entfernen. */
export async function saveSteamSettings(apiKey: string | undefined, steamId: string) {
  if (isTauri()) return invoke<void>('save_steam_settings', { apiKey: apiKey ?? null, steamId });
  if (apiKey && !/^[0-9a-f]{32}$/i.test(apiKey.trim())) throw 'A Steam API key has 32 characters (0-9, A-F).';
  const cur = browserSettings();
  localStorage.setItem(LS, JSON.stringify({ steamId, hasSteamKey: apiKey === undefined ? cur.hasSteamKey : !!apiKey }));
}

export const setTrackPerformance = (enabled: boolean) =>
  isTauri() ? invoke<void>('set_track_performance', { enabled }) : Promise.resolve();

/** Can Vertex capture FPS (administrator or "Performance Log Users")? CPU and memory work regardless. */
export const fpsAvailable = (): Promise<boolean> => (isTauri() ? invoke<boolean>('fps_available') : Promise.resolve(false));

export interface Monitor {
  /** Device name such as `\\.\DISPLAY2`; this is what gets saved. */
  id: string;
  /** Number from the device name, as in the Windows display settings. */
  number: number;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  primary: boolean;
}

export const listMonitors = (): Promise<Monitor[]> =>
  isTauri()
    ? invoke<Monitor[]>('list_monitors')
    : Promise.resolve([
        { id: '\\\\.\\DISPLAY1', number: 1, name: 'Monitor', x: 0, y: 0, width: 2560, height: 1440, primary: true },
        { id: '\\\\.\\DISPLAY2', number: 2, name: 'Monitor', x: 2560, y: 0, width: 1920, height: 1080, primary: false }
      ]);

/** Empty = don't move games. */
export async function setGameMonitor(monitor: string) {
  if (isTauri()) return invoke<void>('set_game_monitor', { monitor });
  localStorage.setItem(LS, JSON.stringify({ ...JSON.parse(localStorage.getItem(LS) ?? '{}'), gameMonitor: monitor }));
}
