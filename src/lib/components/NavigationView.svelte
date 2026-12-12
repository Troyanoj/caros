<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import type { IconName } from "$lib/icons";
  import { app } from "$lib/stores/app.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { mapController } from "$lib/stores/map.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import {
    formatDistance,
    formatDuration,
    formatEta,
    formatSpeed,
    speedUnit,
  } from "$lib/format";
  import type { Place } from "$lib/types";

  let showSteps = $state(false);

  const nextStep = $derived(nav.nextStep);
  const turnIcon = $derived(maneuverIcon(nextStep?.maneuver ?? "straight"));
  const home = $derived(app.settings.places.home);
  const work = $derived(app.settings.places.work);
  const voiceOn = $derived(app.settings.voiceGuidance);

  function maneuverIcon(maneuver: string): IconName {
    if (maneuver.startsWith("turn-")) {
      const key = maneuver.slice(5);
      if (key === "sharp-left" || key === "slight-left" || key === "left") {
        return maneuver as IconName;
      }
      if (key === "sharp-right" || key === "slight-right" || key === "right") {
        return maneuver as IconName;
      }
      if (key === "uturn") return "uturn";
      return "straight";
    }
    if (maneuver.startsWith("fork-")) {
      return maneuver.includes("left") ? "fork-left" : "fork-right";
    }
    if (maneuver.startsWith("exit-")) {
      return maneuver.includes("left") ? "exit-left" : "exit-right";
    }
    switch (maneuver) {
      case "roundabout":
        return "roundabout";
      case "arrive":
        return "arrive";
      case "depart":
        return "depart";
      case "merge":
        return "merge";
      case "ramp":
        return "ramp";
      default:
        return "straight";
    }
  }

  function goPlace(place: Place): void {
    void nav.plan(place, false);
  }

  function start(): void {
    nav.start();
    mapController.recenter();
  }

  function clearRoute(): void {
    nav.clear();
  }

  function toggleVoice(): void {
    app.updateSettings((settings) => {
      settings.voiceGuidance = !settings.voiceGuidance;
    });
    if (!app.settings.voiceGuidance && "speechSynthesis" in window) {
      window.speechSynthesis.cancel();
    }
  }

  function requestClose(): void {
    if (nav.active) nav.stop();
    app.setView("home");
  }
</script>

