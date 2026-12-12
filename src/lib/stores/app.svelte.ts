import { api } from "$lib/api";
import type {
  AppInfo,
  Settings,
  SystemStatus,
  Theme,
  TileStatus,
  Toast,
  View,
} from "$lib/types";
import { defaultSettings } from "$lib/types";

export class AppState {
  settings = $state<Settings>(defaultSettings());
  view = $state<View>("home");
  ready = $state(false);
  bootError = $state<string | null>(null);
  system = $state<SystemStatus | null>(null);
  appInfo = $state<AppInfo | null>(null);
  tileStatus = $state<TileStatus | null>(null);
  now = $state(new Date());
  toasts = $state<Toast[]>([]);
  welcomeOpen = $state(false);
  searchOpen = $state(false);
  searchMode = $state<"destination" | "city">("destination");
  searchSeed = $state("");
  folderPickerOpen = $state(false);
  folderPickerPurpose = $state<"music" | "maps">("music");
  diagnosticsOpen = $state(false);
  systemLoading = $state(false);
  saving = $state(false);

  private clockTimer: ReturnType<typeof setInterval> | null = null;
  private systemTimer: ReturnType<typeof setInterval> | null = null;
  private saveTimer: ReturnType<typeof setTimeout> | null = null;
  private toastSequence = 0;
  private initialized = false;

  get isLight(): boolean {
    if (this.settings.theme === "light") return true;
    if (this.settings.theme === "dark") return false;
    const hour = this.now.getHours();
    return hour >= 7 && hour < 19;
  }

  get themeClass(): string {
    return this.isLight ? "theme-light" : "theme-dark";
  }

  async init(): Promise<void> {
    if (this.initialized) return;
    this.initialized = true;

    this.clockTimer = setInterval(() => {
      this.now = new Date();
    }, 20_000);

    const [settings, system, appInfo, tiles] = await Promise.all([
      settled(api.getSettings(), "settings"),
      settled(api.getSystemStatus(), "system"),
      settled(api.getAppInfo(), "app-info"),
      settled(api.getTileStatus(), "tiles"),
    ]);

    if (settings.status === "fulfilled") {
      this.settings = settings.value;
      this.welcomeOpen = !this.settings.onboarded;
    } else {
      this.bootError = "No se pudo cargar la configuración. Se usarán los valores por defecto.";
      this.toast(this.bootError, "error", 6000);
    }
    if (system.status === "fulfilled") this.system = system.value;
    if (appInfo.status === "fulfilled") this.appInfo = appInfo.value;
    if (tiles.status === "fulfilled") this.tileStatus = tiles.value;

    this.ready = true;
    this.refreshSystem();
    this.systemTimer = setInterval(() => this.refreshSystem(), 15_000);
  }

  async refreshSystem(): Promise<void> {
    if (this.systemLoading) return;
    this.systemLoading = true;
    try {
      this.system = await api.getSystemStatus();
    } catch {
      // Un fallo puntual de sysfs no debe interrumpir la experiencia.
    } finally {
      this.systemLoading = false;
    }
  }

  setView(view: View): void {
    if (this.view === view) return;
    this.view = view;
    this.searchOpen = false;
  }

  openSearch(mode: "destination" | "city" = "destination", seed = ""): void {
    this.searchMode = mode;
    this.searchSeed = seed;
    this.searchOpen = true;
  }

  closeSearch(): void {
    this.searchOpen = false;
  }

  updateSettings(mutator: (settings: Settings) => void, persist = true): void {
    const next = clone(this.settings);
    mutator(next);
    next.uiScale = Math.min(1.6, Math.max(0.8, next.uiScale));
    this.settings = next;
    if (persist) this.scheduleSave();
  }

  scheduleSave(): void {
    if (this.saveTimer) clearTimeout(this.saveTimer);
    this.saveTimer = setTimeout(() => this.persist(), 450);
  }

  async persist(): Promise<void> {
    if (this.saving) {
      this.scheduleSave();
      return;
    }
    this.saving = true;
    try {
      const saved = await api.saveSettings(this.settings);
      this.settings = saved;
    } catch (error) {
      this.toast(`No se pudieron guardar los ajustes: ${errorText(error)}`, "error");
    } finally {
      this.saving = false;
    }
  }

  async setTheme(theme: Theme): Promise<void> {
    this.updateSettings((settings) => {
      settings.theme = theme;
      const hour = this.now.getHours();
      settings.map.style =
        theme === "light" || (theme === "auto" && hour >= 7 && hour < 19)
          ? "light"
          : "dark";
    });
  }

  async setUiScale(scale: number): Promise<void> {
    try {
      const saved = await api.setUiScale(scale);
      this.settings = saved;
    } catch (error) {
      this.toast(`No se pudo cambiar la escala: ${errorText(error)}`, "error");
    }
  }

  async setFullscreen(enabled: boolean): Promise<void> {
    try {
      const saved = await api.setFullscreen(enabled);
      this.settings = saved;
    } catch (error) {
      this.toast(`No se pudo cambiar la pantalla completa: ${errorText(error)}`, "error");
    }
  }

  async toggleKeepAwake(enabled: boolean): Promise<void> {
    this.updateSettings((settings) => {
      settings.keepAwake = enabled;
    });
  }

  async quit(): Promise<void> {
    await api.quitApp();
  }

  async restart(): Promise<void> {
    await api.restartApp();
  }

  toast(
    message: string,
    kind: Toast["kind"] = "info",
    timeout = 4200,
  ): void {
    const id = ++this.toastSequence;
    this.toasts = [...this.toasts, { id, message, kind, timeout }];
    setTimeout(() => this.dismissToast(id), timeout);
  }

  dismissToast(id: number): void {
    this.toasts = this.toasts.filter((toast) => toast.id !== id);
  }

  completeOnboarding(): void {
    this.updateSettings((settings) => {
      settings.onboarded = true;
    });
    this.welcomeOpen = false;
    this.toast("Configuración inicial completada", "success");
  }

  openFolderPicker(purpose: "music" | "maps" = "music"): void {
    this.folderPickerPurpose = purpose;
    this.folderPickerOpen = true;
  }
}

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

async function settled<T>(
  promise: Promise<T>,
  label: string,
): Promise<PromiseSettledResult<T>> {
  try {
    const value = await Promise.race([
      promise,
      new Promise<never>((_, reject) =>
        setTimeout(() => reject(new Error(`${label} no respondió`)), 5000),
      ),
    ]);
    return { status: "fulfilled", value };
  } catch (reason) {
    console.warn(`[CarOS] ${label}:`, reason);
    return { status: "rejected", reason };
  }
}

function errorText(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error);
}

export const app = new AppState();
