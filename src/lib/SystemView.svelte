<script lang="ts">
  import { fly } from 'svelte/transition';
  import { flip } from 'svelte/animate';
  import { formatBytes, formatPlaytime, storeName, ago, type Game } from './games';
  import { loadSystemInfo, loadUsage, formatUptime, type SystemInfo, type Usage } from './system';
  import { dur, ease, rise, stagger } from './motion';

  // show: 'hardware' (Settings) or 'games' (Activity).
  let { games = [], loading = false, show }: { games?: Game[]; loading?: boolean; show: 'hardware' | 'games' } = $props();

  let info = $state<SystemInfo>();
  let infoError = $state('');
  let usage = $state<Usage>();

  $effect(() => {
    if (show !== 'hardware') return;
    loadSystemInfo()
      .then((i) => (info = i))
      .catch((e) => (infoError = String(e)));
  });

  // Live-Auslastung, solange die Hardware sichtbar ist.
  $effect(() => {
    if (show !== 'hardware') return;
    let alive = true;
    const tick = () => loadUsage().then((u) => alive && (usage = u)).catch(() => {});
    tick();
    const id = setInterval(tick, 2000);
    return () => {
      alive = false;
      clearInterval(id);
    };
  });

  const pct = (part: number, total: number) => (total > 0 ? Math.min(100, Math.max(0, (part / total) * 100)) : 0);

  // Game data
  const totalSize = $derived(games.reduce((a, g) => a + (g.sizeBytes ?? 0), 0));
  const totalPlay = $derived(games.reduce((a, g) => a + (g.playtimeMinutes ?? 0), 0));
  const mostPlayed = $derived(
    games.reduce<Game | undefined>((best, g) => ((g.playtimeMinutes ?? 0) > (best?.playtimeMinutes ?? 0) ? g : best), undefined)
  );

  /** Disk usage by games, matched via the install path's drive. */
  const gamesOnDisk = (mount: string) => {
    const m = mount.toLowerCase();
    return games.filter((g) => g.installDir.toLowerCase().startsWith(m)).reduce((a, g) => a + (g.sizeBytes ?? 0), 0);
  };

  type SortKey = 'title' | 'store' | 'size' | 'playtime' | 'lastPlayed';
  let sortKey = $state<SortKey>('size');
  let sortDesc = $state(true);
  const sortValue: Record<SortKey, (g: Game) => string | number> = {
    title: (g) => g.title.toLowerCase(),
    store: (g) => g.store,
    size: (g) => g.sizeBytes ?? -1,
    playtime: (g) => g.playtimeMinutes ?? -1,
    lastPlayed: (g) => g.lastPlayed ?? -1
  };
  const sorted = $derived(
    [...games].sort((a, b) => {
      const x = sortValue[sortKey](a);
      const y = sortValue[sortKey](b);
      const c = x < y ? -1 : x > y ? 1 : 0;
      return sortDesc ? -c : c;
    })
  );
  const maxSize = $derived(Math.max(1, ...games.map((g) => g.sizeBytes ?? 0)));

  function sortBy(key: SortKey) {
    if (sortKey === key) sortDesc = !sortDesc;
    else {
      sortKey = key;
      sortDesc = key !== 'title' && key !== 'store';
    }
  }

  const columns: [SortKey, string][] = [
    ['title', 'Game'],
    ['store', 'Store'],
    ['size', 'Size'],
    ['playtime', 'Playtime'],
    ['lastPlayed', 'Last played']
  ];
</script>

