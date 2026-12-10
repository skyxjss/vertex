<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import { heroUrl, wideUrl, logoUrl, launchGame, gameRunning, playedAgo, formatPlaytime, formatBytes, type Game } from './games';
  import StopButton from './StopButton.svelte';
  import { favorites } from './favorites.svelte';
  import { trimmedLogo } from './trim';
  import { dur, ease, heroStagger } from './motion';
  import { homeSlide } from './nav.svelte';

  // Full-bleed hero: the selected game's art fills the window behind everything.
  let { game, loading, error, onLibrary }: { game?: Game; loading: boolean; error: string; onLibrary: () => void } = $props();

  // Hero art with fallback to the wide header; per game, so a crossfade keeps the old layer intact.
  let artFailed = $state<Record<string, boolean>>({});
  let artLoaded = $state<Record<string, boolean>>({});
  // Logo per game: undefined = loading, '' = none (show the title), else the trimmed image.
  let logos = $state<Record<string, string>>({});
  $effect(() => {
    const g = game;
    if (!g || g.id in logos) return;
    const src = logoUrl(g);
    if (!src) {
      logos[g.id] = '';
      return;
    }
    trimmedLogo(src)
      .then((url) => (logos[g.id] = url))
      .catch(() => (logos[g.id] = ''));
  });

  // Play turns into Stop while the hero game runs (checked every 5 s, and soon after Play).
  let running = $state(false);
  const check = () => game && gameRunning(game).then((r) => (running = r)).catch(() => {});
  $effect(() => {
    game?.id;
    running = false;
    check();
    const id = setInterval(check, 5000);
    return () => clearInterval(id);
  });
  async function play(g: Game) {
    await launchGame(g);
    for (const ms of [1500, 4000, 8000]) setTimeout(check, ms);
  }

  const art = (g: Game) => (artFailed[g.id] ? wideUrl(g) : heroUrl(g) ?? wideUrl(g));
  const stats = $derived(
    game
      ? ([
          ['clock', game.playtimeMinutes ? formatPlaytime(game.playtimeMinutes) : ''],
          ['calendar', playedAgo(game.lastPlayed)],
          ['disk', game.sizeBytes ? formatBytes(game.sizeBytes) : '']
        ] as const).filter(([, v]) => v)
      : []
  );
  const icons = {
    clock: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2',
    calendar: 'M4 6h16v14H4zM4 10h16M8 3v4M16 3v4',
    disk: 'M4 7h16v10H4zM4 13h16M7 16h.01'
  };

  /** Slide-up entrance for the i-th hero element. */
  const enter = (i: number) => ({ y: 16, duration: dur.slow() * 1.5, delay: heroStagger(i) + dur.crossfade() / 4, easing: ease });
</script>

