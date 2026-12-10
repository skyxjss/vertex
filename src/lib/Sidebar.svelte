<script lang="ts">
  let { active = $bindable(0) }: { active?: number } = $props();

  const items: [string, string][] = [
    ['Home', 'M3 11l9-8 9 8M5 10v10h5v-6h4v6h5V10'],
    ['Library', 'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z'],
    ['Downloads', 'M12 4v11M7 10l5 5 5-5M5 20h14'],
    ['Settings', 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM4 12h2M18 12h2M12 4v2M12 18v2M6.3 6.3l1.4 1.4M16.3 16.3l1.4 1.4M6.3 17.7l1.4-1.4M16.3 7.7l1.4-1.4']
  ];
</script>

<nav aria-label="Main">
  <div class="logo" aria-label="Vertex">
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5l8 14 8-14" /></svg>
  </div>

  <div class="items" style:--i={active}>
    <span class="indicator" aria-hidden="true"></span>
    {#each items as [label, d], i}
      <button class="item" class:active={active === i} aria-label={label} aria-current={active === i ? 'page' : undefined} onclick={() => (active = i)}>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path {d} /></svg>
        <span class="tip" role="tooltip">{label}</span>
      </button>
    {/each}
  </div>
</nav>

<style>
  nav {
    --item: 40px;
    --gap: var(--space-1);
    position: relative;
    width: 64px;
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: var(--space-3) 0;
    box-sizing: border-box;
    border-right: 1px solid var(--border);
    background: var(--bg);
    z-index: 2;
  }

  .logo {
    width: 32px;
    height: 32px;
    border-radius: var(--radius-button);
    background: var(--primary);
    color: var(--on-primary);
    display: grid;
    place-items: center;
    margin-bottom: var(--space-4);
  }

  .items {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--gap);
  }

  /* Slides to the active item: one item height plus one gap per step. */
  .indicator {
    position: absolute;
    top: 0;
    left: 0;
    width: var(--item);
    height: var(--item);
    box-sizing: border-box;
    border-radius: var(--radius-button);
    background: var(--active);
    border: 1px solid var(--border-strong);
    transform: translateY(calc(var(--i) * (var(--item) + var(--gap))));
    transition: transform var(--dur-slow) var(--ease);
  }

  .item {
    position: relative;
    width: var(--item);
    height: var(--item);
    border: 0;
    border-radius: var(--radius-button);
    background: transparent;
    color: var(--text-3);
    display: grid;
    place-items: center;
    cursor: pointer;
    transition:
      color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .item:hover {
    color: var(--text);
    background: var(--hover);
  }
  .item.active {
    color: var(--text);
    background: transparent;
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
