<script lang="ts">
  import { onMount, tick } from "svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { app } from "$lib/stores/app.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { weather } from "$lib/stores/weather.svelte";
  import { formatDistance } from "$lib/format";
  import { haversine } from "$lib/geo";
  import type { Place } from "$lib/types";

  let query = $state(app.searchSeed);
  let inputEl = $state<HTMLInputElement | null>(null);
  let favoriteBusy = $state<string | null>(null);

  const mode = $derived(app.searchMode);
  const hasQuery = $derived(query.trim().length >= 2);
  const recents = $derived(app.settings.recent.slice(0, 5));
  const favorites = $derived(app.settings.favorites.slice(0, 4));

  onMount(() => {
    tick().then(() => inputEl?.focus());
    return () => nav.clearSearch();
  });

  $effect(() => {
    const current = query;
    const timer = setTimeout(() => {
      if (current.trim().length >= 2) void nav.search(current);
      else nav.clearSearch();
    }, 280);
    return () => clearTimeout(timer);
  });

  function close(): void {
    app.closeSearch();
  }

  function distanceTo(place: Place): string | null {
    if (!gps.position) return null;
    const meters = haversine(
      [gps.position.lon, gps.position.lat],
      [place.lon, place.lat],
    );
    return formatDistance(meters, app.settings.units);
  }

  async function choose(place: Place): Promise<void> {
    if (mode === "city") {
      app.closeSearch();
      await weather.setLocation(place);
      return;
    }
    app.closeSearch();
    app.setView("map");
    await nav.plan(place, false);
  }

  function goSaved(place: Place | null): void {
    if (!place) {
      app.toast("Aún no has guardado este lugar", "info");
      return;
    }
    void choose(place);
  }

  function toggleFavorite(event: MouseEvent, place: Place): void {
    event.stopPropagation();
    favoriteBusy = place.id;
    nav.toggleFavorite(place);
    favoriteBusy = null;
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.preventDefault();
      close();
    }
    if (event.key === "Enter" && nav.searchResults.length > 0) {
      event.preventDefault();
      void choose(nav.searchResults[0]);
    }
  }
</script>

<svelte:window on:keydown={onKeydown} />

