<script lang="ts">
  import { fly } from 'svelte/transition';
  import { dur, ease } from './motion';

  // Name kommt vom Steam-Konto; der Status ist ein Platzhalter, bis Vertex Online-Status kennt.
  let { name = 'Player', status = 'Offline', onSettings }: { name?: string; status?: string; onSettings?: () => void } = $props();

  let open = $state(false);
  let root = $state<HTMLDivElement>();

  const items: [string, string, () => void][] = [
    ['Account & settings', 'M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M14 4v4M8 10v4M16 16v4', () => onSettings?.()]
  ];

  function onWindowClick(e: MouseEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }
  function onWindowKey(e: KeyboardEvent) {
    if (open && e.key === 'Escape') open = false;
  }
</script>

<svelte:window onclick={onWindowClick} onkeydown={onWindowKey} />

<div class="profile" bind:this={root}>
  <button class="trigger" class:open aria-haspopup="menu" aria-expanded={open} onclick={() => (open = !open)}>
    <span class="avatar" aria-hidden="true">{name.charAt(0).toUpperCase()}</span>
    <span class="text">
      <span class="name">{name}</span>
      <span class="status">{status}</span>
    </span>
    <svg class="chev" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6" /></svg>
  </button>

  {#if open}
    <div class="menu" role="menu" transition:fly={{ y: -4, duration: dur.base(), easing: ease }}>
      <div class="who">
        <span class="avatar lg" aria-hidden="true">{name.charAt(0).toUpperCase()}</span>
        <div>
          <div class="who-name">{name}</div>
          <div class="who-status">{status}</div>
        </div>
      </div>
      {#each items as [label, d, action]}
        <button
          class="item"
          role="menuitem"
          onclick={() => {
            open = false;
            action();
          }}
        >
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path {d} /></svg>
          {label}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .profile {
    position: relative;
  }

  .trigger {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    height: 40px;
    padding: 0 var(--space-1) 0 var(--space-half);
    box-sizing: border-box;
    border: 1px solid rgb(255 255 255 / 0.08);
    border-radius: var(--radius-pill);
    background: var(--glass);
    backdrop-filter: var(--blur);
    -webkit-backdrop-filter: var(--blur);
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease);
  }
  .trigger:hover {
    background: var(--glass-light);
  }
  .trigger.open {
    background: var(--glass-light);
    border-color: var(--border-strong);
  }
  .text {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    line-height: 1.15;
    padding-right: var(--space-half);
  }
  .status {
    font-size: 11px;
    color: var(--text-2);
  }

  .avatar {
    width: 32px;
    height: 32px;
    border-radius: var(--radius-pill);
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    box-sizing: border-box;
    display: grid;
    place-items: center;
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
  }
  .avatar.lg {
    width: 40px;
    height: 40px;
    font-size: 15px;
  }
  .name {
    font-size: 13px;
    font-weight: 500;
  }
  .chev {
    color: var(--text-3);
    transition: transform var(--dur-base) var(--ease);
  }
  .open .chev {
    transform: rotate(180deg);
  }

  .menu {
    position: absolute;
    right: 0;
    top: calc(100% + var(--space-1));
    width: 224px;
    padding: var(--space-half);
    border-radius: var(--radius-card);
    border: 1px solid var(--border);
    background: var(--surface-1);
    box-shadow: 0 16px 32px -12px rgb(0 0 0 / 0.9);
    z-index: 10;
  }
  .who {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1);
    margin-bottom: var(--space-half);
    border-bottom: 1px solid var(--border);
  }
  .who-name {
    font-size: 14px;
    font-weight: 600;
  }
  .who-status {
    font-size: 12px;
    color: var(--text-2);
  }
  .item {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    width: 100%;
    height: 32px;
    padding: 0 var(--space-1);
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-2);
    font-size: 13px;
    text-align: left;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease),
      color var(--dur-fast) var(--ease);
  }
  .item:hover {
    background: var(--hover);
    color: var(--text);
  }
</style>
