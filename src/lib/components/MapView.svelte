<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import "maplibre-gl/dist/maplibre-gl.css";
  import Icon from "$lib/components/Icon.svelte";
    import { app } from "$lib/stores/app.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { mapController } from "$lib/stores/map.svelte";
  import { nav } from "$lib/stores/nav.svelte";

  let container = $state<HTMLDivElement | null>(null);
  let mounted = $state(false);

  const offlineUrl = $derived(
    app.settings.map.preferOffline && app.tileStatus?.running && app.tileStatus.url
      ? app.tileStatus.url
      : null,
  );
  const offlineFormat = $derived(app.tileStatus?.format ?? null);

  const visible = $derived(
    app.view === "home" || app.view === "map" || app.view === "trip",
  );

  onMount(() => {
    if (!container) return;
    mounted = true;
    mapController.onPick = (lat, lon) => {
      if (app.view === "home" || app.view === "trip") app.setView("map");
      void nav.pickAt(lat, lon);
    };
    const center: [number, number] = gps.position
      ? [gps.position.lon, gps.position.lat]
      : [app.settings.weather.lon, app.settings.weather.lat];
    void mapController.create(container, app.settings.map.style, center);
    return () => mapController.destroy();
  });

  $effect(() => {
    if (!mounted || !mapController.ready) return;
    mapController.setStyle(app.settings.map.style, offlineUrl, offlineFormat);
  });

  $effect(() => {
    const position = gps.position;
    if (!mounted || !mapController.ready || !position) return;
    mapController.setPosition(position, gps.heading, gps.speedKmh, gps.isDemo);
  });

  $effect(() => {
    if (!mounted || !mapController.ready) return;
    mapController.setNavigationMode(nav.active);
  });

  $effect(() => {
    if (!mounted || !mapController.ready) return;
    const route = nav.route;
    if (route) mapController.setRoute(route);
    else mapController.clearRoute();
  });

  $effect(() => {
    if (!mounted || !mapController.ready) return;
    const place = nav.selected;
    if (place && !nav.route) mapController.focusPlace(place);
  });

  $effect(() => {
    if (!mounted || !mapController.ready) return;
    mapController.setActive(visible);
  });

  $effect(() => {
    if (!mounted || !mapController.ready) return;
    mapController.setPicked(nav.picked);
  });

  $effect(() => {
    if (!mounted || !mapController.ready) return;
    mapController.setSavedPlaces(app.settings.places.home, app.settings.places.work);
  });

  function retry(): void {
    window.location.reload();
  }
</script>

<div class="map-view">
  <div class="map-canvas" bind:this={container}></div>

  {#if mapController.error}
    <div class="map-error card">
      <div class="map-error__icon"><Icon name="alert-triangle" size={28} /></div>
      <div>
        <h3>No se pudo iniciar el mapa</h3>
        <p>{mapController.error}</p>
        <button class="btn btn-soft" onclick={retry}>
          <Icon name="refresh" size={18} /> Reintentar
        </button>
      </div>
    </div>
  {/if}

</div>

<style>
  .map-view {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }

  .map-canvas {
    position: absolute;
    inset: 0;
  }

  .map-error {
    position: absolute;
    z-index: 10;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    align-items: flex-start;
    gap: 18px;
    max-width: 440px;
    padding: 22px;
    color: var(--text);
  }

  .map-error__icon {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border-radius: 16px;
    background: rgba(251, 113, 133, 0.12);
    color: var(--red);
    flex: none;
  }

  .map-error h3 {
    margin: 0 0 6px;
    font-size: 1.05rem;
  }

  .map-error p {
    margin: 0 0 16px;
    color: var(--text-2);
    font-size: 0.9rem;
    line-height: 1.45;
  }
</style>
