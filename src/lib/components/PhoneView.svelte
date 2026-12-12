<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { api } from "$lib/api";
  import { app } from "$lib/stores/app.svelte";
  import { formatTime } from "$lib/format";
  import type { BluetoothDevice } from "$lib/types";

  interface RecentCall {
    number: string;
    at: number;
  }

  let number = $state("");
  let devices = $state<BluetoothDevice[]>([]);
  let loadingDevices = $state(false);
  let recentCalls = $state<RecentCall[]>([]);

  const keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "*", "0", "#"];

  onMount(() => {
    loadCalls();
    void refreshDevices();
  });

  async function refreshDevices(): Promise<void> {
    if (loadingDevices) return;
    loadingDevices = true;
    try {
      devices = await api.getBluetoothDevices();
    } catch (error) {
      app.toast(`Bluetooth: ${String(error)}`, "warning");
    } finally {
      loadingDevices = false;
    }
  }

  function loadCalls(): void {
    try {
      const raw = localStorage.getItem("caros.calls");
      if (raw) recentCalls = JSON.parse(raw) as RecentCall[];
    } catch {
      recentCalls = [];
    }
  }

  function saveCalls(): void {
    localStorage.setItem("caros.calls", JSON.stringify(recentCalls.slice(0, 12)));
  }

  function press(key: string): void {
    if (number.length >= 22) return;
    number += key;
    if ("vibrate" in navigator) navigator.vibrate?.(8);
  }

  function backspace(): void {
    number = number.slice(0, -1);
  }

  function clear(): void {
    number = "";
  }

  function pickRecent(call: RecentCall): void {
    number = call.number;
  }

  async function call(): Promise<void> {
    if (!number.trim()) {
      app.toast("Marca un número primero", "info");
      return;
    }
    try {
      await api.openExternal(`tel:${number.replace(/[^\d+*#]/g, "")}`);
      recentCalls = [
        { number, at: Date.now() },
        ...recentCalls.filter((call) => call.number !== number),
      ].slice(0, 12);
      saveCalls();
      app.toast("Abriendo el marcador del sistema…", "info");
    } catch (error) {
      app.toast(
        `No hay una aplicación de llamadas disponible: ${String(error)}`,
        "error",
        6000,
      );
    }
  }

  async function openBluetoothSettings(): Promise<void> {
    try {
      await api.openSystemSettings("bluetooth");
    } catch (error) {
      app.toast(String(error), "error");
    }
  }

  async function openNetworkSettings(): Promise<void> {
    try {
      await api.openSystemSettings("wifi");
    } catch (error) {
      app.toast(String(error), "error");
    }
  }
</script>

