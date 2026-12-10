<script lang="ts">
  // Minutes played per day for the last n days: thin white bars, one per day, hover for details.
  import { addDays, dayKey, duration, startOfToday, type DayStat } from './playtime';

  let { days, n = 30 }: { days: Map<string, DayStat>; n?: number } = $props();

  const bars = $derived.by(() => {
    const today = startOfToday();
    return Array.from({ length: n }, (_, i) => {
      const date = addDays(today, i - n + 1);
      return { date, minutes: days.get(dayKey(date))?.minutes ?? 0 };
    });
  });
  // Round the scale up to whole hours so the gridline label is readable.
  const maxHours = $derived(Math.max(1, Math.ceil(Math.max(...bars.map((b) => b.minutes)) / 60)));
  const avg = $derived(bars.reduce((a, b) => a + b.minutes, 0) / n);
  let hover = $state<number>();
</script>

<div class="chart">
  <div class="plot" role="list" aria-label="Playtime per day, last {n} days">
    <div class="grid" aria-hidden="true">
      <span style:bottom="100%">{maxHours} h</span>
      <span style:bottom="50%">{maxHours / 2} h</span>
    </div>
    {#if avg > 0}
      <div class="avg" style:bottom="{(avg / (maxHours * 60)) * 100}%" aria-hidden="true"><span>avg {duration(avg)}</span></div>
    {/if}
    {#each bars as b, i}
      <div
        class="col"
        role="listitem"
        aria-label="{b.date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })}: {duration(b.minutes)}"
        onmouseenter={() => (hover = i)}
        onmouseleave={() => (hover = undefined)}
      >
        <span class="bar" class:empty={b.minutes < 1} style:height="{(b.minutes / (maxHours * 60)) * 100}%"></span>
        {#if hover === i}
          <div class="tip" style:bottom="calc({(b.minutes / (maxHours * 60)) * 100}% + 8px)">
            <div>{duration(b.minutes)}</div>
            <div class="tip-sub">{b.date.toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short' })}</div>
          </div>
        {/if}
      </div>
    {/each}
  </div>
  <div class="axis" aria-hidden="true">
    <span>{bars[0].date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })}</span>
    <span>Today</span>
  </div>
</div>

<style>
  .plot {
    position: relative;
    height: 160px;
    display: flex;
    align-items: flex-end;
    gap: 2px;
    border-bottom: 1px solid var(--border-strong);
  }
  .grid span {
    position: absolute;
    left: 0;
    right: 0;
    border-top: 1px dashed var(--border);
    font-size: 11px;
    color: var(--text-3);
    padding-top: 2px;
  }
  .avg {
    position: absolute;
    left: 0;
    right: 0;
    border-top: 1px solid var(--text-3);
    pointer-events: none;
    z-index: 1;
  }
  .avg span {
    position: absolute;
    right: 0;
    bottom: 2px;
    font-size: 11px;
    color: var(--text-2);
    background: var(--surface-1);
    padding: 0 var(--space-half);
  }
  .col {
    position: relative;
    flex: 1;
    height: 100%;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    cursor: default;
  }
  .bar {
    width: min(100%, 14px);
    min-height: 2px;
    border-radius: 4px 4px 0 0;
    background: var(--text-2);
    transition:
      background var(--dur-fast) var(--ease),
      height var(--dur-slow) var(--ease);
  }
  .bar.empty {
    background: var(--surface-2);
  }
  .col:hover .bar:not(.empty) {
    background: var(--text);
  }
  .tip {
    position: absolute;
    left: 50%;
    transform: translateX(-50%);
    padding: var(--space-half) var(--space-1);
    border-radius: 6px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    font-size: 12px;
    white-space: nowrap;
    pointer-events: none;
    z-index: 5;
  }
  .tip-sub {
    color: var(--text-2);
    font-size: 11px;
  }
  .axis {
    display: flex;
    justify-content: space-between;
    margin-top: var(--space-half);
    font-size: 11px;
    color: var(--text-3);
  }
</style>
