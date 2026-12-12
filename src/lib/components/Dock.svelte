<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { app } from "$lib/stores/app.svelte";
  import { player } from "$lib/stores/player.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import type { View } from "$lib/types";

  const items: Array<{ view: View; label: string; icon: "home" | "map" | "music" | "phone" | "weather" | "settings" }> = [
    { view: "home", label: "Inicio", icon: "home" },
    { view: "map", label: "Mapa", icon: "map" },
    { view: "media", label: "Música", icon: "music" },
    { view: "phone", label: "Teléfono", icon: "phone" },
    { view: "weather", label: "Clima", icon: "weather" },
    { view: "settings", label: "Ajustes", icon: "settings" },
  ];

  function go(view: View): void {
    app.setView(view);
  }
</script>

<nav class="dock" aria-label="Aplicaciones">
  {#each items as item (item.view)}
    <button
      class="dock-item"
      class:active={app.view === item.view}
      onclick={() => go(item.view)}
      aria-current={app.view === item.view ? "page" : undefined}
    >
      <span class="dock-icon">
        <Icon
          name={item.view === "map" && nav.active ? "navigation" : item.icon}
          size={25}
          stroke={app.view === item.view ? 2.1 : 1.8}
        />
        {#if item.view === "media" && player.playing}
          <span class="equalizer" aria-hidden="true">
            <i></i><i></i><i></i>
          </span>
        {/if}
        {#if item.view === "phone" && app.system?.bluetoothPowered}
          <span class="dock-dot"></span>
        {/if}
      </span>
      <span class="dock-label">{item.label}</span>
      {#if app.view === item.view}
        <span class="dock-indicator"></span>
      {/if}
    </button>
  {/each}
</nav>

<style>
  .dock {
    position: absolute;
    z-index: 40;
    left: 0;
    right: 0;
    bottom: 0;
    height: var(--dock-h);
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    align-items: stretch;
    padding: 8px calc(var(--page-pad) + 8px) max(8px, env(safe-area-inset-bottom));
    background: linear-gradient(
      to top,
      rgba(5, 8, 14, 0.97) 0%,
      rgba(5, 8, 14, 0.9) 62%,
      rgba(5, 8, 14, 0.7) 100%
    );
    border-top: 1px solid rgba(255, 255, 255, 0.07);
    backdrop-filter: blur(22px);
  }

  :global(.theme-light) .dock {
    background: linear-gradient(
      to top,
      rgba(248, 251, 255, 0.98) 0%,
      rgba(248, 251, 255, 0.92) 70%,
      rgba(248, 251, 255, 0.75) 100%
    );
    border-top-color: rgba(15, 35, 60, 0.08);
  }

  .dock-item {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 0;
    border-radius: 18px;
    color: var(--text-3);
    transition: color 0.15s ease, transform 0.12s ease, background 0.15s ease;
  }

  .dock-item:active {
    transform: scale(0.95);
    background: rgba(255, 255, 255, 0.05);
  }

  .dock-item.active {
    color: var(--accent);
  }

  .dock-icon {
    position: relative;
    display: grid;
    place-items: center;
    width: 42px;
    height: 32px;
  }

  .dock-label {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.72rem;
    font-weight: 650;
    letter-spacing: 0.01em;
  }

  .dock-indicator {
    position: absolute;
    top: 0;
    width: 30px;
    height: 3px;
    border-radius: 0 0 4px 4px;
    background: var(--accent);
    box-shadow: 0 0 12px rgba(var(--accent-rgb), 0.6);
  }

  .dock-dot {
    position: absolute;
    top: 2px;
    right: 6px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--green);
    box-shadow: 0 0 0 3px rgba(52, 211, 153, 0.12);
  }

  .equalizer {
    position: absolute;
    right: 2px;
    bottom: 1px;
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 12px;
    padding: 2px 3px;
    border-radius: 4px;
    background: var(--accent);
  }

  .equalizer i {
    display: block;
    width: 2px;
    height: 8px;
    border-radius: 1px;
    background: var(--accent-ink);
    animation: equalize 0.9s ease-in-out infinite;
    transform-origin: bottom;
  }

  .equalizer i:nth-child(2) {
    animation-delay: 0.18s;
    height: 11px;
  }

  .equalizer i:nth-child(3) {
    animation-delay: 0.36s;
    height: 6px;
  }

  @media (max-width: 1020px) {
    .dock {
      padding-left: var(--page-pad);
      padding-right: var(--page-pad);
    }
    .dock-label {
      font-size: 0.64rem;
    }
    .dock-icon {
      width: 36px;
      height: 28px;
    }
  }

  @media (max-height: 720px) {
    .dock-label {
      font-size: 0.62rem;
    }
    .dock-icon {
      height: 24px;
    }
  }
</style>
