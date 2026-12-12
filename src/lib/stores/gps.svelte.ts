import { api } from "$lib/api";
import { bearing, cumulativeDistances, haversine, pointAtDistance, type LngLat } from "$lib/geo";
import { app } from "$lib/stores/app.svelte";
import type { GpsFix, GpsState, TripState } from "$lib/types";

const EMPTY_STATE: GpsState = {
  status: "searching",
  fix: null,
  error: null,
  port: null,
  source: "serial",
  updatedAt: 0,
};

export class GpsStore {
  state = $state<GpsState>(EMPTY_STATE);
  position = $state<{ lat: number; lon: number } | null>(null);
  speedKmh = $state(0);
  heading = $state(0);
  altitudeM = $state<number | null>(null);
  accuracyM = $state<number | null>(null);
  satellites = $state<number | null>(null);
  isDemo = $state(false);
  stale = $state(false);
  lastUpdate = $state(0);
  trip = $state<TripState>({
    distanceM: 0,
    movingS: 0,
    maxKmh: 0,
    avgKmh: 0,
    startedAt: 0,
  });

  private interval: ReturnType<typeof setInterval> | null = null;
  private polling = false;
  private noFixSince = 0;
  private hadRealFix = false;
  private lastPosition: { lat: number; lon: number; at: number } | null = null;

  get lngLat(): LngLat | null {
    return this.position ? [this.position.lon, this.position.lat] : null;
  }

  get isFixed(): boolean {
    return Boolean(this.position) && this.state.status === "ok";
  }

  start(): void {
    if (this.interval !== null) return;
    void this.tick();
    this.interval = setInterval(() => void this.tick(), 1000);
  }

  stop(): void {
    if (this.interval !== null) {
      clearInterval(this.interval);
      this.interval = null;
    }
  }

  async refreshNow(): Promise<void> {
    await this.tick();
  }

  resetTrip(): void {
    this.trip = {
      distanceM: 0,
      movingS: 0,
      maxKmh: 0,
      avgKmh: 0,
      startedAt: Date.now(),
    };
    this.lastPosition = this.position
      ? { ...this.position, at: Date.now() }
      : null;
  }

  private async tick(): Promise<void> {
    if (this.polling) return;
    this.polling = true;
    const started = Date.now();
    try {
      const mode = app.settings.gps.mode;
      if (mode === "off") {
        this.stale = false;
        this.state = {
          ...EMPTY_STATE,
          status: "disabled",
          updatedAt: Date.now(),
        };
        this.speedKmh = 0;
        return;
      }

      const result = await api.getGpsState();
      this.state = result;
      this.lastUpdate = Date.now();

      if (result.fix?.valid && Number.isFinite(result.fix.lat) && Number.isFinite(result.fix.lon)) {
        this.hadRealFix = true;
        this.noFixSince = 0;
        this.stale = false;
        this.isDemo = false;
        this.applyFix(result.fix, "serial", started);
        return;
      }

      if (this.noFixSince === 0) this.noFixSince = Date.now();
      const waitingForFix = Date.now() - this.noFixSince;

      this.isDemo = false;
      this.speedKmh = 0;
      this.stale = this.lastRealFixAge() > 12_000;
    } catch (error) {
      this.state = {
        ...EMPTY_STATE,
        status: "error",
        error: error instanceof Error ? error.message : String(error),
        updatedAt: Date.now(),
      };
    } finally {
      this.polling = false;
      const elapsed = Date.now() - started;
      if (elapsed > 3000 && this.interval) {
        // Evita que una lectura serie lenta bloquee la interfaz.
      }
    }
  }

  private lastRealFixAge(): number {
    if (!this.state.fix?.updatedAt) return Number.POSITIVE_INFINITY;
    return Date.now() - this.state.fix.updatedAt;
  }

  private applyFix(fix: GpsFix, source: "serial", now: number): void {
    const previous = this.lastPosition;
    const next = { lat: fix.lat, lon: fix.lon };
    let heading = fix.heading;
    if ((!heading || !Number.isFinite(heading)) && previous) {
      heading = bearing([previous.lon, previous.lat], [next.lon, next.lat]);
    }
    this.position = next;
    this.speedKmh = Number.isFinite(fix.speedKmh) ? Math.max(0, fix.speedKmh) : 0;
    this.heading = Number.isFinite(heading) ? heading : this.heading;
    this.altitudeM = fix.altitudeM;
    this.accuracyM = fix.accuracyM;
    this.satellites = fix.satellites;
    this.lastUpdate = now;
    this.isDemo = false;
    this.stale = false;
    this.hadRealFix = true;

    if (previous) {
      const dt = Math.max(0, Math.min(10, (now - previous.at) / 1000));
      const moved = haversine([previous.lon, previous.lat], [next.lon, next.lat]);
      if (dt > 0 && dt < 8 && moved < 300) {
        const moving = this.speedKmh > 2 || moved / dt > 1.5;
        if (moving) {
          this.trip.distanceM += moved;
          this.trip.movingS += dt;
          this.trip.maxKmh = Math.max(this.trip.maxKmh, this.speedKmh);
          this.trip.avgKmh =
            this.trip.movingS > 0 ? (this.trip.distanceM / this.trip.movingS) * 3.6 : 0;
          if (!this.trip.startedAt) this.trip.startedAt = now;
        }
      }
    }
    if (!this.trip.startedAt) this.trip.startedAt = now;
    this.lastPosition = { ...next, at: now };
  }
}

export const gps = new GpsStore();