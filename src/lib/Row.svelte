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

  // Horizontal scrolling: arrow buttons at the edges, mouse drag, trackpad and Shift+wheel (native).
  let rowEl = $state<HTMLDivElement>();
  let canPrev = $state(false);
  let canNext = $state(false);
  function update() {
    if (!rowEl) return;
    canPrev = rowEl.scrollLeft > 4;
    canNext = rowEl.scrollLeft < rowEl.scrollWidth - rowEl.clientWidth - 4;
  }
  $effect(() => {
    games.length;
    if (!rowEl) return;
    update();
    const ro = new ResizeObserver(update);
    ro.observe(rowEl);
    return () => ro.disconnect();
  });
  /** Scroll by most of a visible page, so one card stays for orientation. */
  const page = (dir: 1 | -1) => rowEl?.scrollBy({ left: dir * rowEl.clientWidth * 0.8, behavior: 'smooth' });

  // Drag to scroll with the mouse; a drag does not count as a click on the card.
  let drag: { x: number; left: number; moved: boolean } | undefined;
  let suppressClick = false;
  function onDown(e: PointerEvent) {
    if (e.pointerType !== 'mouse' || e.button !== 0 || !rowEl) return;
    drag = { x: e.clientX, left: rowEl.scrollLeft, moved: false };
    suppressClick = false;
  }
  function onMove(e: PointerEvent) {
    if (!drag || !rowEl) return;
    const dx = e.clientX - drag.x;
    if (!drag.moved && Math.abs(dx) < 6) return;
    drag.moved = true;
    rowEl.classList.add('dragging');
    rowEl.scrollLeft = drag.left - dx;
  }
  function onUp() {
    if (drag?.moved) suppressClick = true;
    drag = undefined;
    rowEl?.classList.remove('dragging');
  }
  function onClickCapture(e: MouseEvent) {
    if (!suppressClick) return;
    suppressClick = false;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<svelte:window onpointermove={onMove} onpointerup={onUp} />

{#if games.length}
  <section in:fly|global={rise(rowDelay)}>
    <header>
      <h2>{title}<span class="count">{games.length}</span></h2>
      {#if onAll}<button class="all" onclick={onAll}>See all</button>{/if}
    </header>
    <div class="rail" class:fade-l={canPrev} class:fade-r={canNext}>
    <button data-pad-skip class="edge prev" class:show={canPrev} aria-label="Scroll {title} left" tabindex={canPrev ? 0 : -1} onclick={() => page(-1)}>
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 5l-7 7 7 7" /></svg>
    </button>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="row scroll" bind:this={rowEl} onscroll={update} onpointerdown={onDown} onclickcapture={onClickCapture} ondragstart={(e) => e.preventDefault()}>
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
    <button data-pad-skip class="edge next" class:show={canNext} aria-label="Scroll {title} right" tabindex={canNext ? 0 : -1} onclick={() => page(1)}>
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 5l7 7-7 7" /></svg>
    </button>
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
  .row:global(.dragging) {
    cursor: grabbing;
    user-select: none;
  }
  .row:global(.dragging) .item {
    pointer-events: none;
  }

  /* Soft edges where more cards are hidden. */
  .rail {
    position: relative;
    --fade-l: 0px;
    --fade-r: 0px;
  }
  .rail .row {
    mask-image: linear-gradient(90deg, transparent 0, #000 var(--fade-l), #000 calc(100% - var(--fade-r)), transparent 100%);
  }
  .rail.fade-l {
    --fade-l: 48px;
  }
  .rail.fade-r {
    --fade-r: 48px;
  }

  .edge {
    position: absolute;
    top: calc(50% - 24px);
    z-index: 2;
    width: 40px;
    height: 40px;
    border: 1px solid rgb(255 255 255 / 0.12);
    border-radius: var(--radius-pill);
    background: var(--glass);
    backdrop-filter: var(--blur);
    -webkit-backdrop-filter: var(--blur);
    color: var(--text);
    display: grid;
    place-items: center;
    cursor: pointer;
    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-base) var(--ease),
      background var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .edge.prev {
    left: calc(-1 * var(--space-2));
  }
  .edge.next {
    right: calc(-1 * var(--space-2));
  }
  .rail:hover .edge.show,
  .edge.show:focus-visible {
    opacity: 1;
    pointer-events: auto;
  }
  .edge:hover {
    background: var(--primary);
    color: var(--on-primary);
  }
  .edge:active {
    transform: scale(0.94);
  }

  .item {
    flex: none;
    width: 160px;
  }
  .item.wide {
    width: 288px;
  }
</style>
