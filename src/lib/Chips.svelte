<script lang="ts" generics="T extends string">
  // Segmented filter: a white pill slides to the selected chip.
  let { options, value = $bindable(), label }: { options: [T, string][]; value: T; label: string } = $props();

  let chips = $state<HTMLButtonElement[]>([]);
  let pill = $state({ x: 0, w: 0 });
  let placed = $state(false); // no slide on the very first placement

  function measure() {
    const el = chips[options.findIndex(([id]) => id === value)];
    if (!el) return;
    pill = { x: el.offsetLeft, w: el.offsetWidth };
  }

  $effect(() => {
    value;
    measure();
    if (!placed) requestAnimationFrame(() => (placed = true));
  });

  // Chip widths change once Inter has loaded, so re-measure on resize.
  $effect(() => {
    const ro = new ResizeObserver(measure);
    chips.forEach((c) => c && ro.observe(c));
    return () => ro.disconnect();
  });
</script>

<div class="chips" role="group" aria-label={label}>
  <span class="pill" class:placed aria-hidden="true" style:width="{pill.w}px" style:transform="translateX({pill.x}px)"></span>
  {#each options as [id, label], i}
    <button
      bind:this={chips[i]}
      class="chip"
      class:on={value === id}
      aria-pressed={value === id}
      onclick={() => (value = id)}>{label}</button
    >
  {/each}
</div>

<style>
  .chips {
    position: relative;
    flex: none;
    display: inline-flex;
    gap: var(--space-half);
    padding: var(--space-half);
    border: 1px solid var(--border);
    border-radius: var(--radius-pill);
    background: var(--surface-1);
  }

  .pill {
    position: absolute;
    top: var(--space-half);
    bottom: var(--space-half);
    left: 0;
    border-radius: var(--radius-pill);
    background: var(--primary);
  }
  .pill.placed {
    transition:
      transform var(--dur-slow) var(--ease),
      width var(--dur-slow) var(--ease);
  }

  .chip {
    position: relative;
    height: 32px;
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--text-2);
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    transition: color var(--dur-base) var(--ease);
  }
  .chip:hover {
    color: var(--text);
  }
  .chip.on {
    color: var(--on-primary);
  }
</style>
