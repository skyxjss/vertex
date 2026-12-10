<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import { flip } from 'svelte/animate';
  import GameCard from './GameCard.svelte';
  import { storeName, type Game } from './games';
  import { dur, ease, rise, stagger } from './motion';

  let {
    title,
    games,
    meta = (g) => storeName(g.store),
    wide = false,
    order = 0,
    onAll
  }: {
    title: string;
    games: Game[];
    meta?: (g: Game) => string;
    wide?: boolean;
    order?: number;
    onAll?: () => void;
  } = $props();

  // Rows enter one after another, cards stagger within their row.
  const rowDelay = $derived(stagger(order * 3));
</script>

{#if games.length}
  <section in:fly|global={rise(rowDelay)}>
    <header>
      <h2>{title}<span class="count">{games.length}</span></h2>
      {#if onAll}<button class="all" onclick={onAll}>See all</button>{/if}
    </header>
    <div class="row scroll">
      {#each games as g, i (g.id)}
        <div
          class="item"
          class:wide
          animate:flip={{ duration: dur.slow(), easing: ease }}
          in:fly|global={rise(stagger(i, rowDelay))}
          out:fade={{ duration: dur.fast(), easing: ease }}
        >
          <GameCard game={g} meta={meta(g)} {wide} />
        </div>
      {/each}
    </div>
  </section>
{/if}

<style>
  section {
    margin-bottom: var(--space-5);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    min-height: 32px;
    margin-bottom: var(--space-1);
  }
  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: var(--tracking-tight);
  }
  .count {
    margin-left: var(--space-1);
    color: var(--text-3);
    font-weight: 500;
  }
  .all {
    height: 32px;
    padding: 0 var(--space-1);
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
  .all:hover {
    color: var(--text);
    background: var(--hover);
  }

  .row {
    position: relative;
    display: flex;
    gap: var(--space-3);
    overflow-x: auto;
    /* Room for the hover scale and focus ring. */
    padding: var(--space-1) var(--space-half) var(--space-2);
    margin: 0 calc(-1 * var(--space-half));
  }
  .item {
    flex: none;
    width: 160px;
  }
  .item.wide {
    width: 288px;
  }
</style>
