<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import { flip } from 'svelte/animate';
  import Cover from './Cover.svelte';
  import { coverUrl, storeName, wideUrl, ago, type Game } from './games';
  import { dur, ease, rise, stagger } from './motion';

  let {
    title,
    games,
    wide = false,
    order = 0
  }: { title: string; games: Game[]; wide?: boolean; order?: number } = $props();

  const image = (g: Game) => (wide ? wideUrl(g) : coverUrl(g));
  const meta = (g: Game) => (wide && g.lastPlayed ? `${storeName(g.store)} · ${ago(g.lastPlayed)}` : storeName(g.store));
  // Rows enter one after another, cards stagger within their row.
  const rowDelay = $derived(stagger(order * 3));
</script>

{#if games.length}
  <section in:fly|global={rise(rowDelay)}>
    <header>
      <h2>{title}<span class="count">{games.length}</span></h2>
      <button class="all">See all</button>
    </header>
    <div class="row scroll">
      {#each games as g, i (g.id)}
        <button
          class="card"
          class:wide
          title={g.title}
          animate:flip={{ duration: dur.slow(), easing: ease }}
          in:fly|global={rise(stagger(i, rowDelay))}
          out:fade={{ duration: dur.fast(), easing: ease }}
        >
          <div class="poster">
            <Cover src={image(g)} title={g.title} />
            <span class="play" aria-hidden="true">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg>
            </span>
          </div>
          <div class="name">{g.title}</div>
          <div class="meta">{meta(g)}</div>
        </button>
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

  .card {
    flex: none;
    width: 160px;
    padding: 0;
    border: 0;
    background: none;
    text-align: left;
    cursor: pointer;
    border-radius: var(--radius-card);
  }
  .card.wide {
    width: 288px;
  }
  .card:focus-visible {
    outline: none;
  }

  .poster {
    position: relative;
    aspect-ratio: 2 / 3;
    border-radius: var(--radius-card);
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--border);
    transition:
      transform var(--dur-base) var(--ease),
      box-shadow var(--dur-base) var(--ease);
  }
  .wide .poster {
    aspect-ratio: 460 / 215;
  }
  .card:hover .poster {
    transform: scale(1.03);
    box-shadow: var(--shadow-lift);
  }
  .card:focus-visible .poster {
    transform: scale(1.03);
    box-shadow: 0 0 0 2px var(--focus);
  }

  .play {
    position: absolute;
    right: var(--space-1);
    bottom: var(--space-1);
    width: 32px;
    height: 32px;
    border-radius: var(--radius-pill);
    background: var(--primary);
    color: var(--on-primary);
    display: grid;
    place-items: center;
    opacity: 0;
    transform: translateY(var(--space-half));
    transition:
      opacity var(--dur-base) var(--ease),
      transform var(--dur-base) var(--ease);
  }
  .play svg {
    margin-left: 2px;
  }
  .card:hover .play,
  .card:focus-visible .play {
    opacity: 1;
    transform: none;
  }

  .name {
    margin-top: var(--space-1);
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .meta {
    margin-top: 2px;
    font-size: 12px;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
