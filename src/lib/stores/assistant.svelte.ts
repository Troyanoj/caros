import { api } from "$lib/api";
import { formatDistance, formatDuration } from "$lib/format";
import { app } from "$lib/stores/app.svelte";
import { gps } from "$lib/stores/gps.svelte";
import { nav } from "$lib/stores/nav.svelte";
import { player } from "$lib/stores/player.svelte";
import { weather } from "$lib/stores/weather.svelte";
import type { AssistantReply, AssistantStatus, Place } from "$lib/types";

export class AssistantStore {
  open = $state(false);
  status = $state<AssistantStatus | null>(null);
  preparing = $state(false);
  listening = $state(false);
  thinking = $state(false);
  transcript = $state("");
  reply = $state<AssistantReply | null>(null);
  places = $state<Place[]>([]);
  error = $state<string | null>(null);
  lastVolume = 55;

  private busy = false;

  get ready(): boolean {
    return Boolean(this.status?.ready);
  }

  get modelMissing(): boolean {
    return Boolean(this.status && !this.status.ready);
  }

  async openPanel(): Promise<void> {
    this.open = true;
    if (!this.status) await this.refreshStatus();
  }

  close(): void {
    this.open = false;
    if (typeof window !== "undefined" && "speechSynthesis" in window) {
      window.speechSynthesis.cancel();
    }
  }

  toggle(): void {
    if (this.open) this.close();
    else void this.openPanel();
  }

  async refreshStatus(): Promise<void> {
    try {
      this.status = await api.assistantStatus();
    } catch (error) {
      this.error = errorText(error);
    }
  }

  async prepare(): Promise<void> {
    if (this.preparing) return;
    this.preparing = true;
    this.error = null;
    try {
      this.status = await api.assistantPrepare();
      app.toast("Asistente local listo", "success");
    } catch (error) {
      this.error = errorText(error);
    } finally {
      this.preparing = false;
    }
  }

  async startListening(): Promise<void> {
    if (this.busy) return;
    if (!app.settings.assistant.enabled) {
      app.toast("El asistente está desactivado en Ajustes", "info");
      return;
    }
    this.open = true;
    this.reply = null;
    this.places = [];
    this.transcript = "";
    this.error = null;
    if (!this.status) await this.refreshStatus();
    if (!this.status?.ready) {
      await this.prepare();
      if (!this.status?.ready) return;
    }

    this.busy = true;
    this.listening = true;
    try {
      const text = await api.assistantListen(this.status.listenSeconds);
      this.transcript = text;
      this.listening = false;
      await this.understand(text);
    } catch (error) {
      this.error = errorText(error);
    } finally {
      this.listening = false;
      this.busy = false;
      this.thinking = false;
    }
  }

  async quickCommand(text: string): Promise<void> {
    if (this.busy) return;
    this.open = true;
    this.reply = null;
    this.places = [];
    this.transcript = text;
    this.error = null;
    this.busy = true;
    try {
      await this.understand(text);
    } finally {
      this.busy = false;
      this.thinking = false;
    }
  }

  private async understand(text: string): Promise<void> {
    this.thinking = true;
    this.error = null;
    try {
      const context = JSON.stringify({
        view: app.view,
        lat: gps.position?.lat ?? app.settings.weather.lat,
        lon: gps.position?.lon ?? app.settings.weather.lon,
        speedKmh: Math.round(gps.speedKmh),
        route: nav.route
          ? {
              destination: nav.destination?.name ?? "",
              remainingM: Math.round(nav.remainingM),
              etaS: Math.round(nav.etaS),
              instruction: nav.instruction,
            }
          : null,
        music: player.current
          ? { title: player.current.title, playing: player.playing }
          : null,
      });
      const reply = await api.assistantProcess(text, context);
      this.reply = reply;
      this.places = reply.places ?? [];
      await this.execute(reply);
    } catch (error) {
      this.error = errorText(error);
    } finally {
      this.thinking = false;
    }
  }