<div class="nav-view">
  {#if nav.active}
    <div class="nav-top">
      <button class="nav-exit" onclick={requestClose} aria-label="Salir de la navegación">
        <Icon name="x" size={24} />
      </button>

      <div class="turn-banner">
        <div class="turn-icon"><Icon name={turnIcon} size={38} stroke={1.8} /></div>
        <div class="turn-text">
          <div class="turn-distance">
            {#if nav.arrived}
              Destino
            {:else}
              en {formatDistance(nav.distanceToManeuver, app.settings.units)}
            {/if}
          </div>
          <div class="turn-instruction">{nav.instruction}</div>
          {#if nextStep?.name}
            <div class="turn-street">{nextStep.name}</div>
          {/if}
        </div>
      </div>

      <button
        class="nav-voice"
        class:active={voiceOn}
        onclick={toggleVoice}
        aria-label={voiceOn ? "Silenciar indicaciones" : "Activar indicaciones"}
      >
        <Icon name={voiceOn ? "volume" : "volume-x"} size={22} />
      </button>
    </div>

    <div class="map-controls" class:with-banner={true}>
      <button
        class="map-ctl"
        class:active={mapController.following}
        onclick={() => mapController.recenter()}
        aria-label="Centrar en el coche"
      >
        <Icon name="locate" size={22} />
      </button>
      <button class="map-ctl" onclick={() => mapController.zoomBy(1)} aria-label="Acercar">
        <Icon name="plus" size={22} />
      </button>
      <button class="map-ctl" onclick={() => mapController.zoomBy(-1)} aria-label="Alejar">
        <Icon name="minus" size={22} />
      </button>
      <button
        class="map-ctl"
        class:active={mapController.pitchMode !== "flat"}
        onclick={() => mapController.cyclePitch()}
        aria-label="Cambiar inclinación"
      >
        <Icon name="compass" size={22} />
      </button>
    </div>

    {#if nav.offRoute}
      <div class="off-route card">
        <Icon name="alert-triangle" size={20} />
        <div>
          <strong>Fuera de ruta</strong>
          <span>Has salido del camino marcado.</span>
        </div>
        <button class="btn btn-soft" onclick={() => void nav.recalculate()}>
          <Icon name="refresh" size={18} /> Recalcular
        </button>
      </div>
    {/if}

    {#if nav.arrived}
      <div class="arrived card">
        <div class="arrived-icon"><Icon name="flag" size={28} /></div>
        <div>
          <strong>Has llegado a tu destino</strong>
          <span>{nav.destination?.name ?? ""}</span>
        </div>
        <button class="btn btn-primary" onclick={clearRoute}>Finalizar</button>
      </div>
    {/if}

    <div class="nav-bottom">
      <div class="eta-card">
        {#if nav.arrived}
          <div class="eta-arrived">Destino alcanzado</div>
        {:else}
          <div class="eta-row">
            <div class="eta-time">{formatDuration(nav.etaS)}</div>
            <div class="eta-arrival">{formatEta(nav.etaS, app.settings.clock24h)}</div>
          </div>
          <div class="eta-meta">
            <span>{formatDistance(nav.remainingM, app.settings.units)} restantes</span>
            <span class="eta-dot"></span>
            <span>{nav.instruction}</span>
          </div>
          <div class="route-progress">
            <span style={`width:${nav.progress * 100}%`}></span>
          </div>
        {/if}
      </div>

      <div class="speed-bubble">
        <div class="speed-number">
          {gps.isFixed ? formatSpeed(gps.speedKmh, app.settings.units) : "—"}
        </div>
        <div class="speed-unit">{speedUnit(app.settings.units)}</div>
        {#if gps.isDemo}
          <div class="speed-demo">DEMO</div>
        {/if}
      </div>
    </div>
  {:else}
    <div class="map-top">
      <button class="map-home" onclick={() => app.setView("home")} aria-label="Ir al inicio">
        <Icon name="chevron-left" size={24} />
      </button>

      <button class="map-search" onclick={() => app.openSearch("destination")}>
        <Icon name="search" size={22} />
        <span>¿A dónde vas?</span>
        <span class="map-search__hint">Buscar destino</span>
      </button>

      <button
        class="map-voice"
        class:active={voiceOn}
        onclick={toggleVoice}
        aria-label={voiceOn ? "Silenciar indicaciones" : "Activar indicaciones"}
      >
        <Icon name={voiceOn ? "volume" : "volume-x"} size={20} />
      </button>
    </div>

    <div class="map-controls" class:with-route={Boolean(nav.route)}>
      <button
        class="map-ctl"
        class:active={mapController.following}
        onclick={() => mapController.recenter()}
        aria-label="Centrar en el coche"
      >
        <Icon name="locate" size={22} />
      </button>
      <button class="map-ctl" onclick={() => mapController.zoomBy(1)} aria-label="Acercar">
        <Icon name="plus" size={22} />
      </button>
      <button class="map-ctl" onclick={() => mapController.zoomBy(-1)} aria-label="Alejar">
        <Icon name="minus" size={22} />
      </button>
      <button class="map-ctl" onclick={() => mapController.cyclePitch()} aria-label="Cambiar inclinación">
        <Icon name="compass" size={22} />
      </button>
    </div>

    {#if nav.planning}
      <div class="planning card">
        <span class="spinner"></span>
        <div>
          <strong>Calculando la mejor ruta…</strong>
          <span>{nav.destination?.name ?? ""}</span>
        </div>
      </div>
    {:else if nav.route && !nav.picked}
      <div class="route-sheet">
        <div class="route-sheet__head">
          <div class="route-dest">
            <span class="label">Destino</span>
            <strong>{nav.destination?.name ?? "Destino"}</strong>
            <span class="route-address">{nav.destination?.label ?? ""}</span>
          </div>
          <button class="icon-btn" onclick={clearRoute} aria-label="Cerrar ruta">
            <Icon name="x" size={20} />
          </button>
        </div>

        <div class="route-summary">
          <div class="route-stat">
            <span class="label">Distancia</span>
            <strong>{formatDistance(nav.route.distanceM, app.settings.units)}</strong>
          </div>
          <div class="route-stat">
            <span class="label">Tiempo</span>
            <strong>{formatDuration(nav.route.durationS)}</strong>
          </div>
          <div class="route-stat">
            <span class="label">Llegada</span>
            <strong>{formatEta(nav.route.durationS, app.settings.clock24h)}</strong>
          </div>
          <button class="btn btn-primary start-btn" onclick={start}>
            <Icon name="navigation" size={20} /> Iniciar
          </button>
        </div>

        <div class="route-actions">
          <button class="route-action" onclick={() => nav.toggleFavorite(nav.destination!)}>
            <Icon name={nav.isFavorite(nav.destination) ? "star" : "star"} size={18} />
            {nav.isFavorite(nav.destination) ? "En favoritos" : "Guardar"}
          </button>
          <button class="route-action" onclick={() => app.setView("home")}>
            <Icon name="home" size={18} /> Inicio
          </button>
          <button class="route-action" onclick={() => (showSteps = !showSteps)}>
            <Icon name={showSteps ? "chevron-up" : "list"} size={18} />
            {showSteps ? "Ocultar pasos" : `${nav.route.steps.length} pasos`}
          </button>
        </div>

        {#if showSteps}
          <div class="route-steps scroll-y">
            {#each nav.route.steps as step, index (index)}
              <div class="route-step">
                <span class="step-index">{index + 1}</span>
                <span class="step-icon"><Icon name={maneuverIcon(step.maneuver)} size={19} /></span>
                <span class="step-text">{step.instruction}</span>
                <span class="step-distance">{formatDistance(step.distanceM, app.settings.units)}</span>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {:else if !nav.route && !nav.picked}
      <div class="idle-bottom">
        <button class="idle-card" onclick={() => app.openSearch("destination")}>
          <span class="idle-icon accent"><Icon name="search" size={22} /></span>
          <span>
            <strong>Buscar destino</strong>
            <small>Direcciones, lugares y favoritos</small>
          </span>
        </button>
        <button class="idle-card" class:disabled={!home} onclick={() => (home ? goPlace(home) : app.toast("Guarda tu Casa desde un destino", "info"))}>
          <span class="idle-icon"><Icon name="home" size={22} /></span>
          <span>
            <strong>Casa</strong>
            <small>{home?.name ?? "Sin configurar"}</small>
          </span>
        </button>
        <button class="idle-card" class:disabled={!work} onclick={() => (work ? goPlace(work) : app.toast("Guarda tu Trabajo desde un destino", "info"))}>
          <span class="idle-icon"><Icon name="flag" size={22} /></span>
          <span>
            <strong>Trabajo</strong>
            <small>{work?.name ?? "Sin configurar"}</small>
          </span>
        </button>
      </div>
    {/if}

    {#if nav.picked}
      <div class="picked-sheet card">
        <div class="picked-head">
          <div class="picked-icon"><Icon name="map-pin" size={24} /></div>
          <div class="picked-text">
            <span class="label">Punto seleccionado</span>
            <strong>{nav.picked.name}</strong>
            <span class="picked-address">{nav.picked.label}</span>
          </div>
          <button class="icon-btn" onclick={() => nav.clearPick()} aria-label="Quitar selección">
            <Icon name="x" size={20} />
          </button>
        </div>

        {#if nav.picking}
          <div class="picked-loading">
            <span class="spinner"></span>
            <span>Buscando la dirección…</span>
          </div>
        {:else if nav.pickError}
          <p class="picked-error">{nav.pickError}</p>
        {/if}

        <div class="picked-coords">
          {nav.picked.lat.toFixed(6)}, {nav.picked.lon.toFixed(6)}
        </div>

        <div class="picked-actions">
          <button class="btn btn-primary" onclick={() => void nav.goToPicked()}>
            <Icon name="navigation" size={19} /> Ir
          </button>
          <button class="btn" onclick={() => nav.savePicked("home")}>
            <Icon name="home" size={18} /> Casa
          </button>
          <button class="btn" onclick={() => nav.savePicked("work")}>
            <Icon name="flag" size={18} /> Trabajo
          </button>
          <button class="btn" onclick={() => nav.savePicked("favorite")}>
            <Icon name="star" size={18} /> Favorito
          </button>
        </div>

        <p class="picked-hint">
          <Icon name="info" size={14} />
          «Casa» y «Trabajo» colocan una chincheta fija en el mapa para volver con un toque.
        </p>
      </div>
    {/if}

    {#if gps.isDemo}
      <div class="demo-badge">
        <Icon name="navigation" size={14} />
        Modo demo · GPS simulado
      </div>
    {/if}
  {/if}
</div>

<style>
  .nav-view {
    position: absolute;
    inset: 0;
    z-index: 3;
    pointer-events: none;
  }

  .nav-view button {
    pointer-events: auto;
  }

  .nav-top {
    position: absolute;
    top: calc(var(--status-h) + 12px);
    left: var(--page-pad);
    right: var(--page-pad);
    display: flex;
    align-items: flex-start;
    gap: 12px;
    pointer-events: none;
  }

  .nav-exit,
  .nav-voice,
  .map-home,
  .map-voice {
    display: grid;
    place-items: center;
    width: 58px;
    height: 58px;
    border-radius: 18px;
    background: rgba(9, 14, 23, 0.8);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: var(--text);
    backdrop-filter: blur(16px);
    box-shadow: var(--shadow-soft);
    flex: none;
    pointer-events: auto;
  }

  :global(.theme-light) .nav-exit,
  :global(.theme-light) .nav-voice,
  :global(.theme-light) .map-home,
  :global(.theme-light) .map-voice {
    background: rgba(255, 255, 255, 0.9);
    border-color: rgba(15, 35, 60, 0.12);
  }

  .nav-voice.active,
  .map-voice.active {
    color: var(--accent);
    border-color: rgba(var(--accent-rgb), 0.3);
  }

  .turn-banner {
    display: flex;
    align-items: center;
    gap: 14px;
    flex: 1;
    max-width: 720px;
    margin: 0 auto;
    padding: 12px 18px;
    border-radius: 22px;
    background: rgba(9, 14, 23, 0.88);
    border: 1px solid rgba(255, 255, 255, 0.12);
    backdrop-filter: blur(18px);
    box-shadow: var(--shadow);
    color: var(--text);
    pointer-events: auto;
  }

  :global(.theme-light) .turn-banner {
    background: rgba(255, 255, 255, 0.92);
    border-color: rgba(15, 35, 60, 0.12);
  }

  .turn-icon {
    display: grid;
    place-items: center;
    width: 58px;
    height: 58px;
    border-radius: 18px;
    background: linear-gradient(145deg, #4cc9f0, #2f7ef0);
    color: #071018;
    flex: none;
  }

  .turn-text {
    min-width: 0;
  }

  .turn-distance {
    color: var(--accent);
    font-size: 0.76rem;
    font-weight: 750;
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }

  .turn-instruction {
    margin-top: 2px;
    font-size: 1.08rem;
    font-weight: 700;
    line-height: 1.2;
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .turn-street {
    margin-top: 2px;
    color: var(--text-2);
    font-size: 0.78rem;
  }

  .map-controls {
    position: absolute;
    right: var(--page-pad);
    bottom: calc(var(--dock-h) + 20px);
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 6;
    pointer-events: none;
  }

  .map-controls.with-banner {
    bottom: 120px;
  }

  .map-ctl {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border-radius: 15px;
    background: rgba(9, 14, 23, 0.82);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: var(--text);
    backdrop-filter: blur(14px);
    box-shadow: var(--shadow-soft);
    pointer-events: auto;
  }

  :global(.theme-light) .map-ctl {
    background: rgba(255, 255, 255, 0.9);
    border-color: rgba(15, 35, 60, 0.12);
  }

  .map-ctl:active {
    transform: scale(0.93);
  }

  .map-ctl.active {
    color: var(--accent);
    border-color: rgba(var(--accent-rgb), 0.32);
  }

  .nav-bottom {
    position: absolute;
    left: var(--page-pad);
    right: var(--page-pad);
    bottom: 20px;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    pointer-events: none;
  }

  .eta-card {
    width: min(460px, 55vw);
    padding: 14px 18px;
    border-radius: 22px;
    background: rgba(9, 14, 23, 0.84);
    border: 1px solid rgba(255, 255, 255, 0.12);
    backdrop-filter: blur(18px);
    box-shadow: var(--shadow);
    pointer-events: auto;
  }

  :global(.theme-light) .eta-card {
    background: rgba(255, 255, 255, 0.92);
    border-color: rgba(15, 35, 60, 0.12);
  }

  .eta-row {
    display: flex;
    align-items: baseline;
    gap: 12px;
  }

  .eta-time {
    font-size: 1.8rem;
    line-height: 1;
    font-weight: 800;
    letter-spacing: -0.03em;
  }

  .eta-arrival {
    color: var(--text-2);
    font-size: 0.84rem;
    font-weight: 600;
  }

  .eta-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
    color: var(--text-2);
    font-size: 0.76rem;
    font-weight: 550;
    min-width: 0;
  }

  .eta-meta span:last-child {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .eta-dot {
    width: 3px;
    height: 3px;
    border-radius: 50%;
    background: var(--text-3);
    flex: none;
  }

  .route-progress {
    height: 5px;
    margin-top: 10px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    overflow: hidden;
  }

  .route-progress span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transition: width 0.5s ease;
  }

  .eta-arrived {
    color: var(--green);
    font-weight: 700;
    font-size: 1rem;
  }

  .speed-bubble {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    width: 116px;
    height: 116px;
    border-radius: 50%;
    background: rgba(9, 14, 23, 0.9);
    border: 3px solid rgba(var(--accent-rgb), 0.6);
    color: var(--text);
    box-shadow: var(--shadow), inset 0 0 30px rgba(var(--accent-rgb), 0.1);
    pointer-events: auto;
    flex: none;
  }

  :global(.theme-light) .speed-bubble {
    background: rgba(255, 255, 255, 0.94);
  }

  .speed-number {
    font-size: 2.35rem;
    line-height: 0.9;
    font-weight: 850;
    letter-spacing: -0.05em;
    font-variant-numeric: tabular-nums;
  }

  .speed-unit {
    color: var(--text-2);
    font-size: 0.66rem;
    font-weight: 700;
  }

  .speed-demo {
    margin-top: 2px;
    color: var(--amber);
    font-size: 0.52rem;
    font-weight: 800;
    letter-spacing: 0.12em;
  }

  .off-route,
  .arrived {
    position: absolute;
    left: 50%;
    bottom: 154px;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 18px;
    border-color: rgba(251, 191, 36, 0.35);
    color: var(--amber);
    pointer-events: auto;
    z-index: 7;
  }

  .off-route div,
  .arrived div {
    display: flex;
    flex-direction: column;
    gap: 2px;
    color: var(--text);
  }

  .off-route span,
  .arrived span {
    color: var(--text-2);
    font-size: 0.78rem;
  }

  .arrived {
    border-color: rgba(52, 211, 153, 0.35);
    color: var(--green);
  }

  .arrived-icon {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 14px;
    background: rgba(52, 211, 153, 0.13);
    color: var(--green);
    flex: none;
  }

  .map-top {
    position: absolute;
    top: calc(var(--status-h) + 12px);
    left: var(--page-pad);
    right: var(--page-pad);
    display: flex;
    align-items: center;
    gap: 12px;
    z-index: 5;
    pointer-events: none;
  }

  .map-search {
    flex: 1;
    max-width: 560px;
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 58px;
    padding: 0 18px;
    border-radius: 18px;
    background: rgba(9, 14, 23, 0.84);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: var(--text);
    backdrop-filter: blur(18px);
    box-shadow: var(--shadow-soft);
    text-align: left;
    pointer-events: auto;
  }

  :global(.theme-light) .map-search {
    background: rgba(255, 255, 255, 0.92);
    border-color: rgba(15, 35, 60, 0.12);
  }

  .map-search > span:first-of-type {
    font-size: 1rem;
    font-weight: 650;
  }

  .map-search__hint {
    margin-left: auto;
    color: var(--text-3);
    font-size: 0.72rem;
    font-weight: 550;
  }

  .map-voice {
    margin-left: auto;
  }

  .route-sheet {
    position: absolute;
    left: var(--page-pad);
    right: calc(var(--page-pad) + 76px);
    bottom: 20px;
    max-width: 760px;
    padding: 18px;
    border-radius: 26px;
    background: rgba(9, 14, 23, 0.9);
    border: 1px solid rgba(255, 255, 255, 0.12);
    backdrop-filter: blur(20px);
    box-shadow: var(--shadow);
    pointer-events: auto;
    z-index: 6;
  }

  :global(.theme-light) .route-sheet {
    background: rgba(255, 255, 255, 0.95);
    border-color: rgba(15, 35, 60, 0.12);
  }

  .route-sheet__head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .route-dest {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .route-dest strong {
    font-size: 1.22rem;
    font-weight: 750;
    letter-spacing: -0.02em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .route-address {
    color: var(--text-2);
    font-size: 0.78rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .route-summary {
    display: flex;
    align-items: flex-end;
    gap: 24px;
    margin-top: 14px;
  }

  .route-stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .route-stat strong {
    font-size: 1.25rem;
    font-weight: 750;
    letter-spacing: -0.02em;
  }

  .start-btn {
    margin-left: auto;
    min-width: 150px;
    height: 58px;
  }

  .route-actions {
    display: flex;
    gap: 8px;
    margin-top: 14px;
    padding-top: 12px;
    border-top: 1px solid var(--border);
    flex-wrap: wrap;
  }

  .route-action {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 42px;
    padding: 0 13px;
    border-radius: 12px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text-2);
    font-size: 0.78rem;
    font-weight: 650;
  }

  .route-action:active {
    transform: scale(0.96);
  }

  .route-steps {
    max-height: 190px;
    margin-top: 12px;
    border-top: 1px solid var(--border);
    padding-top: 8px;
  }

  .route-step {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 4px;
    border-bottom: 1px solid var(--border);
    font-size: 0.8rem;
    color: var(--text-2);
  }

  .route-step:last-child {
    border-bottom: 0;
  }

  .step-index {
    width: 18px;
    color: var(--text-3);
    font-size: 0.66rem;
    font-weight: 700;
    flex: none;
  }

  .step-icon {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 9px;
    background: var(--surface-2);
    color: var(--accent);
    flex: none;
  }

  .step-text {
    flex: 1;
    color: var(--text);
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .step-distance {
    color: var(--text-3);
    font-size: 0.7rem;
    flex: none;
  }

  .idle-bottom {
    position: absolute;
    left: var(--page-pad);
    right: var(--page-pad);
    bottom: 20px;
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    pointer-events: none;
  }

  .idle-card {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 10px 14px 10px 10px;
    border-radius: 18px;
    background: rgba(9, 14, 23, 0.84);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: var(--text);
    text-align: left;
    backdrop-filter: blur(16px);
    box-shadow: var(--shadow-soft);
    pointer-events: auto;
    min-height: 64px;
  }

  :global(.theme-light) .idle-card {
    background: rgba(255, 255, 255, 0.92);
    border-color: rgba(15, 35, 60, 0.12);
  }

  .idle-card:active {
    transform: scale(0.97);
  }

  .idle-card.disabled {
    opacity: 0.6;
  }

  .idle-icon {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: 13px;
    background: var(--surface-2);
    color: var(--text-2);
    flex: none;
  }

  .idle-icon.accent {
    background: rgba(var(--accent-rgb), 0.13);
    color: var(--accent);
  }

  .idle-card span:last-child {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }

  .idle-card strong {
    font-size: 0.84rem;
  }

  .idle-card small {
    color: var(--text-3);
    font-size: 0.68rem;
    max-width: 140px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .planning {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 18px 22px;
    pointer-events: auto;
  }

  .planning div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .planning strong {
    font-size: 0.95rem;
  }

  .planning span {
    color: var(--text-2);
    font-size: 0.78rem;
  }

  .spinner {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: 3px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
    flex: none;
  }

  .demo-badge {
    position: absolute;
    right: var(--page-pad);
    top: calc(var(--status-h) + 82px);
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-radius: 999px;
    background: rgba(251, 191, 36, 0.12);
    border: 1px solid rgba(251, 191, 36, 0.28);
    color: var(--amber);
    font-size: 0.66rem;
    font-weight: 700;
    backdrop-filter: blur(10px);
  }

  .picked-sheet {
    position: absolute;
    left: var(--page-pad);
    right: calc(var(--page-pad) + 76px);
    bottom: 20px;
    max-width: 660px;
    padding: 16px 18px;
    z-index: 8;
    background: var(--surface-solid);
    border-color: var(--border-strong);
    backdrop-filter: blur(20px);
    pointer-events: auto;
  }

  .picked-head {
    display: flex;
    align-items: flex-start;
    gap: 12px;
  }

  .picked-icon {
    display: grid;
    place-items: center;
    width: 48px;
    height: 48px;
    border-radius: 15px;
    background: rgba(251, 113, 133, 0.14);
    color: #fb7185;
    flex: none;
  }

  .picked-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
    min-width: 0;
  }

  .picked-text strong {
    font-size: 1.1rem;
    font-weight: 750;
    letter-spacing: -0.02em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .picked-address {
    color: var(--text-2);
    font-size: 0.78rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .picked-head .icon-btn {
    width: 42px;
    height: 42px;
    border-radius: 12px;
    flex: none;
  }

  .picked-loading {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    color: var(--text-2);
    font-size: 0.76rem;
  }

  .picked-loading .spinner {
    width: 16px;
    height: 16px;
    border-width: 2px;
  }

  .picked-error {
    margin-top: 8px;
    color: var(--amber);
    font-size: 0.72rem;
  }

  .picked-coords {
    margin-top: 8px;
    color: var(--text-3);
    font-size: 0.68rem;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
  }

  .picked-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 12px;
    padding-top: 12px;
    border-top: 1px solid var(--border);
  }

  .picked-actions .btn {
    min-height: 44px;
    padding: 0 13px;
    font-size: 0.76rem;
  }

  .picked-actions .btn-primary {
    min-width: 92px;
  }

  .picked-hint {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    margin-top: 10px;
    color: var(--text-3);
    font-size: 0.66rem;
    line-height: 1.35;
  }

  @media (max-width: 900px) {
    .turn-banner {
      max-width: none;
    }
    .map-search__hint {
      display: none;
    }
    .route-sheet {
      right: var(--page-pad);
      bottom: 84px;
      max-width: none;
    }
    .route-summary {
      gap: 16px;
    }
    .start-btn {
      min-width: 120px;
    }
    .map-controls {
      bottom: 76px;
    }
    .route-actions {
      display: none;
    }
  }

  @media (max-height: 700px) {
    .nav-bottom {
      bottom: 14px;
    }
    .speed-bubble {
      width: 96px;
      height: 96px;
    }
    .speed-number {
      font-size: 1.9rem;
    }
    .turn-icon {
      width: 48px;
      height: 48px;
    }
    .turn-banner {
      padding: 10px 14px;
    }
    .turn-instruction {
      font-size: 0.98rem;
    }
  }
</style>
