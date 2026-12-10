export type Store = 'steam' | 'epic';

export interface Game {
  id: string;
  title: string;
  store: Store;
  cover?: string;
  lastPlayed?: number; // unix seconds
}

// Dummy-Daten, werden in Schritt 2 durch den Rust-Scanner ersetzt.
const hue = (s: string) => [...s].reduce((a, c) => a + c.charCodeAt(0), 0) % 360;
export const coverColor = (title: string) => `linear-gradient(160deg, hsl(${hue(title)} 45% 32%), hsl(${(hue(title) + 50) % 360} 50% 14%))`;

const now = Math.floor(Date.now() / 1000);
export const dummyGames: Game[] = [
  { id: 's1', title: 'Counter-Strike 2', store: 'steam', lastPlayed: now - 3600 },
  { id: 's2', title: 'Elden Ring', store: 'steam', lastPlayed: now - 86400 },
  { id: 's3', title: 'Hades', store: 'steam' },
  { id: 's4', title: 'Cyberpunk 2077', store: 'steam', lastPlayed: now - 7200 },
  { id: 's5', title: 'Stardew Valley', store: 'steam' },
  { id: 's6', title: 'Baldur\'s Gate 3', store: 'steam' },
  { id: 's7', title: 'Portal 2', store: 'steam' },
  { id: 'e1', title: 'Fortnite', store: 'epic', lastPlayed: now - 172800 },
  { id: 'e2', title: 'Rocket League', store: 'epic' },
  { id: 'e3', title: 'Alan Wake 2', store: 'epic' },
  { id: 'e4', title: 'Control', store: 'epic' },
  { id: 'e5', title: 'Fall Guys', store: 'epic' }
];
