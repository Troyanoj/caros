<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/components/Icon.svelte";
  import WeatherIcon from "$lib/components/WeatherIcon.svelte";
  import { app } from "$lib/stores/app.svelte";
  import { weather } from "$lib/stores/weather.svelte";
  import {
    formatDay,
    formatHour,
    formatTemp,
    formatTime,
    speedUnit,
    weatherWindDirection,
  } from "$lib/format";
  import { weatherCondition, weatherToneClass } from "$lib/weather";

  const current = $derived(weather.current);
  const today = $derived(weather.daily[0] ?? null);
  const condition = $derived(current ? weatherCondition(current.code, current.isDay) : null);
  const toneClass = $derived(current ? weatherToneClass(current.code, current.isDay) : "tone-cloud");
  const hourly = $derived(weather.aheadHourly.slice(0, 24));
  const updated = $derived(
    weather.data ? new Date(weather.data.updatedAt).toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit" }) : "",
  );

  onMount(() => {
    if (!weather.data || Date.now() - weather.lastFetch > 5 * 60 * 1000) {
      void weather.refresh();
    }
  });

  function changeCity(): void {
    app.openSearch("city");
  }
</script>

<div class="weather-view {toneClass}">
  <div class="weather-sky"></div>

  <div class="weather-content">
    <section class="weather-current">
      <div class="weather-top">
        <button class="location-btn" onclick={changeCity}>
          <Icon name="map-pin" size={18} />
          <span>{weather.locationName}</span>
          <Icon name="chevron-down" size={16} />
        </button>
        <div class="weather-actions">
          <button
            class="ghost-btn"
            class:active={app.settings.weather.mode === "gps"}
            onclick={() => void weather.useGpsLocation()}
          >
            <Icon name="gps" size={17} /> Mi GPS
          </button>
          <button class="ghost-btn" onclick={() => void weather.refresh(true)} disabled={weather.loading}>
            <Icon name="refresh" size={17} class={weather.loading ? "spin" : ""} /> Actualizar
          </button>
        </div>
      </div>

      {#if current}
        <div class="hero-weather">
          <div class="hero-icon">
            <WeatherIcon code={current.code} isDay={current.isDay} size={92} />
          </div>
          <div class="hero-reading">
            <div class="hero-temp">{formatTemp(current.tempC, app.settings.units)}</div>
            <div class="hero-condition">{condition?.label}</div>
            <div class="hero-feels">
              Sensación {formatTemp(current.feelsC, app.settings.units)}
              {#if today}
                <span class="hero-dot">·</span> Máx {formatTemp(today.maxC, app.settings.units)} / Mín {formatTemp(today.minC, app.settings.units)}
              {/if}
            </div>
          </div>
        </div>

        <div class="weather-facts">
          <div class="fact">
            <span class="fact-icon"><Icon name="wind" size={20} /></span>
            <span class="fact-text">
              <small>Viento</small>
              <strong>{Math.round(current.windKmh)} {speedUnit(app.settings.units)} {weatherWindDirection(current.windDir)}</strong>
            </span>
          </div>
          <div class="fact">
            <span class="fact-icon"><Icon name="droplet" size={20} /></span>
            <span class="fact-text">
              <small>Humedad</small>
              <strong>{Math.round(current.humidity)}%</strong>
            </span>
          </div>
          <div class="fact">
            <span class="fact-icon"><Icon name="rain" size={20} /></span>
            <span class="fact-text">
              <small>Precipitación</small>
              <strong>{current.precipMm.toFixed(1)} mm</strong>
            </span>
          </div>
          <div class="fact">
            <span class="fact-icon"><Icon name="eye" size={20} /></span>
            <span class="fact-text">
              <small>Índice UV</small>
              <strong>{today ? today.uv.toFixed(1) : "—"}</strong>
            </span>
          </div>
          <div class="fact">
            <span class="fact-icon"><Icon name="sunrise" size={20} /></span>
            <span class="fact-text">
              <small>Amanecer</small>
              <strong>{today ? formatTime(today.sunrise, true) : "—"}</strong>
            </span>
          </div>
          <div class="fact">
            <span class="fact-icon"><Icon name="sunset" size={20} /></span>
            <span class="fact-text">
              <small>Atardecer</small>
              <strong>{today ? formatTime(today.sunset, true) : "—"}</strong>
            </span>
          </div>
        </div>

        <div class="weather-updated">
          <span class="dot"></span>
          {weather.data?.stale ? "Datos guardados sin conexión" : `Actualizado a las ${updated}`}
          {#if weather.data?.timezone}
            <span class="tz">· {weather.data.timezone}</span>
          {/if}
        </div>
      {:else if weather.loading}
        <div class="weather-loading">
          <span class="spinner"></span>
          <p>Cargando el clima de {weather.locationName}…</p>
        </div>
      {:else}
        <div class="weather-loading">
          <Icon name="alert-triangle" size={28} />
          <p>{weather.error ?? "No se pudo cargar el clima."}</p>
          <button class="btn btn-soft" onclick={() => void weather.refresh(true)}>Reintentar</button>
        </div>
      {/if}
    </section>

    <section class="weather-side">
      <div class="panel hourly-panel">
        <div class="panel-head">
          <div>
            <span class="label">Próximas horas</span>
            <h2>Hoy</h2>
          </div>
          <span class="panel-note">24 h</span>
        </div>
        <div class="hourly-scroll scroll-x">
          {#each hourly as hour, index (hour.time)}
            <div class="hour-card" class:now={index === 0}>
              <span class="hour-time">{index === 0 ? "Ahora" : formatHour(hour.time, app.settings.clock24h)}</span>
              <WeatherIcon
                code={hour.code}
                isDay={current?.isDay ?? true}
                size={26}
              />
              <strong>{formatTemp(hour.tempC, app.settings.units)}</strong>
              <span class="hour-rain">
                <Icon name="droplet" size={11} /> {Math.round(hour.precipProb)}%
              </span>
            </div>
          {/each}
          {#if !hourly.length}
            <div class="hourly-skeleton">
              {#each Array(8) as _}
                <div class="skeleton"></div>
              {/each}
            </div>
          {/if}
        </div>
      </div>

      <div class="panel daily-panel">
        <div class="panel-head">
          <div>
            <span class="label">Pronóstico</span>
            <h2>Próximos 7 días</h2>
          </div>
        </div>
        <div class="daily-list">
          {#each weather.daily as day, index (day.date)}
            <div class="day-row" class:today={index === 0}>
              <span class="day-name">{formatDay(day.date)}</span>
              <WeatherIcon code={day.code} isDay={true} size={24} />
              <span class="day-rain">
                <Icon name="droplet" size={11} /> {Math.round(day.precipProb)}%
              </span>
              <span class="day-min">{formatTemp(day.minC, app.settings.units)}</span>
              <div class="day-bar">
                <span
                  style={`left:${Math.max(0, (day.minC - 15) * 3)}%; right:${Math.max(0, 100 - (day.maxC - 15) * 3)}%`}
                ></span>
              </div>
              <span class="day-max">{formatTemp(day.maxC, app.settings.units)}</span>
            </div>
          {/each}
          {#if !weather.daily.length}
            {#each Array(5) as _}
              <div class="skeleton day-skeleton"></div>
            {/each}
          {/if}
        </div>
      </div>

      {#if today}
        <div class="panel sun-panel">
          <div class="sun-row">
            <span class="sun-icon"><Icon name="sunrise" size={22} /></span>
            <span>
              <small>Amanecer</small>
              <strong>{formatTime(today.sunrise, true)}</strong>
            </span>
          </div>
          <div class="sun-track">
            <span class="sun-track__fill"></span>
            <span class="sun-track__sun"><Icon name="sun" size={18} /></span>
          </div>
          <div class="sun-row right">
            <span>
              <small>Atardecer</small>
              <strong>{formatTime(today.sunset, true)}</strong>
            </span>
            <span class="sun-icon"><Icon name="sunset" size={22} /></span>
          </div>
        </div>
      {/if}
    </section>
  </div>
</div>

<style>
  .weather-view {
    pointer-events: auto;
    position: relative;
    height: 100%;
    overflow: hidden;
    background: #0a1520;
  }

  .weather-sky {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(circle at 18% 12%, rgba(255, 255, 255, 0.18), transparent 28%),
      linear-gradient(160deg, #1a6e9c, #2d8ec4 45%, #15547e);
    transition: background 0.4s ease;
  }

  .tone-cloud .weather-sky {
    background:
      radial-gradient(circle at 18% 12%, rgba(255, 255, 255, 0.12), transparent 28%),
      linear-gradient(160deg, #2a3a52, #455a75 55%, #172334);
  }

  .tone-rain .weather-sky {
    background:
      radial-gradient(circle at 18% 12%, rgba(125, 211, 252, 0.18), transparent 28%),
      linear-gradient(160deg, #1d3a52, #2e607d 55%, #101f2e);
  }

  .tone-storm .weather-sky {
    background:
      radial-gradient(circle at 18% 12%, rgba(196, 181, 253, 0.18), transparent 28%),
      linear-gradient(160deg, #2e2a52, #4b4275 55%, #171528);
  }

  .tone-snow .weather-sky {
    background:
      radial-gradient(circle at 18% 12%, rgba(255, 255, 255, 0.26), transparent 28%),
      linear-gradient(160deg, #3b5674, #6a89a8 55%, #26394d);
  }

  .tone-fog .weather-sky {
    background:
      radial-gradient(circle at 18% 12%, rgba(255, 255, 255, 0.16), transparent 28%),
      linear-gradient(160deg, #3a4654, #5b6a7a 55%, #232c36);
  }

  .is-night .weather-sky {
    background:
      radial-gradient(circle at 18% 12%, rgba(255, 255, 255, 0.1), transparent 28%),
      linear-gradient(160deg, #121a36, #26356b 55%, #090e1d);
  }

  .weather-view::after {
    content: "";
    position: absolute;
    inset: 0;
    background: linear-gradient(
      to bottom,
      rgba(5, 8, 14, 0.36) 0%,
      rgba(5, 8, 14, 0.06) 30%,
      rgba(5, 8, 14, 0.5) 100%
    );
    pointer-events: none;
  }

  .weather-content {
    position: relative;
    z-index: 2;
    display: grid;
    grid-template-columns: minmax(380px, 0.95fr) minmax(420px, 1.05fr);
    gap: 22px;
    height: 100%;
    padding: calc(var(--status-h) + 14px) var(--page-pad) calc(var(--dock-h) + 20px);
    color: #fff;
    overflow: hidden;
  }

  .weather-current {
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
    padding: 10px 4px;
  }

  .weather-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .location-btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 14px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    border: 1px solid rgba(255, 255, 255, 0.16);
    color: #fff;
    font-size: 0.88rem;
    font-weight: 650;
    backdrop-filter: blur(12px);
  }

  .weather-actions {
    display: flex;
    gap: 8px;
  }

  .ghost-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 40px;
    padding: 0 12px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    border: 1px solid rgba(255, 255, 255, 0.14);
    color: rgba(255, 255, 255, 0.84);
    font-size: 0.74rem;
    font-weight: 650;
    backdrop-filter: blur(12px);
  }

  .ghost-btn.active {
    background: rgba(255, 255, 255, 0.22);
    color: #fff;
  }

  .hero-weather {
    display: flex;
    align-items: center;
    gap: 18px;
    margin: clamp(18px, 4vh, 44px) 0 10px;
  }

  .hero-icon {
    display: grid;
    place-items: center;
    filter: drop-shadow(0 12px 22px rgba(0, 0, 0, 0.28));
  }

  .hero-temp {
    font-size: clamp(5.5rem, 10vw, 9rem);
    line-height: 0.8;
    font-weight: 800;
    letter-spacing: -0.07em;
    text-shadow: 0 10px 40px rgba(0, 0, 0, 0.22);
  }

  .hero-condition {
    margin-top: 10px;
    font-size: clamp(1.2rem, 1.8vw, 1.6rem);
    font-weight: 650;
    color: rgba(255, 255, 255, 0.92);
  }

  .hero-feels {
    margin-top: 4px;
    color: rgba(255, 255, 255, 0.68);
    font-size: 0.9rem;
    font-weight: 550;
  }

  .hero-dot {
    margin: 0 4px;
    opacity: 0.6;
  }

  .weather-facts {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
    margin-top: auto;
  }

  .fact {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 11px;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.1);
    border: 1px solid rgba(255, 255, 255, 0.13);
    backdrop-filter: blur(12px);
    min-width: 0;
  }

  .fact-icon {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.12);
    color: #fff;
    flex: none;
  }

  .fact-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }

  .fact-text small {
    color: rgba(255, 255, 255, 0.62);
    font-size: 0.64rem;
    font-weight: 650;
    letter-spacing: 0.02em;
  }

  .fact-text strong {
    font-size: 0.78rem;
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .weather-updated {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-top: 14px;
    color: rgba(255, 255, 255, 0.55);
    font-size: 0.68rem;
    font-weight: 550;
  }

  .weather-updated .dot {
    width: 6px;
    height: 6px;
    box-shadow: none;
  }

  .tz {
    opacity: 0.7;
  }

  .weather-side {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
  }

  .panel {
    padding: 16px;
    border-radius: 24px;
    background: rgba(8, 13, 22, 0.48);
    border: 1px solid rgba(255, 255, 255, 0.14);
    backdrop-filter: blur(18px);
    color: #fff;
    box-shadow: 0 18px 50px rgba(0, 0, 0, 0.16);
  }

  .panel-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 10px;
  }

  .panel .label {
    color: rgba(255, 255, 255, 0.55);
  }

  .panel h2 {
    margin-top: 2px;
    font-size: 1.1rem;
    font-weight: 720;
    letter-spacing: -0.02em;
  }

  .panel-note {
    color: rgba(255, 255, 255, 0.5);
    font-size: 0.68rem;
    font-weight: 650;
  }

  .hourly-scroll {
    display: flex;
    gap: 8px;
    padding-bottom: 2px;
  }

  .hour-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    min-width: 62px;
    padding: 10px 8px;
    border-radius: 15px;
    background: rgba(255, 255, 255, 0.07);
    border: 1px solid transparent;
  }

  .hour-card.now {
    background: rgba(255, 255, 255, 0.16);
    border-color: rgba(255, 255, 255, 0.2);
  }

  .hour-time {
    color: rgba(255, 255, 255, 0.64);
    font-size: 0.64rem;
    font-weight: 650;
    white-space: nowrap;
  }

  .hour-card strong {
    font-size: 0.86rem;
    font-weight: 700;
  }

  .hour-rain {
    display: inline-flex;
    align-items: center;
    gap: 1px;
    color: rgba(125, 211, 252, 0.9);
    font-size: 0.58rem;
    font-weight: 650;
  }

  .hourly-skeleton {
    display: flex;
    gap: 8px;
  }

  .hourly-skeleton .skeleton {
    width: 62px;
    height: 104px;
  }

  .daily-panel {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .daily-list {
    display: flex;
    flex-direction: column;
    overflow-y: auto;
    scrollbar-width: none;
    min-height: 0;
  }

  .day-row {
    display: grid;
    grid-template-columns: 62px 26px 48px 38px minmax(60px, 1fr) 38px;
    align-items: center;
    gap: 8px;
    padding: 7px 4px;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
    color: rgba(255, 255, 255, 0.82);
    font-size: 0.76rem;
  }

  .day-row:first-child {
    border-top: 0;
  }

  .day-row.today {
    color: #fff;
    font-weight: 650;
  }

  .day-name {
    font-weight: 650;
  }

  .day-rain {
    display: inline-flex;
    align-items: center;
    gap: 1px;
    color: rgba(125, 211, 252, 0.85);
    font-size: 0.62rem;
    font-weight: 650;
  }

  .day-min {
    text-align: right;
    color: rgba(255, 255, 255, 0.55);
  }

  .day-max {
    text-align: right;
    font-weight: 700;
  }

  .day-bar {
    position: relative;
    height: 4px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    overflow: hidden;
  }

  .day-bar span {
    position: absolute;
    top: 0;
    bottom: 0;
    border-radius: 999px;
    background: linear-gradient(90deg, #7dd3fc, #fbbf24);
  }

  .day-skeleton {
    height: 32px;
    margin: 4px 0;
    opacity: 0.18;
  }

  .sun-panel {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 14px 16px;
  }

  .sun-row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 88px;
  }

  .sun-row.right {
    justify-content: flex-end;
    text-align: right;
  }

  .sun-row span:last-child {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .sun-row small {
    color: rgba(255, 255, 255, 0.55);
    font-size: 0.6rem;
  }

  .sun-row strong {
    font-size: 0.78rem;
  }

  .sun-icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.12);
    color: #fbbf24;
    flex: none;
  }

  .sun-track {
    position: relative;
    flex: 1;
    height: 4px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.16);
  }

  .sun-track__fill {
    position: absolute;
    inset: 0 40% 0 0;
    border-radius: inherit;
    background: linear-gradient(90deg, #fbbf24, #fde68a);
  }

  .sun-track__sun {
    position: absolute;
    left: 58%;
    top: 50%;
    transform: translate(-50%, -50%);
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    background: #fbbf24;
    color: #7c4a03;
    box-shadow: 0 0 18px rgba(251, 191, 36, 0.5);
  }

  .weather-loading {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 14px;
    margin-top: 40px;
    color: rgba(255, 255, 255, 0.75);
  }

  .weather-loading .spinner {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: 3px solid rgba(255, 255, 255, 0.18);
    border-top-color: #fff;
    animation: spin 0.8s linear infinite;
  }

  @media (max-width: 1000px) {
    .weather-content {
      grid-template-columns: 1fr;
      overflow-y: auto;
    }
    .weather-side {
      overflow: visible;
    }
    .weather-facts {
      margin-top: 18px;
    }
    .hero-weather {
      margin-top: 20px;
    }
    .daily-panel {
      min-height: 280px;
    }
    .sun-panel {
      display: none;
    }
  }

  @media (max-height: 720px) {
    .weather-content {
      padding-top: calc(var(--status-h) + 8px);
    }
    .hero-temp {
      font-size: 4.5rem;
    }
    .weather-facts {
      gap: 6px;
    }
    .fact {
      padding: 8px;
    }
    .fact-icon {
      width: 30px;
      height: 30px;
    }
    .sun-panel {
      display: none;
    }
    .panel {
      padding: 12px;
    }
  }
</style>
