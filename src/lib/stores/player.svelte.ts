import { api, assetUrl, isTauri } from "$lib/api";
import { app } from "$lib/stores/app.svelte";
import type { Track } from "$lib/types";

export type RepeatMode = "off" | "all" | "one";

export class PlayerStore {
  tracks = $state<Track[]>([]);
  loading = $state(false);
  error = $state<string | null>(null);
  current = $state<Track | null>(null);
  playing = $state(false);
  progress = $state(0);
  duration = $state(0);
  volume = $state(0.7);
  shuffle = $state(false);
  repeat = $state<RepeatMode>("off");
  scannedAt = $state(0);

  private audio: HTMLAudioElement | null = null;
  private mockTimer: ReturnType<typeof setInterval> | null = null;
  private mockProgress = 0;
  private loadToken = 0;
  private mediaBase = "";

  async prepare(): Promise<void> {
    if (!isTauri) return;
    try {
      this.mediaBase = (await api.getMediaBaseUrl()) ?? "";
    } catch {
      this.mediaBase = "";
    }
  }

  get currentCover(): string | null {
    return assetUrl(this.current?.coverPath);
  }

  get progressFraction(): number {
    if (!this.duration) return 0;
    return Math.max(0, Math.min(1, this.progress / this.duration));
  }

  get hasLibrary(): boolean {
    return this.tracks.length > 0;
  }

  async loadLibrary(force = false): Promise<void> {
    if (this.loading) return;
    if (!force && this.tracks.length > 0) return;
    if (!app.settings.music.dirs.length) {
      this.tracks = [];
      this.error = null;
      return;
    }
    const token = ++this.loadToken;
    this.loading = true;
    this.error = null;
    try {
      const library = await api.scanMusic(app.settings.music.dirs);
      if (token !== this.loadToken) return;
      this.tracks = library.tracks;
      this.scannedAt = library.scannedAt;
      if (library.errors.length) {
        app.toast(library.errors[0], "warning", 5000);
      }
      if (this.current) {
        const updated = this.tracks.find((track) => track.id === this.current?.id);
        if (updated) this.current = updated;
      }
    } catch (error) {
      if (token !== this.loadToken) return;
      this.error = error instanceof Error ? error.message : String(error);
      this.tracks = [];
    } finally {
      if (token === this.loadToken) this.loading = false;
    }
  }

  playTrack(track: Track): void {
    if (this.current?.id === track.id) {
      this.toggle();
      return;
    }
    this.current = track;
    this.progress = 0;
    this.duration = track.duration || 0;
    this.playing = true;

    if (!isTauri) {
      this.startMockProgress();
      this.updateMediaSession();
      return;
    }

    if (isTauri && !this.mediaBase) {
      void this.prepare().then(() => {
        if (this.current?.id === track.id) this.playTrack(track);
      });
      return;
    }

    const audio = this.ensureAudio();
    audio.pause();
    const source = this.sourceFor(track);
    if (!source) {
      this.playing = false;
      app.toast("No se pudo acceder al archivo de audio", "error");
      return;
    }
    audio.src = source;
    audio.volume = this.volume;
    audio.currentTime = 0;
    audio
      .play()
      .then(() => {
        this.playing = true;
        this.updateMediaSession();
      })
      .catch((error) => {
        this.playing = false;
        app.toast(
          "No se pudo reproducir. Revisa la salida de audio y los códecs GStreamer.",
          "error",
          6000,
        );
      });
  }

  toggle(): void {
    if (!this.current) {
      if (this.tracks.length > 0) this.playTrack(this.tracks[0]);
      else app.toast("Añade música en Ajustes para empezar", "info");
      return;
    }
    if (this.playing) this.pause();
    else this.play();
  }

  play(): void {
    if (!this.current) {
      if (this.tracks.length > 0) this.playTrack(this.tracks[0]);
      return;
    }
    if (!isTauri) {
      this.playing = true;
      this.startMockProgress();
      return;
    }
    const audio = this.ensureAudio();
    if (!audio.src) {
      this.playTrack(this.current);
      return;
    }
    audio
      .play()
      .then(() => {
        this.playing = true;
      })
      .catch((error) => {
        this.playing = false;
        app.toast(`No se pudo reproducir: ${error.message ?? error}`, "error");
      });
  }

  pause(): void {
    this.playing = false;
    if (this.audio) this.audio.pause();
    this.stopMockProgress();
  }

  togglePlay(): void {
    this.toggle();
  }

