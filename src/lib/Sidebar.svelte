<script lang="ts" module>
  export type View = 'home' | 'library' | 'activity' | 'settings';
</script>

<script lang="ts">
  // Floating nav rail: a slim glass pill, vertically centered on the left edge.
  let {
    active = $bindable('home'),
    refreshing = false,
    onRefresh
  }: { active?: View; refreshing?: boolean; onRefresh: () => void } = $props();

  const items: [View, string, string][] = [
    ['home', 'Home', 'M3 11l9-8 9 8M5 10v10h5v-6h4v6h5V10'],
    ['library', 'Library', 'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z'],
    ['activity', 'Activity', 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2'],
    ['settings', 'Settings', 'M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M14 4v4M8 10v4M16 16v4']
  ];
  const index = $derived(items.findIndex(([id]) => id === active));
</script>

<nav class="rail-wrap" aria-label="Main">
  <div class="rail" style:--i={index}>
    <span class="indicator" aria-hidden="true"></span>
    {#each items as [id, label, d]}
      <button class="item" class:active={active === id} aria-label={label} aria-current={active === id ? 'page' : undefined} onclick={() => (active = id)}>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path {d} /></svg>
        <span class="tip" role="tooltip">{label}</span>
      </button>
    {/each}
  </div>

  <div class="rail">
    <button class="item" class:spinning={refreshing} aria-label="Refresh library" disabled={refreshing} onclick={onRefresh}>
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 11a8 8 0 0 0-14.6-4.5L4 8M4 4v4h4M4 13a8 8 0 0 0 14.6 4.5L20 16M20 20v-4h-4" /></svg>
      <span class="tip" role="tooltip">{refreshing ? 'Refreshing…' : 'Refresh library'}</span>
    </button>
  </div>
</nav>

<style>
  .rail-wrap {
    --item: 36px;
    --gap: var(--space-half);
    position: fixed;
    left: var(--space-3);
    top: 50%;
    transform: translateY(-50%);
    z-index: 20;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
  }

  .rail {
    position: relative;
    padding: var(--space-half);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--gap);
    border-radius: var(--radius-pill);
    border: 1px solid rgb(255 255 255 / 0.08);
    background: var(--glass);
    backdrop-filter: var(--blur);
    -webkit-backdrop-filter: var(--blur);
  }

  /* White circle behind the active icon; springs to the next item. */
  .indicator {
    position: absolute;
    top: var(--space-half);
    left: 50%;
    width: var(--item);
    height: var(--item);
    margin-left: calc(var(--item) / -2);
    border-radius: var(--radius-pill);
    background: var(--primary);
    transform: translateY(calc(var(--i) * (var(--item) + var(--gap))));
    transition: transform var(--dur-spring) var(--ease-spring);
  }

  .item {
    position: relative;
    width: var(--item);
    height: var(--item);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
    transition:
      color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .item:hover {
    color: var(--text);
    background: var(--glass-light);
  }
  .item.active,
  .item.active:hover {
    color: var(--on-primary);
    background: transparent;
  }
  .item:disabled {
    cursor: default;
  }
  .spinning svg {
    animation: spin 0.9s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .tip {
    position: absolute;
    left: calc(100% + var(--space-2));
    top: 50%;
    padding: var(--space-half) var(--space-1);
    border-radius: 6px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
    pointer-events: none;
    opacity: 0;
    transform: translate(calc(-1 * var(--space-half)), -50%);
    transition:
      opacity var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .item:hover .tip,
  .item:focus-visible .tip {
    opacity: 1;
    transform: translate(0, -50%);
    transition-delay: 200ms;
  }
</style>
