<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import AssistantPanel from "$lib/components/AssistantPanel.svelte";
  import Attribution from "$lib/components/Attribution.svelte";
  import BootScreen from "$lib/components/BootScreen.svelte";
  import Dock from "$lib/components/Dock.svelte";
  import FolderPicker from "$lib/components/FolderPicker.svelte";
  import HomeView from "$lib/components/HomeView.svelte";
  import MapView from "$lib/components/MapView.svelte";
  import MediaView from "$lib/components/MediaView.svelte";
  import NavigationView from "$lib/components/NavigationView.svelte";
  import PhoneView from "$lib/components/PhoneView.svelte";
  import SearchPanel from "$lib/components/SearchPanel.svelte";
  import SettingsView from "$lib/components/SettingsView.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import Toasts from "$lib/components/Toasts.svelte";
  import TripView from "$lib/components/TripView.svelte";
  import WeatherView from "$lib/components/WeatherView.svelte";
  import Welcome from "$lib/components/Welcome.svelte";
  import { app } from "$lib/stores/app.svelte";
  import { assistant } from "$lib/stores/assistant.svelte";
  import { gps } from "$lib/stores/gps.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { player } from "$lib/stores/player.svelte";
  import { weather } from "$lib/stores/weather.svelte";

  const mapVisible = $derived(
    app.view === "home" || app.view === "map" || app.view === "trip",
  );

  onMount(async () => {
    await app.init();
    await player.prepare();
    player.restoreVolume();
    if (app.settings.music.dirs.length) void player.loadLibrary();
    gps.start();
    weather.start();
    document.getElementById("caros-boot")?.remove();
  });

  onDestroy(() => {
    gps.stop();
    weather.stop();
  });

  $effect(() => {
    document.documentElement.classList.toggle("theme-light", app.isLight);
    document.documentElement.classList.toggle("theme-dark", !app.isLight);
    document.documentElement.style.colorScheme = app.isLight ? "light" : "dark";
  });

  $effect(() => {
    const position = gps.position;
    if (position && nav.route) {
      nav.updateProgress(position);
    }
  });

  function handleKeydown(event: KeyboardEvent): void {
    const target = event.target as HTMLElement | null;
    const typing =
      target?.tagName === "INPUT" ||
      target?.tagName === "TEXTAREA" ||
      target?.tagName === "SELECT" ||
      target?.isContentEditable;

    if (event.ctrlKey && event.code === "Space") {
      event.preventDefault();
      void assistant.openPanel();
      return;
    }

    if (event.key === "F11") {
      event.preventDefault();
      void app.setFullscreen(!app.settings.fullscreen);
      return;
    }

    if (event.key === "Escape") {
      if (assistant.open) {
        assistant.close();
        return;
      }
      if (app.searchOpen) {
        app.closeSearch();
        return;
      }
      if (app.folderPickerOpen) {
        app.folderPickerOpen = false;
        return;
      }
      if (nav.active) {
        nav.stop();
        return;
      }
      if (app.view !== "home") app.setView("home");
      return;
    }

    if (typing) return;

    if (event.key === " " || event.code === "Space") {
      event.preventDefault();
      player.toggle();
      return;
    }
    if (event.key === "MediaPlayPause") {
      event.preventDefault();
      player.toggle();
    }
    if (event.key === "MediaTrackNext") {
      event.preventDefault();
      player.next();
    }
    if (event.key === "MediaTrackPrevious") {
      event.preventDefault();
      player.previous();
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="app-shell" class:theme-light={app.isLight}>
  <div class="map-layer" class:is-hidden={!mapVisible} aria-hidden={!mapVisible}>
    <MapView />
  </div>

  <div class="view-layer">
    {#if app.ready}
      {#if app.view === "home"}
        <HomeView />
      {:else if app.view === "map"}
        <NavigationView />
      {:else if app.view === "media"}
        <MediaView />
      {:else if app.view === "phone"}
        <PhoneView />
      {:else if app.view === "weather"}
        <WeatherView />
      {:else if app.view === "trip"}
        <TripView />
      {:else if app.view === "settings"}
        <SettingsView />
      {/if}
    {/if}
  </div>

  {#if app.ready}
    <StatusBar />
    <Attribution />
    {#if app.view !== "map"}
      <Dock />
    {/if}
  {/if}

  <Toasts />

  {#if app.searchOpen}
    <SearchPanel />
  {/if}
  {#if assistant.open}
    <AssistantPanel />
  {/if}
  {#if app.folderPickerOpen}
    <FolderPicker />
  {/if}
  {#if app.welcomeOpen && app.ready}
    <Welcome />
  {/if}
  {#if !app.ready}
    <BootScreen />
  {/if}
</div>

<style>
  .view-layer {
    position: absolute;
    inset: 0;
    z-index: 2;
    pointer-events: none;
  }

  .view-layer :global(.theme-light) {
    color-scheme: light;
  }

  @media (max-width: 700px) {
    .app-shell {
      overflow: hidden;
    }
  }
</style>
