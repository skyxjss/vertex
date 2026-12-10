<script lang="ts">
  // Button legend at the bottom while the controller is in use.
  import { fly } from 'svelte/transition';
  import { pad } from './gamepad.svelte';
  import { dur, ease } from './motion';

  let { canPlay = true }: { canPlay?: boolean } = $props();

  // PlayStation pads report "054c" (Sony) in their id: show their symbols instead.
  const ps = $derived(/054c|playstation|dualsense|dualshock/i.test(pad.name));
  const hints = $derived(
    (
      [
        [ps ? '✕' : 'A', 'Select'],
        [ps ? '○' : 'B', 'Back'],
        canPlay ? [ps ? '□' : 'X', 'Play'] : undefined,
        [ps ? '△' : 'Y', 'Favorite'],
        [ps ? 'L1 R1' : 'LB RB', 'Switch']
      ] as ([string, string] | undefined)[]
    ).filter((h): h is [string, string] => !!h)
  );
</script>

{#if pad.active}
  <div class="hints" transition:fly={{ y: 16, duration: dur.base(), easing: ease }} aria-hidden="true">
    {#each hints as [key, label]}
      <span class="hint"><kbd>{key}</kbd>{label}</span>
    {/each}
  </div>
{/if}

<style>
  .hints {
    position: fixed;
    right: var(--space-3);
    bottom: var(--space-3);
    z-index: 40;
    display: flex;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: var(--radius-pill);
    background: var(--glass);
    backdrop-filter: var(--blur);
    -webkit-backdrop-filter: var(--blur);
    font-size: 12px;
    color: var(--text-2);
    pointer-events: none;
  }
  .hint {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  kbd {
    min-width: 20px;
    height: 20px;
    padding: 0 5px;
    display: inline-grid;
    place-items: center;
    border-radius: var(--radius-pill);
    background: var(--text);
    color: var(--bg);
    font: inherit;
    font-size: 11px;
    font-weight: 700;
  }
</style>
