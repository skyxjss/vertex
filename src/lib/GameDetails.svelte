<script lang="ts">
  // Info window for one game: art, quick actions, what Vertex and Steam know, plus a short store blurb.
  import { fade, scale } from 'svelte/transition';
  import { tick } from 'svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { isTauri } from '@tauri-apps/api/core';
  import {
    heroUrl,
    wideUrl,
    logoUrl,
    storeName,
    playedAgo,
    formatPlaytime,
    formatBytes,
    launchGame,
    storeDetails,
    storePageUrl,
    openInstallDir,
    removeCustomGame,
    gameRunning,
    type Game,
    type StoreDetails
  } from './games';
  import { favorites } from './favorites.svelte';
  import { editor, openEditor, library } from './details.svelte';
  import { trimmedLogo } from './trim';
  import { duration, perfAverage, ramText, type Session } from './playtime';
  import { dur, ease } from './motion';
  import StopButton from './StopButton.svelte';

  let { game, sessions, onClose }: { game: Game; sessions: Session[]; onClose: () => void } = $props();

  let info = $state<StoreDetails>();
  let infoLoading = $state(true);
  let logo = $state<string>();
  let artFailed = $state(false);
  let dialog = $state<HTMLDivElement>();

  $effect(() => {
    const g = game;
    info = undefined;
    infoLoading = true;
    logo = undefined;
    artFailed = false;
    storeDetails(g).then((d) => {
      if (game.id !== g.id) return;
      info = d;
      infoLoading = false;
    });
    const src = logoUrl(g);
    if (src) trimmedLogo(src).then((u) => game.id === g.id && (logo = u)).catch(() => {});
  });

  // Focus moves into the window and back to the card afterwards.
  const opener = document.activeElement as HTMLElement | null;
  tick().then(() => dialog?.querySelector<HTMLElement>('.primary')?.focus());
  function close() {
    onClose();
    opener?.focus?.();
  }
  // Running state straight from the processes (works without tracking too), checked every 3 s.
  let running = $state(false);
  const checkRunning = () => gameRunning(game).then((r) => (running = r)).catch(() => {});
  $effect(() => {
    game.id;
    running = false;
    checkRunning();
    const id = setInterval(checkRunning, 3000);
    return () => clearInterval(id);
  });
  async function play() {
    await launchGame(game);
    // Games need a moment to start; check a few times soon after.
    for (const ms of [1500, 4000, 8000]) setTimeout(checkRunning, ms);
  }

  // Own games: remove asks once more before it happens.
  let confirmRemove = $state(false);
  $effect(() => {
    game.id;
    confirmRemove = false;
  });
  async function remove() {
    if (!confirmRemove) {
      confirmRemove = true;
      return;
    }
    await removeCustomGame(game.id);
    favorites.has(game.id) && favorites.toggle(game.id);
    library.reload();
    close();
  }

  function onKey(e: KeyboardEvent) {
    if (editor.open) return; // the editor on top handles its own keys
    if (e.key === 'Escape') {
      e.preventDefault();
      close();
    } else if (e.key === 'Tab' && dialog) {
      // Keep Tab inside the window.
      const items = [...dialog.querySelectorAll<HTMLElement>('button, a[href]')].filter((el) => !el.hasAttribute('disabled'));
      const first = items[0];
      const last = items.at(-1);
      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault();
        last?.focus();
      } else if (!e.shiftKey && document.activeElement === last) {
        e.preventDefault();
        first?.focus();
      }
    }
  }

  const art = $derived(artFailed ? wideUrl(game) : heroUrl(game) ?? wideUrl(game));
  const mine = $derived(sessions.filter((s) => s.gameId === game.id));
  const tracked = $derived(mine.reduce((a, s) => a + (s.end - s.start) / 60, 0));
  const lastSession = $derived(mine.reduce<Session | undefined>((a, s) => (!a || s.start > a.start ? s : a), undefined));
  const playing = $derived(mine.some((s) => s.live));
  const perf = $derived(perfAverage(mine));

  const facts = $derived(
    (
      [
        ['Playtime', game.playtimeMinutes ? formatPlaytime(game.playtimeMinutes) : ''],
        ['Tracked by Vertex', tracked >= 1 ? `${duration(tracked)} · ${mine.length} ${mine.length === 1 ? 'session' : 'sessions'}` : ''],
        ['Last played', game.lastPlayed ? playedAgo(game.lastPlayed) : ''],
        ['Avg FPS', perf?.avgFps ? `${Math.round(perf.avgFps)}${perf.low1Fps ? ` · 1% low ${Math.round(perf.low1Fps)}` : ''}` : ''],
        ['CPU · Memory', perf ? `${Math.round(perf.avgCpu)}% · ${ramText(perf.avgRamMb)} (peak ${ramText(perf.peakRamMb)})` : ''],
        ['Size', game.sizeBytes ? formatBytes(game.sizeBytes) : ''],
        ['Release', info?.release ?? ''],
        ['Developer', info?.developers.join(', ') ?? ''],
        ['Publisher', info && info.publishers.join(', ') !== info.developers.join(', ') ? info.publishers.join(', ') : ''],
        ['Metacritic', info?.metacritic ? String(info.metacritic) : '']
      ] as [string, string][]
    ).filter(([, v]) => v)
  );

  const page = $derived(storePageUrl(game));
  const openPage = () => (isTauri() ? openUrl(page) : window.open(page, '_blank'));
