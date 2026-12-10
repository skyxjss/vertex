import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { dummyGames } from './games';

/** One tracked play session (unix seconds). `live`: still running. */
export interface Session {
  gameId: string;
  title: string;
  start: number;
  end: number;
  live?: boolean;
}

// Beispieldaten für den Browser: ein halbes Jahr mit zufälligen, aber festen Sitzungen.
function dummySessions(): Session[] {
  let seed = 7;
  const rand = () => ((seed = (seed * 16807) % 2147483647) - 1) / 2147483646;
  const games = dummyGames.slice(0, 7);
  const out: Session[] = [];
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  for (let d = 180; d >= 0; d--) {
    if (rand() > (d < 30 ? 0.65 : 0.45)) continue;
    const day = today.getTime() / 1000 - d * 86400;
    const count = 1 + Math.floor(rand() * 2.2);
    let t = day + (15 + rand() * 6) * 3600;
    for (let i = 0; i < count && t < day + 86000; i++) {
      const g = games[Math.floor(rand() * rand() * games.length)];
      const len = (20 + rand() * 150) * 60;
      out.push({ gameId: g.id, title: g.title, start: Math.round(t), end: Math.round(t + len) });
      t += len + rand() * 3 * 3600;
    }
  }
  const now = Date.now() / 1000;
  out.push({ gameId: games[0].id, title: games[0].title, start: Math.round(now - 47 * 60), end: Math.round(now), live: true });
  return out;
}

export const loadSessions = (): Promise<Session[]> =>
  isTauri() ? invoke<Session[]>('playtime_sessions') : Promise.resolve(dummySessions());

/** Calls `cb` whenever a session starts or ends. Returns an unsubscribe function. */
export function onPlaytimeChanged(cb: () => void): () => void {
  if (!isTauri()) return () => {};
  const p = listen('playtime-changed', cb);
  return () => void p.then((off) => off());
}

export const setTracking = (enabled: boolean) => (isTauri() ? invoke<void>('set_tracking', { enabled }) : Promise.resolve());
export const openDataDir = () => (isTauri() ? invoke<void>('open_data_dir') : Promise.resolve());

// ---------- Aggregation (local time) ----------

/** "YYYY-MM-DD" in local time. */
export const dayKey = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;

export interface DayStat {
  minutes: number;
  /** Minutes per game id on that day. */
  games: Map<string, number>;
}

/** Minutes per local day; sessions across midnight are split between the days. */
export function perDay(sessions: Session[]): Map<string, DayStat> {
  const days = new Map<string, DayStat>();
  for (const s of sessions) {
    let t = s.start * 1000;
    const end = s.end * 1000;
    while (t < end) {
      const d = new Date(t);
      const next = new Date(d.getFullYear(), d.getMonth(), d.getDate() + 1).getTime();
      const part = (Math.min(end, next) - t) / 60000;
      const key = dayKey(d);
      const day = days.get(key) ?? { minutes: 0, games: new Map() };
      day.minutes += part;
      day.games.set(s.gameId, (day.games.get(s.gameId) ?? 0) + part);
      days.set(key, day);
      t = next;
    }
  }
  return days;
}

export const addDays = (d: Date, n: number) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);
export const startOfToday = () => {
  const d = new Date();
  return new Date(d.getFullYear(), d.getMonth(), d.getDate());
};

/** Minutes played in the last `n` days including today. */
export function lastDays(days: Map<string, DayStat>, n: number) {
  const today = startOfToday();
  let total = 0;
  for (let i = 0; i < n; i++) total += days.get(dayKey(addDays(today, -i)))?.minutes ?? 0;
  return total;
}

/** Current streak (ending today or yesterday) and longest streak, in days. A day counts from 1 minute. */
export function streaks(days: Map<string, DayStat>) {
  const played = (d: Date) => (days.get(dayKey(d))?.minutes ?? 0) >= 1;
  const today = startOfToday();
  let current = 0;
  let d = played(today) ? today : addDays(today, -1);
  while (played(d)) {
    current++;
    d = addDays(d, -1);
  }
  const keys = [...days.keys()].filter((k) => (days.get(k)?.minutes ?? 0) >= 1).sort();
  let longest = 0;
  let run = 0;
  let prev: Date | undefined;
  for (const k of keys) {
    const [y, m, dd] = k.split('-').map(Number);
    const date = new Date(y, m - 1, dd);
    run = prev && dayKey(addDays(prev, 1)) === k ? run + 1 : 1;
    longest = Math.max(longest, run);
    prev = date;
  }
  return { current, longest };
}

/** Total minutes per game, most played first. */
export function perGame(sessions: Session[]) {
  const map = new Map<string, { title: string; minutes: number; sessions: number }>();
  for (const s of sessions) {
    const e = map.get(s.gameId) ?? { title: s.title, minutes: 0, sessions: 0 };
    e.minutes += (s.end - s.start) / 60;
    e.sessions++;
    map.set(s.gameId, e);
  }
  return [...map.entries()].map(([id, v]) => ({ id, ...v })).sort((a, b) => b.minutes - a.minutes);
}

/** "2 h 15 min", "45 min", "0 min" */
export function duration(minutes: number) {
  const m = Math.round(minutes);
  if (m < 60) return `${m} min`;
  const h = Math.floor(m / 60);
  const r = m % 60;
  return r ? `${h} h ${r} min` : `${h} h`;
}
