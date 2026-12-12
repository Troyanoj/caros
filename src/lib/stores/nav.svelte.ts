import { api } from "$lib/api";
import { nearestOnRoute } from "$lib/geo";
import { app } from "$lib/stores/app.svelte";
import { gps } from "$lib/stores/gps.svelte";
import type { Place, RoutePlan, RouteStep } from "$lib/types";

export class NavigationStore {
  route = $state<RoutePlan | null>(null);
  destination = $state<Place | null>(null);
  selected = $state<Place | null>(null);
  searchResults = $state<Place[]>([]);
  searching = $state(false);
  searchError = $state<string | null>(null);
  planning = $state(false);
  active = $state(false);
  offRoute = $state(false);
  currentStepIndex = $state(0);
  distanceToManeuver = $state(0);
  remainingM = $state(0);
  etaS = $state(0);
  arrived = $state(false);
  picked = $state<Place | null>(null);
  picking = $state(false);
  pickError = $state<string | null>(null);

  private cumulative: number[] = [];
  private stepEnds: number[] = [];
  private nearestIndex = 0;
  private searchToken = 0;
  private pickToken = 0;
  private lastAnnouncedStep = -1;
  private lastAnnouncedBucket = -1;
  private lastSpokenAt = 0;

  get nextStep(): RouteStep | null {
    if (!this.route || this.route.steps.length === 0) return null;
    return this.route.steps[Math.min(this.currentStepIndex, this.route.steps.length - 1)];
  }

  get instruction(): string {
    if (this.arrived) return "Has llegado a tu destino";
    return this.nextStep?.instruction ?? "Sin ruta activa";
  }

  get progress(): number {
    if (!this.route || this.route.distanceM <= 0) return 0;
    return Math.max(0, Math.min(1, 1 - this.remainingM / this.route.distanceM));
  }

  get speedMs(): number {
    if (!this.route || this.route.durationS <= 0) return 13.9;
    return this.route.distanceM / this.route.durationS;
  }

  get etaLabel(): string {
    return `${Math.max(1, Math.round(this.etaS / 60))} min`;
  }

  async search(query: string): Promise<void> {
    const token = ++this.searchToken;
    const trimmed = query.trim();
    if (trimmed.length < 2) {
      this.searchResults = [];
      this.searching = false;
      this.searchError = null;
      return;
    }
    this.searching = true;
    this.searchError = null;
    try {
      const results = await api.searchPlaces(
        trimmed,
        gps.position?.lat,
        gps.position?.lon,
      );
      if (token !== this.searchToken) return;
      this.searchResults = results;
    } catch (error) {
      if (token !== this.searchToken) return;
      this.searchResults = [];
      this.searchError = error instanceof Error ? error.message : String(error);
    } finally {
      if (token === this.searchToken) this.searching = false;
    }
  }

  clearSearch(): void {
    this.searchToken += 1;
    this.searchResults = [];
    this.searching = false;
    this.searchError = null;
  }

  select(place: Place): void {
    this.selected = place;
    app.searchOpen = false;
  }

  async pickAt(lat: number, lon: number): Promise<void> {
    const token = ++this.pickToken;
    const provisional: Place = {
      id: `picked-${lat.toFixed(6)},${lon.toFixed(6)}`,
      name: "Ubicación seleccionada",
      label: "Buscando dirección…",
      lat,
      lon,
      category: "punto",
    };
    this.picked = provisional;
    this.picking = true;
    this.pickError = null;
    try {
      const place = await api.reverseGeocode(lat, lon);
      if (token !== this.pickToken) return;
      this.picked = place ?? {
        ...provisional,
        label: `${lat.toFixed(5)}, ${lon.toFixed(5)}`,
      };
      if (!place) {
        this.pickError = "No se pudo obtener la dirección; se usarán las coordenadas.";
      }
    } catch (error) {
      if (token !== this.pickToken) return;
      this.picked = {
        ...provisional,
        label: `${lat.toFixed(5)}, ${lon.toFixed(5)}`,
      };
      this.pickError = error instanceof Error ? error.message : String(error);
    } finally {
      if (token === this.pickToken) this.picking = false;
    }
  }

  clearPick(): void {
    this.pickToken += 1;
    this.picked = null;
    this.picking = false;
    this.pickError = null;
  }

  async goToPicked(): Promise<void> {
    const place = this.picked;
    if (!place) return;
    this.clearPick();
    app.setView("map");
    await this.plan(place, true);
  }

