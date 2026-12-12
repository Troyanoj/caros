<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import WeatherIcon from "$lib/components/WeatherIcon.svelte";
  import { app } from "$lib/stores/app.svelte";
  import { assistant } from "$lib/stores/assistant.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { weather } from "$lib/stores/weather.svelte";
  import { formatDateLong, formatTemp, formatTime } from "$lib/format";
  import { weatherCondition } from "$lib/weather";

  const currentCode = $derived(weather.current?.code ?? 3);
  const currentIsDay = $derived(weather.current?.isDay ?? true);
  const condition = $derived(weatherCondition(currentCode, currentIsDay));
  const gpsState = $derived(
    gps.isDemo
      ? "demo"
      : gps.state.status === "ok"
        ? "ok"
        : gps.state.status === "disabled"
          ? "off"
          : "searching",
  );
  const bluetoothConnected = $derived(
    app.system?.bluetoothAvailable && app.system?.bluetoothPowered,
  );
</script>

<header
  class="status-bar"
  class:solid={app.view !== "home" && app.view !== "map" && app.view !== "trip"}
>
  <button class="clock" onclick={() => app.setView("home")} aria-label="Ir al inicio">
    <span class="time">{formatTime(app.now, app.settings.clock24h)}</span>
    <span class="date">{formatDateLong(app.now)}</span>
  </button>

  <div class="spacer"></div>

  <div class="status-actions">
    <button
      class="status-chip assistant-chip"
      class:listening={assistant.listening}
      onclick={() => void assistant.openPanel()}
      aria-label="Abrir asistente de voz"
      title="Asistente de voz"
    >
      <Icon name={assistant.listening ? "microphone" : "sparkles"} size={18} />
      <span class="chip-text">Asistente</span>
    </button>

    <button
      class="status-chip weather-chip"
      onclick={() => app.setView("weather")}
      aria-label="Abrir el clima"
      title={`${condition.label}${weather.locationName ? ` · ${weather.locationName}` : ""}`}
    >
      <WeatherIcon code={currentCode} isDay={currentIsDay} size={20} />
      {#if weather.current}
        <span>{formatTemp(weather.current.tempC, app.settings.units)}</span>
      {:else}
        <span class="faint">--°</span>
      {/if}
    </button>

    <button
      class="status-chip gps-chip"
      class:demo={gpsState === "demo"}
      class:warning={gpsState === "searching"}
      class:off={gpsState === "off"}
      onclick={() => app.setView(gps.isFixed ? "trip" : "settings")}
      title={gps.isDemo ? "GPS simulado (modo demo)" : "Estado del GPS"}
    >
      <Icon name="gps" size={18} />
      <span class="chip-text">
        {#if gpsState === "demo"}
          DEMO
        {:else if gpsState === "ok"}
          GPS
        {:else if gpsState === "off"}
          GPS off
        {:else}
          Sin GPS
        {/if}
      </span>
    </button>

    <button
      class="status-chip icon-only-mobile"
      class:active={bluetoothConnected}
      onclick={() => app.setView("phone")}
      title={bluetoothConnected ? "Bluetooth activo" : "Bluetooth"}
    >
      <Icon name={bluetoothConnected ? "bluetooth-connected" : "bluetooth"} size={18} />
    </button>

    <button
      class="status-chip network-chip"
      onclick={() => app.setView("settings")}
      title={app.system?.wifiSsid ?? app.system?.networkIface ?? "Red"}
    >
      <Icon name={app.system?.networkOnline ? "wifi" : "wifi-off"} size={18} />
      <span class="chip-text network-name">
        {app.system?.wifiSsid ?? (app.system?.networkOnline ? "En línea" : "Sin red")}
      </span>
    </button>

    <button
      class="status-chip battery-chip"
      onclick={() => app.setView("settings")}
      title={app.system?.batteryState ?? "Batería"}
    >
      <Icon name={app.system?.onAc ? "battery-charging" : "battery"} size={20} />
      <span class="chip-text">
        {app.system?.batteryPercent != null ? `${app.system.batteryPercent}%` : "--%"}
      </span>
    </button>
  </div>
</header>

<style>
  .status-bar {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    z-index: 30;
    height: var(--status-h);
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 var(--page-pad);
    background: linear-gradient(
      to bottom,
      rgba(4, 8, 14, 0.82) 0%,
      rgba(4, 8, 14, 0.52) 58%,
      rgba(4, 8, 14, 0) 100%
    );
    color: var(--text);
  }

  :global(.theme-light) .status-bar:not(.solid) {
    background: linear-gradient(
      to bottom,
      rgba(255, 255, 255, 0.86) 0%,
      rgba(255, 255, 255, 0.5) 58%,
      rgba(255, 255, 255, 0) 100%
    );
  }

  .status-bar.solid {
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .clock {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 1px;
    padding: 4px 8px 4px 0;
    min-height: 48px;
    justify-content: center;
    color: var(--text);
    border-radius: 10px;
  }

  .time {
    font-size: 1.55rem;
    line-height: 1;
    font-weight: 750;
    letter-spacing: -0.02em;
    font-variant-numeric: tabular-nums;
  }

  .date {
    font-size: 0.72rem;
    color: var(--text-2);
    font-weight: 550;
    letter-spacing: 0.01em;
    white-space: nowrap;
  }

  .status-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .status-chip {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 40px;
    padding: 7px 12px;
    border-radius: 999px;
    color: var(--text-2);
    background: rgba(255, 255, 255, 0.055);
    border: 1px solid rgba(255, 255, 255, 0.07);
    font-size: 0.82rem;
    font-weight: 650;
    white-space: nowrap;
    transition: background 0.12s ease, transform 0.12s ease, color 0.12s ease;
  }

  :global(.theme-light) .status-chip {
    background: rgba(15, 35, 60, 0.05);
    border-color: rgba(15, 35, 60, 0.08);
  }

  .status-chip:active {
    transform: scale(0.95);
    background: rgba(255, 255, 255, 0.12);
  }

  .status-chip.active {
    color: var(--accent);
  }

  .status-chip.demo {
    color: var(--amber);
    background: rgba(251, 191, 36, 0.1);
    border-color: rgba(251, 191, 36, 0.24);
  }

  .status-chip.warning {
    color: var(--text-3);
  }

  .status-chip.off {
    color: var(--red);
    background: rgba(251, 113, 133, 0.09);
    border-color: rgba(251, 113, 133, 0.18);
  }

  .weather-chip {
    color: var(--text);
  }

  .assistant-chip {
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.09);
    border-color: rgba(var(--accent-rgb), 0.22);
  }

  .assistant-chip.listening {
    color: #fff;
    background: rgba(225, 29, 72, 0.9);
    border-color: transparent;
    animation: pulse 1.2s ease-in-out infinite;
  }

  .network-name {
    max-width: 120px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  @media (max-width: 1280px) {
    .date,
    .network-name {
      display: none;
    }
    .network-chip {
      padding: 7px 10px;
    }
  }

  @media (max-width: 1020px) {
    .chip-text {
      display: none;
    }
    .status-chip {
      padding: 7px 10px;
    }
    .clock .time {
      font-size: 1.3rem;
    }
    .date {
      display: none;
    }
  }

  @media (max-height: 720px) {
    .time {
      font-size: 1.3rem;
    }
    .status-chip {
      min-height: 36px;
    }
  }
</style>
