<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { fade } from 'svelte/transition';
  import HomeView from '$lib/HomeView.svelte';
  import LibraryView from '$lib/LibraryView.svelte';
  import Sidebar, { type View } from '$lib/Sidebar.svelte';
  import SystemView from '$lib/SystemView.svelte';
  import SettingsView from '$lib/SettingsView.svelte';
  import Profile from '$lib/Profile.svelte';
  import { loadGames, loadOwned, mergeLibrary, matchesInstall, type Game, type InstallFilter, type LibrarySort, type Store } from '$lib/games';
  import { dur, ease } from '$lib/motion';

  // Installed games from the scanner; the Steam library (owned) is added in the library view.
  let games = $state<Game[]>([]);
  let loading = $state(true);
  let error = $state('');
  loadGames()
    .then((g) => (games = g))
    .catch((e) => (error = String(e)))
    .finally(() => (loading = false));

  let owned = $state<Game[]>([]);
  let ownedSource = $state<'api' | 'local'>('local');
  let ownedError = $state('');
  function reloadOwned() {
    ownedError = '';
    loadOwned()
      .then((o) => {
        owned = o.games;
        ownedSource = o.source;
      })
      .catch((e) => {
        owned = [];
        ownedError = String(e);
      });
  }
  reloadOwned();
  const library = $derived(mergeLibrary(games, owned));

  // Render after mount so the page-load entrance transitions play.
  let ready = $state(false);
  onMount(() => (ready = true));

  let query = $state('');
  let filter = $state<'all' | Store>('all');
  let sort = $state<LibrarySort>('name');
  let install = $state<InstallFilter>('all');
  let view = $state<View>('home');
  let searchEl = $state<HTMLInputElement>();
  let mainEl = $state<HTMLElement>();

  const titles: Record<View, [string, string?]> = {
    home: ['Home'],
    library: ['Library'],
    system: ['System', 'Hardware and game data'],
    downloads: ['Downloads', 'Coming soon'],
    settings: ['Settings']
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
        (filter === 'all' || g.store === filter) &&
        matchesInstall(g, library.some((x) => !x.installed) ? install : 'all')
    ).length
  );

  function openLibrary(by?: LibrarySort) {
    if (by) {
      sort = by;
      filter = 'all';
    }
    view = 'library';
  }

  function onKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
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
  <Sidebar bind:active={view} />

  <main class="scroll" bind:this={mainEl}>
    {#if ready}
      <header class="top" in:fade|global={{ duration: dur.slow(), easing: ease }}>
        <div>
          <h1>{titles[view][0]}</h1>
          <p class="sub">
            {#if titles[view][1]}{titles[view][1]}
            {:else if loading}Scanning installed games…
            {:else if view === 'library' && shownCount !== library.length}{shownCount} of {library.length} games
            {:else if view === 'library' && library.length > games.length}{games.length} installed · {library.length} in library
            {:else if view === 'settings'}Steam library and more
            {:else}{games.length} games installed{/if}
          </p>
        </div>
        <label class="search">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7" /><path d="M20 20l-3.5-3.5" /></svg>
          <input bind:this={searchEl} type="search" aria-label="Search games" placeholder="Search games" bind:value={query}
            oninput={() => {
              // Search lives in the library.
              if (view !== 'library') view = 'library';
            }}
          />
          <kbd>Ctrl K</kbd>
        </label>
        <div class="account">
          <Profile />
        </div>
      </header>

      {#key view}
        <div class="view" in:fade={{ duration: dur.base(), easing: ease }}>
          {#if view === 'home'}
            <HomeView {games} {loading} {error} onAll={openLibrary} />
          {:else if view === 'library'}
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
          {:else if view === 'system'}
            <SystemView {games} {loading} />
          {:else if view === 'settings'}
            <SettingsView onSteamChange={reloadOwned} ownedCount={owned.length} {ownedSource} {ownedError} />
          {:else}
            <p class="empty">{titles[view][0]} gibt es noch nicht.</p>
          {/if}
        </div>
      {/key}
    {/if}
  </main>
</div>

<style>
  .app {
    display: flex;
    height: 100vh;
    overflow: hidden;
  }

  main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: var(--space-5) var(--space-6) var(--space-8);
    box-sizing: border-box;
  }

  /* Header */
  /* Title | centered search | account */
  .top {
    display: grid;
    grid-template-columns: 1fr minmax(0, 440px) 1fr;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }
  .account {
    justify-self: end;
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
    width: 100%;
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

  .empty {
    margin-top: var(--space-8);
    text-align: center;
    font-size: 14px;
    color: var(--text-2);
  }
</style>