  savePicked(kind: "home" | "work" | "favorite"): void {
    const place = this.picked;
    if (!place) return;
    if (kind === "home") {
      this.setHome(place);
    } else if (kind === "work") {
      this.setWork(place);
    } else {
      this.toggleFavorite(place);
    }
  }

  async plan(place: Place, autoStart = false): Promise<boolean> {
    if (this.planning) return false;
    const origin = gps.position ?? {
      lat: app.settings.weather.lat,
      lon: app.settings.weather.lon,
    };
    if (
      Math.abs(origin.lat - place.lat) < 0.0002 &&
      Math.abs(origin.lon - place.lon) < 0.0002
    ) {
      app.toast("Ya estás en ese destino", "info");
      return false;
    }

    this.planning = true;
    this.destination = place;
    this.selected = place;
    this.arrived = false;
    try {
      const route = await api.getRoute(origin.lat, origin.lon, place.lat, place.lon);
      this.route = route;
      this.cumulative = [];
      let total = 0;
      for (let index = 0; index < route.geometry.length; index += 1) {
        if (index > 0) {
          const previous = route.geometry[index - 1];
          const current = route.geometry[index];
          total += haversine(previous, current);
        }
        this.cumulative.push(total);
      }
      this.stepEnds = [];
      let stepTotal = 0;
      for (const step of route.steps) {
        stepTotal += step.distanceM;
        this.stepEnds.push(stepTotal);
      }
      this.nearestIndex = 0;
      this.currentStepIndex = 0;
      this.remainingM = route.distanceM;
      this.etaS = route.durationS;
      this.distanceToManeuver = route.steps[0]?.distanceM ?? 0;
      this.offRoute = false;
      this.lastAnnouncedStep = -1;
      this.lastAnnouncedBucket = -1;
      app.searchOpen = false;

      app.updateSettings((settings) => {
        settings.recent = settings.recent.filter(
          (item) =>
            item.name !== place.name ||
            Math.abs(item.lat - place.lat) > 0.0001 ||
            Math.abs(item.lon - place.lon) > 0.0001,
        );
        settings.recent.unshift(place);
        settings.recent = settings.recent.slice(0, 12);
      });
      if (autoStart) this.start();
      return true;
    } catch (error) {
      app.toast(error instanceof Error ? error.message : String(error), "error", 6000);
      return false;
    } finally {
      this.planning = false;
    }
  }

  start(): void {
    if (!this.route) {
      app.toast("Primero elige un destino", "info");
      return;
    }
    this.active = true;
    this.arrived = false;
    this.offRoute = false;
    this.currentStepIndex = 0;
    this.lastAnnouncedStep = -1;
    this.lastAnnouncedBucket = -1;
    this.updateProgress(
      gps.position ?? {
        lat: this.route.geometry[0][1],
        lon: this.route.geometry[0][0],
      },
    );
    this.announceStep(0, true);
  }

  stop(): void {
    this.active = false;
    this.offRoute = false;
    if ("speechSynthesis" in window) window.speechSynthesis.cancel();
  }

  clear(): void {
    this.stop();
    this.route = null;
    this.destination = null;
    this.selected = null;
    this.arrived = false;
    this.remainingM = 0;
    this.etaS = 0;
    this.searchResults = [];
  }

  updateProgress(position: { lat: number; lon: number }): void {
    if (!this.route || this.cumulative.length < 2) return;
    const result = nearestOnRoute(
      [position.lon, position.lat],
      this.route.geometry,
      this.cumulative,
      this.nearestIndex,
      45,
    );
    this.nearestIndex = result.index;
    this.remainingM = Math.max(0, this.route.distanceM - result.alongM);
    this.offRoute = result.distanceM > 55;

    while (
      this.currentStepIndex < this.route.steps.length - 1 &&
      result.alongM > this.stepEnds[this.currentStepIndex] + 3
    ) {
      this.currentStepIndex += 1;
      if (this.active) this.announceStep(this.currentStepIndex, false);
    }

    const stepEnd = this.stepEnds[this.currentStepIndex] ?? this.route.distanceM;
    this.distanceToManeuver = Math.max(0, stepEnd - result.alongM);

    const speed = Math.max(
      5,
      gps.speedKmh > 8 ? gps.speedKmh / 3.6 : this.speedMs,
    );
    this.etaS = this.remainingM / speed;

    if (this.active && this.remainingM < 18 && !this.arrived) {
      this.arrived = true;
      this.speak("Has llegado a tu destino");
      this.active = false;
    }

    if (this.active && !this.arrived && this.distanceToManeuver < 220) {
      const bucket = this.distanceToManeuver < 60 ? 60 : this.distanceToManeuver < 150 ? 150 : 220;
      if (bucket !== this.lastAnnouncedBucket && this.nextStep) {
        this.lastAnnouncedBucket = bucket;
        const meters = Math.max(10, Math.round(this.distanceToManeuver / 10) * 10);
        this.speak(`${meters} metros. ${this.nextStep.instruction}`);
      }
    }
  }

