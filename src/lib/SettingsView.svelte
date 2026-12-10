<script lang="ts">
  import { fly, fade } from 'svelte/transition';
  import { getSettings, saveSteamSettings, steamAccounts, type Settings, type SteamAccount } from './settings';
  import { dur, ease, rise } from './motion';

  // Called after saving, so the page reloads the Steam library.
  let {
    onSteamChange,
    ownedCount,
    ownedSource,
    ownedError
  }: { onSteamChange: () => void; ownedCount: number; ownedSource: 'api' | 'local'; ownedError: string } = $props();

  let settings = $state<Settings>();
  let accounts = $state<SteamAccount[]>([]);
  let key = $state('');
  let steamId = $state('');
  let saving = $state(false);
  let message = $state<{ ok: boolean; text: string }>();

  Promise.all([getSettings(), steamAccounts()]).then(([s, a]) => {
    settings = s;
    accounts = a;
    steamId = s.steamId || a[0]?.steamId || '';
  });

  const keyLooksValid = $derived(/^[0-9a-f]{32}$/i.test(key.trim()));

  async function save(apiKey: string | undefined) {
    saving = true;
    message = undefined;
    try {
      await saveSteamSettings(apiKey, steamId);
      settings = await getSettings();
      key = '';
      message = {
        ok: true,
        text: apiKey === '' ? 'API-Key entfernt. Zurück zu den lokalen Steam-Dateien.' : 'Gespeichert. Steam-Bibliothek wird geladen …'
      };
      onSteamChange();
    } catch (e) {
      message = { ok: false, text: String(e) };
    } finally {
      saving = false;
    }
  }
</script>

<section in:fly|global={rise()}>
  <div class="head">
    <h2>Steam library</h2>
    <p class="desc">
      Zeigt auch Spiele aus deiner Steam-Bibliothek, die nicht installiert sind. Ohne Key liest Vertex sie aus
      den lokalen Steam-Dateien; das findet nur Spiele, die du schon gestartet oder angesehen hast. Mit einem
      persönlichen Steam-Web-API-Key ist die Liste vollständig. Der Key bleibt auf diesem PC und wird nur an
      api.steampowered.com gesendet.
    </p>
  </div>

  <div class="card">
    <div class="field">
      <span class="label" id="account-label">Account</span>
      {#if accounts.length}
        <div class="accounts" role="group" aria-labelledby="account-label">
          {#each accounts as a (a.steamId)}
            <button
              class="account"
              class:on={steamId === a.steamId}
              aria-pressed={steamId === a.steamId}
              disabled={saving}
              onclick={() => {
                if (steamId === a.steamId) return;
                steamId = a.steamId;
                save(undefined);
              }}
            >
              <span class="avatar" aria-hidden="true">{(a.persona || '?').charAt(0).toUpperCase()}</span>
              <span class="who">
                <span class="persona">{a.persona || 'Unknown'}</span>
                <span class="id">{a.steamId}{a.mostRecent ? ' · last used' : ''}</span>
              </span>
            </button>
          {/each}
        </div>
      {:else}
        <p class="hint">Kein Steam-Konto auf diesem PC gefunden.</p>
      {/if}
    </div>

    <div class="field">
      <label for="key">Web API key</label>
      <div class="row">
        <input
          id="key"
          type="password"
          autocomplete="off"
          spellcheck="false"
          placeholder={settings?.hasSteamKey ? '•••••••••••••••• saved' : '32 characters'}
          bind:value={key}
        />
        <button class="btn primary" disabled={saving || !keyLooksValid} onclick={() => save(key.trim())}>
          {saving ? 'Saving…' : 'Save'}
        </button>
        {#if settings?.hasSteamKey}
          <button class="btn ghost" disabled={saving} onclick={() => save('')}>Remove key</button>
        {/if}
      </div>
      <p class="hint">
        Key erstellen auf <span class="mono">steamcommunity.com/dev/apikey</span> (als Domain z. B. „localhost“ eintragen).
        Im Steam-Profil müssen unter Privatsphäre die Spieldetails öffentlich sein.
      </p>
    </div>

    {#if message}
      <p class="status" class:error={!message.ok} in:fade={{ duration: dur.base(), easing: ease }}>{message.text}</p>
    {:else if settings}
      <p class="status" class:error={!!ownedError} in:fade={{ duration: dur.base(), easing: ease }}>
        {#if ownedError}{ownedError}
        {:else if ownedSource === 'api'}{ownedCount} Spiele in der Steam-Bibliothek (vollständig über die Web API).
        {:else}Ohne API-Key: {ownedCount} Spiele aus den lokalen Steam-Dateien. Nie gestartete Spiele fehlen.{/if}
      </p>
    {/if}
  </div>
</section>

<style>
  section {
    max-width: 720px;
  }
  .head {
    margin-bottom: var(--space-2);
  }
  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: var(--tracking-tight);
  }
  .desc {
    margin: var(--space-1) 0 0;
    font-size: 13px;
    line-height: 1.5;
    color: var(--text-2);
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
    background: var(--surface-1);
  }
  .field label,
  .field .label {
    display: block;
    margin-bottom: var(--space-1);
    font-size: 12px;
    font-weight: 500;
    color: var(--text-2);
  }
  .hint {
    margin: var(--space-1) 0 0;
    font-size: 12px;
    line-height: 1.5;
    color: var(--text-3);
  }
  .mono {
    color: var(--text-2);
  }

  .accounts {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: var(--space-1);
  }
  .account {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1);
    border: 1px solid var(--border);
    border-radius: var(--radius-button);
    background: transparent;
    text-align: left;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease),
      border-color var(--dur-fast) var(--ease);
  }
  .account:hover {
    background: var(--hover);
  }
  .account.on {
    background: var(--active);
    border-color: var(--border-strong);
  }
  .avatar {
    flex: none;
    width: 32px;
    height: 32px;
    border-radius: var(--radius-pill);
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    box-sizing: border-box;
    display: grid;
    place-items: center;
    font-size: 13px;
    font-weight: 600;
  }
  .who {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .persona {
    font-size: 13px;
    font-weight: 500;
  }
  .id {
    font-size: 11px;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }

  .row {
    display: flex;
    gap: var(--space-1);
  }
  input {
    flex: 1;
    min-width: 0;
    height: 40px;
    padding: 0 var(--space-2);
    box-sizing: border-box;
    border-radius: var(--radius-button);
    border: 1px solid var(--border);
    background: var(--bg);
    font-size: 14px;
    outline: none;
    transition:
      border-color var(--dur-fast) var(--ease),
      box-shadow var(--dur-fast) var(--ease);
  }
  input::placeholder {
    color: var(--text-3);
  }
  input:focus {
    border-color: var(--border-strong);
    box-shadow: 0 0 0 2px var(--focus);
  }

  .btn {
    height: 40px;
    padding: 0 var(--space-2);
    border-radius: var(--radius-button);
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    white-space: nowrap;
    transition:
      background var(--dur-fast) var(--ease),
      opacity var(--dur-fast) var(--ease);
  }
  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .primary {
    border: 1px solid var(--primary);
    background: var(--primary);
    color: var(--on-primary);
  }
  .primary:not(:disabled):hover {
    background: var(--primary-hover);
  }
  .ghost {
    border: 1px solid var(--border-strong);
    background: transparent;
  }
  .ghost:not(:disabled):hover {
    background: var(--active);
  }

  .status {
    margin: 0;
    padding-top: var(--space-2);
    border-top: 1px solid var(--border);
    font-size: 13px;
    color: var(--text-2);
  }
  .status.error {
    color: var(--text);
    font-weight: 500;
  }
</style>
