<script lang="ts" module>
  export type SettingsTab = 'general' | 'steam' | 'hardware' | 'stats' | 'about';
</script>

<script lang="ts">
  import { fade, fly } from 'svelte/transition';
  import { isTauri } from '@tauri-apps/api/core';
  import { getVersion } from '@tauri-apps/api/app';
  import Chips from './Chips.svelte';
  import SettingsView from './SettingsView.svelte';
  import SystemView from './SystemView.svelte';
  import { prefs, savePrefs } from './prefs.svelte';
  import {
    getSettings,
    setTrackPerformance,
    fpsAvailable,
    listMonitors,
    setGameMonitor,
    type Settings,
    type Monitor
  } from './settings';
  import { epicReport, formatEpicReport, type EpicReport } from './games';
  import { setTracking, openDataDir } from './playtime';
  import { dur, ease, rise } from './motion';
  import type { Game } from './games';

  let {
    tab = $bindable('general'),
    games,
    loading,
    onSteamChange,
    onTrackingChange,
    ownedCount,
    ownedSource,
    ownedError
  }: {
    tab?: SettingsTab;
    games: Game[];
    loading: boolean;
    onSteamChange: () => void;
    onTrackingChange: (on: boolean) => void;
    ownedCount: number;
    ownedSource: 'api' | 'local';
    ownedError: string;
  } = $props();

  const tabs: [SettingsTab, string][] = [
    ['general', 'General'],
    ['steam', 'Steam'],
    ['hardware', 'Hardware'],
    ['stats', 'Stats'],
    ['about', 'About']
  ];

  const startViews: ['home' | 'library', string][] = [
    ['home', 'Home'],
    ['library', 'Library']
  ];
  const motions: ['system' | 'reduced', string][] = [
    ['system', 'System'],
    ['reduced', 'Reduced']
  ];
  // Persist every change to the UI preferences.
  $effect(() => {
    prefs.startView;
    prefs.motion;
    prefs.minimizeOnLaunch;
    savePrefs();
  });

  let settings = $state<Settings>();
  getSettings().then((s) => (settings = s));
  let version = $state('');
  if (isTauri()) getVersion().then((v) => (version = v));

  // Epic scan diagnostics, loaded when the About tab opens.
  let epic = $state<EpicReport>();
  let copied = $state(false);
  $effect(() => {
    if (tab === 'about' && !epic) epicReport().then((r) => (epic = r)).catch(() => {});
  });
  async function copyReport() {
    if (!epic) return;
    await navigator.clipboard.writeText(formatEpicReport(epic));
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  // Performance: FPS needs a Windows permission, checked when the General tab opens.
  let fps = $state<boolean>();
  $effect(() => {
    if (tab === 'general' && fps === undefined) fpsAvailable().then((ok) => (fps = ok)).catch(() => (fps = false));
  });
  async function togglePerformance() {
    if (!settings) return;
    const on = !settings.trackPerformance;
    await setTrackPerformance(on);
    settings.trackPerformance = on;
  }

  // Display for new games.
  let monitors = $state<Monitor[]>([]);
  let monitorError = $state('');
  $effect(() => {
    if (tab === 'general') listMonitors().then((m) => (monitors = m)).catch(() => {});
  });
  const displayNumber = (id: string) => id.match(/(\d+)$/)?.[1] ?? '?';
  const monitorOptions = $derived.by<[string, string][]>(() => {
    const opts: [string, string][] = [['', 'Don’t move']];
    for (const m of monitors) opts.push([m.id, `Display ${m.number}`]);
    const saved = settings?.gameMonitor;
    // A saved display that is unplugged right now stays visible instead of silently changing.
    if (saved && !monitors.some((m) => m.id === saved)) opts.push([saved, `Display ${displayNumber(saved)} (not connected)`]);
    return opts;
  });
  const monitorInfo = $derived(monitors.find((m) => m.id === settings?.gameMonitor));
  async function pickMonitor(id: string) {
    if (!settings) return;
    const before = settings.gameMonitor;
    monitorError = '';
    settings.gameMonitor = id; // the chip moves right away
    try {
      await setGameMonitor(id);
    } catch (e) {
      settings.gameMonitor = before;
      monitorError = String(e);
    }
  }

  async function toggleTracking() {
    if (!settings) return;
    const on = !settings.trackPlaytime;
    await setTracking(on);
    settings.trackPlaytime = on;
    onTrackingChange(on);
  }
</script>

<div class="tabs" in:fly|global={rise()}>
  <Chips options={tabs} bind:value={tab} label="Settings sections" />
</div>

{#key tab}
  <div class="panel" in:fade={{ duration: dur.base(), easing: ease }}>
    {#if tab === 'general'}
      <section class="list">
        <div class="row">
          <div>
            <div class="title">Start page</div>
            <div class="desc">What Vertex shows when it starts.</div>
          </div>
          <Chips options={startViews} bind:value={prefs.startView} label="Start page" />
        </div>

        <div class="row">
          <div>
            <div class="title">Minimize when a game starts</div>
            <div class="desc">Vertex gets out of the way after “Play”.</div>
          </div>
          <button class="switch" role="switch" aria-checked={prefs.minimizeOnLaunch} aria-label="Minimize when a game starts" onclick={() => (prefs.minimizeOnLaunch = !prefs.minimizeOnLaunch)}>
            <span></span>
          </button>
        </div>

        <div class="row">
          <div>
            <div class="title">Animations</div>
            <div class="desc">“System” follows the Windows setting, “Reduced” turns motion off.</div>
          </div>
          <Chips options={motions} bind:value={prefs.motion} label="Animations" />
        </div>

        <div class="row">
          <div>
            <div class="title">Track playtime</div>
            <div class="desc">
              Records locally when and how long you play (while Vertex is running). Powers the Activity page.
            </div>
          </div>
          <button class="switch" role="switch" aria-checked={settings?.trackPlaytime ?? true} aria-label="Track playtime" disabled={!settings} onclick={toggleTracking}>
            <span></span>
          </button>
        </div>

        <div class="row">
          <div>
            <div class="title">Track performance</div>
            <div class="desc">
              Records average FPS, 1% lows, CPU and memory for every session. Shown in Activity and in the game info.
              Needs playtime tracking.
            </div>
            {#if settings?.trackPerformance && settings.trackPlaytime}
              {#if fps === false}
                <div class="desc warn">
                  FPS capture needs a Windows permission, so only CPU and memory are recorded. Either run Vertex as
                  administrator, or add your account to the “Performance Log Users” group once (PowerShell as
                  administrator, then sign out and in again):
                </div>
                <div class="desc mono small">Add-LocalGroupMember -SID S-1-5-32-559 -Member "$env:COMPUTERNAME\$env:USERNAME"</div>
              {:else if fps}
                <div class="desc small">FPS capture is available. It works for DirectX games; Vulkan and OpenGL games show no FPS.</div>
              {/if}
            {/if}
          </div>
          <button
            class="switch"
            role="switch"
            aria-checked={(settings?.trackPerformance ?? true) && (settings?.trackPlaytime ?? true)}
            aria-label="Track performance"
            disabled={!settings || !settings.trackPlaytime}
            onclick={togglePerformance}
          >
            <span></span>
          </button>
        </div>

        <div class="row">
          <div>
            <div class="title">Open games on</div>
            <div class="desc">
              After “Play”, Vertex moves the game’s window to this display. Works for windowed and borderless games;
              games in exclusive fullscreen choose their display themselves.
            </div>
            {#if monitorInfo}
              <div class="desc small">
                {monitorInfo.width} × {monitorInfo.height}{monitorInfo.primary ? ' · main display' : ''}
              </div>
            {/if}
            {#if monitorError}<div class="desc warn">{monitorError}</div>{/if}
          </div>
          <Chips options={monitorOptions} bind:value={() => settings?.gameMonitor ?? '', pickMonitor} label="Display for games" />
        </div>
      </section>
    {:else if tab === 'steam'}
      <SettingsView {onSteamChange} {ownedCount} {ownedSource} {ownedError} />
    {:else if tab === 'hardware'}
      <SystemView show="hardware" {games} />
    {:else if tab === 'stats'}
      <SystemView show="games" {games} {loading} />
    {:else}
      <section class="list">
        <div class="row">
          <div>
            <div class="title">Vertex {version}</div>
            <div class="desc">Lightweight game launcher for Windows. Tauri, Rust and Svelte.</div>
          </div>
        </div>
        <div class="row">
          <div>
            <div class="title">Playtime data</div>
            <div class="desc mono">{settings?.dataDir || '–'}</div>
          </div>
          <button class="btn" onclick={openDataDir} disabled={!isTauri()}>Open folder</button>
        </div>
        <div class="row">
          <div>
            <div class="title">Epic Games detection</div>
            {#if epic}
              <div class="desc">
                {epic.found.length} {epic.found.length === 1 ? 'game' : 'games'} found{epic.found.length ? `: ${epic.found.join(', ')}` : ''}
              </div>
              <div class="desc mono small">
                {#each epic.dataDirs as [p, n]}<div>{p} · {n < 0 ? 'missing' : `${n} manifests`}</div>{/each}
                {#each epic.installedList as [p, n]}<div>{p} · {n < 0 ? 'unreadable' : `${n} entries`}</div>{/each}
                {#each epic.skipped as s}<div>Skipped: {s}</div>{/each}
              </div>
            {:else}
              <div class="desc">Checking…</div>
            {/if}
          </div>
          <button class="btn" onclick={copyReport} disabled={!epic}>{copied ? 'Copied' : 'Copy report'}</button>
        </div>
        <div class="row">
          <div>
            <div class="title">Privacy</div>
            <div class="desc">
              Playtime and settings stay on this PC. The network is only used for Steam images and, with an API key,
              your Steam library.
            </div>
          </div>
        </div>
        <div class="row">
          <div>
            <div class="title">Shortcuts</div>
            <div class="desc"><kbd>Ctrl</kbd> <kbd>K</kbd> Suche · <kbd>Esc</kbd> Suche leeren</div>
          </div>
        </div>
      </section>
    {/if}
  </div>
{/key}

<style>
  .tabs {
    margin-bottom: var(--space-4);
  }
  .panel {
    max-width: 1100px;
  }

  .list {
    max-width: 760px;
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background: var(--surface-1);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    min-height: 48px;
  }
  .row + .row {
    border-top: 1px solid var(--border);
  }
  .title {
    font-size: 14px;
    font-weight: 500;
  }
  .desc {
    margin-top: 2px;
    font-size: 12px;
    line-height: 1.5;
    color: var(--text-2);
  }
  .small {
    font-size: 11px;
    color: var(--text-3);
  }
  .warn {
    color: var(--text);
  }
  .mono {
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    word-break: break-all;
  }
  kbd {
    font: inherit;
    font-size: 11px;
    color: var(--text);
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    padding: 0 4px;
  }

  /* Toggle switch: white knob on a pill; on = white pill with black knob. */
  .switch {
    flex: none;
    position: relative;
    width: 40px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-pill);
    background: var(--surface-2);
    cursor: pointer;
    transition:
      background var(--dur-base) var(--ease),
      border-color var(--dur-base) var(--ease);
  }
  .switch span {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: var(--radius-pill);
    background: var(--text-2);
    transition:
      transform var(--dur-spring) var(--ease-spring),
      background var(--dur-base) var(--ease);
  }
  .switch[aria-checked='true'] {
    background: var(--primary);
    border-color: var(--primary);
  }
  .switch[aria-checked='true'] span {
    transform: translateX(16px);
    background: var(--on-primary);
  }
  .switch:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .btn {
    flex: none;
    height: 36px;
    padding: 0 var(--space-2);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-button);
    background: transparent;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease);
  }
  .btn:not(:disabled):hover {
    background: var(--active);
  }
  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
