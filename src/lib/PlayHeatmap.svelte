<script lang="ts">
  // Calendar of the last year: one cell per day, brighter = longer played. One hue (white), 5 steps.
  import { addDays, dayKey, duration, startOfToday, type DayStat } from './playtime';

  let { days, titles }: { days: Map<string, DayStat>; titles: Map<string, string> } = $props();

  const WEEKS = 53;
  // Thresholds in minutes for levels 1–4.
  const steps = [1, 30, 90, 180];
  const level = (m: number) => steps.filter((s) => m >= s).length;

  const grid = $derived.by(() => {
    const today = startOfToday();
    const mondayOffset = (today.getDay() + 6) % 7;
    const first = addDays(today, -mondayOffset - (WEEKS - 1) * 7);
    const weeks: { date: Date; key: string; minutes: number; future: boolean }[][] = [];
    for (let w = 0; w < WEEKS; w++) {
      const col = [];
      for (let d = 0; d < 7; d++) {
        const date = addDays(first, w * 7 + d);
        const key = dayKey(date);
        col.push({ date, key, minutes: days.get(key)?.minutes ?? 0, future: date > today });
      }
      weeks.push(col);
    }
    return weeks;
  });

  // Month label above the first week that starts in that month.
  const months = $derived(
    grid.map((col, i) => {
      const m = col[0].date.getMonth();
      return i === 0 || grid[i - 1][0].date.getMonth() !== m ? col[0].date.toLocaleDateString('en-GB', { month: 'short' }) : '';
    })
  );

  let hover = $state<{ key: string; x: number; y: number; text: string; sub: string }>();
  function show(e: MouseEvent | FocusEvent, cell: { date: Date; key: string; minutes: number }) {
    const el = e.currentTarget as HTMLElement;
    const day = days.get(cell.key);
    const top = day
      ? [...day.games.entries()]
          .sort((a, b) => b[1] - a[1])
          .slice(0, 3)
          .map(([id]) => titles.get(id) ?? id)
          .join(', ')
      : '';
    hover = {
      key: cell.key,
      x: el.offsetLeft + el.offsetWidth / 2,
      y: el.offsetTop,
      text: `${cell.date.toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short' })} · ${cell.minutes >= 1 ? duration(cell.minutes) : 'Not played'}`,
      sub: top
    };
  }
</script>

<div class="heatmap">
  <div class="months" aria-hidden="true">
    {#each months as m}<span>{m}</span>{/each}
  </div>
  <div class="body">
    <div class="weekdays" aria-hidden="true"><span>Mon</span><span></span><span>Wed</span><span></span><span>Fri</span><span></span><span></span></div>
    <div class="grid" role="grid" aria-label="Days played in the last year">
      {#each grid as col}
        <div class="col" role="row">
          {#each col as cell (cell.key)}
            {#if cell.future}
              <span class="cell future" role="gridcell" aria-hidden="true"></span>
            {:else}
              <span
                class="cell l{level(cell.minutes)}"
                role="gridcell"
                tabindex="-1"
                aria-label="{cell.key}: {cell.minutes >= 1 ? duration(cell.minutes) : 'not played'}"
                onmouseenter={(e) => show(e, cell)}
                onmouseleave={() => (hover = undefined)}
              ></span>
            {/if}
          {/each}
        </div>
      {/each}
      {#if hover}
        <div class="tip" style:left="{hover.x}px" style:top="{hover.y}px">
          <div>{hover.text}</div>
          {#if hover.sub}<div class="tip-sub">{hover.sub}</div>{/if}
        </div>
      {/if}
    </div>
  </div>
  <div class="legend" aria-hidden="true">
    Less
    {#each [0, 1, 2, 3, 4] as l}<span class="cell l{l}"></span>{/each}
    More
  </div>
</div>

<style>
  .heatmap {
    --gap: 3px;
    font-size: 11px;
    color: var(--text-3);
  }
  .months {
    display: grid;
    grid-template-columns: repeat(53, 1fr);
    gap: var(--gap);
    margin-left: 32px;
    margin-bottom: var(--space-half);
    white-space: nowrap;
  }
  .body {
    display: flex;
    gap: var(--space-1);
  }
  .weekdays {
    width: 24px;
    flex: none;
    display: grid;
    grid-template-rows: repeat(7, 1fr);
    gap: var(--gap);
    line-height: 1;
    align-items: center;
  }
  .grid {
    position: relative;
    flex: 1;
    display: grid;
    grid-template-columns: repeat(53, 1fr);
    gap: var(--gap);
  }
  .col {
    display: grid;
    grid-template-rows: repeat(7, 1fr);
    gap: var(--gap);
  }
  .cell {
    display: block;
    aspect-ratio: 1;
    border-radius: 3px;
    background: var(--surface-2);
    transition: box-shadow var(--dur-fast) var(--ease);
  }
  .cell.l1 {
    background: rgb(255 255 255 / 0.2);
  }
  .cell.l2 {
    background: rgb(255 255 255 / 0.4);
  }
  .cell.l3 {
    background: rgb(255 255 255 / 0.68);
  }
  .cell.l4 {
    background: var(--text);
  }
  .cell.future {
    background: transparent;
  }
  .grid .cell:not(.future):hover {
    box-shadow: 0 0 0 1px var(--bg), 0 0 0 2px var(--text);
  }

  .tip {
    position: absolute;
    transform: translate(-50%, calc(-100% - 8px));
    padding: var(--space-half) var(--space-1);
    border-radius: 6px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    color: var(--text);
    font-size: 12px;
    white-space: nowrap;
    pointer-events: none;
    z-index: 5;
  }
  .tip-sub {
    color: var(--text-2);
    font-size: 11px;
  }

  .legend {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-half);
    margin-top: var(--space-1);
  }
  .legend .cell {
    width: 11px;
  }
</style>