<div class="phone-view">
  <section class="dialer card">
    <div class="dialer-head">
      <div>
        <span class="label">Teléfono</span>
        <h1>Marcador</h1>
      </div>
      <span class="bt-pill" class:on={app.system?.bluetoothPowered}>
        <Icon name={app.system?.bluetoothPowered ? "bluetooth-connected" : "bluetooth"} size={16} />
        {app.system?.bluetoothPowered ? "Bluetooth activo" : "Bluetooth inactivo"}
      </span>
    </div>

    <div class="number-display" class:empty={!number}>
      {number || "Marca un número"}
      {#if number}
        <button class="backspace" onclick={backspace} aria-label="Borrar dígito">
          <Icon name="backspace" size={22} />
        </button>
      {/if}
    </div>

    <div class="keypad">
      {#each keys as key (key)}
        <button class="key" onclick={() => press(key)}>
          <span class="key-main">{key}</span>
          {#if key === "2"}<span class="key-sub">ABC</span>{/if}
          {#if key === "3"}<span class="key-sub">DEF</span>{/if}
          {#if key === "4"}<span class="key-sub">GHI</span>{/if}
          {#if key === "5"}<span class="key-sub">JKL</span>{/if}
          {#if key === "6"}<span class="key-sub">MNO</span>{/if}
          {#if key === "7"}<span class="key-sub">PQRS</span>{/if}
          {#if key === "8"}<span class="key-sub">TUV</span>{/if}
          {#if key === "9"}<span class="key-sub">WXYZ</span>{/if}
        </button>
      {/each}
    </div>

    <div class="dial-actions">
      <button class="clear-number" onclick={clear} disabled={!number}>Borrar todo</button>
      <button class="call-btn" onclick={() => void call()} aria-label="Llamar">
        <Icon name="call" size={28} />
      </button>
      <button class="open-settings" onclick={() => void openBluetoothSettings()}>
        <Icon name="bluetooth" size={20} />
        Bluetooth
      </button>
    </div>

    <p class="dial-hint">
      <Icon name="info" size={15} />
      CarOS abre el marcador del sistema. Para llamar necesitas un teléfono enlazado por
      Bluetooth o una aplicación de telefonía compatible con Ubuntu.
    </p>
  </section>

  <aside class="phone-side">
    <div class="bt-card card">
      <div class="bt-head">
        <div>
          <span class="label">Conexión</span>
          <h2>Teléfono y Bluetooth</h2>
        </div>
        <button class="icon-btn" onclick={() => void refreshDevices()} aria-label="Actualizar">
          <Icon name="refresh" size={18} class={loadingDevices ? "spin" : ""} />
        </button>
      </div>

      <div class="bt-state">
        <span
          class="bt-state__dot"
          class:on={app.system?.bluetoothAvailable && app.system?.bluetoothPowered}
          class:off={!app.system?.bluetoothAvailable}
        ></span>
        <div>
          <strong>
            {#if !app.system?.bluetoothAvailable}
              Sin adaptador Bluetooth
            {:else if app.system.bluetoothPowered}
              Bluetooth encendido
            {:else}
              Bluetooth apagado
            {/if}
          </strong>
          <span>
            {app.system?.bluetoothAvailable
              ? "Empareja tu teléfono desde la configuración del sistema."
              : "Este equipo no tiene adaptador Bluetooth detectado."}
          </span>
        </div>
      </div>

      {#if devices.length}
        <div class="device-list">
          {#each devices as device (device.mac)}
            <div class="device">
              <span class="device-icon" class:connected={device.connected}>
                <Icon name={device.connected ? "bluetooth-connected" : "bluetooth"} size={19} />
              </span>
              <span class="device-text">
                <strong>{device.name}</strong>
                <small>{device.mac} · {device.connected ? "Conectado" : "Emparejado"}</small>
              </span>
              {#if device.connected}
                <span class="device-live"><span class="dot"></span> En línea</span>
              {/if}
            </div>
          {/each}
        </div>
      {:else}
        <div class="bt-empty">
          <Icon name="headphones" size={22} />
          <span>No hay dispositivos emparejados todavía.</span>
        </div>
      {/if}

      <div class="bt-actions">
        <button class="btn btn-soft" onclick={() => void openBluetoothSettings()}>
          <Icon name="settings" size={18} /> Abrir Bluetooth
        </button>
        <button class="btn" onclick={() => void openNetworkSettings()}>
          <Icon name="wifi" size={18} /> Red
        </button>
      </div>
    </div>

    <div class="calls-card card">
      <div class="calls-head">
        <div>
          <span class="label">Historial local</span>
          <h2>Llamadas recientes</h2>
        </div>
        {#if recentCalls.length}
          <button
            class="mini-link"
            onclick={() => {
              recentCalls = [];
              saveCalls();
            }}
          >
            Borrar
          </button>
        {/if}
      </div>

      {#if recentCalls.length}
        <div class="calls-list">
          {#each recentCalls as call, index (call.number + call.at)}
            <button class="call-item" onclick={() => pickRecent(call)}>
              <span class="call-icon"><Icon name="call" size={18} /></span>
              <span class="call-text">
                <strong>{call.number}</strong>
                <small>{formatTime(new Date(call.at), app.settings.clock24h)}</small>
              </span>
              {#if index === 0}<span class="pill">Última</span>{/if}
              <Icon name="chevron-right" size={17} />
            </button>
          {/each}
        </div>
      {:else}
        <div class="calls-empty">
          <Icon name="clock" size={20} />
          <span>Las llamadas marcadas aparecerán aquí.</span>
        </div>
      {/if}
    </div>

    <div class="help-card card">
      <div class="help-head">
        <span class="help-icon"><Icon name="bluetooth-connected" size={20} /></span>
        <div>
          <span class="label">Cómo conectar</span>
          <h2>Tu teléfono en 3 pasos</h2>
        </div>
      </div>
      <ol class="help-steps">
        <li><span>1</span> Activa Bluetooth en tu teléfono y en la tablet.</li>
        <li><span>2</span> Empareja los dispositivos desde los ajustes de Ubuntu.</li>
        <li><span>3</span> Permite llamadas y contactos para usarlos desde CarOS.</li>
      </ol>
      <button class="btn btn-soft help-btn" onclick={() => void openBluetoothSettings()}>
        <Icon name="settings" size={17} /> Abrir ajustes de Bluetooth
      </button>
    </div>
  </aside>
</div>

<style>
  .phone-view {
    pointer-events: auto;
    position: relative;
    display: grid;
    grid-template-columns: minmax(360px, 0.9fr) minmax(360px, 1.1fr);
    gap: 22px;
    height: 100%;
    padding: calc(var(--status-h) + 14px) var(--page-pad) calc(var(--dock-h) + 20px);
    overflow: hidden;
  }

  .dialer {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 20px;
    overflow-y: auto;
    scrollbar-width: none;
  }

  .dialer-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
  }

  .dialer-head h1 {
    margin-top: 2px;
    font-size: 1.4rem;
    font-weight: 780;
    letter-spacing: -0.03em;
  }

  .bt-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text-3);
    font-size: 0.68rem;
    font-weight: 700;
    white-space: nowrap;
  }

  .bt-pill.on {
    color: var(--green);
    background: rgba(52, 211, 153, 0.1);
    border-color: rgba(52, 211, 153, 0.24);
  }

  .number-display {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    min-height: 82px;
    margin: 14px 0 8px;
    padding: 10px 16px;
    border-radius: 20px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    font-size: clamp(1.6rem, 3vw, 2.5rem);
    font-weight: 750;
    letter-spacing: 0.04em;
    font-variant-numeric: tabular-nums;
    word-break: break-all;
    text-align: center;
  }

  .number-display.empty {
    color: var(--text-3);
    font-size: 1.05rem;
    font-weight: 550;
    letter-spacing: 0;
  }

  .backspace {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    margin-left: 12px;
    border-radius: 13px;
    background: rgba(255, 255, 255, 0.07);
    color: var(--text-2);
  }

  .keypad {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
    width: min(360px, 100%);
  }

  .key {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 58px;
    border-radius: 16px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text);
    transition: transform 0.1s ease, background 0.1s ease;
  }

  .key:active {
    transform: scale(0.94);
    background: var(--surface-3);
  }

  .key-main {
    font-size: 1.32rem;
    font-weight: 700;
    line-height: 1;
  }

  .key-sub {
    margin-top: 2px;
    color: var(--text-3);
    font-size: 0.52rem;
    font-weight: 700;
    letter-spacing: 0.12em;
  }

  .dial-actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    width: min(360px, 100%);
    margin-top: 14px;
  }

  .clear-number,
  .open-settings {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 42px;
    padding: 0 10px;
    color: var(--text-3);
    font-size: 0.72rem;
    font-weight: 650;
  }

  .clear-number:disabled {
    opacity: 0.4;
  }

  .call-btn {
    display: grid;
    place-items: center;
    width: 66px;
    height: 66px;
    border-radius: 50%;
    background: linear-gradient(150deg, #34d399, #0f9f6e);
    color: #03140d;
    box-shadow: 0 14px 30px rgba(16, 185, 129, 0.3);
  }

  .call-btn:active {
    transform: scale(0.93);
  }

  .dial-hint {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    width: min(360px, 100%);
    margin-top: 14px;
    color: var(--text-3);
    font-size: 0.68rem;
    line-height: 1.4;
  }

  .phone-side {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
  }

  .bt-card,
  .calls-card {
    padding: 18px;
  }

  .bt-head,
  .calls-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .bt-head h2,
  .calls-head h2 {
    margin-top: 2px;
    font-size: 1.12rem;
    font-weight: 720;
    letter-spacing: -0.02em;
  }

  .bt-head .icon-btn {
    width: 42px;
    height: 42px;
    border-radius: 12px;
  }

  .bt-state {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    margin: 14px 0;
    padding: 12px;
    border-radius: 15px;
    background: var(--surface-2);
    border: 1px solid var(--border);
  }

  .bt-state__dot {
    width: 11px;
    height: 11px;
    margin-top: 4px;
    border-radius: 50%;
    background: var(--text-3);
    box-shadow: 0 0 0 4px rgba(120, 140, 160, 0.12);
    flex: none;
  }

  .bt-state__dot.on {
    background: var(--green);
    box-shadow: 0 0 0 4px rgba(52, 211, 153, 0.13);
  }

  .bt-state__dot.off {
    background: var(--red);
    box-shadow: 0 0 0 4px rgba(251, 113, 133, 0.12);
  }

  .bt-state div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .bt-state strong {
    font-size: 0.88rem;
  }

  .bt-state span {
    color: var(--text-2);
    font-size: 0.76rem;
    line-height: 1.35;
  }

  .device-list {
    display: flex;
    flex-direction: column;
  }

  .device {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 10px 0;
    border-top: 1px solid var(--border);
  }

  .device:first-child {
    border-top: 0;
  }

  .device-icon {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: 12px;
    background: var(--surface-2);
    color: var(--text-3);
    flex: none;
  }

  .device-icon.connected {
    background: rgba(52, 211, 153, 0.12);
    color: var(--green);
  }

  .device-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    flex: 1;
    min-width: 0;
  }

  .device-text strong {
    font-size: 0.82rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .device-text small {
    color: var(--text-3);
    font-size: 0.68rem;
  }

  .device-live {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--green);
    font-size: 0.64rem;
    font-weight: 700;
    flex: none;
  }

  .bt-empty,
  .calls-empty {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 16px;
    border-radius: 14px;
    background: var(--surface-2);
    color: var(--text-3);
    font-size: 0.78rem;
  }

  .bt-actions {
    display: flex;
    gap: 8px;
    margin-top: 14px;
  }

  .bt-actions .btn {
    flex: 1;
    min-height: 46px;
    font-size: 0.8rem;
    padding: 0 12px;
  }

  .calls-list {
    margin-top: 10px;
    display: flex;
    flex-direction: column;
  }

  .call-item {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 10px 4px;
    border-top: 1px solid var(--border);
    text-align: left;
    color: var(--text);
  }

  .call-item:first-child {
    border-top: 0;
  }

  .call-icon {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 12px;
    background: rgba(52, 211, 153, 0.1);
    color: var(--green);
    flex: none;
  }

  .call-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    flex: 1;
    min-width: 0;
  }

  .call-text strong {
    font-size: 0.84rem;
  }

  .call-text small {
    color: var(--text-3);
    font-size: 0.68rem;
  }

  .mini-link {
    color: var(--accent);
    font-size: 0.72rem;
    font-weight: 700;
    padding: 6px;
  }

  .help-card {
    padding: 16px;
  }

  .help-head {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }

  .help-icon {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 12px;
    background: rgba(var(--accent-rgb), 0.12);
    color: var(--accent);
    flex: none;
  }

  .help-head h2 {
    margin-top: 2px;
    font-size: 1.02rem;
    font-weight: 720;
    letter-spacing: -0.02em;
  }

  .help-steps {
    display: flex;
    flex-direction: column;
    gap: 7px;
    margin: 12px 0 12px;
    padding: 0;
    list-style: none;
    color: var(--text-2);
    font-size: 0.76rem;
    line-height: 1.4;
  }

  .help-steps li {
    display: flex;
    align-items: flex-start;
    gap: 8px;
  }

  .help-steps li span {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    min-width: 20px;
    border-radius: 50%;
    background: var(--surface-2);
    color: var(--accent);
    font-size: 0.62rem;
    font-weight: 750;
  }

  .help-btn {
    width: 100%;
    min-height: 42px;
    font-size: 0.76rem;
  }

  @media (max-width: 980px) {
    .phone-view {
      grid-template-columns: 1fr;
      overflow-y: auto;
      gap: 14px;
    }
    .phone-side {
      overflow: visible;
    }
    .keypad {
      gap: 6px;
    }
    .key {
      min-height: 48px;
    }
  }

  @media (max-height: 720px) {
    .phone-view {
      padding-top: calc(var(--status-h) + 8px);
    }
    .number-display {
      min-height: 64px;
    }
    .key {
      min-height: 46px;
    }
    .dial-hint {
      display: none;
    }
  }
</style>