  next(automatic = false): void {
    if (!this.current || this.tracks.length === 0) return;
    if (automatic && this.repeat === "one") {
      this.seek(0);
      this.play();
      return;
    }
    const index = this.tracks.findIndex((track) => track.id === this.current?.id);
    let nextIndex = index + 1;
    if (this.shuffle && this.tracks.length > 1) {
      do {
        nextIndex = Math.floor(Math.random() * this.tracks.length);
      } while (nextIndex === index);
    }
    if (nextIndex >= this.tracks.length) {
      if (this.repeat === "off" && automatic) {
        this.pause();
        this.seek(0);
        return;
      }
      nextIndex = 0;
    }
    this.playTrack(this.tracks[nextIndex]);
  }

  previous(): void {
    if (!this.current || this.tracks.length === 0) return;
    if (this.progress > 4) {
      this.seek(0);
      return;
    }
    const index = this.tracks.findIndex((track) => track.id === this.current?.id);
    const previousIndex = index <= 0 ? this.tracks.length - 1 : index - 1;
    this.playTrack(this.tracks[previousIndex]);
  }

  seek(fraction: number): void {
    const target = Math.max(0, Math.min(1, fraction)) * (this.duration || this.current?.duration || 0);
    this.progress = target;
    this.mockProgress = target;
    if (this.audio && this.duration > 0) {
      this.audio.currentTime = target;
    }
  }

  seekTo(seconds: number): void {
    if (!this.duration) return;
    this.seek(seconds / this.duration);
  }

  setVolume(value: number): void {
    this.volume = Math.max(0, Math.min(1, value));
    if (this.audio) this.audio.volume = this.volume;
    localStorage.setItem("caros.volume", String(this.volume));
    app.updateSettings((settings) => {
      settings.music.volume = this.volume;
    });
  }

  toggleShuffle(): void {
    this.shuffle = !this.shuffle;
  }

  cycleRepeat(): void {
    this.repeat = this.repeat === "off" ? "all" : this.repeat === "all" ? "one" : "off";
  }

  restoreVolume(): void {
    const stored = Number(localStorage.getItem("caros.volume") ?? app.settings.music.volume);
    if (Number.isFinite(stored)) this.volume = Math.max(0, Math.min(1, stored));
    if (this.audio) this.audio.volume = this.volume;
  }

  private sourceFor(track: Track): string | null {
    if (this.mediaBase) {
      return `${this.mediaBase}/media?path=${encodeURIComponent(track.path)}`;
    }
    return assetUrl(track.path);
  }

  private ensureAudio(): HTMLAudioElement {
    if (this.audio) return this.audio;
    const audio = new Audio();
    audio.preload = "metadata";
    audio.volume = this.volume;
    audio.addEventListener("timeupdate", () => {
      this.progress = audio.currentTime;
    });
    audio.addEventListener("loadedmetadata", () => {
      this.duration = Number.isFinite(audio.duration) ? audio.duration : this.current?.duration ?? 0;
    });
    audio.addEventListener("play", () => {
      this.playing = true;
    });
    audio.addEventListener("pause", () => {
      if (!audio.ended) this.playing = false;
    });
    audio.addEventListener("ended", () => {
      this.playing = false;
      this.next(true);
    });
    audio.addEventListener("error", () => {
      this.playing = false;
      app.toast("No se pudo cargar este archivo de audio", "error");
    });
    this.audio = audio;
    return audio;
  }

  private startMockProgress(): void {
    this.stopMockProgress();
    this.mockProgress = this.progress;
    this.mockTimer = setInterval(() => {
      if (!this.playing) return;
      this.mockProgress += 0.5;
      const total = this.duration || this.current?.duration || 0;
      if (total > 0 && this.mockProgress >= total) {
        this.mockProgress = 0;
        this.progress = 0;
        this.next(true);
      } else {
        this.progress = this.mockProgress;
      }
    }, 500);
  }

  private stopMockProgress(): void {
    if (this.mockTimer) {
      clearInterval(this.mockTimer);
      this.mockTimer = null;
    }
  }

  private updateMediaSession(): void {
    if (typeof navigator === "undefined" || !("mediaSession" in navigator) || !this.current) {
      return;
    }
    try {
      const artwork = this.currentCover
        ? [{ src: this.currentCover, sizes: "512x512" }]
        : [];
      navigator.mediaSession.metadata = new MediaMetadata({
        title: this.current.title,
        artist: this.current.artist,
        album: this.current.album,
        artwork,
      });
      navigator.mediaSession.setActionHandler("play", () => this.play());
      navigator.mediaSession.setActionHandler("pause", () => this.pause());
      navigator.mediaSession.setActionHandler("previoustrack", () => this.previous());
      navigator.mediaSession.setActionHandler("nexttrack", () => this.next());
    } catch {
      // MediaSession es opcional.
    }
  }
}

export const player = new PlayerStore();
