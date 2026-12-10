<script lang="ts">
  // Poster (or wide header) with title and one meta line below. Fills its parent's width.
  // Click opens the info window; the round button on the poster plays or installs directly.
  import Cover from './Cover.svelte';
  import { coverUrl, wideUrl, launchGame, type Game } from './games';
  import { favorites } from './favorites.svelte';
  import { openDetails } from './details.svelte';

  let { game, meta, wide = false }: { game: Game; meta: string; wide?: boolean } = $props();
</script>

<div class="card" class:wide class:uninstalled={!game.installed} data-game-id={game.id}>
  <button class="open" aria-label="{game.title}: details" onclick={() => openDetails(game)}>
    <div class="poster">
      <Cover src={wide ? wideUrl(game) : coverUrl(game)} title={game.title} />
    </div>
    <div class="name">{game.title}</div>
    <div class="meta">{meta}</div>
  </button>

  <!-- Same box as the poster, so the buttons sit on its corners. -->
  <!-- Controller: X plays the focused card, so these buttons are skipped while navigating. -->
  <div class="overlay" data-pad-skip>
    {#if favorites.has(game.id)}
      <span class="fav" title="Favorite" aria-label="Favorite">
        <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor"><path d="M12 3.5l2.6 5.3 5.9.9-4.2 4.1 1 5.8L12 16.9l-5.3 2.8 1-5.8-4.2-4.1 5.9-.9z" /></svg>
      </span>
    {/if}
    {#if game.installed}
      <button class="play" aria-label="Play {game.title}" title="Play" onclick={() => launchGame(game)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg>
      </button>
    {:else}
      <button class="play install" aria-label="Install {game.title}" title="Install with Steam" onclick={() => launchGame(game)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11M7 10l5 5 5-5M5 20h14" /></svg>
        Install
      </button>
    {/if}
  </div>
</div>

<style>
  .card {
    position: relative;
  }
  .open {
    display: block;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    text-align: left;
    cursor: pointer;
    border-radius: var(--radius-card);
  }
  .open:focus-visible {
    outline: none;
  }
  .overlay {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    aspect-ratio: 2 / 3;
    pointer-events: none;
  }
  .wide .overlay {
    aspect-ratio: 460 / 215;
  }
  .overlay > * {
    pointer-events: auto;
  }
  .fav {
    position: absolute;
    top: var(--space-1);
    left: var(--space-1);
    width: 24px;
    height: 24px;
    border-radius: var(--radius-pill);
    background: var(--glass);
    backdrop-filter: var(--blur);
    -webkit-backdrop-filter: var(--blur);
    color: var(--text);
    display: grid;
    place-items: center;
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
  .open:focus-visible .poster {
    transform: scale(1.03);
    box-shadow: 0 0 0 2px var(--focus);
  }
  /* Controller: bigger lift and a solid ring, readable from the couch. */
  :global(html[data-input='pad']) .open:focus .poster {
    transform: scale(1.04);
    box-shadow:
      0 0 0 3px var(--text),
      var(--shadow-lift);
  }

  .play {
    position: absolute;
    border: 0;
    padding: 0;
    cursor: pointer;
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
  .play:hover {
    transform: scale(1.08) !important;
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
  .uninstalled:focus-within .poster :global(img.loaded) {
    filter: grayscale(0.4) brightness(0.8);
  }
  .uninstalled .name {
    color: var(--text-2);
  }
  .card:hover .play,
  .card:focus-within .play {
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
  :global(html[data-input='pad']) .open:focus {
    outline: none;
  }
</style>
