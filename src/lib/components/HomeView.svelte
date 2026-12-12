<script lang="ts">
  import AlbumArt from "$lib/components/AlbumArt.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import WeatherIcon from "$lib/components/WeatherIcon.svelte";
  import { app } from "$lib/stores/app.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { player } from "$lib/stores/player.svelte";
  import { weather } from "$lib/stores/weather.svelte";
  import {
    formatDateLong,
    formatDistance,
    formatDuration,
    formatHour,
    formatSpeed,
    formatTemp,
    formatTrackTime,
    greeting,
    speedUnit,
  } from "$lib/format";
  import { weatherCondition, weatherToneClass } from "$lib/weather";
  import type { Place } from "$lib/types";

  const condition = $derived(
    weather.current ? weatherCondition(weather.current.code, weather.current.isDay) : null,
  );
  const toneClass = $derived(
    weather.current
      ? weatherToneClass(weather.current.code, weather.current.isDay)
      : "tone-cloud",
  );
  const hourly = $derived(weather.aheadHourly.slice(0, 5));
  const homePlace = $derived(app.settings.places.home);
  const workPlace = $derived(app.settings.places.work);
  const recent = $derived(app.settings.recent.slice(0, 2));

  function goPlace(place: Place): void {
    app.setView("map");
    void nav.plan(place, true);
  }

  function openSearch(seed = ""): void {
    app.openSearch("destination", seed);
  }

  function openMedia(): void {
    app.setView("media");
  }
</script>

