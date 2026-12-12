<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/components/Icon.svelte";
  import Toggle from "$lib/components/Toggle.svelte";
  import { api } from "$lib/api";
  import { app } from "$lib/stores/app.svelte";
  import { assistant } from "$lib/stores/assistant.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { player } from "$lib/stores/player.svelte";
  import { weather } from "$lib/stores/weather.svelte";
  import { defaultSettings } from "$lib/types";
  import type { SerialPortInfo } from "$lib/types";

  let ports = $state<SerialPortInfo[]>([]);
  let loadingPorts = $state(false);
  let uiScale = $state(app.settings.uiScale);
  let sysVolume = $state(app.system?.volumePercent ?? 50);
  let logs = $state("");
  let showLogs = $state(false);
  let routingServer = $state(app.settings.routing.server);
  let cloudKey = $state(app.settings.assistant.cloudApiKey);
  let cloudBase = $state(app.settings.assistant.cloudBaseUrl);
  let cloudModel = $state(app.settings.assistant.cloudModel);

  const checks = $derived([
    { label: "Backend", ok: app.ready, detail: app.appInfo ? `v${app.appInfo.version}` : "—" },
    {
      label: "GPS",
      ok: gps.isFixed,
      detail: gps.isDemo ? "simulado" : gps.isFixed ? "señal válida" : "sin señal",
      warning: gps.isDemo,
    },
    {
      label: "Red",
      ok: Boolean(app.system?.networkOnline),
      detail: app.system?.wifiSsid ?? "sin conexión",
    },
    {
      label: "Mapas",
      ok: Boolean(app.tileStatus?.running) || Boolean(app.system?.networkOnline),
      detail: app.tileStatus?.running
        ? `${app.tileStatus.tileCount} teselas offline`
        : "tiles online",
    },
    {
      label: "Música",
      ok: player.tracks.length > 0,
      detail: `${player.tracks.length} canciones`,
      warning: player.tracks.length === 0,
    },
    {
      label: "Bluetooth",
      ok: Boolean(app.system?.bluetoothAvailable),
      detail: app.system?.bluetoothAvailable ? "disponible" : "sin adaptador",
      warning: !app.system?.bluetoothAvailable,
    },
    {
      label: "Almacenamiento",
      ok: (app.system?.storageFreeGb ?? 0) > 2,
      detail: `${(app.system?.storageFreeGb ?? 0).toFixed(1)} GB libres`,
    },
  ]);

  onMount(() => {
    void loadPorts();
    void refreshTiles();
    void assistant.refreshStatus();
  });

  $effect(() => {
    uiScale = app.settings.uiScale;
  });

  $effect(() => {
    if (app.system?.volumePercent != null) sysVolume = app.system.volumePercent;
  });

  $effect(() => {
    routingServer = app.settings.routing.server;
    cloudKey = app.settings.assistant.cloudApiKey;
    cloudBase = app.settings.assistant.cloudBaseUrl;
    cloudModel = app.settings.assistant.cloudModel;
  });

  async function loadPorts(): Promise<void> {
    loadingPorts = true;
    try {
      ports = await api.listSerialPorts();
    } catch {
      ports = [];
    } finally {
      loadingPorts = false;
    }
  }

  async function applyGps(patch: Partial<{ mode: string; port: string | null; baud: number }>): Promise<void> {
    app.updateSettings((settings) => {
      if (patch.mode !== undefined) settings.gps.mode = patch.mode as typeof settings.gps.mode;
      if (patch.port !== undefined) settings.gps.port = patch.port;
      if (patch.baud !== undefined) settings.gps.baud = patch.baud;
    });
    try {
      await api.setGpsConfig(
        app.settings.gps.mode,
        app.settings.gps.port,
        app.settings.gps.baud,
      );
      await gps.refreshNow();
    } catch (error) {
      app.toast(`No se pudo configurar el GPS: ${String(error)}`, "error");
    }
  }

  function setTheme(theme: "auto" | "dark" | "light"): void {
    app.updateSettings((settings) => {
      settings.theme = theme;
      const hour = new Date().getHours();
      settings.map.style =
        theme === "light" || (theme === "auto" && hour >= 7 && hour < 19)
          ? "light"
          : "dark";
    });
  }

  function setUnits(units: "metric" | "imperial"): void {
    app.updateSettings((settings) => {
      settings.units = units;
    });
  }

  function setMapStyle(style: "dark" | "light"): void {
    app.updateSettings((settings) => {
      settings.map.style = style;
    });
  }

  function commitUiScale(): void {
    void app.setUiScale(uiScale);
  }

  function commitVolume(): void {
    void api
      .setSystemVolume(sysVolume)
      .catch((error) => app.toast(String(error), "warning"));
  }

  function commitRoutingServer(): void {
    const value = routingServer.trim() || "https://router.project-osrm.org";
    app.updateSettings((settings) => {
      settings.routing.server = value;
    });
  }

  async function refreshTiles(): Promise<void> {
    try {
      app.tileStatus = await api.getTileStatus();
    } catch {
      // Sin estado de mapas.
    }
  }

  async function refreshLogs(): Promise<void> {
    try {
      logs = await api.getLogs(300);
      showLogs = true;
    } catch (error) {
      app.toast(String(error), "error");
    }
  }

  function updateAssistant(mutator: (settings: typeof app.settings.assistant) => void): void {
    app.updateSettings((settings) => mutator(settings.assistant));
  }

  async function addMusicDir(): Promise<void> {
    app.openFolderPicker("music");
  }

  function removeMusicDir(dir: string): void {
    app.updateSettings((settings) => {
      settings.music.dirs = settings.music.dirs.filter((item) => item !== dir);
    });
    void player.loadLibrary(true);
  }

  function rescanMusic(): void {
    void player.loadLibrary(true);
  }

  async function openMusicDir(dir: string): Promise<void> {
    try {
      await api.openMusicFolder(dir);
    } catch (error) {
      app.toast(String(error), "error");
    }
  }

  async function openMaps(): Promise<void> {
    try {
      await api.openMapsFolder();
    } catch (error) {
      app.toast(String(error), "error");
    }
  }

  async function chooseCity(): Promise<void> {
    app.openSearch("city");
  }

  async function resetSettings(): Promise<void> {
    if (!window.confirm("¿Restablecer todos los ajustes de CarOS? Se conservarán tus archivos.")) {
      return;
    }
    const defaults = defaultSettings();
    const fresh = {
      ...defaults,
      onboarded: true,
      music: { ...defaults.music, dirs: app.settings.music.dirs },
    };
    try {
      const saved = await api.saveSettings(fresh);
      app.settings = saved;
      await api.setGpsConfig(saved.gps.mode, saved.gps.port, saved.gps.baud);
      await gps.refreshNow();
      app.toast("Ajustes restablecidos", "success");
    } catch (error) {
      app.toast(String(error), "error");
    }
  }

  async function confirmQuit(): Promise<void> {
    if (window.confirm("¿Salir de CarOS?")) await app.quit();
  }

  async function confirmRestart(): Promise<void> {
    if (window.confirm("¿Reiniciar CarOS?")) await app.restart();
  }

  function formatStorage(): string {
    const mb = app.system?.memoryUsedMb ?? 0;
    const total = app.system?.memoryTotalMb ?? 0;
    return total ? `${(mb / 1024).toFixed(1)} / ${(total / 1024).toFixed(1)} GB` : "—";
  }
