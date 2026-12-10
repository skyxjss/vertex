<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import Row from './Row.svelte';
  import Cover from './Cover.svelte';
  import { heroUrl, storeName, ago, formatPlaytime, type Game, type LibrarySort } from './games';
  import { dur, ease, rise, stagger } from './motion';

  // Quick entry: the last played game, recent activity and favourites. No store rows, no filters.
  let { games, loading, error, onAll }: { games: Game[]; loading: boolean; error: string; onAll: (sort: LibrarySort) => void } = $props();

  const recent = $derived(
    games.filter((g) => g.lastPlayed).sort((a, b) => b.lastPlayed! - a.lastPlayed!).slice(0, 10)
  );
  const hero = $derived(recent[0]);
  const mostPlayed = $derived(
    games
      .filter((g) => g.playtimeMinutes)
      .sort((a, b) => b.playtimeMinutes! - a.playtimeMinutes!)
      .slice(0, 10)
  );
</script>

{#if hero}
  <section class="hero" in:fly|global={rise()}>
    <div class="kenburns">
      <Cover src={heroUrl(hero)} title={hero.title} />
    </div>
    <div class="hero-body" in:fly|global={rise(stagger(4))}>
      <div class="kicker">Jump back in</div>
      <h2>{hero.title}</h2>
      <div class="facts">
        <span>{storeName(hero.store)}</span>
        <span>Last played {ago(hero.lastPlayed).toLowerCase()}</span>
        {#if hero.playtimeMinutes}<span>{formatPlaytime(hero.playtimeMinutes)} played</span>{/if}
      </div>
      <div class="actions">
        <button class="btn primary">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg>
          Play
        </button>
        <button class="btn ghost">Details</button>
      </div>
    </div>
  </section>
{/if}

<Row title="Last Played" games={recent} wide order={1} onAll={() => onAll('recent')} meta={(g) => `${storeName(g.store)} · ${ago(g.lastPlayed)}`} />
<Row title="Most Played" games={mostPlayed} order={2} onAll={() => onAll('playtime')} meta={(g) => `${formatPlaytime(g.playtimeMinutes)} played`} />

{#if error}
  <p class="empty" in:fade={{ duration: dur.base() }}>Scan fehlgeschlagen: {error}</p>
{:else if !loading && !games.length}
  <p class="empty" in:fade={{ duration: dur.base() }}>Keine Spiele gefunden.</p>
{:else if !loading && !recent.length}
  <div class="empty" in:fade={{ duration: dur.base() }}>
    <p>Noch nichts gespielt.</p>
    <button class="btn ghost" onclick={() => onAll('name')}>Browse library</button>
  </div>
{/if}

{#if !loading && games.length}
  <button class="library-link" onclick={() => onAll('name')} in:fade|global={{ duration: dur.slow(), delay: stagger(9), easing: ease }}>
    All {games.length} games
    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14M13 6l6 6-6 6" /></svg>
  </button>
{/if}

<style>
  /* Hero */
  .hero {
    position: relative;
    height: 320px;
    border-radius: var(--radius-card);
    overflow: hidden;
    margin-bottom: var(--space-4);
    box-shadow: 0 0 0 1px var(--border);
    isolation: isolate;
  }
  .kenburns {
    position: absolute;
    inset: 0;
    /* Darken the art for legible text without a gradient overlay. */
    filter: brightness(0.4);
    animation: kenburns var(--kenburns) ease-in-out infinite alternate;
    transform-origin: 70% 40%;
  }
  @keyframes kenburns {
    from { transform: scale(1); }
    to { transform: scale(1.08); }
  }
  .hero-body {
    position: absolute;
    left: var(--space-5);
    bottom: var(--space-5);
    max-width: 560px;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .kicker {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-2);
  }
  h2 {
    margin: 0;
    font-size: 40px;
    font-weight: 700;
    letter-spacing: -0.035em;
    line-height: 1;
  }
  .facts {
    display: flex;
    gap: var(--space-2);
    font-size: 13px;
    color: var(--text-2);
  }
  .facts span + span::before {
    content: '·';
    margin-right: var(--space-2);
    color: var(--text-3);
  }
  .actions {
    display: flex;
    gap: var(--space-1);
    margin-top: var(--space-1);
  }

  /* Buttons */
  .btn {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    height: 40px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-button);
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .btn:active {
    transform: scale(0.98);
  }
  .primary {
    border: 1px solid var(--primary);
    background: var(--primary);
    color: var(--on-primary);
  }
  .primary:hover {
    background: var(--primary-hover);
  }
  .ghost {
    border: 1px solid var(--border-strong);
    background: transparent;
    color: var(--text);
  }
  .ghost:hover {
    background: var(--active);
  }


  .empty {
    margin-top: var(--space-8);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
    text-align: center;
    font-size: 14px;
    color: var(--text-2);
  }
  .empty p {
    margin: 0;
  }

  .library-link {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    height: 32px;
    padding: 0 var(--space-1);
    margin-left: calc(-1 * var(--space-1));
    border: 0;
    border-radius: var(--radius-button);
    background: none;
    color: var(--text-2);
    font-size: 13px;
    cursor: pointer;
    transition:
      color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .library-link:hover {
    color: var(--text);
    background: var(--hover);
  }
</style>
