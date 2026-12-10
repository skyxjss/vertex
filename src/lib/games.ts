import { invoke } from '@tauri-apps/api/core';

export type Store = 'steam' | 'epic';

export interface Game {
  id: string;
  title: string;
  store: Store;
  install_dir: string;
  cover?: string;
  lastPlayed?: number; // unix seconds, folgt in Schritt 3
}

const hue = (s: string) => [...s].reduce((a, c) => a + c.charCodeAt(0), 0) % 360;
export const coverColor = (title: string) => `linear-gradient(160deg, hsl(${hue(title)} 45% 32%), hsl(${(hue(title) + 50) % 360} 50% 14%))`;

/** Installierte Spiele vom Rust-Scanner (Steam + Epic). */
export const scanGames = () => invoke<Game[]>('scan_games');
