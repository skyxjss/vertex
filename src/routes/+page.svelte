<script lang="ts">
  import { onMount } from 'svelte';
  import { fade, fly } from 'svelte/transition';
  import Row from '$lib/Row.svelte';
  import Cover from '$lib/Cover.svelte';
  import Chips from '$lib/Chips.svelte';
  import Sidebar, { type View } from '$lib/Sidebar.svelte';
  import SystemView from '$lib/SystemView.svelte';
  import Profile from '$lib/Profile.svelte';
  import { loadGames, heroUrl, storeName, ago, formatPlaytime, type Game, type Store } from '$lib/games';
  import { dur, ease, rise, stagger } from '$lib/motion';

  let games = $state<Game[]>([]);
  let loading = $state(true);
  let error = $state('');
  loadGames()
    .then((g) => (games = g))
    .catch((e) => (error = String(e)))
    .finally(() => (loading = false));

  // Render after mount so the page-load entrance transitions play.
  let ready = $state(false);
  onMount(() => (ready = true));

  let query = $state('');
  let filter = $state<'all' | Store>('all');
  let view = $state<View>('home');
  let searchEl = $state<HTMLInputElement>();
  let mainEl = $state<HTMLElement>();
  const isLibrary = $derived(view === 'home' || view === 'library');

  const titles: Record<View, [string, string?]> = {
    home: ['Home'],
    library: ['Library'],
    system: ['System', 'Hardware and game data'],
    downloads: ['Downloads', 'Coming soon'],
    settings: ['Settings', 'Coming soon']
  };

  // Each view starts at the top.
  $effect(() => {
    view;
    mainEl?.scrollTo({ top: 0 });
  });



  const visible = $derived(
    games.filter(
      (g) => g.title.toLowerCase().includes(query.trim().toLowerCase()) && (filter === 'all' || g.store === filter)
    )
  );
  const recent = $derived(
    visible.filter((g) => g.lastPlayed).sort((a, b) => b.lastPlayed! - a.lastPlayed!).slice(0, 8)
  );
  const hero = $derived(query ? undefined : recent[0]);
  const steam = $derived(visible.filter((g) => g.store === 'steam'));
  const epic = $derived(visible.filter((g) => g.store === 'epic'));

  const chips: ['all' | Store, string][] = [
    ['all', 'All games'],
    ['steam', 'Steam'],
    ['epic', 'Epic Games']
  ];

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
            {:else}{games.length} games installed{/if}
          </p>
        </div>
        <label class="search">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7" /><path d="M20 20l-3.5-3.5" /></svg>
          <input bind:this={searchEl} type="search" aria-label="Search games" placeholder="Search games" bind:value={query}
            oninput={() => {
              // Searching from another view jumps back to the games.
              if (!isLibrary) view = 'home';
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
          {#if isLibrary}
            {#if hero}
              {#key hero.id}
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
              {/key}
            {/if}

            <div class="filters" in:fly|global={rise(stagger(2))}>
              <Chips options={chips} bind:value={filter} />
            </div>

            <Row title="Last Played" games={recent} wide order={1} />
            <Row title="Steam" games={steam} order={2} />
            <Row title="Epic Games" games={epic} order={3} />

            {#if error}
              <p class="empty" in:fade={{ duration: dur.base() }}>Scan fehlgeschlagen: {error}</p>
            {:else if !loading && !visible.length}
              <p class="empty" in:fade={{ duration: dur.base() }}>
                {query ? `No games match “${query.trim()}”.` : 'Keine Spiele gefunden.'}
              </p>
            {/if}
          {:else if view === 'system'}
            <SystemView {games} {loading} />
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

  .filters {
    margin-bottom: var(--space-4);
  }

  .empty {
    margin-top: var(--space-8);
    text-align: center;
    font-size: 14px;
    color: var(--text-2);
  }
</style>