<!-- Backdrop: fixed behind the whole window, crossfades between games. -->
<div class="backdrop" aria-hidden="true" in:homeSlide|global={{ depth: 0.45 }} out:homeSlide|global={{ depth: 0.45, out: true }}>
  <!-- Keyed each over a single game: the old layer keeps its own game while it fades out. -->
  {#each game ? [game] : [] as g (g.id)}
    {@const src = art(g)}
    <div class="layer" class:loaded={artLoaded[g.id]} transition:fade={{ duration: dur.crossfade(), easing: ease }}>
      {#if src}
        <img
          {src}
          alt=""
          draggable="false"
          onload={() => (artLoaded[g.id] = true)}
          onerror={() => {
            if (artFailed[g.id]) artLoaded[g.id] = false;
            else artFailed[g.id] = true;
          }}
        />
      {/if}
    </div>
  {/each}
  <div class="vignette"></div>
</div>

<section class="hero" in:homeSlide|global out:homeSlide|global={{ out: true }}>
  {#if game}
    {#each [game] as g (g.id)}
      <div class="content" data-game-id={g.id}>
        <div class="logo-slot">
          {#if logos[g.id]}
            <img class="logo" src={logos[g.id]} alt={g.title} draggable="false" in:fly|global={enter(0)} />
          {:else if logos[g.id] === ''}
            <h1 in:fly|global={enter(0)}>{g.title}</h1>
          {/if}
        </div>

        {#if stats.length}
          <div class="meta" in:fly|global={enter(1)}>
            {#each stats as [icon, value]}
              <span class="stat">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d={icons[icon]} /></svg>
                {value}
              </span>
            {/each}
          </div>
        {/if}

        <div class="actions" in:fly|global={enter(2)}>
          {#if running}
            <StopButton game={g} large onStopped={() => (running = false)} />
          {:else}
          <button class="btn play" data-pad-default onclick={() => play(g)}>
            {#if g.installed}
              <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg>
              Play
            {:else}
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11M7 10l5 5 5-5M5 20h14" /></svg>
              Install
            {/if}
          </button>
          {/if}
          <button class="btn ghost" class:on={favorites.has(g.id)} aria-pressed={favorites.has(g.id)} onclick={() => favorites.toggle(g.id)}>
            <svg width="14" height="14" viewBox="0 0 24 24" fill={favorites.has(g.id) ? 'currentColor' : 'none'} stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M12 3.5l2.6 5.3 5.9.9-4.2 4.1 1 5.8L12 16.9l-5.3 2.8 1-5.8-4.2-4.1 5.9-.9z" /></svg>
            {favorites.has(g.id) ? 'Favorited' : 'Favorite'}
          </button>
        </div>
      </div>
    {/each}
  {:else if error}
    <p class="empty" in:fade={{ duration: dur.base() }}>Scan fehlgeschlagen: {error}</p>
  {:else if !loading}
    <div class="empty" in:fade={{ duration: dur.base() }}>
      <p>Keine Spiele gefunden.</p>
      <button class="btn ghost" onclick={onLibrary}>Open library</button>
    </div>
  {/if}

  <!-- Scrolling down (wheel, arrow key or this button) leads into the library. -->
  <button class="hint" onclick={onLibrary} in:fade|global={{ duration: dur.slow(), delay: heroStagger(4) + dur.crossfade() / 3 }}>
    Library
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6" /></svg>
  </button>
</section>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 0;
    overflow: hidden;
    background: var(--bg);
  }
  .layer {
    position: absolute;
    inset: 0;
  }
  .layer img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 30%;
    opacity: 0;
    transition: opacity var(--dur-crossfade) var(--ease);
    animation: kenburns var(--kenburns) ease-in-out infinite alternate;
    transform-origin: 65% 40%;
  }
  .layer.loaded img {
    opacity: 1;
  }
  @keyframes kenburns {
    from {
      transform: scale(1.02);
    }
    to {
      transform: scale(1.1);
    }
  }
  .vignette {
    position: absolute;
    inset: 0;
    background: var(--vignette-top), var(--vignette-bottom), var(--vignette-side);
  }

  .hero {
    position: relative;
    z-index: 1;
    /* Window height, not 100%: keeps its shape while sliding out under the library layout. */
    height: calc(100vh - var(--topbar-h));
    display: flex;
    flex-direction: column;
    justify-content: center;
  }
  .content {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    max-width: 560px;
    /* Optical center: slightly above the middle. */
    padding-bottom: var(--space-8);
  }

  /* Keeps the layout steady while the logo is being trimmed. */
  .logo-slot {
    min-height: 96px;
    display: flex;
    align-items: flex-end;
  }
  .logo {
    display: block;
    max-width: min(440px, 100%);
    max-height: 140px;
    width: auto;
    height: auto;
    filter: drop-shadow(0 4px 24px rgb(0 0 0 / 0.5));
  }
  h1 {
    margin: 0;
    font-size: clamp(40px, 5vw, 64px);
    font-weight: 800;
    line-height: 0.95;
    letter-spacing: -0.035em;
    text-transform: uppercase;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    font-size: 13px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }
  .stat {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .stat + .stat::before {
    content: '·';
    margin-right: calc(var(--space-2) - 6px);
    color: var(--text-3);
  }

  .actions {
    display: flex;
    gap: var(--space-1);
  }
  .btn {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    height: 44px;
    padding: 0 var(--space-3);
    border-radius: var(--radius-pill);
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .btn:active {
    transform: scale(0.97);
  }
  .play {
    border: 1px solid var(--primary);
    background: var(--primary);
    color: var(--on-primary);
  }
  .play:hover {
    background: var(--primary-hover);
  }
  .ghost {
    border: 1px solid rgb(255 255 255 / 0.12);
    background: var(--glass-light);
    backdrop-filter: var(--blur);
    -webkit-backdrop-filter: var(--blur);
    color: var(--text);
  }
  .ghost:hover,
  .ghost.on {
    background: rgb(255 255 255 / 0.16);
    border-color: var(--border-strong);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    font-size: 14px;
    color: var(--text-2);
  }
  .empty p {
    margin: 0;
  }

  .hint {
    position: absolute;
    left: 50%;
    bottom: var(--space-4);
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: var(--space-1) var(--space-2);
    border: 0;
    border-radius: var(--radius-pill);
    background: none;
    color: var(--text-2);
    font-size: 12px;
    font-weight: 500;
    letter-spacing: 0.04em;
    cursor: pointer;
    text-shadow: 0 1px 8px rgb(0 0 0 / 0.6);
    transition: color var(--dur-fast) var(--ease);
  }
  .hint:hover {
    color: var(--text);
  }
  .hint svg {
    animation: nudge 2.2s var(--ease) infinite;
  }
  @keyframes nudge {
    0%,
    60%,
    100% {
      transform: translateY(0);
    }
    30% {
      transform: translateY(4px);
    }
  }
</style>
