<script lang="ts">
  import { fly } from 'svelte/transition';
  import SystemView from './SystemView.svelte';
  import { iconUrl, playedAgo, formatPlaytime, storeName, launchGame, type Game } from './games';
  import { rise, stagger } from './motion';

  // Recent activity (also games that are not installed) and the game data of installed games.
  let { library, installed, loading }: { library: Game[]; installed: Game[]; loading: boolean } = $props();

  const recent = $derived(
    library
      .filter((g) => g.lastPlayed)
      .sort((a, b) => b.lastPlayed! - a.lastPlayed!)
      .slice(0, 12)
  );
  let iconFailed = $state<Record<string, boolean>>({});
</script>

{#if recent.length}
  <section class="recent" in:fly|global={rise()}>
    <h2>Recently played</h2>
    <ol>
      {#each recent as g, i (g.id)}
        <li in:fly|global={rise(stagger(i))}>
          <button onclick={() => launchGame(g)} title={g.installed ? `Play ${g.title}` : `Install ${g.title}`}>
            <span class="icon">
              {#if !iconFailed[g.id]}
                <img src={iconUrl(g)} alt="" onerror={() => (iconFailed[g.id] = true)} />
              {:else}
                {g.title.charAt(0)}
              {/if}
            </span>
            <span class="title">{g.title}</span>
            <span class="when">{playedAgo(g.lastPlayed)}</span>
            <span class="time">{formatPlaytime(g.playtimeMinutes)}</span>
            <span class="store">{g.installed ? storeName(g.store) : 'Not installed'}</span>
          </button>
        </li>
      {/each}
    </ol>
  </section>
{/if}

<SystemView show="games" games={installed} {loading} />

<style>
  .recent {
    margin-bottom: var(--space-5);
  }
  h2 {
    margin: 0 0 var(--space-2);
    font-size: 15px;
    font-weight: 600;
    letter-spacing: var(--tracking-tight);
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    overflow: hidden;
  }
  li + li {
    border-top: 1px solid var(--border);
  }
  button {
    width: 100%;
    display: grid;
    grid-template-columns: 32px minmax(0, 1fr) 160px 80px 110px;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border: 0;
    background: var(--bg);
    font-size: 13px;
    color: var(--text-2);
    text-align: left;
    cursor: pointer;
    font-variant-numeric: tabular-nums;
    transition: background var(--dur-fast) var(--ease);
  }
  button:hover {
    background: var(--surface-1);
  }
  .icon {
    width: 32px;
    height: 32px;
    border-radius: 8px;
    overflow: hidden;
    background: var(--surface-2);
    display: grid;
    place-items: center;
    font-weight: 600;
    color: var(--text-3);
  }
  .icon img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 20%;
  }
  .title {
    color: var(--text);
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .store {
    color: var(--text-3);
    text-align: right;
  }
</style>
