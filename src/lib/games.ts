export type Store = 'steam' | 'epic';

export interface Game {
  id: string;
  title: string;
  store: Store;
  appId?: number; // Steam App-ID für Cover
  lastPlayed?: number; // unix seconds
  hours?: number;
}

const steamCdn = 'https://cdn.cloudflare.steamstatic.com/steam/apps';
export const coverUrl = (g: Game) => (g.appId ? `${steamCdn}/${g.appId}/library_600x900.jpg` : undefined);
export const wideUrl = (g: Game) => (g.appId ? `${steamCdn}/${g.appId}/header.jpg` : undefined);
export const heroUrl = (g: Game) => (g.appId ? `${steamCdn}/${g.appId}/library_hero.jpg` : undefined);
export const storeName = (s: Store) => (s === 'steam' ? 'Steam' : 'Epic Games');

const hue = (s: string) => [...s].reduce((a, c) => a * 7 + c.charCodeAt(0), 3) % 360;
export const fallbackBg = (t: string) => {
  const h = hue(t);
  return `radial-gradient(130% 90% at 80% 0%, hsl(${(h + 40) % 360} 75% 55%) 0%, hsl(${h} 60% 30%) 40%, hsl(${(h + 300) % 360} 50% 10%) 100%)`;
};

export const ago = (ts?: number) => {
  if (!ts) return '';
  const h = Math.floor((Date.now() / 1000 - ts) / 3600);
  if (h < 1) return 'Just now';
  if (h < 24) return `${h} hour${h > 1 ? 's' : ''} ago`;
  const d = Math.floor(h / 24);
  return d === 1 ? 'Yesterday' : `${d} days ago`;
};

// Dummy-Daten, werden in Schritt 2 durch den Rust-Scanner ersetzt.
const now = Math.floor(Date.now() / 1000);
export const dummyGames: Game[] = [
  { id: 's730', title: 'Counter-Strike 2', store: 'steam', appId: 730, lastPlayed: now - 3 * 3600, hours: 312 },
  { id: 's1245620', title: 'Elden Ring', store: 'steam', appId: 1245620, lastPlayed: now - 26 * 3600, hours: 88 },
  { id: 's1145360', title: 'Hades', store: 'steam', appId: 1145360, lastPlayed: now - 7 * 86400, hours: 51 },
  { id: 's1091500', title: 'Cyberpunk 2077', store: 'steam', appId: 1091500, lastPlayed: now - 3600, hours: 42 },
  { id: 's413150', title: 'Stardew Valley', store: 'steam', appId: 413150 },
  { id: 's1086940', title: "Baldur's Gate 3", store: 'steam', appId: 1086940 },
  { id: 's620', title: 'Portal 2', store: 'steam', appId: 620 },
  { id: 'e1', title: 'Fortnite', store: 'epic', lastPlayed: now - 2 * 86400 },
  { id: 'e2', title: 'Rocket League', store: 'epic' },
  { id: 'e3', title: 'Alan Wake 2', store: 'epic' },
  { id: 'e4', title: 'Control', store: 'epic' },
  { id: 'e5', title: 'Fall Guys', store: 'epic' }
];
