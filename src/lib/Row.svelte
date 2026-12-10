<script lang="ts">
  import Cover from './Cover.svelte';
  import { coverUrl, storeName, type Game } from './games';
  let { title, games }: { title: string; games: Game[] } = $props();
</script>

{#if games.length}
  <section>
    <header>
      <h2>{title} <small>{games.length}</small></h2>
      <button class="all">See all</button>
    </header>
    <div class="row scroll">
      {#each games as g (g.id)}
        <button class="card" title={g.title}>
          <div class="poster">
            <Cover src={coverUrl(g)} title={g.title} />
            <div class="play" aria-hidden="true"><svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4v16l13-8z" /></svg></div>
          </div>
          <div class="name">{g.title}</div>
          <div class="meta">{storeName(g.store)}</div>
        </button>
      {/each}
    </div>
  </section>
{/if}

<style>
  section { margin-bottom: 36px; }
  header { display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 8px; }
  h2 { margin: 0; font-family: var(--display); font-size: 20px; font-weight: 600; letter-spacing: -0.01em; }
  small { color: var(--muted); font-weight: 500; font-size: 15px; margin-left: 6px; }
  .all { background: none; border: 0; color: var(--accent-2); font-size: 13px; font-weight: 600; cursor: pointer; }
  .row { display: flex; gap: 20px; overflow-x: auto; padding: 10px 2px 12px; }
  .card { flex: none; width: 168px; background: none; border: 0; padding: 0; color: inherit; cursor: pointer; text-align: left; }
  .poster { position: relative; height: 236px; border-radius: 16px; overflow: hidden; transition: transform 0.18s, box-shadow 0.18s; }
  .card:hover .poster, .card:focus-visible .poster { transform: translateY(-6px); box-shadow: 0 18px 40px -12px #000, 0 0 0 2px var(--accent); }
  .play { position: absolute; top: 12px; right: 12px; width: 40px; height: 40px; border-radius: 50%; background: var(--accent); color: var(--on-accent); display: grid; place-items: center; opacity: 0; transform: scale(0.8); transition: all 0.18s; }
  .card:hover .play { opacity: 1; transform: scale(1); }
  .name { margin-top: 12px; font-size: 14px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .meta { font-size: 12px; color: var(--muted); margin-top: 2px; }
</style>
