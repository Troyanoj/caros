<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { api } from "$lib/api";
  import { app } from "$lib/stores/app.svelte";
  import { player } from "$lib/stores/player.svelte";
  import type { DirListing } from "$lib/types";

  let listing = $state<DirListing | null>(null);
  let loading = $state(false);
  let error = $state<string | null>(null);

  onMount(() => {
    void load(null);
  });

  async function load(path: string | null): Promise<void> {
    loading = true;
    error = null;
    try {
      listing = await api.listDir(path);
    } catch (cause) {
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      loading = false;
    }
  }

  function close(): void {
    app.folderPickerOpen = false;
  }

  function chooseCurrent(): void {
    if (!listing) return;
    if (app.folderPickerPurpose === "music") {
      const dir = listing.path;
      if (app.settings.music.dirs.includes(dir)) {
        app.toast("Esa carpeta ya está en la biblioteca", "info");
        close();
        return;
      }
      app.updateSettings((settings) => {
        settings.music.dirs = [...settings.music.dirs, dir];
      });
      void player.loadLibrary(true);
      app.toast("Carpeta añadida a la música", "success");
      close();
    } else {
      app.toast("Copia el archivo .mbtiles en esta carpeta y reinicia CarOS", "info", 6000);
      close();
    }
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape") close();
  }
</script>

<svelte:window on:keydown={onKeydown} />

<div class="picker-overlay" role="dialog" aria-modal="true" aria-label="Elegir carpeta">
  <button class="picker-backdrop" onclick={close} aria-label="Cerrar"></button>

  <div class="picker-panel">
    <div class="picker-head">
      <div class="picker-icon"><Icon name="folder-open" size={24} /></div>
      <div>
        <span class="label">Biblioteca</span>
        <h2>Elegir carpeta de música</h2>
      </div>
      <button class="icon-btn" onclick={close} aria-label="Cerrar">
        <Icon name="x" size={20} />
      </button>
    </div>

    <div class="path-bar">
      <button
        class="path-up"
        disabled={!listing?.parent}
        onclick={() => void load(listing?.parent ?? null)}
        aria-label="Subir un nivel"
      >
        <Icon name="chevron-left" size={20} />
      </button>
      <span class="path-text" title={listing?.path ?? ""}>{listing?.path ?? "Cargando…"}</span>
      <button class="path-home" onclick={() => void load(null)} aria-label="Ir al inicio">
        <Icon name="home" size={18} />
      </button>
    </div>

    <div class="picker-body scroll-y">
      {#if loading}
        <div class="picker-state">
          <span class="spinner"></span>
          <span>Leyendo carpetas…</span>
        </div>
      {:else if error}
        <div class="picker-state error">
          <Icon name="alert-triangle" size={22} />
          <div>
            <strong>No se pudo abrir la carpeta</strong>
            <p>{error}</p>
            <button class="btn btn-soft" onclick={() => void load(listing?.path ?? null)}>Reintentar</button>
          </div>
        </div>
      {:else if listing}
        {#each listing.entries as entry (entry.path)}
          <button class="dir-row" onclick={() => void load(entry.path)}>
            <span class="dir-icon"><Icon name="folder" size={20} /></span>
            <span class="dir-name">{entry.name}</span>
            <Icon name="chevron-right" size={18} />
          </button>
        {:else}
          <div class="picker-state">
            <Icon name="folder" size={22} />
            <span>Esta carpeta no tiene subcarpetas visibles.</span>
          </div>
        {/each}
      {/if}
    </div>

    <div class="picker-foot">
      <span class="picker-hint">
        <Icon name="info" size={15} />
        Se escanearán MP3, FLAC, M4A, OGG, OPUS y WAV.
      </span>
      <div class="picker-actions">
        <button class="btn" onclick={close}>Cancelar</button>
        <button class="btn btn-primary" disabled={!listing || loading} onclick={chooseCurrent}>
          <Icon name="check" size={18} /> Usar esta carpeta
        </button>
      </div>
    </div>
  </div>
</div>

<style>
  .picker-overlay {
    position: fixed;
    inset: 0;
    z-index: 70;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 4vh 4vw;
  }

  .picker-backdrop {
    position: absolute;
    inset: 0;
    background: rgba(3, 6, 12, 0.72);
    backdrop-filter: blur(8px);
  }

  .picker-panel {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    width: min(720px, 92vw);
    max-height: 86vh;
    border-radius: 26px;
    background: var(--surface-solid);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow);
    overflow: hidden;
    animation: slide-up 0.25s ease both;
  }

  .picker-head {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 18px 20px 12px;
  }

  .picker-head h2 {
    margin-top: 2px;
    font-size: 1.15rem;
    font-weight: 750;
    letter-spacing: -0.02em;
  }

  .picker-icon {
    display: grid;
    place-items: center;
    width: 50px;
    height: 50px;
    border-radius: 15px;
    background: rgba(var(--accent-rgb), 0.12);
    color: var(--accent);
    flex: none;
  }

  .picker-head .icon-btn {
    margin-left: auto;
    width: 42px;
    height: 42px;
    border-radius: 12px;
  }

  .path-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 20px 10px;
    padding: 6px;
    border-radius: 14px;
    background: var(--surface-2);
    border: 1px solid var(--border);
  }

  .path-up,
  .path-home {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 10px;
    background: var(--surface-3);
    color: var(--text-2);
    flex: none;
  }

  .path-up:disabled {
    opacity: 0.35;
  }

  .path-text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-2);
    font-size: 0.78rem;
    font-weight: 550;
    direction: rtl;
    text-align: left;
  }

  .picker-body {
    flex: 1;
    min-height: 200px;
    max-height: 46vh;
    padding: 0 20px 12px;
  }

  .dir-row {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 10px 8px;
    border-radius: 12px;
    border-bottom: 1px solid var(--border);
    text-align: left;
    color: var(--text);
  }

  .dir-row:active {
    background: var(--surface-2);
  }

  .dir-icon {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: 12px;
    background: var(--surface-2);
    color: var(--accent);
    flex: none;
  }

  .dir-name {
    flex: 1;
    font-size: 0.88rem;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .picker-state {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 26px 12px;
    color: var(--text-3);
    font-size: 0.84rem;
  }

  .picker-state div {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .picker-state strong {
    color: var(--text);
    font-size: 0.94rem;
  }

  .picker-state.error {
    color: var(--amber);
  }

  .spinner {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 2.5px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }

  .picker-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 12px 20px 16px;
    border-top: 1px solid var(--border);
    flex-wrap: wrap;
  }

  .picker-hint {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    color: var(--text-3);
    font-size: 0.68rem;
  }

  .picker-actions {
    display: flex;
    gap: 8px;
    margin-left: auto;
  }

  .picker-actions .btn {
    min-height: 44px;
    font-size: 0.78rem;
  }

  @media (max-width: 640px) {
    .picker-overlay {
      padding: 0;
    }
    .picker-panel {
      width: 100%;
      height: 100%;
      max-height: none;
      border-radius: 0;
    }
    .picker-body {
      max-height: none;
    }
  }
</style>
