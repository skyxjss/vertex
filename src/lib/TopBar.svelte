<script lang="ts">
  import { fade } from 'svelte/transition';
  import Profile from './Profile.svelte';
  import { iconUrl, type Game } from './games';
  import { minimizeWindow, closeWindow } from './window';
  import { dur, ease } from './motion';

  // Floating custom titlebar (decorations: false). The bar itself is the drag region.
  let {
    recent = [],
    selected,
    onSelect,
    refreshing,
    onRefresh,
    name,
    status,
    onSettings
  }: {
    recent?: Game[];
    selected?: string;
    onSelect: (g: Game) => void;
    refreshing: boolean;
    onRefresh: () => void;
    name: string;
    status: string;
    onSettings: () => void;
  } = $props();

  let iconFailed = $state<Record<string, boolean>>({});
</script>

<header class="topbar" data-tauri-drag-region>
  <div class="logo" aria-label="Vertex" data-tauri-drag-region>
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5l8 14 8-14" /></svg>
  </div>

  <div class="right">
    {#if recent.length}
      <div class="pill recent" role="group" aria-label="Recently played" transition:fade={{ duration: dur.base(), easing: ease }}>
        {#each recent as g (g.id)}
          <button class="game" class:on={selected === g.id} aria-label={g.title} aria-pressed={selected === g.id} onclick={() => onSelect(g)}>
            {#if !iconFailed[g.id]}
              <img src={iconUrl(g)} alt="" draggable="false" onerror={() => (iconFailed[g.id] = true)} />
            {:else}
              <span>{g.title.charAt(0)}</span>
            {/if}
            <span class="tip" role="tooltip">{g.title}</span>
          </button>
        {/each}
      </div>
    {/if}

    <button class="pill round" aria-label="Refresh library" disabled={refreshing} class:spinning={refreshing} onclick={onRefresh}>
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 11a8 8 0 0 0-14.6-4.5L4 8M4 4v4h4M4 13a8 8 0 0 0 14.6 4.5L20 16M20 20v-4h-4" /></svg>
    </button>

    <Profile {name} {status} {onSettings} />

    <div class="window">
      <button aria-label="Minimize" onclick={minimizeWindow}>
        <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M2 6h8" /></svg>
      </button>
      <button class="close" aria-label="Close" onclick={closeWindow}>
        <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" /></svg>
      </button>
    </div>
  </div>
</header>

<style>
  .topbar {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: var(--topbar-h);
    padding: 0 var(--space-2) 0 var(--space-3);
    display: flex;
    align-items: center;
    justify-content: space-between;
    z-index: 30;
    user-select: none;
  }

  .logo {
    width: 32px;
    height: 32px;
    margin-left: 6px;
    border-radius: var(--radius-pill);
    background: var(--primary);
    color: var(--on-primary);
    display: grid;
    place-items: center;
  }

  .right {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  .pill {
    height: 40px;
    border-radius: var(--radius-pill);
    border: 1px solid rgb(255 255 255 / 0.08);
    background: var(--glass);
    backdrop-filter: var(--blur);
    -webkit-backdrop-filter: var(--blur);
    box-sizing: border-box;
  }
  .round {
    width: 40px;
    display: grid;
    place-items: center;
    color: var(--text-2);
    cursor: pointer;
    transition:
      color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .round:hover {
    color: var(--text);
    background: var(--glass-light);
  }
  .round:disabled {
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

  .recent {
    display: flex;
    align-items: center;
    gap: var(--space-half);
    padding: 0 var(--space-half);
  }
  .game {
    position: relative;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-pill);
    background: var(--surface-2);
    cursor: pointer;
    opacity: 0.55;
    box-shadow: 0 0 0 0 transparent;
    transition:
      opacity var(--dur-base) var(--ease),
      box-shadow var(--dur-base) var(--ease),
      transform var(--dur-base) var(--ease);
  }
  .game img {
    width: 100%;
    height: 100%;
    border-radius: var(--radius-pill);
    object-fit: cover;
    object-position: center 20%;
    display: block;
  }
  .game span:not(.tip) {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
  }
  .game:hover {
    opacity: 0.9;
    transform: scale(1.06);
  }
  .game.on {
    opacity: 1;
    box-shadow: 0 0 0 2px var(--primary);
  }

  .tip {
    position: absolute;
    top: calc(100% + var(--space-1));
    left: 50%;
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
    transform: translate(-50%, calc(-1 * var(--space-half)));
    transition:
      opacity var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .game:hover .tip,
  .game:focus-visible .tip {
    opacity: 1;
    transform: translate(-50%, 0);
    transition-delay: 200ms;
  }

  .window {
    display: flex;
    margin-left: var(--space-1);
  }
  .window button {
    width: 36px;
    height: 32px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
    transition:
      color var(--dur-fast) var(--ease),
      background var(--dur-fast) var(--ease);
  }
  .window button:hover {
    color: var(--text);
    background: var(--glass-light);
  }
  .window .close:hover {
    background: var(--primary);
    color: var(--on-primary);
  }
</style>