  async recalculate(): Promise<void> {
    if (!this.destination) return;
    const wasActive = this.active;
    const place = this.destination;
    this.route = null;
    const ok = await this.plan(place, wasActive);
    if (!ok) this.stop();
  }

  toggleFavorite(place: Place): void {
    const exists = this.isFavorite(place);
    app.updateSettings((settings) => {
      if (exists) {
        settings.favorites = settings.favorites.filter(
          (item) => item.name !== place.name || Math.abs(item.lat - place.lat) > 0.0001,
        );
      } else {
        settings.favorites = [place, ...settings.favorites].slice(0, 24);
      }
    });
    app.toast(exists ? "Eliminado de favoritos" : "Añadido a favoritos", "success");
  }

  isFavorite(place: Place | null): boolean {
    if (!place) return false;
    return app.settings.favorites.some(
      (item) =>
        item.name === place.name &&
        Math.abs(item.lat - place.lat) < 0.0001 &&
        Math.abs(item.lon - place.lon) < 0.0001,
    );
  }

  setHome(place: Place): void {
    app.updateSettings((settings) => {
      settings.places.home = place;
    });
    app.toast("Casa guardada", "success");
  }

  setWork(place: Place): void {
    app.updateSettings((settings) => {
      settings.places.work = place;
    });
    app.toast("Trabajo guardado", "success");
  }

  async goHome(): Promise<void> {
    const place = app.settings.places.home;
    if (!place) {
      app.toast("Configura tu Casa desde un destino guardado", "info");
      return;
    }
    app.setView("map");
    await this.plan(place, true);
  }

  async goWork(): Promise<void> {
    const place = app.settings.places.work;
    if (!place) {
      app.toast("Configura tu Trabajo desde un destino guardado", "info");
      return;
    }
    app.setView("map");
    await this.plan(place, true);
  }

  private announceStep(index: number, force: boolean): void {
    if (!this.route || index >= this.route.steps.length) return;
    if (!force && this.lastAnnouncedStep === index) return;
    this.lastAnnouncedStep = index;
    this.lastAnnouncedBucket = -1;
    this.currentStepIndex = index;
    const step = this.route.steps[index];
    if (step && index > 0) this.speak(step.instruction);
  }

  private speak(text: string): void {
    if (!app.settings.voiceGuidance) return;
    if (typeof window === "undefined" || !("speechSynthesis" in window)) return;
    const now = Date.now();
    if (now - this.lastSpokenAt < 1500) return;
    this.lastSpokenAt = now;
    try {
      const utterance = new SpeechSynthesisUtterance(text);
      utterance.lang = "es-ES";
      utterance.rate = 1;
      utterance.pitch = 1;
      utterance.volume = 0.9;
      const voices = window.speechSynthesis.getVoices();
      const spanish = voices.find((voice) => voice.lang.toLowerCase().startsWith("es"));
      if (spanish) utterance.voice = spanish;
      window.speechSynthesis.cancel();
      window.speechSynthesis.speak(utterance);
    } catch {
      // La síntesis de voz es opcional.
    }
  }
}

function haversine(a: [number, number], b: [number, number]): number {
  const radius = 6_371_000;
  const lat1 = (a[1] * Math.PI) / 180;
  const lat2 = (b[1] * Math.PI) / 180;
  const dLat = lat2 - lat1;
  const dLon = ((b[0] - a[0]) * Math.PI) / 180;
  const h =
    Math.sin(dLat / 2) ** 2 +
    Math.cos(lat1) * Math.cos(lat2) * Math.sin(dLon / 2) ** 2;
  return 2 * radius * Math.asin(Math.min(1, Math.sqrt(h)));
}

export const nav = new NavigationStore();
