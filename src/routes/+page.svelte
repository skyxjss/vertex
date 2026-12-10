<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import HomeView from '$lib/HomeView.svelte';
  import LibraryView from '$lib/LibraryView.svelte';
  import ActivityView from '$lib/ActivityView.svelte';
  import SettingsPage, { type SettingsTab } from '$lib/SettingsPage.svelte';
  import Sidebar, { type View } from '$lib/Sidebar.svelte';
  import TopBar from '$lib/TopBar.svelte';
  import { loadGames, loadOwned, mergeLibrary, matchesInstall, matchesFilter, launchGame, type Game, type InstallFilter, type LibrarySort, type LibraryFilter } from '$lib/games';
  import GameDetails from '$lib/GameDetails.svelte';
  import GameEditor from '$lib/GameEditor.svelte';
  import PadHints from '$lib/PadHints.svelte';
  import { startGamepad, focusDefault, type Dir } from '$lib/gamepad.svelte';
  import { favorites } from '$lib/favorites.svelte';
  import { details, closeDetails, editor, openEditor, closeEditor, library as libraryHooks } from '$lib/details.svelte';
  import { getSettings, steamAccounts } from '$lib/settings';
  import { loadSessions, onPlaytimeChanged, type Session } from '$lib/playtime';
  import { prefs, applyMotion } from '$lib/prefs.svelte';
  import { nav, slideMs, viewIn, viewOut } from '$lib/nav.svelte';

  // Installed games from the scanner, plus the Steam library (owned, maybe not installed).
  let games = $state<Game[]>([]);
  let loading = $state(true);
  let error = $state('');
  let owned = $state<Game[]>([]);
  let ownedSource = $state<'api' | 'local'>('local');
  let ownedError = $state('');
  // Epic stores no "last played" locally: Vertex's own sessions fill the gap (for every store).
  const library = $derived.by(() => {
    const last = new Map<string, number>();
    for (const s of sessions) last.set(s.gameId, Math.max(last.get(s.gameId) ?? 0, s.end));
    return mergeLibrary(games, owned).map((g) => (!g.lastPlayed && last.has(g.id) ? { ...g, lastPlayed: last.get(g.id) } : g));
  });

  libraryHooks.reload = () => void loadInstalled();
  /** After adding/editing an own game: reload, then show the fresh entry in the info window. */
  async function onEditorSaved(added?: Game) {
    const id = added?.id ?? editor.edit?.id;
    closeEditor();
    await loadInstalled();
    const fresh = games.find((g) => g.id === id);
    if (fresh) details.game = fresh;
  }

  async function loadInstalled() {
    try {
      games = await loadGames();
      error = '';
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }
  async function reloadOwned() {
    ownedError = '';
    try {
      const o = await loadOwned();
      owned = o.games;
      ownedSource = o.source;
    } catch (e) {
      owned = [];
      ownedError = String(e);
    }
  }

  // Playtime tracked by Vertex. Reload when a session starts/ends, and every 30 s for live durations.
  let sessions = $state<Session[]>([]);
  let tracking = $state(true);
  const reloadSessions = () => loadSessions().then((s) => (sessions = s)).catch(() => {});
  reloadSessions();
  getSettings().then((s) => (tracking = s.trackPlaytime)).catch(() => {});
  $effect(() => {
    const off = onPlaytimeChanged(reloadSessions);
    const id = setInterval(() => {
      if (sessions.some((s) => s.live) || view === 'activity') reloadSessions();
    }, 30_000);
    return () => {
      off();
      clearInterval(id);
    };
  });

  // Steam account shown in the top bar.
  let accountName = $state('Player');
  async function loadAccount() {
    const [s, accounts] = await Promise.all([getSettings(), steamAccounts()]);
    const a = accounts.find((x) => x.steamId === s.steamId) ?? accounts[0];
    accountName = a?.persona || 'Player';
  }

  let refreshing = $state(false);
  async function refresh() {
    if (refreshing) return;
    refreshing = true;
    await Promise.all([loadInstalled(), reloadOwned(), reloadSessions(), loadAccount().catch(() => {})]);
    refreshing = false;
  }
  loadInstalled();
  reloadOwned();
  loadAccount().catch(() => {});

  // Render after mount so the page-load entrance transitions play.
  let ready = $state(false);
  onMount(() => {
    applyMotion();
    ready = true;
    return startGamepad({ back: padBack, shoulder: padShoulder, play: padPlay, favorite: padFavorite, edge: padEdge });
  });

  // ---------- Controller ----------
  const order: View[] = ['home', 'library', 'activity', 'settings'];
  /** Game behind the focused element: a card, the Home hero, or the open info window. */
  function padGame(el: Element | null): Game | undefined {
    if (details.game) return details.game;
    const id = el?.closest('[data-game-id]')?.getAttribute('data-game-id');
    return (id && library.find((g) => g.id === id)) || (view === 'home' ? hero : undefined);
  }
  /** After a view change, put the focus on the new view's main element. */
  const refocus = () => setTimeout(focusDefault, slideMs() + 50);
  function switchTo(v: View) {
    if (v === view) return;
    if (view === 'home' && v === 'library') go('library', 1);
    else if (view === 'library' && v === 'home') go('home', -1);
    else view = v;
    (document.activeElement as HTMLElement | null)?.blur();
    refocus();
  }
  function padBack() {
    // Dialogs close themselves on Escape (and give focus back to the card).
    if (details.game || editor.open) {
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    } else if (view !== 'home') switchTo('home');
  }
  function padShoulder(step: -1 | 1) {
    if (details.game || editor.open) return;
    switchTo(order[(order.indexOf(view) + step + order.length) % order.length]);
  }
  function padPlay(el: Element | null) {
    const g = padGame(el);
    if (g) launchGame(g);
  }
  function padFavorite(el: Element | null) {
    const g = padGame(el);
    if (g) favorites.toggle(g.id);
  }
  function padEdge(dir: Dir) {
    if (view === 'home' && dir === 'down' && !details.game) {
      switchTo('library');
      return true;
    }
    return false;
  }

  let view = $state<View>(prefs.startView);
  let settingsTab = $state<SettingsTab>('general');
  let query = $state('');
  let filter = $state<LibraryFilter>('all');
  let sort = $state<LibrarySort>('name');
  let install = $state<InstallFilter>('all');
  let searchEl = $state<HTMLInputElement>();
  let mainEl = $state<HTMLElement>();

  // Home hero: recently played games (top bar pill); fall back to installed games.
  const recentGames = $derived.by(() => {
    const played = library.filter((g) => g.lastPlayed).sort((a, b) => b.lastPlayed! - a.lastPlayed!);
    return (played.length ? played : games).slice(0, 6);
  });
  let heroId = $state<string>();
  const hero = $derived(recentGames.find((g) => g.id === heroId) ?? recentGames[0]);

  const titles: Record<Exclude<View, 'home'>, string> = {
    library: 'Library',
    activity: 'Activity',
    settings: 'Settings'
  };

  // Each view starts at the top; the search only applies to the library.
  $effect(() => {
    const v = view;
    untrack(() => {
      mainEl?.scrollTo({ top: 0 });
      if (v !== 'library') query = '';
    });
  });

  const shownCount = $derived(
    library.filter(
      (g) =>
        g.title.toLowerCase().includes(query.trim().toLowerCase()) &&
        matchesFilter(g, filter) &&
        matchesInstall(g, library.some((x) => !x.installed) ? install : 'all')
    ).length
  );

  // Home ↔ Library by scrolling: down on Home slides into the library, up at the very top slides back.
  let busy = false;
  let wheelSum = 0;
  let wheelIdle: ReturnType<typeof setTimeout> | undefined;
  let topSince = 0;
  function go(v: View, dir: -1 | 1) {
    if (busy || view === v) return;
    busy = true;
    nav.dir = dir;
    view = v;
    topSince = performance.now();
    setTimeout(() => {
      nav.dir = 0;
      busy = false;
      wheelSum = 0;
    }, slideMs() + 150);
  }
  function onWheel(e: WheelEvent) {
    if (busy || details.game || editor.open || e.defaultPrevented || e.ctrlKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
    const dy = e.deltaMode === 1 ? e.deltaY * 40 : e.deltaY;
    clearTimeout(wheelIdle);
    wheelIdle = setTimeout(() => (wheelSum = 0), 250);
    if (view === 'home' && dy > 0) {
      wheelSum += dy;
      if (wheelSum >= 60) go('library', 1);
    } else if (view === 'library' && dy < 0 && !query && mainEl && mainEl.scrollTop <= 0) {
      // Only a fresh pull at the top, not the momentum of scrolling up the list.
      if (performance.now() - topSince < 400) return;
      wheelSum += dy;
      if (wheelSum <= -240) go('home', -1);
    } else wheelSum = 0;
  }
  function onMainScroll() {
    if (mainEl && mainEl.scrollTop > 0) topSince = Infinity;
    else if (topSince === Infinity) topSince = performance.now();
  }

  async function onKey(e: KeyboardEvent) {
    const typing = document.activeElement instanceof HTMLInputElement;
    if (details.game || editor.open) return;
    if (view === 'home' && !typing && (e.key === 'ArrowDown' || e.key === 'PageDown')) {
      e.preventDefault();
      go('library', 1);
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      view = 'library';
      await tick();
      searchEl?.focus();
      searchEl?.select();
    } else if (e.key === 'Escape' && document.activeElement === searchEl) {
      query = '';
      searchEl?.blur();
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="app">
  {#if view !== 'home'}<div class="shade" aria-hidden="true"></div>{/if}

  <TopBar
    recent={view === 'home' ? recentGames : []}
    selected={hero?.id}
    onSelect={(g) => (heroId = g.id)}
    {refreshing}
    onRefresh={refresh}
    name={accountName}
    status="Offline"
    onSettings={() => (view = 'settings')}
  />
  <Sidebar bind:active={view} {refreshing} onRefresh={refresh} />

  <main class="scroll" class:home={view === 'home'} bind:this={mainEl} onwheel={onWheel} onscroll={onMainScroll}>
    {#if ready}
      <div class="stack">
      {#key view}
        <div class="view" in:viewIn={{ home: view === 'home' }} out:viewOut>
          {#if view === 'home'}
            <HomeView game={hero} {loading} {error} onLibrary={() => go('library', 1)} />
          {:else}
            <header class="head">
              <div>
                <h1>{titles[view]}</h1>
                <p class="sub">
                  {#if loading}Scanning installed games…
                  {:else if view === 'library' && shownCount !== library.length}{shownCount} of {library.length} games
                  {:else if view === 'library' && library.length > games.length}{games.length} installed · {library.length} in library
                  {:else if view === 'activity'}When and how long you played
                  {:else if view === 'settings'}Preferences, Steam, hardware and stats
                  {:else}{games.length} games installed{/if}
                </p>
              </div>
              {#if view === 'library'}
                <div class="tools">
                <label class="search">
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7" /><path d="M20 20l-3.5-3.5" /></svg>
                  <input bind:this={searchEl} type="search" aria-label="Search games" placeholder="Search games" bind:value={query} />
                  <kbd>Ctrl K</kbd>
                </label>
                <button class="add" onclick={() => openEditor()} title="Add a game from an .exe">
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14" /></svg>
                  Add game
                </button>
                </div>
              {/if}
            </header>

            {#if view === 'library'}
              <LibraryView
                games={library}
                {query}
                {loading}
                {error}
                partial={ownedSource === 'local'}
                onSettings={() => (view = 'settings')}
                bind:filter
                bind:sort
                bind:install
              />
            {:else if view === 'activity'}
              <ActivityView
                {library}
                {sessions}
                {tracking}
                onSettings={() => {
                  settingsTab = 'general';
                  view = 'settings';
                }}
              />
            {:else}
              <SettingsPage
                bind:tab={settingsTab}
                {games}
                {loading}
                onSteamChange={() => {
                  reloadOwned();
                  loadAccount().catch(() => {});
                }}
                onTrackingChange={(on) => {
                  tracking = on;
                  reloadSessions();
                }}
                ownedCount={owned.length}
                {ownedSource}
                {ownedError}
              />
            {/if}
          {/if}
        </div>
      {/key}
      </div>
    {/if}
  </main>

  {#if details.game}
    <GameDetails game={details.game} {sessions} onClose={closeDetails} />
  {/if}
  <PadHints />
  {#if editor.open}
    <GameEditor edit={editor.edit} onClose={closeEditor} onSaved={onEditorSaved} />
  {/if}
</div>

<style>
  .app {
    position: relative;
    height: 100vh;
    overflow: hidden;
  }

  main {
    position: relative;
    z-index: 1;
    height: 100%;
    overflow-y: auto;
    padding: calc(var(--topbar-h) + var(--space-3)) var(--space-6) var(--space-8) calc(var(--content-left) + var(--space-3));
    box-sizing: border-box;
  }
  /* Home: the hero fills the window, content sits left-center. */
  main.home {
    overflow: hidden;
    padding: var(--topbar-h) var(--space-6) 0 calc(var(--content-left) + var(--space-5));
  }
  /* Old and new view share one cell, so they can overlap while sliding. */
  .stack {
    display: grid;
    min-height: 100%;
  }
  main.home .stack {
    height: 100%;
  }
  .view {
    grid-area: 1 / 1;
    min-width: 0;
    min-height: 100%;
  }
  main.home .view {
    height: 100%;
  }
  /* Content scrolls under the floating top bar: fade it out there. */
  .shade {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: calc(var(--topbar-h) + var(--space-2));
    background: linear-gradient(180deg, var(--bg) 55%, transparent);
    z-index: 2;
    pointer-events: none;
  }

  .head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }
  h1 {
    margin: 0;
    font-size: 28px;
    font-weight: 700;
    letter-spacing: -0.03em;
    line-height: 1.1;
  }
  .sub {
    margin: var(--space-1) 0 0;
    font-size: 13px;
    color: var(--text-2);
  }

  .search {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    width: 360px;
    max-width: 50%;
    height: 40px;
    padding: 0 var(--space-1) 0 var(--space-2);
    box-sizing: border-box;
    border-radius: var(--radius-button);
    border: 1px solid var(--border);
    background: var(--surface-1);
    color: var(--text-3);
    cursor: text;
    transition:
      border-color var(--dur-fast) var(--ease),
      box-shadow var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .search:hover {
    border-color: var(--border-strong);
  }
  .search:focus-within {
    background: var(--surface-2);
    border-color: var(--border-strong);
    box-shadow: 0 0 0 2px var(--focus);
    color: var(--text-2);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: none;
    background: none;
    font-size: 14px;
    color: var(--text);
  }
  .search input::placeholder {
    color: var(--text-3);
  }
  .search input::-webkit-search-cancel-button {
    display: none;
  }
  kbd {
    font: inherit;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-3);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 2px 6px;
  }


  .add {
    flex: none;
    height: 40px;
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
    transition: background var(--dur-fast) var(--ease);
  }
  .add:hover {
    background: var(--active);
  }
  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    flex: 0 1 480px;
    min-width: 0;
  }
  .tools .search {
    flex: 1;
    max-width: none;
    width: auto;
  }
</style>
