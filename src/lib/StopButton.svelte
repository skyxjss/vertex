<script lang="ts">
  // Stops a running game: first a normal close (the game can save), then "Force quit" if it is still running.
  import { onDestroy } from 'svelte';
  import { stopGame, gameRunning, type Game } from './games';

  let {
    game,
    compact = false,
    large = false,
    onStopped
  }: { game: Game; compact?: boolean; large?: boolean; onStopped?: () => void } = $props();

  let phase = $state<'idle' | 'closing' | 'force'>('idle');
  let timer: ReturnType<typeof setInterval> | undefined;
  onDestroy(() => clearInterval(timer));

  /** Check every second for up to 8 s whether the game is gone. */
  function watch(afterForce: boolean) {
    clearInterval(timer);
    let left = 8;
    timer = setInterval(async () => {
      if (!(await gameRunning(game).catch(() => false))) {
        clearInterval(timer);
        phase = 'idle';
        onStopped?.();
      } else if (--left <= 0) {
        clearInterval(timer);
        phase = afterForce ? 'idle' : 'force';
      }
    }, 1000);
  }

  async function stop() {
    if (phase === 'closing') return;
    const force = phase === 'force';
    phase = 'closing';
    try {
      await stopGame(game, force);
      watch(force);
    } catch {
      phase = 'force';
    }
  }

  const label = $derived(phase === 'closing' ? 'Closing…' : phase === 'force' ? 'Force quit' : 'Stop');
</script>

<button
  class="stop"
  class:compact
  class:large
  class:force={phase === 'force'}
  disabled={phase === 'closing'}
  onclick={stop}
  aria-label="{label} {game.title}"
  title={phase === 'force' ? `${game.title} reagiert nicht – hart beenden (nicht gespeicherter Fortschritt geht verloren)` : `${game.title} beenden`}
>
  <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><rect x="5" y="5" width="14" height="14" rx="2" /></svg>
  {#if !compact || phase !== 'idle'}<span>{label}</span>{/if}
</button>

<style>
  .stop {
    height: 36px;
    padding: 0 var(--space-3);
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    border: 1px solid var(--primary);
    border-radius: var(--radius-pill);
    background: var(--primary);
    color: var(--on-primary);
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease),
      transform var(--dur-fast) var(--ease);
  }
  .stop:active:not(:disabled) {
    transform: scale(0.97);
  }
  .stop:disabled {
    opacity: 0.6;
    cursor: default;
  }
  /* Force: inverted, so it reads as a different, harder action. */
  .stop.force {
    background: transparent;
    color: var(--text);
    border-color: var(--text);
  }
  .large {
    height: 44px;
    font-size: 14px;
  }
  .compact {
    height: 28px;
    min-width: 28px;
    padding: 0 8px;
    justify-content: center;
    font-size: 12px;
  }
</style>
