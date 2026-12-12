<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { api } from "$lib/api";
  import { app } from "$lib/stores/app.svelte";

  const visible = $derived(
    app.view === "home" || app.view === "map" || app.view === "trip",
  );
  const offline = $derived(
    Boolean(app.tileStatus?.running) && Boolean(app.settings.map.preferOffline),
  );
</script>

{#if visible}
  <div class="attribution" class:on-map={app.view === "map"}>
    {#if offline}
      <Icon name="folder" size={11} />
      <span>Mapa offline · {app.tileStatus?.name || "MBTiles"}</span>
    {:else}
      <button onclick={() => api.openExternal("https://www.openstreetmap.org/copyright")}>
        © OpenStreetMap
      </button>
      <span>·</span>
      <button onclick={() => api.openExternal("https://openfreemap.org/")}>© OpenFreeMap</button>
    {/if}
  </div>
{/if}

<style>
  .attribution {
    position: fixed;
    z-index: 24;
    left: 50%;
    bottom: calc(var(--dock-h) + 8px);
    transform: translateX(-50%);
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px;
    border-radius: 7px;
    background: rgba(4, 8, 14, 0.55);
    color: rgba(255, 255, 255, 0.6);
    font-size: 0.63rem;
    font-weight: 500;
    letter-spacing: 0.01em;
    backdrop-filter: blur(6px);
    pointer-events: auto;
    white-space: nowrap;
  }

  .attribution button {
    color: inherit;
    font-size: inherit;
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  .attribution.on-map {
    bottom: 5px;
  }

  :global(.theme-light) .attribution {
    background: rgba(255, 255, 255, 0.7);
    color: rgba(20, 35, 55, 0.66);
  }
</style>