<div class="search-overlay" role="dialog" aria-modal="true" aria-label="Buscar">
  <button class="search-backdrop" onclick={close} aria-label="Cerrar búsqueda"></button>

  <div class="search-panel">
    <div class="search-head">
      <button class="icon-btn" onclick={close} aria-label="Volver">
        <Icon name="chevron-left" size={22} />
      </button>
      <div class="search-title">
        <span class="label">{mode === "city" ? "Ubicación del clima" : "Navegación"}</span>
        <h2>{mode === "city" ? "Elige una ciudad" : "¿A dónde vas?"}</h2>
      </div>
    </div>

    <div class="search-input">
      <Icon name="search" size={24} />
      <input
        bind:this={inputEl}
        bind:value={query}
        type="search"
        placeholder={mode === "city" ? "Busca una ciudad o lugar…" : "Busca una dirección o lugar…"}
        autocomplete="off"
        spellcheck="false"
      />
      {#if query}
        <button class="clear" onclick={() => (query = "")} aria-label="Borrar">
          <Icon name="x" size={18} />
        </button>
      {/if}
    </div>

    <div class="search-body scroll-y">
      {#if hasQuery}
        {#if nav.searching}
          <div class="search-status">
            <span class="spinner"></span>
            <span>Buscando lugares…</span>
          </div>
        {:else if nav.searchError}
          <div class="search-status error">
            <Icon name="wifi-off" size={20} />
            <div>
              <strong>No se pudo buscar</strong>
              <p>{nav.searchError}</p>
            </div>
          </div>
          {#if recents.length}
            <div class="saved-section">
              <span class="label">Mientras tanto</span>
              {#each recents as place (place.id)}
                <button class="result" onclick={() => void choose(place)}>
                  <span class="result-icon"><Icon name="clock" size={20} /></span>
                  <span class="result-text">
                    <strong>{place.name}</strong>
                    <small>{place.label}</small>
                  </span>
                  <Icon name="chevron-right" size={18} />
                </button>
              {/each}
            </div>
          {/if}
        {:else if nav.searchResults.length === 0}
          <div class="search-status empty">
            <Icon name="search" size={24} />
            <div>
              <strong>Sin resultados</strong>
              <p>Prueba con el nombre de una calle, un barrio o un lugar conocido.</p>
            </div>
          </div>
        {:else}
          <div class="results">
            {#each nav.searchResults as place (place.id)}
              <div
                class="result"
                role="button"
                tabindex="0"
                onclick={() => void choose(place)}
                onkeydown={(event) => {
                  if (event.key === "Enter" || event.key === " ") void choose(place);
                }}
              >
                <span class="result-icon"><Icon name="map-pin" size={20} /></span>
                <span class="result-text">
                  <strong>{place.name}</strong>
                  <small>{place.label || place.category}</small>
                </span>
                <span class="result-meta">
                  {#if distanceTo(place)}
                    <span>{distanceTo(place)}</span>
                  {/if}
                  <button
                    class="star-btn"
                    class:active={nav.isFavorite(place)}
                    onclick={(event) => toggleFavorite(event, place)}
                    aria-label={nav.isFavorite(place) ? "Quitar de favoritos" : "Añadir a favoritos"}
                  >
                    <Icon name="star" size={18} />
                  </button>
                </span>
              </div>
            {/each}
          </div>
        {/if}
      {:else}
        <div class="saved-section">
          <span class="label">Accesos rápidos</span>
          <div class="saved-grid">
            <button class="saved-card" onclick={() => goSaved(app.settings.places.home)}>
              <span class="saved-icon"><Icon name="home" size={20} /></span>
              <span>
                <strong>Casa</strong>
                <small>{app.settings.places.home?.name ?? "Sin configurar"}</small>
              </span>
            </button>
            <button class="saved-card" onclick={() => goSaved(app.settings.places.work)}>
              <span class="saved-icon"><Icon name="flag" size={20} /></span>
              <span>
                <strong>Trabajo</strong>
                <small>{app.settings.places.work?.name ?? "Sin configurar"}</small>
              </span>
            </button>
          </div>
        </div>

        {#if favorites.length}
          <div class="saved-section">
            <span class="label">Favoritos</span>
            {#each favorites as place (place.id)}
              <button class="result" onclick={() => void choose(place)}>
                <span class="result-icon"><Icon name="star" size={20} /></span>
                <span class="result-text">
                  <strong>{place.name}</strong>
                  <small>{place.label}</small>
                </span>
                <Icon name="chevron-right" size={18} />
              </button>
            {/each}
          </div>
        {/if}

        {#if recents.length}
          <div class="saved-section">
            <span class="label">Recientes</span>
            {#each recents as place (place.id)}
              <button class="result" onclick={() => void choose(place)}>
                <span class="result-icon"><Icon name="clock" size={20} /></span>
                <span class="result-text">
                  <strong>{place.name}</strong>
                  <small>{place.label}</small>
                </span>
                <span class="result-meta">{distanceTo(place) ?? ""}</span>
              </button>
            {/each}
          </div>
        {/if}

        {#if !favorites.length && !recents.length}
          <div class="search-hint">
            <Icon name="map-pin" size={22} />
            <p>
              Busca un destino para empezar. Los sitios que visites aparecerán aquí para
              volver con un toque.
            </p>
          </div>
        {/if}
      {/if}
    </div>

    <div class="search-foot">
      <Icon name={mode === "city" ? "weather" : "navigation"} size={16} />
      <span>
        {mode === "city"
          ? "El clima y la hora se ajustarán a la ciudad elegida"
          : "Datos de mapas © OpenStreetMap · Búsqueda con Photon · Rutas con OSRM"}
      </span>
    </div>
  </div>
</div>

<style>
  .search-overlay {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    padding: 3vh 3vw;
  }

  .search-backdrop {
    position: absolute;
    inset: 0;
    background: rgba(3, 6, 12, 0.66);
    backdrop-filter: blur(6px);
  }

  :global(.theme-light) .search-backdrop {
    background: rgba(80, 100, 125, 0.35);
  }

  .search-panel {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    width: min(820px, 94vw);
    max-height: 92vh;
    border-radius: 28px;
    background: var(--surface-solid);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow);
    overflow: hidden;
    animation: slide-up 0.28s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  .search-head {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 18px 20px 12px;
  }

  .search-title h2 {
    font-size: 1.25rem;
    font-weight: 750;
    letter-spacing: -0.02em;
    margin-top: 1px;
  }

  .search-input {
    display: flex;
    align-items: center;
    gap: 12px;
    margin: 4px 20px 12px;
    padding: 0 16px;
    min-height: 60px;
    border-radius: 18px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text-3);
  }

  .search-input input {
    flex: 1;
    min-height: 58px;
    border: 0;
    background: transparent;
    box-shadow: none;
    padding: 0;
    font-size: 1.08rem;
    font-weight: 550;
  }

  .search-input input:focus {
    box-shadow: none;
  }

  .clear {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.08);
    color: var(--text-2);
  }

  .search-body {
    flex: 1;
    min-height: 0;
    padding: 0 20px 12px;
  }

  .search-status {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 26px 8px;
    color: var(--text-2);
    font-size: 0.9rem;
  }

  .search-status strong {
    display: block;
    color: var(--text);
    font-size: 0.98rem;
    margin-bottom: 3px;
  }

  .search-status p {
    color: var(--text-2);
    font-size: 0.82rem;
    line-height: 1.4;
  }

  .search-status.error {
    color: var(--amber);
  }

  .search-status.empty {
    color: var(--text-3);
  }

  .spinner {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 2.5px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
    flex: none;
  }

  .results {
    display: flex;
    flex-direction: column;
  }

  .result {
    display: flex;
    align-items: center;
    gap: 13px;
    width: 100%;
    padding: 12px 8px;
    border-top: 1px solid var(--border);
    text-align: left;
    color: var(--text);
    border-radius: 12px;
    transition: background 0.12s ease;
  }

  .result:first-child {
    border-top: 0;
  }

  .result:active {
    background: var(--surface-2);
  }

  .result-icon {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 13px;
    background: var(--surface-2);
    color: var(--accent);
    flex: none;
  }

  .result-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    flex: 1;
  }

  .result-text strong {
    font-size: 0.96rem;
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .result-text small {
    color: var(--text-2);
    font-size: 0.78rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .result-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text-3);
    font-size: 0.76rem;
    font-weight: 600;
    flex: none;
  }

  .star-btn {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 12px;
    color: var(--text-3);
    background: transparent;
  }

  .star-btn.active {
    color: var(--amber);
    background: rgba(251, 191, 36, 0.12);
  }

  .saved-section {
    margin-top: 14px;
  }

  .saved-section .label {
    display: block;
    margin-bottom: 6px;
  }

  .saved-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    margin: 4px 0 12px;
  }

  .saved-card {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 12px;
    border-radius: 16px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    text-align: left;
  }

  .saved-icon {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 12px;
    background: rgba(var(--accent-rgb), 0.12);
    color: var(--accent);
    flex: none;
  }

  .saved-card span:last-child {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }

  .saved-card strong {
    font-size: 0.86rem;
  }

  .saved-card small {
    color: var(--text-2);
    font-size: 0.7rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .search-hint {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    margin: 18px 4px;
    padding: 16px;
    border-radius: 16px;
    background: var(--surface-2);
    color: var(--text-2);
    font-size: 0.84rem;
    line-height: 1.45;
  }

  .search-foot {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 22px 16px;
    border-top: 1px solid var(--border);
    color: var(--text-3);
    font-size: 0.68rem;
    line-height: 1.35;
  }

  @media (max-width: 700px) {
    .search-overlay {
      padding: 0;
      align-items: stretch;
    }
    .search-panel {
      width: 100%;
      max-height: none;
      border-radius: 0;
    }
    .saved-grid {
      grid-template-columns: 1fr;
    }
    .result-meta > span {
      display: none;
    }
  }
</style>