<div class="home-view">
  <div class="home-scrim"></div>

  <div class="home-main">
    <div class="home-hero fade-in">
      <div class="home-kicker">
        <span class="dot" class:amber={!gps.isFixed}></span>
        {gps.isDemo ? "MODO DEMO" : gps.isFixed ? "EN MARCHA" : "ESPERANDO GPS"}
        <span class="kicker-sep">·</span>
        <span class="kicker-location">{weather.locationName}</span>
      </div>
      <h1>{greeting(app.now)}</h1>
      <p class="home-sub">
        {formatDateLong(app.now)} · {gps.isFixed
          ? `${formatSpeed(gps.speedKmh, app.settings.units)} ${speedUnit(app.settings.units)}`
          : "Sin señal GPS"}
      </p>

      <button class="search-cta" onclick={() => openSearch()}>
        <span class="search-cta__icon"><Icon name="search" size={26} /></span>
        <span class="search-cta__text">
          <strong>¿A dónde vas?</strong>
          <small>Busca un destino, una dirección o un lugar</small>
        </span>
        <span class="search-cta__arrow"><Icon name="chevron-right" size={22} /></span>
      </button>

      <div class="quick-row">
        <button
          class="quick-action"
          class:disabled={!homePlace}
          onclick={() => (homePlace ? goPlace(homePlace) : app.toast("Guarda tu Casa desde un destino", "info"))}
        >
          <span class="quick-icon"><Icon name="home" size={22} /></span>
          <span>
            <strong>Casa</strong>
            <small>{homePlace?.name ?? "Sin configurar"}</small>
          </span>
        </button>
        <button
          class="quick-action"
          class:disabled={!workPlace}
          onclick={() => (workPlace ? goPlace(workPlace) : app.toast("Guarda tu Trabajo desde un destino", "info"))}
        >
          <span class="quick-icon"><Icon name="flag" size={22} /></span>
          <span>
            <strong>Trabajo</strong>
            <small>{workPlace?.name ?? "Sin configurar"}</small>
          </span>
        </button>
        <button class="quick-action" onclick={() => openSearch("gasolinera")}>
          <span class="quick-icon"><Icon name="map-pin" size={22} /></span>
          <span>
            <strong>Gasolinera</strong>
            <small>Cerca de ti</small>
          </span>
        </button>
      </div>
    </div>

    <div class="speed-cluster">
      <div class="speed-value">
        {gps.isFixed ? formatSpeed(gps.speedKmh, app.settings.units) : "—"}
      </div>
      <div class="speed-unit">{speedUnit(app.settings.units)}</div>
      <div class="speed-meta">
        <span class="dot" class:amber={gps.isDemo} class:red={!gps.isFixed && !gps.isDemo}></span>
        {gps.isDemo ? "GPS simulado" : gps.isFixed ? "GPS conectado" : "Buscando GPS"}
      </div>
    </div>
  </div>

  <aside class="home-panel">
    <button class="weather-card {toneClass}" onclick={() => app.setView("weather")}>
      <div class="weather-card__top">
        <div>
          <span class="label">Clima</span>
          <div class="weather-place">{weather.locationName}</div>
        </div>
        <WeatherIcon
          code={weather.current?.code ?? 3}
          isDay={weather.current?.isDay ?? true}
          size={42}
        />
      </div>
      <div class="weather-card__main">
        <div class="weather-temp">
          {weather.current ? formatTemp(weather.current.tempC, app.settings.units) : "--°"}
        </div>
        <div class="weather-condition">
          {condition?.label ?? "Cargando clima…"}
          {#if weather.data?.stale}
            <span class="stale">sin conexión</span>
          {/if}
        </div>
      </div>
      <div class="weather-hours">
        {#each hourly as hour, index (hour.time)}
          <div class="weather-hour">
            <span>{index === 0 ? "Ahora" : formatHour(hour.time, app.settings.clock24h)}</span>
            <WeatherIcon code={hour.code} isDay={weather.current?.isDay ?? true} size={19} />
            <strong>{formatTemp(hour.tempC, app.settings.units)}</strong>
          </div>
        {:else}
          <div class="skeleton weather-skeleton"></div>
        {/each}
      </div>
    </button>

    <div class="media-card card">
      <div class="media-card__header">
        <div>
          <span class="label">Ahora suena</span>
          <h3>{player.current ? player.current.title : "Tu música"}</h3>
        </div>
        <button class="mini-link" onclick={openMedia}>
          Abrir <Icon name="chevron-right" size={16} />
        </button>
      </div>

      {#if player.current}
        <button class="media-card__body" onclick={openMedia}>
          <AlbumArt src={player.currentCover} title={player.current.title} size={86} radius={18} />
          <div class="media-info">
            <div class="media-title">{player.current.title}</div>
            <div class="media-artist">{player.current.artist}</div>
            <div class="media-progress">
              <div class="media-progress__bar">
                <span style={`width:${player.progressFraction * 100}%`}></span>
              </div>
              <span>{formatTrackTime(player.progress)}</span>
            </div>
          </div>
        </button>
        <div class="media-controls">
          <button
            class="icon-btn"
            onclick={(event) => {
              event.stopPropagation();
              player.previous();
            }}
            aria-label="Anterior"
          >
            <Icon name="skip-back" size={22} />
          </button>
          <button
            class="play-button"
            onclick={(event) => {
              event.stopPropagation();
              player.toggle();
            }}
            aria-label={player.playing ? "Pausar" : "Reproducir"}
          >
            <Icon name={player.playing ? "pause" : "play"} size={26} />
          </button>
          <button
            class="icon-btn"
            onclick={(event) => {
              event.stopPropagation();
              player.next();
            }}
            aria-label="Siguiente"
          >
            <Icon name="skip-forward" size={22} />
          </button>
        </div>
      {:else}
        <button class="media-empty" onclick={openMedia}>
          <div class="media-empty__art"><Icon name="music" size={34} /></div>
          <div>
            <strong>Añade tu música</strong>
            <span>
              {player.loading
                ? "Buscando archivos…"
                : app.settings.music.dirs.length
                  ? "Tu biblioteca aparecerá aquí"
                  : "Elige una carpeta en Ajustes"}
            </span>
          </div>
          <Icon name="chevron-right" size={20} />
        </button>
      {/if}
    </div>

    <div class="home-mini-grid">
      <button class="trip-mini card" onclick={() => app.setView("trip")}>
        <div class="mini-head">
          <span class="label">Viaje</span>
          <Icon name="trip" size={18} />
        </div>
        <div class="trip-speed">{formatSpeed(gps.speedKmh, app.settings.units)}<small>{speedUnit(app.settings.units)}</small></div>
        <div class="trip-stats">
          <span>{formatDistance(gps.trip.distanceM, app.settings.units)}</span>
          <span>{formatDuration(gps.trip.movingS, true)}</span>
        </div>
      </button>

      <button class="phone-mini card" onclick={() => app.setView("phone")}>
        <div class="mini-head">
          <span class="label">Teléfono</span>
          <Icon name="phone" size={18} />
        </div>
        <div class="phone-status">
          <span
            class="dot"
            class:green={app.system?.bluetoothPowered}
            class:red={!app.system?.bluetoothAvailable}
          ></span>
          {app.system?.bluetoothAvailable
            ? app.system.bluetoothPowered
              ? "Bluetooth listo"
              : "Bluetooth apagado"
            : "Sin Bluetooth"}
        </div>
        <div class="phone-sub">
          {app.system?.wifiSsid ?? "Conecta tu teléfono por Bluetooth"}
        </div>
      </button>
    </div>

    {#if recent.length}
      <div class="recent-card card">
        <div class="recent-head">
          <span class="label">Recientes</span>
          <button class="mini-link" onclick={() => openSearch()}>Buscar</button>
        </div>
        <div class="recent-list">
          {#each recent as place (place.id)}
            <button class="recent-item" onclick={() => goPlace(place)}>
              <span class="recent-icon"><Icon name="clock" size={18} /></span>
              <span class="recent-text">
                <strong>{place.name}</strong>
                <small>{place.label}</small>
              </span>
              <Icon name="chevron-right" size={18} />
            </button>
          {/each}
        </div>
      </div>
    {/if}
  </aside>
</div>

<style>
  .home-view {
    position: absolute;
    inset: 0;
    z-index: 2;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(360px, 430px);
    gap: 24px;
    padding: calc(var(--status-h) + 20px) var(--page-pad) calc(var(--dock-h) + 22px);
    pointer-events: none;
  }

  .home-scrim {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background:
      linear-gradient(90deg, rgba(4, 8, 14, 0.9) 0%, rgba(4, 8, 14, 0.62) 32%, rgba(4, 8, 14, 0.2) 55%, rgba(4, 8, 14, 0.62) 100%),
      linear-gradient(0deg, rgba(4, 8, 14, 0.72) 0%, transparent 38%);
  }

  :global(.theme-light) .home-scrim {
    background:
      linear-gradient(90deg, rgba(246, 250, 255, 0.95) 0%, rgba(246, 250, 255, 0.72) 32%, rgba(246, 250, 255, 0.16) 55%, rgba(246, 250, 255, 0.68) 100%),
      linear-gradient(0deg, rgba(240, 246, 253, 0.78) 0%, transparent 38%);
  }

  .home-main {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    min-width: 0;
    padding-top: 14px;
  }

  .home-hero {
    max-width: 660px;
  }

  .home-kicker {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.72rem;
    font-weight: 750;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: var(--text-2);
  }

  .kicker-sep {
    opacity: 0.5;
  }

  .kicker-location {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 220px;
  }

  .home-hero h1 {
    margin: 10px 0 4px;
    font-size: clamp(2.3rem, 4.1vw, 4rem);
    line-height: 0.98;
    font-weight: 800;
    letter-spacing: -0.045em;
    text-shadow: 0 4px 30px rgba(0, 0, 0, 0.32);
  }

  .home-sub {
    color: var(--text-2);
    font-size: clamp(0.9rem, 1.2vw, 1.05rem);
    font-weight: 550;
  }

  .search-cta {
    display: flex;
    align-items: center;
    gap: 14px;
    width: min(560px, 100%);
    margin-top: 26px;
    padding: 14px 16px;
    border-radius: 22px;
    background: rgba(10, 16, 26, 0.66);
    border: 1px solid rgba(255, 255, 255, 0.13);
    color: var(--text);
    text-align: left;
    box-shadow: var(--shadow-soft);
    backdrop-filter: blur(18px);
    pointer-events: auto;
    transition: transform 0.14s ease, background 0.14s ease;
  }

  :global(.theme-light) .search-cta {
    background: rgba(255, 255, 255, 0.82);
    border-color: rgba(15, 35, 60, 0.12);
  }

  .search-cta:active {
    transform: scale(0.985);
    background: rgba(20, 30, 46, 0.82);
  }

  .search-cta__icon {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border-radius: 17px;
    background: linear-gradient(145deg, #4cc9f0, #2f7ef0);
    color: #04121a;
    flex: none;
  }

  .search-cta__text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .search-cta__text strong {
    font-size: 1.08rem;
    font-weight: 700;
  }

  .search-cta__text small {
    color: var(--text-2);
    font-size: 0.82rem;
  }

  .search-cta__arrow {
    margin-left: auto;
    color: var(--text-3);
  }

  .quick-row {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 14px;
    pointer-events: auto;
  }

  .quick-action {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 58px;
    padding: 8px 14px 8px 8px;
    border-radius: 18px;
    background: rgba(10, 16, 26, 0.56);
    border: 1px solid rgba(255, 255, 255, 0.1);
    color: var(--text);
    text-align: left;
    backdrop-filter: blur(14px);
    transition: transform 0.12s ease, background 0.12s ease;
  }

  :global(.theme-light) .quick-action {
    background: rgba(255, 255, 255, 0.72);
    border-color: rgba(15, 35, 60, 0.1);
  }

  .quick-action:active {
    transform: scale(0.96);
    background: rgba(30, 43, 62, 0.72);
  }

  .quick-action.disabled {
    opacity: 0.62;
  }

  .quick-icon {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: 13px;
    background: rgba(var(--accent-rgb), 0.13);
    color: var(--accent);
    flex: none;
  }

  .quick-action span:last-child {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }

  .quick-action strong {
    font-size: 0.88rem;
    font-weight: 700;
  }

  .quick-action small {
    color: var(--text-2);
    font-size: 0.72rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 140px;
  }

  .speed-cluster {
    align-self: flex-start;
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 2px 8px;
    padding: 14px 18px;
    border-radius: 22px;
    background: rgba(8, 13, 22, 0.62);
    border: 1px solid rgba(255, 255, 255, 0.1);
    backdrop-filter: blur(16px);
    box-shadow: var(--shadow-soft);
    pointer-events: auto;
  }

  :global(.theme-light) .speed-cluster {
    background: rgba(255, 255, 255, 0.8);
    border-color: rgba(15, 35, 60, 0.1);
  }

  .speed-value {
    font-size: clamp(2.4rem, 4vw, 3.6rem);
    line-height: 0.9;
    font-weight: 800;
    letter-spacing: -0.05em;
    font-variant-numeric: tabular-nums;
  }

  .speed-unit {
    font-size: 0.9rem;
    font-weight: 650;
    color: var(--text-2);
  }

  .speed-meta {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
    margin-top: 4px;
    color: var(--text-3);
    font-size: 0.72rem;
    font-weight: 600;
  }

  .home-panel {
    position: relative;
    z-index: 2;
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
    pointer-events: auto;
    padding-bottom: 4px;
  }

  .weather-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px;
    border-radius: 26px;
    border: 1px solid rgba(255, 255, 255, 0.1);
    color: #fff;
    text-align: left;
    overflow: hidden;
    box-shadow: var(--shadow);
    background: linear-gradient(155deg, #1b2c47, #0c1625);
    transition: transform 0.14s ease;
  }

  .weather-card:active {
    transform: scale(0.985);
  }

  .weather-card.tone-clear {
    background: linear-gradient(150deg, #1a6e9c, #2d8ec4 45%, #15547e);
  }

  .weather-card.tone-clear.is-night {
    background: linear-gradient(150deg, #141c3a, #26356b 55%, #0c1228);
  }

  .weather-card.tone-cloud {
    background: linear-gradient(150deg, #2a3a52, #455a75 55%, #172334);
  }

  .weather-card.tone-rain {
    background: linear-gradient(150deg, #1d3a52, #2e607d 55%, #101f2e);
  }

  .weather-card.tone-storm {
    background: linear-gradient(150deg, #2e2a52, #4b4275 55%, #171528);
  }

  .weather-card.tone-snow {
    background: linear-gradient(150deg, #3b5674, #6a89a8 55%, #26394d);
  }

  .weather-card.tone-fog {
    background: linear-gradient(150deg, #3a4654, #5b6a7a 55%, #232c36);
  }

  .weather-card::after {
    content: "";
    position: absolute;
    width: 180px;
    height: 180px;
    right: -40px;
    top: -70px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.09);
    filter: blur(2px);
    pointer-events: none;
  }

  .weather-card__top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .weather-card .label {
    color: rgba(255, 255, 255, 0.62);
  }

  .weather-place {
    margin-top: 2px;
    font-size: 0.9rem;
    font-weight: 650;
    color: rgba(255, 255, 255, 0.88);
  }

  .weather-card__main {
    display: flex;
    align-items: flex-end;
    gap: 12px;
  }

  .weather-temp {
    font-size: 3.5rem;
    line-height: 0.9;
    font-weight: 800;
    letter-spacing: -0.05em;
  }

  .weather-condition {
    padding-bottom: 5px;
    font-size: 0.82rem;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.78);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .weather-condition .stale {
    font-size: 0.64rem;
    color: #fbbf24;
    font-weight: 700;
  }

  .weather-hours {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 4px;
    margin-top: 2px;
    padding-top: 10px;
    border-top: 1px solid rgba(255, 255, 255, 0.12);
  }

  .weather-hour {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    font-size: 0.68rem;
    color: rgba(255, 255, 255, 0.66);
    font-weight: 600;
  }

  .weather-hour strong {
    color: #fff;
    font-size: 0.78rem;
  }

  .weather-skeleton {
    height: 56px;
    grid-column: 1 / -1;
    opacity: 0.3;
  }

  .media-card {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .media-card__header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
  }

  .media-card__header h3 {
    margin-top: 2px;
    font-size: 1.02rem;
    font-weight: 700;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 260px;
  }

  .mini-link {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    color: var(--accent);
    font-size: 0.76rem;
    font-weight: 700;
    padding: 6px 4px;
    flex: none;
  }

  .media-card__body {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
    cursor: pointer;
    text-align: left;
    color: var(--text);
    width: 100%;
  }

  .media-info {
    min-width: 0;
    flex: 1;
  }

  .media-title {
    font-size: 0.94rem;
    font-weight: 700;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .media-artist {
    color: var(--text-2);
    font-size: 0.78rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .media-progress {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    color: var(--text-3);
    font-size: 0.64rem;
    font-variant-numeric: tabular-nums;
  }

  .media-progress__bar {
    flex: 1;
    height: 4px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    overflow: hidden;
  }

  .media-progress__bar span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
  }

  .media-controls {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
  }

  .media-controls .icon-btn {
    width: 46px;
    height: 46px;
    border-radius: 14px;
  }

  .play-button {
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    border-radius: 50%;
    background: linear-gradient(150deg, #5ad8ff, #2f7ef0);
    color: #071018;
    box-shadow: 0 10px 26px rgba(47, 126, 240, 0.3);
    transition: transform 0.12s ease;
  }

  .play-button:active {
    transform: scale(0.93);
  }

  .media-empty {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 8px;
    border-radius: 16px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    text-align: left;
    color: var(--text);
  }

  .media-empty__art {
    display: grid;
    place-items: center;
    width: 62px;
    height: 62px;
    border-radius: 16px;
    background: linear-gradient(145deg, #213a5c, #1a2740);
    color: var(--accent);
    flex: none;
  }

  .media-empty div:nth-child(2) {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
    min-width: 0;
  }

  .media-empty strong {
    font-size: 0.9rem;
  }

  .media-empty span {
    color: var(--text-2);
    font-size: 0.74rem;
  }

  .home-mini-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .trip-mini,
  .phone-mini {
    padding: 14px;
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-height: 126px;
    color: var(--text);
    transition: transform 0.12s ease;
  }

  .trip-mini:active,
  .phone-mini:active {
    transform: scale(0.97);
  }

  .mini-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    color: var(--text-3);
  }

  .trip-speed {
    font-size: 2.1rem;
    line-height: 0.9;
    font-weight: 800;
    letter-spacing: -0.04em;
  }

  .trip-speed small {
    margin-left: 4px;
    font-size: 0.66rem;
    font-weight: 650;
    color: var(--text-3);
    letter-spacing: 0;
  }

  .trip-stats {
    display: flex;
    gap: 10px;
    color: var(--text-2);
    font-size: 0.7rem;
    font-weight: 600;
  }

  .phone-status {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.9rem;
    font-weight: 700;
    margin-top: 4px;
  }

  .phone-sub {
    color: var(--text-2);
    font-size: 0.72rem;
    line-height: 1.3;
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .recent-card {
    padding: 14px 16px;
  }

  .recent-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }

  .recent-list {
    display: flex;
    flex-direction: column;
  }

  .recent-item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 9px 4px;
    border-top: 1px solid var(--border);
    text-align: left;
    color: var(--text);
    min-width: 0;
  }

  .recent-item:first-child {
    border-top: 0;
  }

  .recent-icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: var(--surface-2);
    color: var(--text-2);
    flex: none;
  }

  .recent-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    flex: 1;
  }

  .recent-text strong {
    font-size: 0.82rem;
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .recent-text small {
    color: var(--text-3);
    font-size: 0.68rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 1200px) {
    .home-view {
      grid-template-columns: minmax(0, 1fr) minmax(330px, 380px);
      gap: 18px;
    }
    .quick-action small {
      max-width: 110px;
    }
  }

  @media (max-width: 980px) {
    .home-view {
      grid-template-columns: 1fr;
      grid-template-rows: 1fr auto;
    }
    .home-panel {
      display: grid;
      grid-template-columns: 1.2fr 1fr;
      align-items: start;
      max-height: 350px;
    }
    .recent-card {
      display: none;
    }
    .home-hero h1 {
      font-size: 2.3rem;
    }
    .search-cta {
      margin-top: 16px;
    }
  }

  @media (max-height: 760px) {
    .home-view {
      padding-top: calc(var(--status-h) + 10px);
    }
    .weather-temp {
      font-size: 2.7rem;
    }
    .weather-hours {
      display: none;
    }
    .home-mini-grid {
      display: none;
    }
    .speed-value {
      font-size: 2.4rem;
    }
  }
</style>