</script>

<div class="settings-view scroll-y">
  <header class="settings-header">
    <div>
      <span class="label">Sistema</span>
      <h1>Ajustes</h1>
      <p>Personaliza CarOS para esta tablet y para tu forma de conducir.</p>
    </div>
    <div class="settings-head-actions">
      <span class="save-state" class:saving={app.saving}>
        <span class="dot" class:green={!app.saving} class:amber={app.saving}></span>
        {app.saving ? "Guardando…" : "Ajustes guardados"}
      </span>
      <button class="btn btn-soft" onclick={() => void app.setFullscreen(!app.settings.fullscreen)}>
        <Icon name="panel-left" size={18} />
        {app.settings.fullscreen ? "Salir de pantalla completa" : "Pantalla completa"}
      </button>
    </div>
  </header>

  <div class="settings-grid">
    <div class="settings-col">
      <section class="settings-card">
        <div class="card-head">
          <span class="card-icon"><Icon name="sliders" size={20} /></span>
          <div>
            <h2>Apariencia</h2>
            <p>Tema, escala y unidades de la interfaz.</p>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Tema</strong>
            <span>Automático cambia entre día y noche.</span>
          </div>
          <div class="segmented">
            {#each [["auto", "Automático"], ["dark", "Oscuro"], ["light", "Claro"]] as [value, label] (value)}
              <button
                class:active={app.settings.theme === value}
                onclick={() => setTheme(value as "auto" | "dark" | "light")}
              >{label}</button>
            {/each}
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Unidades</strong>
            <span>Velocidad, distancia y temperatura.</span>
          </div>
          <div class="segmented">
            <button class:active={app.settings.units === "metric"} onclick={() => setUnits("metric")}>km · °C</button>
            <button class:active={app.settings.units === "imperial"} onclick={() => setUnits("imperial")}>mi · °F</button>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Escala de interfaz</strong>
            <span>Amplía los controles para usarlos con guantes o de un vistazo.</span>
          </div>
          <div class="slider-control">
            <input
              type="range"
              min="0.8"
              max="1.4"
              step="0.05"
              bind:value={uiScale}
              style={`--fill:${((uiScale - 0.8) / 0.6) * 100}%`}
              onchange={commitUiScale}
            />
            <span>{Math.round(uiScale * 100)}%</span>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Reloj de 24 horas</strong>
            <span>Formato de las horas en toda la app.</span>
          </div>
          <Toggle
            checked={app.settings.clock24h}
            label="Reloj de 24 horas"
            onchange={(value) => app.updateSettings((settings) => (settings.clock24h = value))}
          />
        </div>
      </section>

      <section class="settings-card">
        <div class="card-head">
          <span class="card-icon"><Icon name="navigation" size={20} /></span>
          <div>
            <h2>Navegación y mapas</h2>
            <p>Estilo del mapa, rutas y mapas sin conexión.</p>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Estilo del mapa</strong>
            <span>Claro para el día, oscuro para la noche.</span>
          </div>
          <div class="segmented">
            <button class:active={app.settings.map.style === "dark"} onclick={() => setMapStyle("dark")}>Oscuro</button>
            <button class:active={app.settings.map.style === "light"} onclick={() => setMapStyle("light")}>Claro</button>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Priorizar mapas offline</strong>
            <span>Usa el MBTiles local si está disponible.</span>
          </div>
          <Toggle
            checked={app.settings.map.preferOffline}
            label="Priorizar mapas offline"
            onchange={(value) => app.updateSettings((settings) => (settings.map.preferOffline = value))}
          />
        </div>

        <div class="offline-block">
          <div class="offline-head">
            <span class="offline-status">
              <span class="dot" class:green={app.tileStatus?.running} class:amber={!app.tileStatus?.running}></span>
              {#if app.tileStatus?.running}
                Mapa offline activo
              {:else if app.tileStatus?.error}
                Error: {app.tileStatus.error}
              {:else}
                Sin mapa offline
              {/if}
            </span>
            <button class="mini-link" onclick={() => void refreshTiles()}>
              <Icon name="refresh" size={14} /> Actualizar
            </button>
          </div>
          {#if app.tileStatus?.file}
            <div class="offline-file">{app.tileStatus.file}</div>
            <div class="offline-meta">
              {app.tileStatus.name || "Mapa"} · {app.tileStatus.tileCount} teselas · {app.tileStatus.format || "?"}
              {#if app.tileStatus.minzoom != null && app.tileStatus.maxzoom != null}
                · z{app.tileStatus.minzoom}–{app.tileStatus.maxzoom}
              {/if}
            </div>
          {:else}
            <p class="offline-help">
              Copia un archivo <code>.mbtiles</code> raster en la carpeta de mapas y reinicia CarOS.
            </p>
          {/if}
          <div class="offline-actions">
            <button class="btn btn-soft" onclick={() => void openMaps()}>
              <Icon name="folder-open" size={17} /> Abrir carpeta de mapas
            </button>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Servidor de rutas</strong>
            <span>Instancia OSRM compatible. Sin conexión no se calculan rutas.</span>
          </div>
          <input
            class="text-input"
            type="text"
            bind:value={routingServer}
            onchange={commitRoutingServer}
            placeholder="https://router.project-osrm.org"
          />
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Indicaciones por voz</strong>
            <span>Anuncia los giros durante la navegación.</span>
          </div>
          <Toggle
            checked={app.settings.voiceGuidance}
            label="Indicaciones por voz"
            onchange={(value) => app.updateSettings((settings) => (settings.voiceGuidance = value))}
          />
        </div>
      </section>

      <section class="settings-card">
        <div class="card-head">
          <span class="card-icon"><Icon name="gps" size={20} /></span>
          <div>
            <h2>GPS y ubicación</h2>
            <p>Receptor serie NMEA o modo demostración.</p>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Modo de GPS</strong>
            <span>Auto detecta un receptor USB serie NMEA.</span>
          </div>
          <div class="segmented">
            {#each [["auto", "Auto"], ["off", "Apagado"]] as [value, label] (value)}
              <button
                class:active={app.settings.gps.mode === value}
                onclick={() => void applyGps({ mode: value })}
              >{label}</button>
            {/each}
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Puerto serie</strong>
            <span>Selecciona el dispositivo del receptor GPS.</span>
          </div>
          <div class="inline-control">
            <select
              value={app.settings.gps.port ?? ""}
              onchange={(event) => void applyGps({ port: (event.currentTarget as HTMLSelectElement).value || null })}
            >
              <option value="">Detección automática</option>
              {#each ports as port (port.name)}
                <option value={port.name}>{port.name}{port.manufacturer ? ` · ${port.manufacturer}` : ""}</option>
              {/each}
            </select>
            <button class="icon-btn" onclick={() => void loadPorts()} aria-label="Buscar puertos">
              <Icon name="refresh" size={18} class={loadingPorts ? "spin" : ""} />
            </button>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Velocidad en baudios</strong>
            <span>Habitual: 9600 para módulos NMEA.</span>
          </div>
          <select
            value={app.settings.gps.baud}
            onchange={(event) => void applyGps({ baud: Number((event.currentTarget as HTMLSelectElement).value) })}
          >
            {#each [4800, 9600, 19200, 38400, 57600, 115200] as baud (baud)}
              <option value={baud}>{baud}</option>
            {/each}
          </select>
        </div>

<div class="gps-state">
          <span class="dot" class:green={gps.state.status === "ok"}></span>
          <span>
            {gps.state.status === "ok"
              ? `Señal válida · ${gps.satellites ?? "?"} satélites · ±${Math.round(gps.accuracyM ?? 0)} m`
              : gps.state.error ?? "Buscando receptor GPS…"}
          </span>
        </div>
      </section>
    </div>

    <div class="settings-col">
      <section class="settings-card">
        <div class="card-head">
          <span class="card-icon"><Icon name="weather" size={20} /></span>
          <div>
            <h2>Clima</h2>
            <p>Ubicación usada para la previsión.</p>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Ubicación</strong>
            <span>{weather.locationName}{app.settings.weather.mode === "gps" ? " · siguiendo el GPS" : ""}</span>
          </div>
          <div class="segmented">
            <button class:active={app.settings.weather.mode === "gps"} onclick={() => void weather.useGpsLocation()}>GPS</button>
            <button class:active={app.settings.weather.mode === "fixed"} onclick={() => void chooseCity()}>Ciudad</button>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Ciudad fija</strong>
            <span>{app.settings.weather.name}</span>
          </div>
          <button class="btn btn-soft" onclick={() => void chooseCity()}>
            <Icon name="search" size={17} /> Cambiar
          </button>
        </div>
      </section>

      <section class="settings-card">
        <div class="card-head">
          <span class="card-icon"><Icon name="music" size={20} /></span>
          <div>
            <h2>Música</h2>
            <p>Carpetas que CarOS escanea en busca de audio.</p>
          </div>
        </div>

        <div class="music-dirs">
          {#each app.settings.music.dirs as dir (dir)}
            <div class="music-dir">
              <span class="music-dir__icon"><Icon name="folder" size={18} /></span>
              <span class="music-dir__path" title={dir}>{dir}</span>
              <button class="mini-icon" onclick={() => void openMusicDir(dir)} aria-label="Abrir carpeta">
                <Icon name="folder-open" size={16} />
              </button>
              <button class="mini-icon danger" onclick={() => removeMusicDir(dir)} aria-label="Quitar carpeta">
                <Icon name="trash" size={16} />
              </button>
            </div>
          {:else}
            <div class="music-empty">
              <Icon name="folder" size={20} />
              <span>No hay carpetas configuradas. Añade tu música para empezar.</span>
            </div>
          {/each}
        </div>

        <div class="music-actions">
          <button class="btn btn-soft" onclick={() => void addMusicDir()}>
            <Icon name="plus" size={17} /> Añadir carpeta
          </button>
          <button class="btn" onclick={rescanMusic} disabled={player.loading || !app.settings.music.dirs.length}>
            <Icon name="refresh" size={17} class={player.loading ? "spin" : ""} />
            {player.loading ? "Escaneando…" : "Volver a escanear"}
          </button>
        </div>
        <div class="music-summary">
          {player.tracks.length} {player.tracks.length === 1 ? "canción" : "canciones"} ·
          {new Set(player.tracks.map((track) => track.artist)).size}
          {new Set(player.tracks.map((track) => track.artist)).size === 1 ? "artista" : "artistas"}
        </div>
      </section>

      <section class="settings-card">
        <div class="card-head">
          <span class="card-icon"><Icon name="settings" size={20} /></span>
          <div>
            <h2>Sistema</h2>
            <p>Pantalla, energía y volumen del equipo.</p>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Pantalla completa</strong>
            <span>Modo kiosco para el coche.</span>
          </div>
          <Toggle
            checked={app.settings.fullscreen}
            label="Pantalla completa"
            onchange={(value) => void app.setFullscreen(value)}
          />
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Evitar que se apague la pantalla</strong>
            <span>Inhibe el reposo mientras CarOS está abierto.</span>
          </div>
          <Toggle
            checked={app.settings.keepAwake}
            label="Evitar reposo"
            onchange={(value) => void app.toggleKeepAwake(value)}
          />
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Volumen del sistema</strong>
            <span>Altavoces o salida de audio de la tablet.</span>
          </div>
          <div class="slider-control">
            <input
              type="range"
              min="0"
              max="100"
              step="1"
              bind:value={sysVolume}
              style={`--fill:${sysVolume}%`}
              onchange={commitVolume}
            />
            <span>{sysVolume}%</span>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Configuración del sistema</strong>
            <span>Abre los ajustes de Ubuntu para pantalla, red o energía.</span>
          </div>
          <div class="inline-buttons">
            <button class="btn btn-soft" onclick={() => void api.openSystemSettings("display")}>Pantalla</button>
            <button class="btn btn-soft" onclick={() => void api.openSystemSettings("power")}>Energía</button>
          </div>
        </div>
      </section>

      <section class="settings-card">
        <div class="card-head">
          <span class="card-icon"><Icon name="sparkles" size={20} /></span>
          <div>
            <h2>Asistente de voz</h2>
            <p>Comandos locales y LLM en la nube opcional.</p>
          </div>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Asistente activado</strong>
            <span>Micrófono, comandos y respuestas por voz.</span>
          </div>
          <Toggle
            checked={app.settings.assistant.enabled}
            label="Asistente activado"
            onchange={(value) => updateAssistant((settings) => (settings.enabled = value))}
          />
        </div>

        <div class="assistant-local">
          <div class="assistant-local__head">
            <span class="offline-status">
              <span class="dot" class:green={assistant.status?.ready} class:amber={!assistant.status?.ready}></span>
              {#if assistant.status?.ready}
                Voz local lista · {assistant.status.modelSizeMb.toFixed(0)} MB
              {:else if assistant.preparing}
                Descargando modelo local…
              {:else}
                Modelo local no descargado
              {/if}
            </span>
            {#if !assistant.status?.ready}
              <button class="btn btn-soft" onclick={() => void assistant.prepare()} disabled={assistant.preparing}>
                <Icon name="download" size={16} class={assistant.preparing ? "spin" : ""} />
                {assistant.preparing ? "Descargando…" : "Descargar 47 MB"}
              </button>
            {/if}
          </div>
          <p class="offline-help">
            Vosk en español se ejecuta en la tablet. El audio no sale del dispositivo. La primera
            descarga necesita conexión; después funciona sin Internet.
          </p>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>Duración de escucha</strong>
            <span>Segundos que el micrófono permanece activo.</span>
          </div>
          <select
            value={app.settings.assistant.listenSeconds}
            onchange={(event) => updateAssistant((settings) => (settings.listenSeconds = Number((event.currentTarget as HTMLSelectElement).value)))}
          >
            {#each [4, 6, 8, 10] as seconds (seconds)}
              <option value={seconds}>{seconds} s</option>
            {/each}
          </select>
        </div>

        <div class="setting-row">
          <div class="setting-label">
            <strong>LLM en la nube (opcional)</strong>
            <span>Solo se usa si el comando local no se entiende.</span>
          </div>
          <Toggle
            checked={app.settings.assistant.cloudEnabled}
            label="LLM en la nube"
            onchange={(value) => updateAssistant((settings) => (settings.cloudEnabled = value))}
          />
        </div>

        {#if app.settings.assistant.cloudEnabled}
          <div class="cloud-config">
            <label>
              <span>Endpoint compatible con OpenAI</span>
              <input
                type="text"
                value={cloudBase}
                onchange={(event) => {
                  cloudBase = (event.currentTarget as HTMLInputElement).value;
                  updateAssistant((settings) => (settings.cloudBaseUrl = cloudBase));
                }}
                placeholder="https://api.openai.com/v1"
              />
            </label>
            <label>
              <span>Modelo</span>
              <input
                type="text"
                value={cloudModel}
                onchange={(event) => {
                  cloudModel = (event.currentTarget as HTMLInputElement).value;
                  updateAssistant((settings) => (settings.cloudModel = cloudModel));
                }}
                placeholder="gpt-4o-mini"
              />
            </label>
            <label>
              <span>API key</span>
              <input
                type="password"
                value={cloudKey}
                oninput={(event) => {
                  cloudKey = (event.currentTarget as HTMLInputElement).value;
                  updateAssistant((settings) => (settings.cloudApiKey = cloudKey));
                }}
                placeholder="sk-..."
                autocomplete="off"
              />
            </label>
            <p class="offline-help">
              La clave se guarda en <code>~/.config/caros/settings.json</code>. Solo se envía la
              transcripción y el contexto del coche cuando el comando local falla. Si desactivas
              esta opción, CarOS funciona 100 % local.
            </p>
          </div>
        {/if}

        <div class="assistant-actions-row">
          <button class="btn btn-soft" onclick={() => void assistant.openPanel()}>
            <Icon name="microphone" size={17} /> Abrir asistente
          </button>
          <button class="btn" onclick={() => void assistant.refreshStatus()}>
            <Icon name="refresh" size={17} /> Revisar modelo
          </button>
        </div>
      </section>

      <section class="settings-card">
        <div class="card-head">
          <span class="card-icon"><Icon name="info" size={20} /></span>
          <div>
            <h2>Acerca de CarOS</h2>
            <p>Información del equipo y de la aplicación.</p>
          </div>
        </div>
        <div class="info-grid">
          <div><span>Versión</span><strong>{app.appInfo?.version ?? "—"}</strong></div>
          <div><span>Equipo</span><strong>{app.appInfo?.hostname ?? "—"}</strong></div>
          <div><span>Procesador</span><strong class="truncate">{app.appInfo?.cpuModel ?? "—"}</strong></div>
          <div><span>Memoria</span><strong>{formatStorage()}</strong></div>
          <div><span>Sistema</span><strong>{app.appInfo?.kernel ?? "—"}</strong></div>
          <div><span>Arquitectura</span><strong>{app.appInfo?.arch ?? "—"}</strong></div>
        </div>
        <div class="about-actions">
          <button class="btn" onclick={() => void api.openExternal("https://www.openstreetmap.org/copyright")}>
            <Icon name="external-link" size={16} /> OpenStreetMap
          </button>
          <button class="btn" onclick={() => void api.openExternal("https://project-osrm.org/")}>
            <Icon name="external-link" size={16} /> OSRM
          </button>
        </div>
      </section>
    </div>
  </div>

  <section class="settings-card diagnostics-card">
    <div class="card-head">
      <span class="card-icon"><Icon name="shield" size={20} /></span>
      <div>
        <h2>Diagnóstico</h2>
        <p>Comprueba de un vistazo que todo está listo para conducir.</p>
      </div>
      <button class="mini-link" onclick={() => void app.refreshSystem()}>
        <Icon name="refresh" size={15} /> Revisar
      </button>
    </div>

    <div class="checks">
      {#each checks as check (check.label)}
        <div class="check">
          <span class="dot" class:green={check.ok && !check.warning} class:amber={!check.ok || check.warning}></span>
          <span class="check-label">{check.label}</span>
          <span class="check-detail">{check.detail}</span>
        </div>
      {/each}
    </div>

    <div class="diagnostic-actions">
      <button class="btn btn-soft" onclick={() => void refreshLogs()}>
        <Icon name="list" size={17} /> Ver registro
      </button>
      <button class="btn" onclick={() => void refreshTiles()}>
        <Icon name="refresh" size={17} /> Estado de mapas
      </button>
      <button class="btn btn-danger" onclick={() => void resetSettings()}>
        <Icon name="trash" size={17} /> Restablecer ajustes
      </button>
    </div>

    {#if showLogs}
      <pre class="logs scroll-y">{logs || "Sin entradas de registro."}</pre>
    {/if}
  </section>

  <footer class="settings-footer">
    <span>CarOS · aplicación local para Ubuntu · sin cuentas ni telemetría</span>
    <div class="footer-buttons">
      <button class="btn" onclick={() => void confirmRestart()}>
        <Icon name="refresh" size={16} /> Reiniciar
      </button>
      <button class="btn btn-danger" onclick={() => void confirmQuit()}>
        <Icon name="power" size={16} /> Salir
      </button>
    </div>
  </footer>
</div>

<style>
  .settings-view {
    pointer-events: auto;
    position: absolute;
    inset: 0;
    padding: calc(var(--status-h) + 14px) var(--page-pad) calc(var(--dock-h) + 24px);
    overflow-y: auto;
    scrollbar-width: none;
  }

  .settings-header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 18px;
    margin-bottom: 18px;
    flex-wrap: wrap;
  }

  .settings-header h1 {
    margin: 2px 0 3px;
    font-size: clamp(1.7rem, 2.6vw, 2.3rem);
    font-weight: 800;
    letter-spacing: -0.04em;
  }

  .settings-header p {
    color: var(--text-2);
    font-size: 0.85rem;
  }

  .settings-head-actions {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }

  .save-state {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    color: var(--text-3);
    font-size: 0.72rem;
    font-weight: 600;
  }

  .save-state.saving {
    color: var(--amber);
  }

  .settings-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
    align-items: start;
  }

  .settings-col {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }

  .settings-card {
    padding: 18px;
    border-radius: 24px;
    background: var(--surface);
    border: 1px solid var(--border);
    backdrop-filter: blur(16px);
    box-shadow: var(--shadow-soft);
  }

  .card-head {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    margin-bottom: 8px;
  }

  .card-icon {
    display: grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: 13px;
    background: rgba(var(--accent-rgb), 0.11);
    color: var(--accent);
    flex: none;
  }

  .card-head h2 {
    font-size: 1.02rem;
    font-weight: 730;
    letter-spacing: -0.02em;
  }

  .card-head p {
    margin-top: 1px;
    color: var(--text-3);
    font-size: 0.72rem;
    line-height: 1.35;
  }

  .card-head .mini-link {
    margin-left: auto;
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 0;
    border-top: 1px solid var(--border);
  }

  .setting-row:first-of-type {
    border-top: 0;
  }

  .setting-label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    flex: 1;
  }

  .setting-label strong {
    font-size: 0.86rem;
    font-weight: 650;
  }

  .setting-label span {
    color: var(--text-3);
    font-size: 0.7rem;
    line-height: 1.4;
  }

  .segmented {
    display: inline-flex;
    padding: 3px;
    border-radius: 12px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    flex: none;
  }

  .segmented button {
    min-height: 34px;
    padding: 0 11px;
    border-radius: 9px;
    color: var(--text-3);
    font-size: 0.72rem;
    font-weight: 650;
    white-space: nowrap;
  }

  .segmented button.active {
    background: var(--accent);
    color: var(--accent-ink);
  }

  .slider-control {
    display: flex;
    align-items: center;
    gap: 10px;
    width: min(230px, 45%);
    flex: none;
  }

  .slider-control span {
    width: 44px;
    text-align: right;
    color: var(--text-2);
    font-size: 0.72rem;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .text-input {
    width: min(280px, 52%);
    min-height: 44px;
    font-size: 0.82rem;
  }

  .inline-control {
    display: flex;
    align-items: center;
    gap: 8px;
    width: min(300px, 55%);
    flex: none;
  }

  .inline-control select {
    flex: 1;
    min-height: 44px;
    font-size: 0.8rem;
  }

  .inline-control .icon-btn {
    width: 44px;
    height: 44px;
    border-radius: 12px;
  }

  .setting-row > select {
    width: min(190px, 42%);
    min-height: 44px;
    font-size: 0.8rem;
  }

  .inline-buttons {
    display: flex;
    gap: 6px;
    flex: none;
  }

  .inline-buttons .btn {
    min-height: 40px;
    padding: 0 12px;
    font-size: 0.72rem;
  }

  .offline-block {
    margin: 8px 0 4px;
    padding: 12px;
    border-radius: 16px;
    background: var(--surface-2);
    border: 1px solid var(--border);
  }

  .offline-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .offline-status {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 0.78rem;
    font-weight: 650;
  }

  .offline-file {
    margin-top: 7px;
    color: var(--text-2);
    font-size: 0.7rem;
    word-break: break-all;
  }

  .offline-meta {
    margin-top: 2px;
    color: var(--text-3);
    font-size: 0.66rem;
  }

  .offline-help {
    margin-top: 7px;
    color: var(--text-3);
    font-size: 0.7rem;
    line-height: 1.4;
  }

  .offline-help code {
    padding: 1px 5px;
    border-radius: 5px;
    background: var(--surface-3);
    color: var(--text-2);
    font-size: 0.68rem;
  }

  .offline-actions {
    margin-top: 10px;
  }

  .offline-actions .btn {
    min-height: 40px;
    font-size: 0.72rem;
  }

  .mini-link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--accent);
    font-size: 0.7rem;
    font-weight: 650;
    padding: 4px;
  }

  .gps-state {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin-top: 8px;
    padding: 10px;
    border-radius: 12px;
    background: var(--surface-2);
    color: var(--text-3);
    font-size: 0.7rem;
    line-height: 1.4;
  }

  .assistant-local {
    margin: 8px 0 4px;
    padding: 12px;
    border-radius: 16px;
    background: var(--surface-2);
    border: 1px solid var(--border);
  }

  .assistant-local__head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .assistant-local__head .btn {
    min-height: 38px;
    font-size: 0.7rem;
  }

  .cloud-config {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 4px 0;
    padding: 12px;
    border-radius: 16px;
    background: var(--surface-2);
    border: 1px solid var(--border);
  }

  .cloud-config label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .cloud-config label span {
    color: var(--text-3);
    font-size: 0.66rem;
    font-weight: 650;
  }

  .cloud-config input {
    min-height: 44px;
    font-size: 0.78rem;
  }

  .assistant-actions-row {
    display: flex;
    gap: 8px;
    margin-top: 12px;
    flex-wrap: wrap;
  }

  .assistant-actions-row .btn {
    min-height: 42px;
    font-size: 0.74rem;
  }

  .music-dirs {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 8px 0 10px;
  }

  .music-dir {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 12px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    min-width: 0;
  }

  .music-dir__icon {
    color: var(--accent);
    flex: none;
  }

  .music-dir__path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.72rem;
    color: var(--text-2);
  }

  .mini-icon {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 9px;
    color: var(--text-3);
    flex: none;
  }

  .mini-icon.danger {
    color: var(--red);
  }

  .music-empty {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px;
    border-radius: 12px;
    background: var(--surface-2);
    color: var(--text-3);
    font-size: 0.74rem;
  }

  .music-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  .music-actions .btn {
    min-height: 44px;
    font-size: 0.76rem;
  }

  .music-summary {
    margin-top: 8px;
    color: var(--text-3);
    font-size: 0.68rem;
  }

  .info-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-top: 8px;
  }

  .info-grid div {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 9px 10px;
    border-radius: 11px;
    background: var(--surface-2);
    min-width: 0;
  }

  .info-grid span {
    color: var(--text-3);
    font-size: 0.62rem;
    font-weight: 650;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .info-grid strong {
    font-size: 0.76rem;
    font-weight: 650;
    min-width: 0;
  }

  .truncate {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .about-actions {
    display: flex;
    gap: 8px;
    margin-top: 10px;
    flex-wrap: wrap;
  }

  .about-actions .btn {
    min-height: 40px;
    font-size: 0.7rem;
  }

  .diagnostics-card {
    margin-top: 14px;
  }

  .checks {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: 6px 16px;
    margin-top: 10px;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 0;
    border-bottom: 1px solid var(--border);
    font-size: 0.76rem;
  }

  .check-label {
    color: var(--text-2);
    font-weight: 600;
    min-width: 88px;
  }

  .check-detail {
    color: var(--text-3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .diagnostic-actions {
    display: flex;
    gap: 8px;
    margin-top: 12px;
    flex-wrap: wrap;
  }

  .diagnostic-actions .btn {
    min-height: 42px;
    font-size: 0.74rem;
  }

  .logs {
    max-height: 220px;
    margin-top: 12px;
    padding: 12px;
    border-radius: 12px;
    background: #05080e;
    border: 1px solid var(--border);
    color: #9fb3c8;
    font-family: "Ubuntu Mono", "SFMono-Regular", Consolas, monospace;
    font-size: 0.68rem;
    line-height: 1.5;
    white-space: pre-wrap;
    word-break: break-word;
  }

  .settings-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    margin-top: 16px;
    padding: 12px 4px 4px;
    color: var(--text-3);
    font-size: 0.68rem;
    flex-wrap: wrap;
  }

  .footer-buttons {
    display: flex;
    gap: 8px;
  }

  .footer-buttons .btn {
    min-height: 40px;
    font-size: 0.72rem;
  }

  @media (max-width: 1100px) {
    .settings-grid {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 640px) {
    .setting-row {
      flex-wrap: wrap;
      gap: 8px;
    }
    .slider-control,
    .inline-control,
    .setting-row > select,
    .text-input {
      width: 100%;
    }
    .info-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
