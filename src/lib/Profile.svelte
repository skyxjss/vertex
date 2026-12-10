<script lang="ts">
  import { fly } from 'svelte/transition';
  import { dur, ease } from './motion';

  // Platzhalter bis es echte Accounts gibt.
  let { name = 'Player', status = 'Local account' }: { name?: string; status?: string } = $props();

  let open = $state(false);
  let root = $state<HTMLDivElement>();

  const items: [string, string][] = [
    ['Profile', 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 20a8 8 0 0 1 16 0'],
    ['Settings', 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM4 12h2M18 12h2M12 4v2M12 18v2M6.3 6.3l1.4 1.4M16.3 16.3l1.4 1.4M6.3 17.7l1.4-1.4M16.3 7.7l1.4-1.4'],
    ['Sign out', 'M15 4h4v16h-4M10 8l-4 4 4 4M6 12h10']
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
    <span class="name">{name}</span>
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
      {#each items as [label, d]}
        <button class="item" role="menuitem" onclick={() => (open = false)}>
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
    border: 1px solid transparent;
    border-radius: var(--radius-button);
    background: transparent;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease);
  }
  .trigger:hover {
    background: var(--hover);
  }
  .trigger.open {
    background: var(--active);
    border-color: var(--border-strong);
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
