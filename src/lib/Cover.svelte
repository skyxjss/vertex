<script lang="ts">
  import { fallbackBg } from './games';
  let { src, title, label = true }: { src?: string; title: string; label?: boolean } = $props();
  let failed = $state(false);
</script>

<div class="cover" style:background={fallbackBg(title)}>
  {#if src && !failed}
    <img {src} alt="" loading="lazy" onerror={() => (failed = true)} />
  {:else if label}
    <span>{title}</span>
  {/if}
</div>

<style>
  .cover { position: absolute; inset: 0; }
  img { width: 100%; height: 100%; object-fit: cover; display: block; }
  span { position: absolute; left: 14px; right: 14px; bottom: 14px; font-family: var(--display); font-weight: 700; font-size: 21px; line-height: 1.05; letter-spacing: -0.02em; color: #fff; text-shadow: 0 2px 12px #0008; }
</style>
