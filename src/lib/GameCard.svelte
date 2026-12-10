<script lang="ts">
  // Poster (or wide header) with title and one meta line below. Fills its parent's width.
  import Cover from './Cover.svelte';
  import { coverUrl, wideUrl, type Game } from './games';

  let { game, meta, wide = false }: { game: Game; meta: string; wide?: boolean } = $props();
</script>

<button class="card" class:wide title={game.title}>
  <div class="poster">
    <Cover src={wide ? wideUrl(game) : coverUrl(game)} title={game.title} />
    <span class="play" aria-hidden="true">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg>
    </span>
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