  private async execute(reply: AssistantReply): Promise<void> {
    const lat = gps.position?.lat ?? app.settings.weather.lat;
    const lon = gps.position?.lon ?? app.settings.weather.lon;

    switch (reply.action) {
      case "navigate": {
        if (!reply.query) break;
        const results = await api.searchPlaces(reply.query, lat, lon);
        const place = results[0];
        if (!place) {
          this.say("No he encontrado ese destino.");
          break;
        }
        this.close();
        app.setView("map");
        await nav.plan(place, true);
        this.say(`Te llevo a ${place.name}.`);
        break;
      }
      case "navigate_nearby":
      case "show_places": {
        const category = reply.category ?? "fuel";
        let places = reply.places ?? [];
        if (!places.length) {
          places = await api.searchNearby(category, lat, lon);
        }
        this.places = places;
        if (!places.length) {
          this.say("No he encontrado lugares cercanos.");
          break;
        }
        app.setView("map");
        if (reply.autoRoute) {
          const place = places[0];
          this.close();
          await nav.plan(place, true);
          this.say(`Te llevo a ${place.name}.`);
        } else {
          nav.select(places[0]);
          this.say(reply.speech || `He encontrado ${places.length} lugares cercanos.`);
        }
        break;
      }
      case "search": {
        if (!reply.query) break;
        this.close();
        app.openSearch("destination", reply.query);
        break;
      }
      case "media_play":
        if (player.current) player.play();
        else if (player.tracks.length) player.playTrack(player.tracks[0]);
        else app.toast("No hay música en la biblioteca", "info");
        this.say(reply.speech);
        break;
      case "media_pause":
        player.pause();
        this.say(reply.speech);
        break;
      case "media_next":
        player.next();
        this.say(reply.speech);
        break;
      case "media_previous":
        player.previous();
        this.say(reply.speech);
        break;
      case "volume_up":
      case "volume_down": {
        const current = app.system?.volumePercent ?? this.lastVolume;
        this.lastVolume = current;
        const next = Math.max(
          0,
          Math.min(100, current + (reply.action === "volume_up" ? 10 : -10)),
        );
        try {
          await api.setSystemVolume(next);
          await app.refreshSystem();
        } catch {
          player.setVolume(
            Math.max(0, Math.min(1, player.volume + (reply.action === "volume_up" ? 0.1 : -0.1))),
          );
        }
        this.say(reply.speech);
        break;
      }
      case "mute":
        this.lastVolume = app.system?.volumePercent ?? this.lastVolume;
        try {
          await api.setSystemVolume(0);
          await app.refreshSystem();
        } catch {
          player.setVolume(0);
        }
        this.say(reply.speech);
        break;
      case "weather":
        app.setView("weather");
        void weather.refresh();
        this.say(reply.speech);
        break;
      case "route_info": {
        if (!nav.route) {
          this.say("No hay ninguna ruta activa.");
          break;
        }
        const speech = `Quedan ${formatDistance(nav.remainingM, app.settings.units)} y ${formatDuration(nav.etaS)}. ${nav.instruction}`;
        this.reply = { ...reply, speech };
        this.say(speech);
        break;
      }
      case "home":
        this.close();
        await nav.goHome();
        this.say(reply.speech);
        break;
      case "work":
        this.close();
        await nav.goWork();
        this.say(reply.speech);
        break;
      case "stop_nav":
        nav.clear();
        this.say(reply.speech);
        break;
      case "theme_dark":
        await app.setTheme("dark");
        this.say(reply.speech);
        break;
      case "theme_light":
        await app.setTheme("light");
        this.say(reply.speech);
        break;
      case "view_settings":
        this.close();
        app.setView("settings");
        break;
      case "view_map":
        this.close();
        app.setView("map");
        break;
      case "view_home":
        this.close();
        app.setView("home");
        break;
      case "answer":
      default:
        this.say(reply.speech);
        break;
    }
  }

  private say(text: string): void {
    if (!text.trim()) return;
    if (typeof window === "undefined" || !("speechSynthesis" in window)) return;
    try {
      const utterance = new SpeechSynthesisUtterance(text);
      utterance.lang = "es-ES";
      utterance.rate = 1;
      utterance.pitch = 1;
      utterance.volume = 1;
      const voices = window.speechSynthesis.getVoices();
      const spanish = voices.find((voice) => voice.lang.toLowerCase().startsWith("es"));
      if (spanish) utterance.voice = spanish;
      window.speechSynthesis.cancel();
      window.speechSynthesis.speak(utterance);
    } catch {
      // La voz es opcional.
    }
  }
}

function errorText(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error);
}

export const assistant = new AssistantStore();
