<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { app } from "$lib/stores/app.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { formatCoordinate } from "$lib/geo";
  import {
    compassLabel,
    formatDistance,
    formatDuration,
    formatSpeed,
    formatTime,
    formatUptime,
    speedUnit,
  } from "$lib/format";

  const speed = $derived(gps.speedKmh);
  const maxSpeed = 180;
  const fraction = $derived(Math.min(1, Math.max(0, speed / maxSpeed)));
  const circumference = 2 * Math.PI * 92;
  const arc = circumference * 0.75;
  const dashOffset = $derived(arc * (1 - fraction));
  const statusText = $derived(
    gps.isDemo
      ? "GPS simulado"
      : gps.state.status === "ok"
        ? "GPS conectado"
        : gps.state.status === "disabled"
          ? "GPS desactivado"
          : gps.state.status === "error"
            ? "Error de GPS"
            : "Buscando señal",
  );
</script>

<div class="trip-view">
  <div class="trip-scrim"></div>

  <div class="trip-content">
    <section class="speed-panel">
      <div class="speed-head">
        <div>
          <span class="label">Cuadro de instrumentos</span>
          <h1>Viaje</h1>
        </div>
        <span class="status-badge" class:demo={gps.isDemo} class:off={!gps.isFixed}>
          <span class="dot" class:amber={gps.isDemo} class:red={!gps.isFixed && !gps.isDemo}></span>
          {statusText}
        </span>
      </div>

      <div class="speedometer">
        <svg viewBox="0 0 240 240" aria-hidden="true">
          <circle
            cx="120"
            cy="120"
            r="92"
            fill="none"
            stroke="rgba(255,255,255,.1)"
            stroke-width="14"
            stroke-linecap="round"
            stroke-dasharray={`${arc} ${circumference}`}
            transform="rotate(135 120 120)"
          />
          <circle
            cx="120"
            cy="120"
            r="92"
            fill="none"
            stroke="url(#speedGradient)"
            stroke-width="14"
            stroke-linecap="round"
            stroke-dasharray={`${arc} ${circumference}`}
            stroke-dashoffset={dashOffset}
            transform="rotate(135 120 120)"
          />
          <defs>
            <linearGradient id="speedGradient" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stop-color="#4cc9f0" />
              <stop offset="65%" stop-color="#3b82f6" />
              <stop offset="100%" stop-color="#a78bfa" />
            </linearGradient>
          </defs>
        </svg>
        <div class="speed-center">
          <div class="speed-number">
            {gps.isFixed ? formatSpeed(speed, app.settings.units) : "—"}
          </div>
          <div class="speed-unit">{speedUnit(app.settings.units)}</div>
          <div class="speed-sub">
            {#if gps.satellites != null}
              {gps.satellites} satélites
            {:else}
              Sin datos
            {/if}
          </div>
        </div>
      </div>

      <div class="speed-actions">
        <button class="btn btn-soft" onclick={() => gps.resetTrip()}>
          <Icon name="refresh" size={18} /> Reiniciar viaje
        </button>
        <button class="btn" onclick={() => app.setView("map")}>
          <Icon name="map" size={18} /> Ir al mapa
        </button>
      </div>
    </section>

    <section class="trip-side">
      <div class="trip-grid">
        <div class="stat-card">
          <span class="stat-icon"><Icon name="route" size={20} /></span>
          <span class="stat-label">Distancia</span>
          <strong>{formatDistance(gps.trip.distanceM, app.settings.units)}</strong>
          <small>recorrida en este viaje</small>
        </div>
        <div class="stat-card">
          <span class="stat-icon"><Icon name="clock" size={20} /></span>
          <span class="stat-label">Tiempo</span>
          <strong>{formatDuration(gps.trip.movingS)}</strong>
          <small>en movimiento</small>
        </div>
        <div class="stat-card">
          <span class="stat-icon"><Icon name="speed" size={20} /></span>
          <span class="stat-label">Media</span>
          <strong>{formatSpeed(gps.trip.avgKmh, app.settings.units)} <em>{speedUnit(app.settings.units)}</em></strong>
          <small>velocidad media</small>
        </div>
        <div class="stat-card">
          <span class="stat-icon"><Icon name="arrow-up-right" size={20} /></span>
          <span class="stat-label">Máxima</span>
          <strong>{formatSpeed(gps.trip.maxKmh, app.settings.units)} <em>{speedUnit(app.settings.units)}</em></strong>
          <small>velocidad punta</small>
        </div>
      </div>

      <div class="compass-card">
        <div class="compass">
          <div class="compass-ring" style={`transform: rotate(${-gps.heading}deg)`}>
            <span class="north">N</span>
            <span class="east">E</span>
            <span class="south">S</span>
            <span class="west">O</span>
            <div class="needle"></div>
          </div>
          <div class="compass-center">{compassLabel(gps.heading)}</div>
        </div>
        <div class="compass-info">
          <span class="label">Rumbo</span>
          <strong>{Math.round(gps.heading)}° {compassLabel(gps.heading)}</strong>
          <span class="compass-coords">
            {#if gps.position}
              {formatCoordinate(gps.position.lat, "N", "S")} · {formatCoordinate(gps.position.lon, "E", "O")}
            {:else}
              Sin posición
            {/if}
          </span>
          <span class="compass-alt">
            {#if gps.altitudeM != null}
              Altitud {Math.round(gps.altitudeM)} m
            {:else}
              Altitud sin datos
            {/if}
            {#if gps.accuracyM != null}
              · Precisión ±{Math.round(gps.accuracyM)} m
            {/if}
          </span>
        </div>
      </div>

      <div class="trip-footer card">
        <div class="footer-item">
          <span class="label">Fuente</span>
          <strong>{gps.isDemo ? "Simulación" : gps.state.source === "serial" ? "GPS serie" : "Sin GPS"}</strong>
          {#if gps.state.port}
            <small>{gps.state.port}</small>
          {:else if gps.isDemo}
            <small>Posición virtual para probar la app</small>
          {:else}
            <small>Conecta un receptor NMEA por USB</small>
          {/if}
        </div>
        <div class="footer-item">
          <span class="label">Inicio del viaje</span>
          <strong>{gps.trip.startedAt ? formatTime(new Date(gps.trip.startedAt), app.settings.clock24h) : "—"}</strong>
          <small>Sistema activo {formatUptime(app.system?.uptimeS ?? 0)}</small>
        </div>
      </div>
    </section>
  </div>
</div>

<style>
  .trip-view {
    pointer-events: auto;
    position: absolute;
    inset: 0;
    z-index: 3;
  }

  .trip-scrim {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(90deg, rgba(4, 8, 14, 0.92) 0%, rgba(4, 8, 14, 0.72) 46%, rgba(4, 8, 14, 0.5) 100%),
      linear-gradient(0deg, rgba(4, 8, 14, 0.8) 0%, transparent 40%);
    pointer-events: none;
  }

  :global(.theme-light) .trip-scrim {
    background:
      linear-gradient(90deg, rgba(246, 250, 255, 0.94) 0%, rgba(246, 250, 255, 0.78) 46%, rgba(246, 250, 255, 0.55) 100%),
      linear-gradient(0deg, rgba(240, 246, 253, 0.8) 0%, transparent 40%);
  }

  .trip-content {
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(380px, 0.9fr) minmax(420px, 1.1fr);
    gap: 22px;
    height: 100%;
    padding: calc(var(--status-h) + 14px) var(--page-pad) calc(var(--dock-h) + 20px);
  }

  .speed-panel {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 20px;
    border-radius: 30px;
    background: var(--surface);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-soft);
    backdrop-filter: blur(18px);
    min-height: 0;
  }

  .speed-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
  }

  .speed-head h1 {
    margin-top: 2px;
    font-size: 1.5rem;
    font-weight: 800;
    letter-spacing: -0.03em;
  }

  .status-badge {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 6px 11px;
    border-radius: 999px;
    background: rgba(52, 211, 153, 0.1);
    border: 1px solid rgba(52, 211, 153, 0.22);
    color: var(--green);
    font-size: 0.68rem;
    font-weight: 700;
    white-space: nowrap;
  }

  .status-badge.demo {
    color: var(--amber);
    background: rgba(251, 191, 36, 0.1);
    border-color: rgba(251, 191, 36, 0.24);
  }

  .status-badge.off {
    color: var(--red);
    background: rgba(251, 113, 133, 0.08);
    border-color: rgba(251, 113, 133, 0.2);
  }

  .speedometer {
    position: relative;
    width: min(360px, 88%);
    aspect-ratio: 1;
    margin: auto;
    display: grid;
    place-items: center;
  }

  .speedometer svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .speed-center {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    margin-top: -6px;
  }

  .speed-number {
    font-size: clamp(3.8rem, 7vw, 6.2rem);
    line-height: 0.82;
    font-weight: 850;
    letter-spacing: -0.07em;
    font-variant-numeric: tabular-nums;
  }

  .speed-unit {
    margin-top: 4px;
    color: var(--text-2);
    font-size: 0.88rem;
    font-weight: 650;
  }

  .speed-sub {
    margin-top: 8px;
    color: var(--text-3);
    font-size: 0.7rem;
    font-weight: 600;
  }

  .speed-actions {
    display: flex;
    gap: 10px;
    width: 100%;
    margin-top: 6px;
  }

  .speed-actions .btn {
    flex: 1;
    min-height: 48px;
    font-size: 0.84rem;
  }

  .trip-side {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
  }

  .trip-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .stat-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 16px;
    border-radius: 22px;
    background: var(--surface);
    border: 1px solid var(--border);
    backdrop-filter: blur(16px);
    box-shadow: var(--shadow-soft);
    overflow: hidden;
  }

  .stat-icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    margin-bottom: 4px;
    border-radius: 11px;
    background: rgba(var(--accent-rgb), 0.1);
    color: var(--accent);
  }

  .stat-label {
    color: var(--text-3);
    font-size: 0.66rem;
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }

  .stat-card strong {
    font-size: 1.65rem;
    line-height: 1.1;
    font-weight: 780;
    letter-spacing: -0.035em;
  }

  .stat-card strong em {
    font-style: normal;
    font-size: 0.74rem;
    font-weight: 650;
    color: var(--text-3);
    letter-spacing: 0;
  }

  .stat-card small {
    color: var(--text-3);
    font-size: 0.68rem;
  }

  .compass-card {
    display: flex;
    align-items: center;
    gap: 20px;
    padding: 18px;
    border-radius: 24px;
    background: var(--surface);
    border: 1px solid var(--border);
    backdrop-filter: blur(16px);
    box-shadow: var(--shadow-soft);
  }

  .compass {
    position: relative;
    width: 132px;
    height: 132px;
    min-width: 132px;
    border-radius: 50%;
    background: radial-gradient(circle at 50% 50%, var(--surface-2), var(--surface-solid));
    border: 1px solid var(--border-strong);
    display: grid;
    place-items: center;
  }

  .compass-ring {
    position: absolute;
    inset: 8px;
    border-radius: 50%;
    border: 1px dashed var(--border);
    transition: transform 0.5s ease;
  }

  .compass-ring span {
    position: absolute;
    color: var(--text-3);
    font-size: 0.62rem;
    font-weight: 750;
  }

  .north {
    top: 2px;
    left: 50%;
    transform: translateX(-50%);
    color: var(--red) !important;
  }

  .east {
    right: 5px;
    top: 50%;
    transform: translateY(-50%);
  }

  .south {
    bottom: 2px;
    left: 50%;
    transform: translateX(-50%);
  }

  .west {
    left: 5px;
    top: 50%;
    transform: translateY(-50%);
  }

  .needle {
    position: absolute;
    left: 50%;
    top: 18%;
    bottom: 50%;
    width: 4px;
    margin-left: -2px;
    border-radius: 4px 4px 0 0;
    background: linear-gradient(to bottom, var(--red), transparent);
    transform-origin: bottom center;
  }

  .compass-center {
    position: relative;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 54px;
    height: 54px;
    border-radius: 50%;
    background: var(--surface-solid);
    border: 1px solid var(--border-strong);
    color: var(--accent);
    font-size: 1.1rem;
    font-weight: 800;
  }

  .compass-info {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .compass-info strong {
    font-size: 1.25rem;
    font-weight: 750;
    letter-spacing: -0.02em;
  }

  .compass-coords,
  .compass-alt {
    color: var(--text-3);
    font-size: 0.72rem;
    font-weight: 550;
    line-height: 1.35;
  }

  .trip-footer {
    display: flex;
    align-items: stretch;
    gap: 18px;
    padding: 16px;
    margin-top: auto;
  }

  .footer-item {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    flex: 1;
  }

  .footer-item strong {
    font-size: 0.84rem;
    font-weight: 650;
  }

  .footer-item small {
    color: var(--text-3);
    font-size: 0.68rem;
    line-height: 1.3;
  }

  @media (max-width: 1000px) {
    .trip-content {
      grid-template-columns: 1fr;
      overflow-y: auto;
    }
    .speed-panel {
      min-height: 480px;
    }
    .trip-side {
      overflow: visible;
    }
    .speedometer {
      width: min(300px, 80%);
    }
  }

  @media (max-height: 720px) {
    .trip-content {
      padding-top: calc(var(--status-h) + 8px);
    }
    .speed-panel {
      padding: 14px;
    }
    .speedometer {
      width: min(280px, 76%);
    }
    .stat-card {
      padding: 12px;
    }
    .stat-card strong {
      font-size: 1.3rem;
    }
    .compass-card {
      padding: 12px;
    }
    .compass {
      width: 100px;
      height: 100px;
      min-width: 100px;
    }
  }
</style>
