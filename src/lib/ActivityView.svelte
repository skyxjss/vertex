<script lang="ts">
  import { fly } from 'svelte/transition';
  import GameIcon from './GameIcon.svelte';
  import StopButton from './StopButton.svelte';
  import PlayHeatmap from './PlayHeatmap.svelte';
  import DailyBars from './DailyBars.svelte';
  import { playedAgo, formatPlaytime, storeName, type Game, type Store } from './games';
  import { openDetails } from './details.svelte';
  import { perDay, perGame, lastDays, streaks, duration, dayKey, addDays, startOfToday, perfLine, type Session } from './playtime';
  import { rise, stagger } from './motion';

  // Playtime tracked by Vertex (sessions), plus Steam's "last played" for games before tracking started.
  let { library, sessions, tracking, onSettings }: { library: Game[]; sessions: Session[]; tracking: boolean; onSettings: () => void } = $props();

  const byId = $derived(new Map(library.map((g) => [g.id, g])));
  /** Game for an id; games that are gone still get an icon via their store id. */
  const gameFor = (id: string, title: string): Game =>
    byId.get(id) ?? { id, title, store: (id.split(':')[0] as Store) ?? 'steam', installDir: '', installed: false };

  const days = $derived(perDay(sessions));
  const titles = $derived(new Map(sessions.map((s) => [s.gameId, s.title])));
  const games = $derived(perGame(sessions));
  const streak = $derived(streaks(days));
  const daysPlayed = $derived([...days.values()].filter((d) => d.minutes >= 1).length);
  const live = $derived(sessions.filter((s) => s.live));

  const tiles = $derived([
    ['Today', duration(lastDays(days, 1))],
    ['Last 7 days', duration(lastDays(days, 7))],
    ['Last 30 days', duration(lastDays(days, 30))],
    ['Days played', String(daysPlayed)],
    ['Current streak', `${streak.current} ${streak.current === 1 ? 'day' : 'days'}`],
    ['Longest streak', `${streak.longest} ${streak.longest === 1 ? 'day' : 'days'}`]
  ]);

  // Session log, newest first, grouped by day.
  const log = $derived.by(() => {
    const sorted = [...sessions].sort((a, b) => b.start - a.start).slice(0, 40);
    const today = dayKey(startOfToday());
    const yesterday = dayKey(addDays(startOfToday(), -1));
    const groups: { label: string; items: Session[] }[] = [];
    for (const s of sorted) {
      const d = new Date(s.start * 1000);
      const key = dayKey(d);
      const label = key === today ? 'Today' : key === yesterday ? 'Yesterday' : d.toLocaleDateString('en-GB', { weekday: 'long', day: 'numeric', month: 'long' });
      const last = groups.at(-1);
      if (last?.label === label) last.items.push(s);
      else groups.push({ label, items: [s] });
    }
    return groups;
  });
  const time = (t: number) => new Date(t * 1000).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });

  // Steam's own "last played" (before Vertex tracked anything).
  const steamRecent = $derived(
    library
      .filter((g) => g.lastPlayed)
      .sort((a, b) => b.lastPlayed! - a.lastPlayed!)
      .slice(0, 8)
  );
  const maxGame = $derived(Math.max(1, ...games.map((g) => g.minutes)));
</script>

