import { api } from "$lib/api";
import { app } from "$lib/stores/app.svelte";
import { gps } from "$lib/stores/gps.svelte";
import type { Place, Weather } from "$lib/types";

export class WeatherStore {
  data = $state<Weather | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);
  lastFetch = 0;

  private timer: ReturnType<typeof setInterval> | null = null;
  private reverseName = "";

  get current() {
    return this.data?.current ?? null;
  }

  get hourly() {
    return this.data?.hourly ?? [];
  }

  get aheadHourly() {
    const hourly = this.data?.hourly ?? [];
    const currentTime = this.data?.current.time;
    if (!currentTime || !hourly.length) return hourly;
    const hourKey = currentTime.slice(0, 13);
    const index = hourly.findIndex((hour) => hour.time.slice(0, 13) >= hourKey);
    return index >= 0 ? hourly.slice(index) : hourly;
  }

  get daily() {
    return this.data?.daily ?? [];
  }

  get locationName(): string {
    if (app.settings.weather.mode === "gps" && this.reverseName) return this.reverseName;
    return this.data?.name ?? app.settings.weather.name;
  }

  start(): void {
    if (this.timer) return;
    void this.refresh();
    this.timer = setInterval(() => void this.refresh(), 10 * 60 * 1000);
  }

  stop(): void {
    if (this.timer) {
      clearInterval(this.timer);
      this.timer = null;
    }
  }

  async refresh(force = false): Promise<void> {
    if (this.loading) return;
    if (!force && this.data && Date.now() - this.lastFetch < 8 * 60 * 1000) return;

    const useGps = app.settings.weather.mode === "gps" && gps.position !== null;
    const lat = useGps ? gps.position!.lat : app.settings.weather.lat;
    const lon = useGps ? gps.position!.lon : app.settings.weather.lon;

    this.loading = true;
    this.error = null;
    try {
      const name = useGps ? await this.resolveName(lat, lon) : app.settings.weather.name;
      const weather = await api.getWeather(lat, lon, name);
      this.data = weather;
      this.lastFetch = Date.now();
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
      if (!this.data) app.toast(`Clima no disponible: ${this.error}`, "warning", 5000);
    } finally {
      this.loading = false;
    }
  }

  async setLocation(place: Place): Promise<void> {
    app.updateSettings((settings) => {
      settings.weather.mode = "fixed";
      settings.weather.lat = place.lat;
      settings.weather.lon = place.lon;
      settings.weather.name = place.name;
    });
    this.reverseName = place.name;
    this.data = null;
    await this.refresh(true);
    app.toast(`Clima actualizado: ${place.name}`, "success");
  }

  async useGpsLocation(): Promise<void> {
    app.updateSettings((settings) => {
      settings.weather.mode = "gps";
    });
    await this.refresh(true);
    app.toast("El clima seguirá tu ubicación GPS", "success");
  }

  private async resolveName(lat: number, lon: number): Promise<string> {
    if (this.reverseName) return this.reverseName;
    try {
      const place = await api.reverseGeocode(lat, lon);
      this.reverseName = place?.name ?? "Tu ubicación";
    } catch {
      this.reverseName = "Tu ubicación";
    }
    return this.reverseName;
  }
}

export const weather = new WeatherStore();
