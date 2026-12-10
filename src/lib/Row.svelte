<script lang="ts">
  import { coverColor, type Game } from './games';
  let { title, games }: { title: string; games: Game[] } = $props();
</script>

{#if games.length}
  <section>
    <header>
      <h2>{title}</h2>
      <button class="all">See All ›</button>
    </header>
    <div class="row">
      {#each games as g (g.id)}
        <button class="card" title={g.title}>
          <div class="cover" style:background={g.cover ? `url(${g.cover}) center/cover` : coverColor(g.title)}>
            <span>{g.title}</span>
          </div>
          <p>{g.title}</p>
        </button>
      {/each}
    </div>
  </section>
{/if}

<style>
  section { margin-bottom: 36px; }
  header { display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 14px; }
  h2 { font-size: 22px; font-weight: 500; margin: 0; }
  .all { background: none; border: 0; color: var(--muted); cursor: pointer; font-size: 14px; }
  .all:hover { color: var(--text); }
  .row { display: flex; gap: 18px; overflow-x: auto; padding-bottom: 8px; }
  .card { background: none; border: 0; color: inherit; padding: 0; width: 160px; flex: none; cursor: pointer; text-align: center; }
  .cover { height: 230px; border-radius: 12px; display: flex; align-items: flex-end; padding: 10px; box-sizing: border-box; text-align: left; font-weight: 700; font-size: 18px; transition: transform .15s, box-shadow .15s; }
  .card:hover .cover { transform: scale(1.04); box-shadow: 0 8px 24px #0008; }
  .card p { margin: 10px 0 0; font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