</script>

<svelte:window onkeydown={onKey} />

<div class="backdrop" transition:fade={{ duration: dur.base(), easing: ease }} onclick={close} aria-hidden="true"></div>

<div
  class="dialog"
  role="dialog"
  aria-modal="true"
  aria-labelledby="details-title"
  bind:this={dialog}
  transition:scale={{ start: 0.96, duration: dur.slow(), easing: ease }}
>
  <div class="banner">
    {#if art}
      <img class="art" src={art} alt="" draggable="false" onerror={() => (artFailed = true)} />
    {/if}
    <div class="shade"></div>
    <div class="brand">
      {#if logo}
        <img class="logo" src={logo} alt="" draggable="false" />
      {/if}
      <h2 id="details-title" class:visually-hidden={!!logo}>{game.title}</h2>
    </div>
    <button class="close" aria-label="Close" onclick={close}>
      <svg width="14" height="14" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
    </button>
  </div>

  <div class="body">
    <div class="actions">
      {#if running}
        <StopButton {game} onStopped={() => (running = false)} />
      {:else}
      <button class="btn primary" onclick={play}>
        {#if game.installed}
          <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg>
          Play
        {:else}
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11M7 10l5 5 5-5M5 20h14" /></svg>
          Install
        {/if}
      </button>
      {/if}
      <button class="btn" class:on={favorites.has(game.id)} aria-pressed={favorites.has(game.id)} onclick={() => favorites.toggle(game.id)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill={favorites.has(game.id) ? 'currentColor' : 'none'} stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M12 3.5l2.6 5.3 5.9.9-4.2 4.1 1 5.8L12 16.9l-5.3 2.8 1-5.8-4.2-4.1 5.9-.9z" /></svg>
        {favorites.has(game.id) ? 'Favorited' : 'Favorite'}
      </button>
      {#if game.installed}
        <button class="btn" onclick={() => openInstallDir(game)}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M3 6h6l2 2h10v11H3z" /></svg>
          Folder
        </button>
      {/if}
      {#if game.store === 'custom'}
        <button class="btn" onclick={() => openEditor(game)}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4" /></svg>
          Edit
        </button>
        <button class="btn" class:danger={confirmRemove} onclick={remove}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3" /></svg>
          {confirmRemove ? 'Really remove?' : 'Remove'}
        </button>
      {/if}
      {#if page}
        <button class="btn" onclick={openPage}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 4h6v6M20 4l-9 9M18 14v6H4V6h6" /></svg>
          Store page
        </button>
      {/if}
    </div>

    <div class="tags">
      <span class="tag">{storeName(game.store)}</span>
      <span class="tag">{game.installed ? 'Installed' : 'Not installed'}</span>
      {#if running || playing}<span class="tag live"><span class="dot"></span>Playing now</span>{/if}
      {#each info?.genres ?? [] as genre}<span class="tag">{genre}</span>{/each}
    </div>

    {#if infoLoading && game.store === 'steam'}
      <div class="skeleton" aria-label="Loading store info"><span></span><span></span><span class="short"></span></div>
    {:else if info?.description}
      <p class="desc">{info.description}</p>
    {/if}

    {#if facts.length}
      <dl class="facts">
        {#each facts as [label, value]}
          <div>
            <dt>{label}</dt>
            <dd>{value}</dd>
          </div>
        {/each}
      </dl>
    {/if}

    {#if lastSession}
      <p class="note">
        Last session: {new Date(lastSession.start * 1000).toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short' })},
        {duration((lastSession.end - lastSession.start) / 60)}{lastSession.live ? ' (running)' : ''}
      </p>
    {/if}
    {#if game.installDir}
      <p class="path" title={game.installDir}>{game.installDir}</p>
    {/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgb(0 0 0 / 0.6);
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
  }
  .dialog {
    position: fixed;
    z-index: 51;
    top: 50%;
    left: 50%;
    translate: -50% -50%;
    width: min(640px, calc(100vw - 2 * var(--space-4)));
    max-height: calc(100vh - 2 * var(--space-4));
    overflow-y: auto;
    border: 1px solid var(--border-strong);
    border-radius: 20px;
    background: var(--surface-1);
    box-shadow: 0 24px 80px rgb(0 0 0 / 0.6);
  }
  .dialog::-webkit-scrollbar {
    width: 0;
  }

  .banner {
    position: relative;
    aspect-ratio: 16 / 7;
    background: var(--surface-2);
    overflow: hidden;
  }
  .art {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 30%;
  }
  .shade {
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, transparent 35%, var(--surface-1) 100%);
  }
  .brand {
    position: absolute;
    left: var(--space-3);
    right: var(--space-6);
    bottom: var(--space-2);
  }
  .logo {
    display: block;
    max-width: min(300px, 70%);
    max-height: 90px;
    filter: drop-shadow(0 4px 20px rgb(0 0 0 / 0.6));
  }
  h2 {
    margin: 0;
    font-size: 28px;
    font-weight: 800;
    letter-spacing: -0.03em;
    line-height: 1.05;
    text-shadow: 0 2px 16px rgb(0 0 0 / 0.6);
  }
  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .close {
    position: absolute;
    top: var(--space-2);
    right: var(--space-2);
    width: 32px;
    height: 32px;
    border: 1px solid rgb(255 255 255 / 0.12);
    border-radius: var(--radius-pill);
    background: var(--glass);
    backdrop-filter: var(--blur);
    -webkit-backdrop-filter: var(--blur);
    color: var(--text);
    display: grid;
    place-items: center;
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease);
  }
  .close:hover {
    background: var(--primary);
    color: var(--on-primary);
  }

  .body {
    padding: var(--space-2) var(--space-3) var(--space-3);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .btn {
    height: 36px;
    padding: 0 var(--space-2);
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .btn:hover {
    background: var(--active);
  }
  .btn:active {
    transform: scale(0.97);
  }
  .btn.primary {
    padding: 0 var(--space-3);
    border-color: var(--primary);
    background: var(--primary);
    color: var(--on-primary);
  }
  .btn.primary:hover {
    background: var(--primary-hover, var(--text));
  }
  .btn.danger {
    border-color: var(--text);
  }
  .btn:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-half);
    margin-top: var(--space-2);
  }
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 10px;
    border-radius: var(--radius-pill);
    background: var(--surface-2);
    color: var(--text-2);
    font-size: 12px;
  }
  .tag.live {
    color: var(--text);
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: var(--radius-pill);
    background: var(--text);
    animation: pulse 1.6s ease-in-out infinite;
  }
  @keyframes pulse {
    50% {
      opacity: 0.3;
    }
  }

  .desc {
    margin: var(--space-2) 0 0;
    font-size: 14px;
    line-height: 1.55;
    color: var(--text-2);
  }
  .skeleton {
    margin-top: var(--space-2);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .skeleton span {
    height: 12px;
    border-radius: 6px;
    background: var(--surface-2);
    animation: pulse 1.4s ease-in-out infinite;
  }
  .skeleton .short {
    width: 60%;
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: var(--space-2) var(--space-3);
    margin: var(--space-3) 0 0;
    padding-top: var(--space-2);
    border-top: 1px solid var(--border);
  }
  dt {
    font-size: 12px;
    color: var(--text-3);
  }
  dd {
    margin: 2px 0 0;
    font-size: 14px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }
  .note {
    margin: var(--space-2) 0 0;
    font-size: 12px;
    color: var(--text-2);
  }
  .path {
    margin: var(--space-1) 0 0;
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    font-size: 11px;
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
