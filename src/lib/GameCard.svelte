<script lang="ts">
  // Poster (or wide header) with title and one meta line below. Fills its parent's width.
  import Cover from './Cover.svelte';
  import { coverUrl, wideUrl, installGame, type Game } from './games';

  let { game, meta, wide = false }: { game: Game; meta: string; wide?: boolean } = $props();
</script>

<button
  class="card"
  class:wide
  class:uninstalled={!game.installed}
  title={game.installed ? game.title : `${game.title} – install with Steam`}
  onclick={() => !game.installed && installGame(game)}
>
  <div class="poster">
    <Cover src={wide ? wideUrl(game) : coverUrl(game)} title={game.title} />
    {#if game.installed}
      <span class="play" aria-hidden="true">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg>
      </span>
    {:else}
      <span class="play install" aria-hidden="true">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11M7 10l5 5 5-5M5 20h14" /></svg>
        Install
      </span>
    {/if}
  </div>
  <div class="name">{game.title}</div>
  <div class="meta">{meta}</div>
</button>

<style>
  .card {
    display: block;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    text-align: left;
    cursor: pointer;
    border-radius: var(--radius-card);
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
  .play:not(.install) svg {
    margin-left: 2px;
  }
  .play.install {
    width: auto;
    padding: 0 var(--space-1) 0 10px;
    gap: 6px;
    display: inline-flex;
    align-items: center;
    font-size: 12px;
    font-weight: 600;
  }

  /* Not installed: the cover drops its color until hovered. */
  .uninstalled .poster :global(img) {
    filter: grayscale(1) brightness(0.55);
  }
  .uninstalled:hover .poster :global(img.loaded),
  .uninstalled:focus-visible .poster :global(img.loaded) {
    filter: grayscale(0.4) brightness(0.8);
  }
  .uninstalled .name {
    color: var(--text-2);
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
