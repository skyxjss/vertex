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
  /** Ordner mit den Spielzeit-Daten. */
  dataDir: string;
}

// Im Browser (ohne Tauri) nur im localStorage, damit sich die Seite ausprobieren lässt.
const LS = 'vertex-settings';
const browserSettings = (): Settings => ({
  hasSteamKey: false,
  steamId: '',
  trackPlaytime: true,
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
