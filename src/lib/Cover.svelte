<script lang="ts">
  // Fills its positioned parent. Shows a shimmering skeleton until the image has
  // loaded, then fades and un-blurs it in. Without an image: a quiet monogram.
  let { src, title }: { src?: string; title: string } = $props();

  let loaded = $state(false);
  let failed = $state(false);
  let img = $state<HTMLImageElement>();

  $effect(() => {
    src; // reset when the source changes
    loaded = false;
    failed = false;
  });

  // A cached image can finish before the load handler is attached.
  $effect(() => {
    if (img?.complete && img.naturalWidth > 0) loaded = true;
  });

  const showImage = $derived(!!src && !failed);
</script>

<div class="cover" class:skeleton={showImage && !loaded}>
  {#if showImage}
    <img
      bind:this={img}
      {src}
      alt=""
      loading="lazy"
      decoding="async"
      draggable="false"
      class:loaded
      onload={() => (loaded = true)}
      onerror={() => (failed = true)}
    />
  {:else}
    <span class="mono" aria-hidden="true">{title.trim().charAt(0)}</span>
  {/if}
</div>

<style>
  .cover {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: var(--surface-2);
    display: grid;
    place-items: center;
  }

  .skeleton::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(100deg, transparent 20%, var(--shimmer) 50%, transparent 80%);
    background-size: 200% 100%;
    filter: blur(8px);
    animation: shimmer 1.4s var(--ease) infinite;
  }

  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    opacity: 0;
    filter: blur(12px);
    transform: scale(1.04);
    transition:
      opacity var(--dur-slow) var(--ease),
      filter var(--dur-slow) var(--ease),
      transform var(--dur-slow) var(--ease);
  }
  img.loaded {
    opacity: 1;
    filter: none;
    transform: none;
  }

  .mono {
    font-size: 32px;
    font-weight: 600;
    letter-spacing: var(--tracking-tight);
    color: var(--text-3);
    text-transform: uppercase;
  }

  @keyframes shimmer {
    from { background-position: 150% 0; }
    to { background-position: -50% 0; }
  }
</style>
