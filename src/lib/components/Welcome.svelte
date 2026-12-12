<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { api } from "$lib/api";
  import { app } from "$lib/stores/app.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { player } from "$lib/stores/player.svelte";
  import { weather } from "$lib/stores/weather.svelte";

  async function setGpsMode(mode: "auto"): Promise<void> {
    app.updateSettings((settings) => {
      settings.gps.mode = mode;
    });
    try {
      await api.setGpsConfig(mode, app.settings.gps.port, app.settings.gps.baud);
      await gps.refreshNow();
    } catch {
      // El modo demo no requiere backend.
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

  function chooseCity(): void {
    app.openSearch("city");
  }

  function addMusic(): void {
    app.openFolderPicker("music");
  }

  function scanMusic(): void {
    void player.loadLibrary(true);
  }

  function finish(): void {
    app.completeOnboarding();
    if (app.settings.music.dirs.length && !player.tracks.length) {
      void player.loadLibrary(true);
    }
  }
</script>

<div class="welcome-overlay">
  <div class="welcome-bg"></div>

  <div class="welcome-panel">
    <div class="welcome-brand">
      <div class="brand-mark"><Icon name="navigation" size={30} stroke={1.5} /></div>
      <div>
        <span class="label">Bienvenido</span>
        <h1>CarOS</h1>
        <p>Tu tablet Ubuntu, convertida en un centro de coche.</p>
      </div>
      <button class="skip" onclick={finish}>Saltar</button>
    </div>

    <div class="welcome-features">
      <div class="feature">
        <span class="feature-icon"><Icon name="navigation" size={20} /></span>
        <div>
          <strong>Navegación</strong>
          <span>Mapas, rutas y GPS en tiempo real.</span>
        </div>
      </div>
      <div class="feature">
        <span class="feature-icon"><Icon name="music" size={20} /></span>
        <div>
          <strong>Música local</strong>
          <span>Tu biblioteca, sin depender de la nube.</span>
        </div>
      </div>
      <div class="feature">
        <span class="feature-icon"><Icon name="phone" size={20} /></span>
        <div>
          <strong>Bluetooth y clima</strong>
          <span>Todo a un toque, pensado para conducir.</span>
        </div>
      </div>
    </div>

    <div class="welcome-setup">
<div class="setup-card">
        <div class="setup-head">
          <span class="setup-icon"><Icon name="gps" size={20} /></span>
          <div>
            <strong>GPS</strong>
            <span>Conecta un receptor USB NMEA para navegación real.</span>
          </div>
        </div>
        <div class="setup-options">
          <button
            class="option"
            class:active={app.settings.gps.mode === "auto"}
            onclick={() => void setGpsMode("auto")}
          >
            <Icon name="satellite" size={17} /> Receptor real
          </button>
        </div>
        <p class="setup-note">
          {gps.isFixed
            ? "GPS detectado y funcionando."
            : "Si no se detecta un GPS, se mostrará 'Buscando receptor GPS…' hasta que se conecte uno."}
        </p>
      </div>

      <div class="setup-card">
        <div class="setup-head">
          <span class="setup-icon"><Icon name="map-pin" size={20} /></span>
          <div>
            <strong>Ubicación</strong>
            <span>Para el clima y el punto de partida.</span>
          </div>
        </div>
        <div class="setup-options">
          <button
            class="option"
            class:active={app.settings.weather.mode === "gps"}
            onclick={() => void weather.useGpsLocation()}
          >
            <Icon name="gps" size={17} /> Seguir GPS
          </button>
          <button class="option" onclick={chooseCity}>
            <Icon name="search" size={17} /> {app.settings.weather.name}
          </button>
        </div>
        <p class="setup-note">Ahora mismo: {weather.locationName}</p>
      </div>

      <div class="setup-card">
        <div class="setup-head">
          <span class="setup-icon"><Icon name="music" size={20} /></span>
          <div>
            <strong>Música</strong>
            <span>Añade la carpeta con tus canciones.</span>
          </div>
        </div>
        <div class="setup-options">
          <button class="option" onclick={addMusic}>
            <Icon name="plus" size={17} /> Añadir carpeta
          </button>
          <button class="option" onclick={scanMusic} disabled={player.loading}>
            <Icon name="refresh" size={17} class={player.loading ? "spin" : ""} /> Escanear
          </button>
        </div>
        <p class="setup-note">
          {app.settings.music.dirs.length
            ? `${app.settings.music.dirs.length} carpeta(s) · ${player.tracks.length} canciones`
            : "También puedes configurarlo más tarde en Ajustes."}
        </p>
      </div>

      <div class="setup-card">
        <div class="setup-head">
          <span class="setup-icon"><Icon name="sun" size={20} /></span>
          <div>
            <strong>Tema</strong>
            <span>Elige cómo se ve la interfaz.</span>
          </div>
        </div>
        <div class="setup-options">
          {#each [["auto", "Automático"], ["dark", "Oscuro"], ["light", "Claro"]] as [value, label] (value)}
            <button
              class="option"
              class:active={app.settings.theme === value}
              onclick={() => setTheme(value as "auto" | "dark" | "light")}
            >{label}</button>
          {/each}
        </div>
      </div>
    </div>

    <div class="welcome-foot">
      <span class="welcome-device">
        <Icon name="shield" size={15} />
        {app.appInfo?.hostname ?? "Tablet"} · {app.appInfo?.cpuModel?.split("@")[0] ?? "Ubuntu"}
      </span>
      <button class="btn btn-primary start" onclick={finish}>
        Empezar a conducir <Icon name="chevron-right" size={19} />
      </button>
    </div>
  </div>
</div>

<style>
  .welcome-overlay {
    position: fixed;
    inset: 0;
    z-index: 55;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 3vh 3vw;
    overflow-y: auto;
  }

  .welcome-bg {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(circle at 18% 12%, rgba(76, 201, 240, 0.18), transparent 36%),
      radial-gradient(circle at 88% 82%, rgba(167, 139, 250, 0.16), transparent 36%),
      #05070c;
  }

  .welcome-panel {
    position: relative;
    z-index: 1;
    width: min(940px, 94vw);
    max-height: 94vh;
    overflow-y: auto;
    scrollbar-width: none;
    padding: 24px;
    border-radius: 30px;
    background: rgba(12, 18, 28, 0.94);
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: var(--shadow);
    color: #f4f8fd;
    animation: slide-up 0.4s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  .welcome-brand {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .brand-mark {
    display: grid;
    place-items: center;
    width: 64px;
    height: 64px;
    border-radius: 20px;
    background: linear-gradient(150deg, #5ad8ff, #2278f0);
    color: #fff;
    box-shadow: 0 16px 40px rgba(34, 120, 240, 0.3);
    flex: none;
  }

  .welcome-brand h1 {
    margin: 1px 0 2px;
    font-size: 2rem;
    line-height: 1;
    font-weight: 800;
    letter-spacing: -0.04em;
  }

  .welcome-brand p {
    color: #93a5bc;
    font-size: 0.86rem;
  }

  .welcome-brand .label {
    color: rgba(76, 201, 240, 0.9);
  }

  .skip {
    margin-left: auto;
    align-self: flex-start;
    color: #93a5bc;
    font-size: 0.78rem;
    font-weight: 600;
    padding: 8px 10px;
    border-radius: 10px;
  }

  .welcome-features {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
    margin-top: 18px;
  }

  .feature {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }

  .feature-icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: rgba(76, 201, 240, 0.12);
    color: #4cc9f0;
    flex: none;
  }

  .feature div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .feature strong {
    font-size: 0.8rem;
    font-weight: 650;
  }

  .feature span {
    color: #8fa2ba;
    font-size: 0.68rem;
    line-height: 1.35;
  }

  .welcome-setup {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    margin-top: 16px;
  }

  .setup-card {
    padding: 14px;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.045);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }

  .setup-head {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }

  .setup-icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: rgba(76, 201, 240, 0.12);
    color: #4cc9f0;
    flex: none;
  }

  .setup-head div {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .setup-head strong {
    font-size: 0.86rem;
    font-weight: 700;
  }

  .setup-head span {
    color: #8fa2ba;
    font-size: 0.68rem;
    line-height: 1.35;
  }

  .setup-options {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }

  .option {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 38px;
    padding: 0 11px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.1);
    color: #b6c5d8;
    font-size: 0.72rem;
    font-weight: 600;
  }

  .option.active {
    background: rgba(76, 201, 240, 0.16);
    border-color: rgba(76, 201, 240, 0.35);
    color: #4cc9f0;
  }

  .option:active {
    transform: scale(0.96);
  }

  .setup-note {
    margin-top: 8px;
    color: #74879e;
    font-size: 0.66rem;
    line-height: 1.35;
  }

  .welcome-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    margin-top: 18px;
    padding-top: 14px;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
    flex-wrap: wrap;
  }

  .welcome-device {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: #74879e;
    font-size: 0.68rem;
  }

  .start {
    min-height: 56px;
    padding: 0 26px;
    font-size: 0.95rem;
  }

  @media (max-width: 720px) {
    .welcome-overlay {
      padding: 0;
    }
    .welcome-panel {
      width: 100%;
      max-height: none;
      min-height: 100%;
      border-radius: 0;
    }
    .welcome-features {
      grid-template-columns: 1fr;
    }
    .welcome-setup {
      grid-template-columns: 1fr;
    }
  }
</style>