{#if show === 'hardware'}
<!-- Hardware -->
<section in:fly|global={rise(stagger(0))}>
  <h2>Hardware</h2>
  {#if infoError}
    <p class="note">Hardware-Infos konnten nicht gelesen werden: {infoError}</p>
  {:else}
    <div class="grid">
      <article class="card">
        <div class="label">Processor</div>
        <div class="value" title={info?.cpu}>{info?.cpu || '–'}</div>
        <div class="sub">{info ? `${info.cores} cores · ${info.threads} threads` : ' '}</div>
        <div class="live">
          <div class="meter" role="meter" aria-label="CPU usage" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(usage?.cpuPercent ?? 0)}>
            <span style:width="{usage?.cpuPercent ?? 0}%"></span>
          </div>
          <span class="num">{usage ? `${Math.round(usage.cpuPercent)} %` : '–'}</span>
        </div>
      </article>

      <article class="card">
        <div class="label">Graphics</div>
        {#if info?.gpus.length}
          {#each info.gpus as gpu}
            <div class="value" title={gpu.name}>{gpu.name}</div>
            <div class="sub">{gpu.vramBytes ? `${formatBytes(gpu.vramBytes)} VRAM` : 'VRAM unknown'}</div>
          {/each}
        {:else}
          <div class="value">{info ? 'Not detected' : '–'}</div>
        {/if}
      </article>

      <article class="card">
        <div class="label">Memory</div>
        <div class="value">{info ? formatBytes(info.memoryBytes) : '–'}</div>
        <div class="sub">
          {usage ? `${formatBytes(usage.memoryUsedBytes)} in use` : ' '}
        </div>
        <div class="live">
          <div class="meter" role="meter" aria-label="Memory usage" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(usage ? pct(usage.memoryUsedBytes, usage.memoryTotalBytes) : 0)}>
            <span style:width="{usage ? pct(usage.memoryUsedBytes, usage.memoryTotalBytes) : 0}%"></span>
          </div>
          <span class="num">{usage ? `${Math.round(pct(usage.memoryUsedBytes, usage.memoryTotalBytes))} %` : '–'}</span>
        </div>
      </article>

      <article class="card">
        <div class="label">System</div>
        <div class="value">{info?.os || '–'}</div>
        <div class="sub">{info ? `${info.hostname} · up ${formatUptime(info.uptimeSecs)}` : ' '}</div>
      </article>
    </div>
  {/if}
</section>

<!-- Storage -->
{#if info?.disks.length}
  <section in:fly|global={rise(stagger(3))}>
    <h2>Storage</h2>
    <div class="disks">
      {#each info.disks as d}
        {@const used = d.totalBytes - d.freeBytes}
        {@const gameBytes = gamesOnDisk(d.mount)}
        <div class="disk">
          <div class="disk-head">
            <span class="mount">{d.mount.replace(/\\$/, '')}</span>
            <span class="disk-name">{[d.name, d.kind].filter(Boolean).join(' · ')}</span>
            <span class="disk-free">{formatBytes(d.freeBytes)} free of {formatBytes(d.totalBytes)}</span>
          </div>
          <div class="meter split" title="{formatBytes(used)} used{gameBytes ? `, ${formatBytes(gameBytes)} games` : ''}">
            <span class="used" style:width="{pct(used, d.totalBytes)}%"></span>
            {#if gameBytes}<span class="games" style:width="{pct(gameBytes, d.totalBytes)}%"></span>{/if}
          </div>
          {#if gameBytes}
            <div class="legend"><i class="sw games"></i>Games {formatBytes(gameBytes)}<i class="sw used"></i>Other {formatBytes(Math.max(0, used - gameBytes))}</div>
          {/if}
        </div>
      {/each}
    </div>
  </section>
{/if}

{/if}

{#if show === 'games'}
<!-- Game data -->
<section in:fly|global={rise(stagger(6))}>
  <h2>Game data</h2>
  <div class="stats">
    <div class="stat">
      <div class="label">Installed</div>
      <div class="big">{loading ? '–' : games.length}</div>
    </div>
    <div class="stat">
      <div class="label">On disk</div>
      <div class="big">{formatBytes(totalSize)}</div>
    </div>
    <div class="stat">
      <div class="label">Total playtime</div>
      <div class="big">{formatPlaytime(totalPlay)}</div>
    </div>
    <div class="stat">
      <div class="label">Most played</div>
      <div class="big small" title={mostPlayed?.title}>{mostPlayed?.title ?? '–'}</div>
      {#if mostPlayed}<div class="sub">{formatPlaytime(mostPlayed.playtimeMinutes)}</div>{/if}
    </div>
  </div>

  {#if games.length}
    <div class="table" role="table" aria-label="Installed games">
      <div class="tr th" role="row">
        {#each columns as [key, label]}
          <button
            class="col-{key}"
            class:on={sortKey === key}
            role="columnheader"
            aria-sort={sortKey === key ? (sortDesc ? 'descending' : 'ascending') : 'none'}
            onclick={() => sortBy(key)}
          >
            {label}
            <svg class="arrow" class:desc={sortDesc} width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19V5M6 11l6-6 6 6" /></svg>
          </button>
        {/each}
      </div>
      {#each sorted as g (g.id)}
        <div class="tr" role="row" animate:flip={{ duration: dur.slow(), easing: ease }}>
          <div class="col-title" role="cell">
            <div class="t">{g.title}</div>
            <div class="path" title={g.installDir}>{g.installDir}</div>
          </div>
          <div class="col-store" role="cell">{storeName(g.store)}</div>
          <div class="col-size" role="cell">
            <span class="bar"><span style:width="{pct(g.sizeBytes ?? 0, maxSize)}%"></span></span>
            {formatBytes(g.sizeBytes)}
          </div>
          <div class="col-playtime" role="cell">{formatPlaytime(g.playtimeMinutes)}</div>
          <div class="col-lastPlayed" role="cell">{ago(g.lastPlayed) || '–'}</div>
        </div>
      {/each}
    </div>
    <p class="note">Spielzeit und „zuletzt gespielt“ liefert bisher nur Steam.</p>
  {/if}
</section>
{/if}

<style>
  section {
    margin-bottom: var(--space-5);
  }
  h2 {
    margin: 0 0 var(--space-2);
    font-size: 15px;
    font-weight: 600;
    letter-spacing: var(--tracking-tight);
  }
  .note {
    margin: var(--space-2) 0 0;
    font-size: 12px;
    color: var(--text-3);
  }

  .label {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-2);
    margin-bottom: var(--space-1);
  }
  .sub {
    margin-top: var(--space-half);
    font-size: 12px;
    color: var(--text-2);
    white-space: pre;
  }

  /* Hardware cards */
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: var(--space-2);
  }
  .card,
  .stat,
  .disk {
    padding: var(--space-2) var(--space-3) var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background: var(--surface-1);
    min-width: 0;
  }
  .card {
    display: flex;
    flex-direction: column;
  }
  .value {
    font-size: 15px;
    font-weight: 600;
    letter-spacing: var(--tracking-tight);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .card .sub + .value {
    margin-top: var(--space-1);
  }
  .live {
    margin-top: auto;
    padding-top: var(--space-2);
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .num {
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: var(--text);
    min-width: 40px;
    text-align: right;
  }

  /* Meters: one color (white) on a faint track */
  .meter {
    position: relative;
    flex: 1;
    height: 4px;
    border-radius: 4px;
    background: var(--active);
    overflow: hidden;
  }
  .meter span {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    border-radius: 4px;
    background: var(--text);
    transition: width var(--dur-slow) var(--ease);
  }
  .meter.split {
    height: 6px;
    margin-top: var(--space-2);
  }
  /* Games part sits on top of "used" in full white, the rest of "used" is dimmer. */
  .meter.split .used {
    background: var(--text-3);
  }
  .meter.split .games {
    background: var(--text);
  }
  .legend {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin-top: var(--space-1);
    font-size: 12px;
    color: var(--text-2);
  }
  .sw {
    width: 8px;
    height: 8px;
    border-radius: 2px;
  }
  .sw.games {
    background: var(--text);
  }
  .sw.used {
    background: var(--text-3);
    margin-left: var(--space-1);
  }

  /* Storage */
  .disks {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: var(--space-2);
  }
  .disk {
    padding-bottom: var(--space-2);
  }
  .disk-head {
    display: flex;
    align-items: baseline;
    gap: var(--space-1);
  }
  .mount {
    font-size: 15px;
    font-weight: 600;
  }
  .disk-name {
    font-size: 12px;
    color: var(--text-3);
  }
  .disk-free {
    margin-left: auto;
    font-size: 12px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }

  /* Stat tiles */
  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: var(--space-2);
    margin-bottom: var(--space-3);
  }
  .big {
    font-size: 28px;
    font-weight: 700;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
    line-height: 1.1;
  }
  .big.small {
    font-size: 17px;
    line-height: 34px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Games table */
  .table {
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    overflow: hidden;
  }
  .tr {
    display: grid;
    grid-template-columns: minmax(0, 2.4fr) 110px 180px 100px 120px;
    gap: var(--space-2);
    align-items: center;
    padding: 0 var(--space-2);
    min-height: 56px;
    border-top: 1px solid var(--border);
    font-size: 13px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
    background: var(--bg);
    transition: background var(--dur-fast) var(--ease);
  }
  .tr:not(.th):hover {
    background: var(--surface-1);
  }
  .th {
    min-height: 40px;
    border-top: 0;
    background: var(--surface-1);
  }
  .th button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-half);
    height: 32px;
    padding: 0;
    border: 0;
    background: none;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-3);
    cursor: pointer;
    text-align: left;
    transition: color var(--dur-fast) var(--ease);
  }
  .th button:hover,
  .th button.on {
    color: var(--text);
  }
  .arrow {
    opacity: 0;
    transition:
      opacity var(--dur-fast) var(--ease),
      transform var(--dur-base) var(--ease);
  }
  .on .arrow {
    opacity: 1;
  }
  .arrow.desc {
    transform: rotate(180deg);
  }
  .t {
    color: var(--text);
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .path {
    margin-top: 2px;
    font-size: 11px;
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .col-size {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .bar {
    position: relative;
    width: 64px;
    height: 4px;
    border-radius: 4px;
    background: var(--active);
    overflow: hidden;
    flex: none;
  }
  .bar span {
    position: absolute;
    inset: 0 auto 0 0;
    border-radius: 4px;
    background: var(--text-2);
  }
</style>
