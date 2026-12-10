<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import { flip } from 'svelte/animate';
  import Chips from './Chips.svelte';
  import GameCard from './GameCard.svelte';
  import Row from './Row.svelte';
  import { sortGames, matchesInstall, matchesFilter, playedAgo, storeName, ago, formatPlaytime, formatBytes, type Game, type LibrarySort, type InstallFilter, type LibraryFilter } from './games';
  import { favorites } from './favorites.svelte';
  import { dur, ease, rise, stagger } from './motion';

  // Every game as a grid: search, store filter and sorting.
  let {
    games,
    query,
    loading,
    error,
    filter = $bindable(),
    sort = $bindable(),
    install = $bindable(),
    partial,
    onSettings
  }: {
    games: Game[];
    query: string;
    loading: boolean;
    error: string;
    filter: LibraryFilter;
    sort: LibrarySort;
    install: InstallFilter;
    /** Not-installed games come from local Steam files only, so the list is incomplete. */
    partial: boolean;
    onSettings: () => void;
  } = $props();

  // The install filter only matters once the Steam library adds games that are not installed.
  const hasUninstalled = $derived(games.some((g) => !g.installed));
  const installs: [InstallFilter, string][] = [
    ['installed', 'Installed'],
    ['all', 'All'],
    ['uninstalled', 'Not installed']
  ];

  // "Other" (own .exe games) only once there is one.
  const filters = $derived<[LibraryFilter, string][]>([
    ['all', 'All'],
    ['favorites', 'Favorites'],
    ['steam', 'Steam'],
    ['epic', 'Epic Games'],
    ...(games.some((g) => g.store === 'custom') ? [['custom', 'Other'] as [LibraryFilter, string]] : [])
  ]);
  const sorts: [LibrarySort, string][] = [
    ['name', 'Name'],
    ['recent', 'Recent'],
    ['playtime', 'Playtime'],
    ['size', 'Size']
  ];

  const shown = $derived(
    sortGames(
      games.filter(
        (g) =>
          g.title.toLowerCase().includes(query.trim().toLowerCase()) &&
          matchesFilter(g, filter) &&
          matchesInstall(g, hasUninstalled ? install : 'all')
      ),
      sort
    )
  );

  // Rows (moved here from Home) show while browsing; a search or filter goes straight to the grid.
  const browsing = $derived(!query.trim() && filter === 'all');
  const favoriteGames = $derived(sortGames(games.filter((g) => favorites.has(g.id)), 'name'));
  const recent = $derived(
    games
      .filter((g) => g.installed && g.lastPlayed)
      .sort((a, b) => b.lastPlayed! - a.lastPlayed!)
      .slice(0, 10)
  );
  const mostPlayed = $derived(
    games
      .filter((g) => g.playtimeMinutes)
      .sort((a, b) => b.playtimeMinutes! - a.playtimeMinutes!)
      .slice(0, 10)
  );
  function seeAll(by: LibrarySort) {
    sort = by;
    install = 'all';
  }

  // The meta line follows the sort, so the order is explained under each card.
  const meta = (g: Game) => {
    switch (sort) {
      case 'name':
        return g.installed ? storeName(g.store) : 'Not installed';
      case 'recent':
        return g.lastPlayed ? ago(g.lastPlayed) : storeName(g.store);
      case 'playtime':
        return g.playtimeMinutes ? `${formatPlaytime(g.playtimeMinutes)} played` : storeName(g.store);
      case 'size':
        return g.sizeBytes ? formatBytes(g.sizeBytes) : storeName(g.store);
      default:
        return storeName(g.store);
    }
  };
</script>

{#if browsing}
  <Row title="Favorites" games={favoriteGames} order={0} onAll={() => (filter = 'favorites')} meta={(g) => (g.installed ? storeName(g.store) : 'Not installed')} />
  <Row title="Last Played" games={recent} wide order={0} onAll={() => seeAll('recent')} meta={(g) => playedAgo(g.lastPlayed)} />
  <Row title="Most Played" games={mostPlayed} order={1} onAll={() => seeAll('playtime')} meta={(g) => `${formatPlaytime(g.playtimeMinutes)} played`} />
  <h2 class="all-title" in:fly|global={rise(stagger(6))}>All games</h2>
{/if}

<div class="toolbar" in:fly|global={rise(browsing ? stagger(7) : 0)}>
  <div class="group">
    <Chips options={filters} bind:value={filter} label="Filter by store" />
    {#if hasUninstalled}
      <Chips options={installs} bind:value={install} label="Filter by install state" />
    {/if}
  </div>
  <div class="sort">
    <span class="sort-label">Sort</span>
    <Chips options={sorts} bind:value={sort} label="Sort games" />
  </div>
</div>

{#if partial && hasUninstalled && install !== 'installed'}
  <p class="partial" in:fade={{ duration: dur.base(), easing: ease }}>
    Nicht installierte Spiele: nur die, die du in Steam schon gestartet oder angesehen hast.
    <button onclick={onSettings}>Komplette Bibliothek mit API-Key</button>
  </p>
{/if}

{#if error}
  <p class="empty" in:fade={{ duration: dur.base() }}>Scan fehlgeschlagen: {error}</p>
{:else if !loading && !shown.length}
  <p class="empty" in:fade={{ duration: dur.base() }}>
    {query.trim()
      ? `No games match “${query.trim()}”.`
      : filter === 'favorites'
        ? 'Noch keine Favoriten. Öffne ein Spiel und tippe auf „Favorite“.'
        : 'Keine Spiele gefunden.'}
  </p>
{:else}
  <div class="grid">
    {#each shown as g, i (g.id)}
      <div
        animate:flip={{ duration: dur.slow(), easing: ease }}
        in:fly|global={rise(stagger(i, stagger(2)))}
        out:fade={{ duration: dur.fast(), easing: ease }}
      >
        <GameCard game={g} meta={meta(g)} />
      </div>
    {/each}
  </div>
{/if}

<style>
  .all-title {
    margin: 0 0 var(--space-2);
    font-size: 15px;
    font-weight: 600;
    letter-spacing: var(--tracking-tight);
  }
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
  }
  .group {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .sort {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .sort-label {
    font-size: 12px;
    color: var(--text-3);
  }

  .grid {
    position: relative;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(152px, 1fr));
    gap: var(--space-4) var(--space-3);
    padding-bottom: var(--space-4);
  }

  .partial {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    margin: calc(-1 * var(--space-1)) 0 var(--space-3);
    font-size: 12px;
    color: var(--text-3);
  }
  .partial button {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-2);
    font-size: 12px;
    text-decoration: underline;
    text-decoration-color: var(--border-strong);
    text-underline-offset: 3px;
    cursor: pointer;
    transition: color var(--dur-fast) var(--ease);
  }
  .partial button:hover {
    color: var(--text);
  }

  .empty {
    margin-top: var(--space-8);
    text-align: center;
    font-size: 14px;
    color: var(--text-2);
  }
</style>
