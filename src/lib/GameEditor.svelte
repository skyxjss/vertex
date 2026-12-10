<script lang="ts">
  // Add any .exe as a game, or edit one added before: name and cover image.
  import { fade, scale } from 'svelte/transition';
  import { onDestroy, onMount, tick } from 'svelte';
  import { pickExe, pickImage, addCustomGame, updateCustomGame, coverUrl, type Game } from './games';
  import { dur, ease } from './motion';

  let { edit, onClose, onSaved }: { edit?: Game; onClose: () => void; onSaved: (g?: Game) => void } = $props();

  let exe = $state('');
  let title = $state('');
  let cover = $state<string>(); // newly picked image path
  let error = $state('');
  let saving = $state(false);
  let nameEl = $state<HTMLInputElement>();

  // Focus goes back to where it came from (card, Add game button) when the window closes.
  const opener = document.activeElement as HTMLElement | null;
  onDestroy(() => {
    if (opener?.isConnected) opener.focus({ preventScroll: true });
  });

  const fileName = (p: string) => p.split(/[\\/]/).pop() ?? p;

  async function chooseExe() {
    const picked = await pickExe().catch(() => undefined);
    if (!picked) return false;
    exe = picked.path;
    // Keep a name the user typed; only replace the suggestion.
    if (!title.trim() || title === suggested) title = picked.title;
    suggested = picked.title;
    error = '';
    await tick();
    nameEl?.select();
    return true;
  }
  let suggested = '';

  async function chooseCover() {
    const p = await pickImage().catch(() => undefined);
    if (p) cover = p;
  }

  onMount(async () => {
    if (edit) {
      title = edit.title;
      exe = edit.installDir;
      await tick();
      nameEl?.select();
    } else if (!(await chooseExe())) {
      onClose(); // dialog cancelled: nothing to add
    }
  });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (saving) return;
    saving = true;
    error = '';
    try {
      if (edit) {
        await updateCustomGame(edit.id, title.trim() !== edit.title ? title.trim() : undefined, cover);
        onSaved();
      } else {
        onSaved(await addCustomGame(exe, title.trim(), cover));
      }
    } catch (err) {
      error = String(err);
    } finally {
      saving = false;
    }
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      onClose();
    }
  }
</script>

<svelte:window onkeydown={onKey} />

{#if exe}
  <div class="backdrop" transition:fade={{ duration: dur.base(), easing: ease }} onclick={onClose} aria-hidden="true"></div>
  <div
    class="dialog"
    role="dialog"
    aria-modal="true"
    aria-labelledby="editor-title"
    transition:scale={{ start: 0.96, duration: dur.slow(), easing: ease }}
  >
  <form onsubmit={save}>
    <h2 id="editor-title">{edit ? 'Edit game' : 'Add game'}</h2>

    <div class="layout">
      <button type="button" class="cover" onclick={chooseCover} title="Choose cover image">
        {#if cover}
          <span class="picked">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l5 5 9-10" /></svg>
            {fileName(cover)}
          </span>
        {:else if edit?.cover}
          <img src={coverUrl(edit)} alt="" />
        {:else}
          <span class="letter">{title.trim().charAt(0).toUpperCase() || '?'}</span>
        {/if}
        <span class="cover-label">{cover || edit?.cover ? 'Change cover' : 'Add cover'}</span>
      </button>

      <div class="fields">
        <label>
          <span>Name</span>
          <input bind:this={nameEl} bind:value={title} maxlength="80" required />
        </label>

        <div class="field">
          <span>{edit ? 'Folder' : 'Program'}</span>
          <div class="path" title={exe}>{edit ? exe : fileName(exe)}</div>
          {#if !edit}
            <div class="path sub" title={exe}>{exe}</div>
            <button type="button" class="link" onclick={chooseExe}>Choose another .exe</button>
          {/if}
        </div>

        <p class="hint">
          Cover: am besten ein Hochformat-Bild (z. B. 600 × 900). Spielzeit wird erfasst, solange ein Programm aus diesem
          Ordner läuft.
        </p>
      </div>
    </div>

    {#if error}<p class="error" role="alert">{error}</p>{/if}

    <div class="actions">
      <button type="button" class="btn" onclick={onClose}>Cancel</button>
      <button type="submit" class="btn primary" disabled={saving || !title.trim()}>{edit ? 'Save' : 'Add to library'}</button>
    </div>
  </form>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: rgb(0 0 0 / 0.6);
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
  }
  .dialog {
    position: fixed;
    z-index: 61;
    top: 50%;
    left: 50%;
    translate: -50% -50%;
    width: min(560px, calc(100vw - 2 * var(--space-4)));
    padding: var(--space-3);
    border: 1px solid var(--border-strong);
    border-radius: 20px;
    background: var(--surface-1);
    box-shadow: 0 24px 80px rgb(0 0 0 / 0.6);
  }
  h2 {
    margin: 0 0 var(--space-3);
    font-size: 18px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .layout {
    display: grid;
    grid-template-columns: 140px minmax(0, 1fr);
    gap: var(--space-3);
  }

  .cover {
    position: relative;
    aspect-ratio: 2 / 3;
    padding: 0;
    border: 1px dashed var(--border-strong);
    border-radius: var(--radius-card);
    background: var(--surface-2);
    overflow: hidden;
    cursor: pointer;
    display: grid;
    place-items: center;
    color: var(--text-2);
  }
  .cover:hover {
    border-color: var(--text-2);
  }
  .cover img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .letter {
    font-size: 48px;
    font-weight: 700;
    color: var(--text-3);
  }
  .picked {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-half);
    padding: var(--space-1);
    font-size: 11px;
    word-break: break-all;
    text-align: center;
  }
  .cover-label {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    padding: var(--space-1) 0;
    background: rgb(0 0 0 / 0.65);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
  }

  .fields {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }
  label,
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-half);
  }
  label > span,
  .field > span {
    font-size: 12px;
    color: var(--text-3);
  }
  input {
    height: 40px;
    padding: 0 var(--space-2);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-button);
    background: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 14px;
  }
  input:focus {
    outline: none;
    border-color: var(--text-2);
  }
  .path {
    font-size: 14px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .path.sub {
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    font-size: 11px;
    font-weight: 400;
    color: var(--text-3);
  }
  .link {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-2);
    font-size: 12px;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .link:hover {
    color: var(--text);
  }
  .hint {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: var(--text-3);
  }
  .error {
    margin: var(--space-2) 0 0;
    font-size: 13px;
    color: var(--text);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-1);
    margin-top: var(--space-3);
  }
  .btn {
    height: 38px;
    padding: 0 var(--space-3);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease);
  }
  .btn:hover {
    background: var(--active);
  }
  .btn.primary {
    border-color: var(--primary);
    background: var(--primary);
    color: var(--on-primary);
  }
  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
