<script lang="ts">
  // Square or round game icon: Steam icon, else the cover cropped, else the first letter.
  import { iconUrl, type Game } from './games';

  let { game, size = 32, round = false }: { game: Game; size?: number; round?: boolean } = $props();
  let failed = $state(false);
  const src = $derived(iconUrl(game));
  $effect(() => {
    src;
    failed = false;
  });
</script>

<span class="icon" class:round style:width="{size}px" style:height="{size}px" style:font-size="{Math.round(size * 0.4)}px">
  {#if src && !failed}
    <img {src} alt="" draggable="false" loading="lazy" onerror={() => (failed = true)} />
  {:else}
    {game.title.trim().charAt(0).toUpperCase()}
  {/if}
</span>

<style>
  .icon {
    flex: none;
    display: grid;
    place-items: center;
    overflow: hidden;
    border-radius: 8px;
    background: var(--surface-2);
    color: var(--text-3);
    font-weight: 600;
  }
  .round {
    border-radius: var(--radius-pill);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 20%;
    display: block;
  }
</style>
