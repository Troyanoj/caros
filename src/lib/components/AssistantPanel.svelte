<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { app } from "$lib/stores/app.svelte";
  import { assistant } from "$lib/stores/assistant.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { formatDistance } from "$lib/format";
  import type { Place } from "$lib/types";

  const quickCommands = [
    "Muéstrame la gasolinera más cercana",
    "Atracciones cerca",
    "Navega a casa",
    "Pon música",
    "¿Qué tiempo hace?",
  ];

  function close(): void {
    assistant.close();
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape") close();
  }

  async function go(place: Place): Promise<void> {
    assistant.close();
    app.setView("map");
    await nav.plan(place, true);
  }

  function openSettings(): void {
    assistant.close();
    app.setView("settings");
  }
</script>

<svelte:window on:keydown={onKeydown} />

<div class="assistant-overlay" role="dialog" aria-modal="true" aria-label="Asistente CarOS">
  <button class="assistant-backdrop" onclick={close} aria-label="Cerrar asistente"></button>

  <div class="assistant-panel">
    <header class="assistant-head">
      <div class="assistant-avatar"><Icon name="sparkles" size={22} /></div>
      <div class="assistant-title">
        <span class="label">Asistente CarOS</span>
        <h2>¿En qué te ayudo?</h2>
      </div>
      <span class="engine-chip" class:cloud={assistant.status?.cloudEnabled}>
        <Icon name={assistant.status?.cloudEnabled ? "cloud" : "shield"} size={14} />
        {assistant.status?.cloudEnabled ? "Local + nube" : "Local"}
      </span>
      <button class="icon-btn" onclick={close} aria-label="Cerrar">
        <Icon name="x" size={20} />
      </button>
    </header>

    {#if assistant.modelMissing && !assistant.preparing}
      <div class="assistant-setup">
        <div class="setup-visual"><Icon name="microphone" size={38} /></div>
        <div>
          <h3>Prepara el reconocimiento local</h3>
          <p>
            CarOS usa Vosk en español, sin enviar tu voz a Internet. La primera vez descarga
            unos 47 MB y ocupa unos 85 MB en disco; después funciona sin conexión.
          </p>
          {#if assistant.error}
            <p class="error-text">{assistant.error}</p>
          {/if}
          <div class="setup-actions">
            <button class="btn btn-primary" onclick={() => void assistant.prepare()}>
              <Icon name="download" size={18} /> Descargar modelo local
            </button>
            <button class="btn" onclick={openSettings}>
              <Icon name="cloud" size={18} /> Configurar nube
            </button>
          </div>
        </div>
      </div>
    {:else if assistant.preparing}
      <div class="assistant-prep">
        <span class="big-spinner"></span>
        <h3>Descargando el modelo de voz…</h3>
        <p>Unos 47 MB de descarga. Se guarda en la tablet para usarlo sin conexión.</p>
      </div>
    {:else}
      <div class="assistant-stage">
        <button
          class="mic-orb"
          class:listening={assistant.listening}
          class:thinking={assistant.thinking}
          onclick={() => void assistant.startListening()}
          disabled={assistant.listening || assistant.thinking}
          aria-label="Hablar con el asistente"
        >
          <span class="mic-ring ring-1"></span>
          <span class="mic-ring ring-2"></span>
          <span class="mic-core">
            <Icon
              name={assistant.listening ? "microphone" : assistant.thinking ? "sparkles" : "microphone"}
              size={40}
              stroke={1.7}
            />
          </span>
        </button>

        <div class="assistant-status">
          {#if assistant.listening}
            Escuchando… habla ahora
          {:else if assistant.thinking}
            Pensando…
          {:else if assistant.error}
            <span class="error-text">{assistant.error}</span>
          {:else if assistant.transcript}
            Te he entendido
          {:else}
            Toca el micrófono para hablar
          {/if}
        </div>

        <div class="quick-row">
          {#each quickCommands as command (command)}
            <button
              class="quick-command"
              onclick={() => void assistant.quickCommand(command)}
              disabled={assistant.listening || assistant.thinking}
            >
              {command}
            </button>
          {/each}
        </div>

        {#if assistant.transcript}
          <div class="conversation">
            <div class="bubble user">
              <span class="bubble-label">Tú</span>
              <p>{assistant.transcript}</p>
            </div>
            {#if assistant.reply?.speech}
              <div class="bubble assistant">
                <span class="bubble-label">
                  CarOS
                  {#if assistant.reply.source === "cloud"}<span class="source-tag">nube</span>{/if}
                </span>
                <p>{assistant.reply.speech}</p>
              </div>
            {/if}
          </div>
        {/if}

        {#if assistant.places.length}
          <div class="assistant-places">
            <div class="places-head">
              <span class="label">Lugares cercanos</span>
              <span>{assistant.places.length}</span>
            </div>
            {#each assistant.places.slice(0, 6) as place (place.id)}
              <button class="place-row" onclick={() => void go(place)}>
                <span class="place-icon"><Icon name="map-pin" size={18} /></span>
                <span class="place-text">
                  <strong>{place.name}</strong>
                  <small>{place.label}</small>
                </span>
                <span class="place-distance">
                  {place.distanceM != null ? formatDistance(place.distanceM, app.settings.units) : ""}
                </span>
                <Icon name="chevron-right" size={17} />
              </button>
            {/each}
          </div>
        {/if}
      </div>
    {/if}

    <footer class="assistant-foot">
      <span>
        <Icon name="shield" size={14} />
        Voz local privada. La nube solo se usa si la activas y no se entiende el comando.
      </span>
      <button class="foot-link" onclick={openSettings}>
        <Icon name="settings" size={15} /> Configurar
      </button>
    </footer>
  </div>
</div>

<style>
  .assistant-overlay {
    position: fixed;
    inset: 0;
    z-index: 62;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    padding: 3vh 3vw;
  }

  .assistant-backdrop {
    position: absolute;
    inset: 0;
    background: rgba(3, 6, 12, 0.6);
    backdrop-filter: blur(6px);
  }

  :global(.theme-light) .assistant-backdrop {
    background: rgba(70, 90, 115, 0.32);
  }

  .assistant-panel {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    width: min(760px, 94vw);
    max-height: 92vh;
    border-radius: 28px;
    background: var(--surface-solid);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow);
    overflow: hidden;
    animation: slide-up 0.26s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  .assistant-head {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px 18px 12px;
  }

  .assistant-avatar {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 15px;
    background: linear-gradient(145deg, #4cc9f0, #2f7ef0);
    color: #04121a;
    flex: none;
  }

  .assistant-title {
    flex: 1;
    min-width: 0;
  }

  .assistant-title h2 {
    margin-top: 1px;
    font-size: 1.12rem;
    font-weight: 750;
    letter-spacing: -0.02em;
  }

  .engine-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 5px 9px;
    border-radius: 999px;
    background: rgba(52, 211, 153, 0.1);
    border: 1px solid rgba(52, 211, 153, 0.25);
    color: var(--green);
    font-size: 0.64rem;
    font-weight: 700;
    white-space: nowrap;
  }

  .engine-chip.cloud {
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.1);
    border-color: rgba(var(--accent-rgb), 0.26);
  }

  .assistant-head .icon-btn {
    width: 40px;
    height: 40px;
    border-radius: 12px;
  }

  .assistant-stage {
    padding: 8px 18px 14px;
    overflow-y: auto;
    scrollbar-width: none;
  }

  .mic-orb {
    position: relative;
    display: grid;
    place-items: center;
    width: 128px;
    height: 128px;
    margin: 8px auto 12px;
    border-radius: 50%;
    color: #04121a;
  }

  .mic-core {
    position: relative;
    z-index: 2;
    display: grid;
    place-items: center;
    width: 92px;
    height: 92px;
    border-radius: 50%;
    background: linear-gradient(150deg, #5ad8ff, #2f7ef0);
    box-shadow: 0 18px 44px rgba(47, 126, 240, 0.35);
    transition: transform 0.15s ease;
  }

  .mic-orb:active .mic-core {
    transform: scale(0.94);
  }

  .mic-orb.listening .mic-core {
    background: linear-gradient(150deg, #fb7185, #e11d48);
    box-shadow: 0 18px 44px rgba(225, 29, 72, 0.35);
  }

  .mic-orb.thinking .mic-core {
    background: linear-gradient(150deg, #a78bfa, #7c3aed);
  }

  .mic-ring {
    position: absolute;
    inset: 10px;
    border-radius: 50%;
    border: 2px solid rgba(var(--accent-rgb), 0.22);
    opacity: 0;
  }

  .mic-orb.listening .ring-1 {
    animation: assistant-ring 1.5s ease-out infinite;
  }

  .mic-orb.listening .ring-2 {
    animation: assistant-ring 1.5s 0.55s ease-out infinite;
  }

  @keyframes assistant-ring {
    0% {
      transform: scale(0.8);
      opacity: 0.8;
    }
    100% {
      transform: scale(1.35);
      opacity: 0;
    }
  }

  .assistant-status {
    text-align: center;
    color: var(--text-2);
    font-size: 0.88rem;
    font-weight: 600;
    min-height: 22px;
  }

  .error-text {
    color: var(--amber);
    font-weight: 600;
    font-size: 0.8rem;
    line-height: 1.35;
  }

  .quick-row {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 7px;
    margin: 14px 0 6px;
  }

  .quick-command {
    min-height: 38px;
    padding: 0 12px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text-2);
    font-size: 0.72rem;
    font-weight: 600;
  }

  .quick-command:active {
    transform: scale(0.96);
    background: var(--surface-3);
  }

  .conversation {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: 10px;
  }

  .bubble {
    padding: 10px 13px;
    border-radius: 14px;
    background: var(--surface-2);
    border: 1px solid var(--border);
  }

  .bubble.assistant {
    background: rgba(var(--accent-rgb), 0.08);
    border-color: rgba(var(--accent-rgb), 0.2);
  }

  .bubble-label {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-3);
    font-size: 0.6rem;
    font-weight: 750;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .bubble p {
    margin-top: 3px;
    font-size: 0.86rem;
    line-height: 1.45;
    color: var(--text);
  }

  .source-tag {
    color: var(--accent);
    font-size: 0.55rem;
    padding: 1px 5px;
    border-radius: 4px;
    background: rgba(var(--accent-rgb), 0.12);
  }

  .assistant-places {
    margin-top: 12px;
    border-top: 1px solid var(--border);
    padding-top: 10px;
  }

  .places-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    color: var(--text-3);
    font-size: 0.7rem;
    margin-bottom: 4px;
  }

  .place-row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 9px 4px;
    border-bottom: 1px solid var(--border);
    text-align: left;
    color: var(--text);
  }

  .place-row:last-child {
    border-bottom: 0;
  }

  .place-icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: rgba(var(--accent-rgb), 0.1);
    color: var(--accent);
    flex: none;
  }

  .place-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    flex: 1;
    min-width: 0;
  }

  .place-text strong {
    font-size: 0.82rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .place-text small {
    color: var(--text-3);
    font-size: 0.68rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .place-distance {
    color: var(--text-3);
    font-size: 0.7rem;
    font-weight: 600;
    flex: none;
  }

  .assistant-setup {
    display: flex;
    gap: 18px;
    padding: 20px;
    margin: 0 18px 12px;
    border-radius: 20px;
    background: var(--surface-2);
    border: 1px solid var(--border);
  }

  .setup-visual {
    display: grid;
    place-items: center;
    width: 82px;
    height: 82px;
    border-radius: 24px;
    background: rgba(var(--accent-rgb), 0.12);
    color: var(--accent);
    flex: none;
  }

  .assistant-setup h3 {
    font-size: 1.02rem;
    font-weight: 730;
    margin-bottom: 4px;
  }

  .assistant-setup p {
    color: var(--text-2);
    font-size: 0.78rem;
    line-height: 1.45;
    max-width: 460px;
  }

  .setup-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    margin-top: 12px;
  }

  .setup-actions .btn {
    min-height: 44px;
    font-size: 0.76rem;
  }

  .assistant-prep {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 34px 20px;
    text-align: center;
  }

  .assistant-prep h3 {
    font-size: 1rem;
    font-weight: 700;
  }

  .assistant-prep p {
    color: var(--text-3);
    font-size: 0.78rem;
  }

  .big-spinner {
    width: 34px;
    height: 34px;
    border-radius: 50%;
    border: 3px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
    margin-bottom: 6px;
  }

  .assistant-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 18px 14px;
    border-top: 1px solid var(--border);
    color: var(--text-3);
    font-size: 0.65rem;
    line-height: 1.35;
    flex-wrap: wrap;
  }

  .assistant-foot span {
    display: inline-flex;
    align-items: flex-start;
    gap: 6px;
    max-width: 500px;
  }

  .foot-link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--accent);
    font-size: 0.68rem;
    font-weight: 650;
    padding: 4px;
    flex: none;
  }

  @media (max-width: 640px) {
    .assistant-overlay {
      padding: 0;
      align-items: stretch;
    }
    .assistant-panel {
      width: 100%;
      max-height: none;
      border-radius: 0;
    }
    .assistant-setup {
      flex-direction: column;
    }
    .engine-chip {
      display: none;
    }
    .mic-orb {
      width: 108px;
      height: 108px;
    }
    .mic-core {
      width: 78px;
      height: 78px;
    }
  }
</style>