{#if live.length}
  <div class="now" in:fly|global={rise()}>
    {#each live as s (s.gameId)}
      <div class="now-item">
        <GameIcon game={gameFor(s.gameId, s.title)} size={28} round />
        <span class="dot" aria-hidden="true"></span>
        <span><strong>{s.title}</strong> · playing for {duration((s.end - s.start) / 60)}</span>
        <StopButton game={gameFor(s.gameId, s.title)} compact />
      </div>
    {/each}
  </div>
{/if}

{#if !tracking}
  <p class="note" in:fly|global={rise()}>
    Playtime tracking is off. <button onclick={onSettings}>Turn it on in Settings</button>
  </p>
{/if}

{#if sessions.length}
  <section in:fly|global={rise(stagger(1))}>
    <div class="tiles">
      {#each tiles as [label, value]}
        <div class="tile">
          <div class="label">{label}</div>
          <div class="value">{value}</div>
        </div>
      {/each}
    </div>
  </section>

  <section class="card" in:fly|global={rise(stagger(3))}>
    <h2>Days played <span class="muted">· last 12 months</span></h2>
    <PlayHeatmap {days} {titles} />
  </section>

  <div class="two">
    <section class="card" in:fly|global={rise(stagger(5))}>
      <h2>Playtime per day <span class="muted">· last 30 days</span></h2>
      <DailyBars {days} n={30} />
    </section>

    <section class="card" in:fly|global={rise(stagger(6))}>
      <h2>Top games <span class="muted">· tracked by Vertex</span></h2>
      <ol class="top">
        {#each games.slice(0, 6) as g}
          <li>
            <GameIcon game={gameFor(g.id, g.title)} size={28} />
            <div class="top-main">
              <div class="top-row">
                <span class="top-title">{g.title}</span>
                <span class="top-time">{duration(g.minutes)}</span>
              </div>
              <span class="track"><span style:width="{(g.minutes / maxGame) * 100}%"></span></span>
            </div>
          </li>
        {/each}
      </ol>
    </section>
  </div>

  <section in:fly|global={rise(stagger(8))}>
    <h2>Sessions</h2>
    <div class="log">
      {#each log as group}
        <div class="day">{group.label}</div>
        {#each group.items as s (s.gameId + s.start)}
          {@const g = gameFor(s.gameId, s.title)}
          <button class="session" onclick={() => openDetails(g)} title="{s.title}: details">
            <GameIcon game={g} size={32} />
            <span class="s-main">
              <span class="s-title">{s.title}</span>
              {#if s.perf}<span class="s-perf">{perfLine(s.perf)}</span>{/if}
            </span>
            <span class="s-time">{time(s.start)} – {s.live ? 'now' : time(s.end)}</span>
            <span class="s-dur">
              {#if s.live}<span class="dot" aria-hidden="true"></span>{/if}
              {duration((s.end - s.start) / 60)}
            </span>
          </button>
        {/each}
      {/each}
    </div>
  </section>
{:else}
  <section class="card intro" in:fly|global={rise()}>
    <h2>No playtime recorded yet</h2>
    <p>
      From now on Vertex records when and how long you play, as long as Vertex is running. The calendar, daily
      playtime, top games and all sessions will show up here.
    </p>
  </section>
{/if}

{#if steamRecent.length}
  <section in:fly|global={rise(stagger(10))}>
    <h2>Recently played <span class="muted">· from Steam</span></h2>
    <div class="log">
      {#each steamRecent as g (g.id)}
        <button class="session" onclick={() => openDetails(g)} title="{g.title}: details">
          <GameIcon game={g} size={32} />
          <span class="s-title">{g.title}</span>
          <span class="s-time">{playedAgo(g.lastPlayed)}</span>
          <span class="s-dur">{g.installed ? formatPlaytime(g.playtimeMinutes) : 'Not installed'}</span>
        </button>
      {/each}
    </div>
    <p class="note small">{storeName('steam')} tracks total playtime itself; Vertex also records individual sessions.</p>
  </section>
{/if}

<style>
  section {
    margin-bottom: var(--space-4);
  }
  h2 {
    margin: 0 0 var(--space-2);
    font-size: 15px;
    font-weight: 600;
    letter-spacing: var(--tracking-tight);
  }
  .muted {
    color: var(--text-3);
    font-weight: 500;
  }
  .card {
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background: var(--surface-1);
  }
  .two {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr);
    gap: var(--space-2);
  }
  .two .card {
    margin-bottom: var(--space-4);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: var(--space-2);
  }
  .tile {
    padding: var(--space-2);
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background: var(--surface-1);
  }
  .label {
    font-size: 12px;
    color: var(--text-2);
    margin-bottom: var(--space-1);
  }
  .value {
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .now {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin-bottom: var(--space-3);
  }
  .now-item {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-2) var(--space-1) var(--space-1);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-pill);
    background: var(--surface-1);
    font-size: 13px;
    color: var(--text-2);
    width: fit-content;
  }
  .now-item strong {
    color: var(--text);
    font-weight: 600;
  }
  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    border-radius: var(--radius-pill);
    background: var(--text);
    animation: pulse 1.6s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      opacity: 0.3;
    }
  }

  .top {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .top li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .top-main {
    flex: 1;
    min-width: 0;
  }
  .top-row {
    display: flex;
    justify-content: space-between;
    gap: var(--space-1);
    font-size: 13px;
    margin-bottom: var(--space-half);
  }
  .top-title {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .top-time {
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .track {
    display: block;
    height: 4px;
    border-radius: 4px;
    background: var(--active);
    overflow: hidden;
  }
  .track span {
    display: block;
    height: 100%;
    border-radius: 4px;
    background: var(--text);
  }

  .log {
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    overflow: hidden;
  }
  .day {
    padding: var(--space-1) var(--space-2);
    font-size: 12px;
    font-weight: 500;
    color: var(--text-3);
    background: var(--surface-1);
    border-top: 1px solid var(--border);
  }
  .day:first-child {
    border-top: 0;
  }
  .session {
    width: 100%;
    display: grid;
    grid-template-columns: 32px minmax(0, 1fr) 140px 110px;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border: 0;
    border-top: 1px solid var(--border);
    background: var(--bg);
    font-size: 13px;
    color: var(--text-2);
    text-align: left;
    cursor: pointer;
    font-variant-numeric: tabular-nums;
    transition: background var(--dur-fast) var(--ease);
  }
  .log > .session:first-child {
    border-top: 0;
  }
  .session:hover {
    background: var(--surface-1);
  }
  .s-main {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .s-perf {
    font-size: 11px;
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .s-title {
    color: var(--text);
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .s-dur {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-1);
    color: var(--text);
  }

  .note {
    font-size: 13px;
    color: var(--text-2);
    margin: 0 0 var(--space-3);
  }
  .note.small {
    font-size: 12px;
    color: var(--text-3);
    margin-top: var(--space-1);
  }
  .note button {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .intro p {
    margin: 0;
    font-size: 13px;
    line-height: 1.5;
    color: var(--text-2);
    max-width: 640px;
  }

  @media (max-width: 1100px) {
    .tiles {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    .two {
      grid-template-columns: 1fr;
    }
  }
</style>
