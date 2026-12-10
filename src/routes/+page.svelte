<script lang="ts">
  import Row from '$lib/Row.svelte';
  import { scanGames, type Game } from '$lib/games';

  let games = $state<Game[]>([]);
  let loading = $state(true);
  let error = $state('');
  scanGames()
    .then((g) => (games = g))
    .catch((e) => (error = String(e)))
    .finally(() => (loading = false));

  let query = $state('');
  const filtered = $derived(
    games.filter((g) => g.title.toLowerCase().includes(query.trim().toLowerCase()))
  );
  const lastPlayed = $derived(
    filtered.filter((g) => g.lastPlayed).sort((a, b) => b.lastPlayed! - a.lastPlayed!).slice(0, 10)
  );
  const steam = $derived(filtered.filter((g) => g.store === 'steam'));
  const epic = $derived(filtered.filter((g) => g.store === 'epic'));
  const nav = ['⌂', '▦', '⚙'];
</script>

<div class="app">
  <aside>
    <div class="logo">V</div>
    {#each nav as icon, i}
      <button class:active={i === 0}>{icon}</button>
    {/each}
  </aside>
  <main>
    <div class="top">
      <input type="search" placeholder="Search games" bind:value={query} />
    </div>
    <Row title="Last Played" games={lastPlayed} />
    <Row title="Steam" games={steam} />
    <Row title="Epic Games" games={epic} />
    {#if loading}<p class="empty">Suche installierte Spiele …</p>
    {:else if error}<p class="empty">Scan fehlgeschlagen: {error}</p>
    {:else if !filtered.length}<p class="empty">Keine Spiele gefunden.</p>{/if}
  </main>
</div>

<style>
  :global(:root) { --bg: #0a1819; --panel: #102426; --text: #f2f2f7; --muted: #7fa3a0; --accent: #14b8a6; }
  :global(body) { margin: 0; background: var(--bg); color: var(--text); font-family: system-ui, 'Segoe UI', sans-serif; }
  .app { display: flex; height: 100vh; }
  aside { width: 76px; background: var(--panel); display: flex; flex-direction: column; align-items: center; gap: 14px; padding-top: 18px; border-right: 1px solid #ffffff10; }
  .logo { width: 44px; height: 44px; border-radius: 12px; background: var(--accent); display: grid; place-items: center; font-weight: 800; font-size: 22px; margin-bottom: 14px; }
  aside button { width: 44px; height: 44px; border-radius: 12px; border: 0; background: none; color: var(--muted); font-size: 22px; cursor: pointer; }
  aside button:hover { color: var(--text); background: #ffffff10; }
  aside button.active { color: var(--accent); }
  main { flex: 1; overflow-y: auto; padding: 20px 40px; }
  .top { display: flex; justify-content: center; margin-bottom: 30px; }
  input { width: 420px; max-width: 100%; padding: 12px 22px; border-radius: 999px; border: 0; background: #ffffff12; color: var(--text); font-size: 15px; outline: none; }
  input:focus { box-shadow: 0 0 0 2px var(--accent); }
  .empty { color: var(--muted); text-align: center; }
</style>
