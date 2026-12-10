<script lang="ts">
  import Row from '$lib/Row.svelte';
  import Cover from '$lib/Cover.svelte';
  import { dummyGames, heroUrl, wideUrl, storeName, ago, type Store } from '$lib/games';

  let query = $state('');
  let filter = $state<'all' | Store>('all');
  let nav = $state(0);
  let searchEl: HTMLInputElement;

  const visible = $derived(
    dummyGames.filter(
      (g) => g.title.toLowerCase().includes(query.trim().toLowerCase()) && (filter === 'all' || g.store === filter)
    )
  );
  const recent = $derived(
    visible.filter((g) => g.lastPlayed).sort((a, b) => b.lastPlayed! - a.lastPlayed!).slice(0, 8)
  );
  const hero = $derived(query ? undefined : recent[0]);
  const steam = $derived(visible.filter((g) => g.store === 'steam'));
  const epic = $derived(visible.filter((g) => g.store === 'epic'));

  const navItems = [
    ['Home', 'M3 11l9-8 9 8M5 10v10h5v-6h4v6h5V10'],
    ['Library', 'M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z'],
    ['Downloads', 'M12 4v11M7 10l5 5 5-5M5 20h14'],
    ['Settings', 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM4 12h2M18 12h2M12 4v2M12 18v2M6.3 6.3l1.4 1.4M16.3 16.3l1.4 1.4M6.3 17.7l1.4-1.4M16.3 7.7l1.4-1.4']
  ];
  const chips: ['all' | Store, string][] = [['all', 'All games'], ['steam', 'Steam'], ['epic', 'Epic Games']];

  function onKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      searchEl?.focus();
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="app">
  <div class="glow" aria-hidden="true"></div>
  <nav>
    <div class="logo" aria-label="Vertex">
      <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#04201e" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5l8 14 8-14" /></svg>
    </div>
    {#each navItems as [label, d], i}
      <button class="nav" class:active={nav === i} aria-label={label} title={label} onclick={() => (nav = i)}>
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path {d} /></svg>
      </button>
    {/each}
    <div class="spacer"></div>
    <div class="avatar">L</div>
  </nav>

  <main class="scroll">
    <div class="top">
      <div class="greet">
        <div class="sub">Welcome back</div>
        <div class="title">Your Library</div>
      </div>
      <label class="search">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7" /><path d="M20 20l-3.5-3.5" /></svg>
        <input bind:this={searchEl} type="search" aria-label="Search games" placeholder="Search your games…" bind:value={query} />
        <kbd>Ctrl K</kbd>
      </label>
    </div>

    {#if hero}
      <section class="hero">
        <Cover src={heroUrl(hero)} title={hero.title} label={false} />
        <div class="shade"></div>
        <div class="hero-body">
          <div class="kicker"><span class="dot"></span>Jump back in</div>
          <h1>{hero.title}</h1>
          <div class="facts">
            <span>{storeName(hero.store)}</span><span>·</span><span>Last played {ago(hero.lastPlayed).toLowerCase()}</span>
            {#if hero.hours}<span>·</span><span>{hero.hours} h played</span>{/if}
          </div>
          <div class="actions">
            <button class="primary"><svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg>Play</button>
            <button class="ghost">Details</button>
          </div>
        </div>
      </section>
    {/if}

    <div class="chips">
      {#each chips as [id, label]}
        <button class="chip" class:on={filter === id} onclick={() => (filter = id)}>{label}</button>
      {/each}
    </div>

    {#if recent.length}
      <section class="recent">
        <h2>Last Played</h2>
        <div class="wide-row scroll">
          {#each recent as g (g.id)}
            <button class="wide" title={g.title}>
              <Cover src={wideUrl(g)} title={g.title} label={false} />
              <div class="wide-shade"></div>
              <div class="wide-text">
                <div class="wt">{g.title}</div>
                <div class="wm">{storeName(g.store)} · {ago(g.lastPlayed)}</div>
              </div>
            </button>
          {/each}
        </div>
      </section>
    {/if}

    <Row title="Steam" games={steam} />
    <Row title="Epic Games" games={epic} />
    {#if !visible.length}<p class="empty">No games found.</p>{/if}
  </main>
</div>

<style>
  :global(:root) {
    --bg: #060d0e; --panel: #0a1415; --text: #e8f3f2; --muted: #7fa3a0; --soft: #c4d6d4;
    --accent: #2dd4bf; --accent-2: #5eead4; --on-accent: #04201e;
    --display: 'Space Grotesk', 'Segoe UI Variable Display', 'Segoe UI', system-ui, sans-serif;
    color-scheme: dark;
  }
  :global(body) { margin: 0; background: var(--bg); color: var(--text); font-family: 'Inter Variable', Inter, 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif; -webkit-font-smoothing: antialiased; }
  :global(button) { font-family: inherit; }
  :global(.scroll::-webkit-scrollbar) { width: 0; height: 0; }

  .app { display: flex; height: 100vh; position: relative; overflow: hidden; }
  .glow { position: absolute; width: 900px; height: 600px; left: -200px; top: -300px; background: radial-gradient(closest-side, #14b8a62e, transparent); pointer-events: none; }

  nav { width: 84px; flex: none; display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 24px 0; box-sizing: border-box; border-right: 1px solid #ffffff0d; background: #0a1415cc; backdrop-filter: blur(20px); z-index: 1; }
  .logo { width: 44px; height: 44px; border-radius: 14px; background: linear-gradient(140deg, #2dd4bf, #0e7490); display: grid; place-items: center; margin-bottom: 28px; box-shadow: 0 8px 24px -6px #14b8a680; }
  .nav { width: 48px; height: 48px; border: 0; border-radius: 14px; background: transparent; color: var(--muted); display: grid; place-items: center; cursor: pointer; transition: all 0.15s; }
  .nav:hover { background: #ffffff0f; color: var(--text); }
  .nav.active { background: #2dd4bf1f; color: var(--accent-2); }
  .spacer { flex: 1; }
  .avatar { width: 40px; height: 40px; border-radius: 50%; background: linear-gradient(140deg, #f59e0b, #ef4444); display: grid; place-items: center; font-weight: 700; font-size: 15px; color: #1a0d05; }

  main { flex: 1; min-width: 0; overflow-y: auto; padding: 24px 48px 48px; box-sizing: border-box; z-index: 1; }
  .top { display: flex; align-items: center; gap: 16px; margin-bottom: 28px; }
  .greet { flex: 1; }
  .sub { font-size: 13px; color: var(--muted); }
  .title { font-family: var(--display); font-size: 26px; font-weight: 600; letter-spacing: -0.02em; }
  .search { display: flex; align-items: center; gap: 10px; width: 380px; max-width: 50%; height: 46px; padding: 0 16px; border-radius: 14px; background: #ffffff0b; border: 1px solid #ffffff10; box-sizing: border-box; color: var(--muted); transition: all 0.15s; }
  .search:focus-within { box-shadow: 0 0 0 2px #2dd4bf66; background: #ffffff12; }
  .search input { flex: 1; min-width: 0; background: none; border: 0; outline: none; color: var(--text); font: 500 14px inherit; font-family: inherit; }
  kbd { font: 11px inherit; font-family: inherit; color: var(--muted); border: 1px solid #ffffff1f; border-radius: 6px; padding: 2px 6px; }

  .hero { position: relative; height: 320px; border-radius: 24px; overflow: hidden; margin-bottom: 32px; }
  .shade { position: absolute; inset: 0; background: linear-gradient(90deg, #060d0ef2 0%, #060d0e99 45%, transparent 80%), linear-gradient(0deg, #060d0e99, transparent 50%); }
  .hero-body { position: absolute; left: 44px; bottom: 40px; display: flex; flex-direction: column; gap: 14px; max-width: 560px; }
  .kicker { display: flex; gap: 8px; align-items: center; font-size: 12px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--accent-2); }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--accent); box-shadow: 0 0 12px var(--accent); }
  h1 { margin: 0; font-family: var(--display); font-size: 52px; font-weight: 700; letter-spacing: -0.03em; line-height: 1; }
  .facts { display: flex; gap: 12px; font-size: 14px; color: var(--soft); }
  .actions { display: flex; gap: 12px; margin-top: 6px; }
  .primary, .ghost { height: 50px; border-radius: 14px; font-weight: 700; font-size: 15px; cursor: pointer; transition: filter 0.15s, transform 0.15s; }
  .primary { display: flex; align-items: center; gap: 10px; padding: 0 28px; border: 0; background: var(--accent); color: var(--on-accent); box-shadow: 0 10px 30px -8px #2dd4bfaa; }
  .ghost { padding: 0 22px; border: 1px solid #ffffff2a; background: #ffffff14; color: var(--text); backdrop-filter: blur(10px); }
  .primary:hover, .ghost:hover { filter: brightness(1.1); transform: translateY(-1px); }

  .chips { display: flex; gap: 8px; margin-bottom: 28px; }
  .chip { height: 38px; padding: 0 18px; border-radius: 999px; border: 1px solid #ffffff14; background: #ffffff0b; color: var(--soft); font-weight: 600; font-size: 13px; cursor: pointer; transition: all 0.15s; }
  .chip:hover { background: #ffffff14; }
  .chip.on { background: var(--accent); border-color: var(--accent); color: var(--on-accent); }

  .recent { margin-bottom: 36px; }
  .recent h2 { margin: 0 0 8px; font-family: var(--display); font-size: 20px; font-weight: 600; letter-spacing: -0.01em; }
  .wide-row { display: flex; gap: 18px; overflow-x: auto; padding: 10px 2px 12px; }
  .wide { position: relative; flex: none; width: 290px; height: 150px; border: 0; border-radius: 18px; padding: 0; overflow: hidden; cursor: pointer; text-align: left; color: #fff; transition: transform 0.18s, box-shadow 0.18s; }
  .wide:hover { transform: translateY(-4px); box-shadow: 0 18px 40px -14px #000, 0 0 0 2px var(--accent); }
  .wide-shade { position: absolute; inset: 0; background: linear-gradient(0deg, #000c, transparent 70%); }
  .wide-text { position: absolute; left: 18px; right: 18px; bottom: 16px; }
  .wt { font-weight: 700; font-size: 17px; }
  .wm { font-size: 12px; color: var(--soft); margin-top: 4px; }
  .empty { color: var(--muted); text-align: center; margin-top: 60px; }
</style>
