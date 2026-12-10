<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import { flip } from 'svelte/animate';
  import Chips from './Chips.svelte';
  import GameCard from './GameCard.svelte';
  import { sortGames, storeName, ago, formatPlaytime, formatBytes, type Game, type LibrarySort, type Store } from './games';
  import { dur, ease, rise, stagger } from './motion';

  // Every game as a grid: search, store filter and sorting.
  let {
    games,
    query,
    loading,
    error,
    filter = $bindable(),
    sort = $bindable()
  }: {
    games: Game[];
    query: string;
    loading: boolean;
    error: string;
    filter: 'all' | Store;
    sort: LibrarySort;
  } = $props();

  const filters: ['all' | Store, string][] = [
    ['all', 'All'],
    ['steam', 'Steam'],
    ['epic', 'Epic Games']
  ];
  const sorts: [LibrarySort, string][] = [
    ['name', 'Name'],
    ['recent', 'Recent'],
    ['playtime', 'Playtime'],
    ['size', 'Size']
  ];

  const shown = $derived(
    sortGames(
      games.filter(
        (g) => g.title.toLowerCase().includes(query.trim().toLowerCase()) && (filter === 'all' || g.store === filter)
      ),
      sort
    )
  );

  // The meta line follows the sort, so the order is explained under each card.
  const meta = (g: Game) => {
    switch (sort) {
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

<div class="toolbar" in:fly|global={rise()}>
  <Chips options={filters} bind:value={filter} label="Filter by store" />
  <div class="sort">
    <span class="sort-label">Sort</span>
    <Chips options={sorts} bind:value={sort} label="Sort games" />
  </div>
</div>

{#if error}
  <p class="empty" in:fade={{ duration: dur.base() }}>Scan fehlgeschlagen: {error}</p>
{:else if !loading && !shown.length}
  <p class="empty" in:fade={{ duration: dur.base() }}>
    {query.trim() ? `No games match “${query.trim()}”.` : 'Keine Spiele gefunden.'}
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
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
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

  .empty {
    margin-top: var(--space-8);
    text-align: center;
    font-size: 14px;
    color: var(--text-2);
  }
</style>
