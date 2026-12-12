import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  AssistantReply,
  AssistantStatus,
  BluetoothDevice,
  DirListing,
  GpsState,
  MusicLibrary,
  Place,
  RoutePlan,
  SerialPortInfo,
  Settings,
  SystemStatus,
  TileStatus,
  Weather,
} from "./types";
import {
  mockGetAppInfo,
  mockGetBluetoothDevices,
  mockGetGpsState,
  mockGetLogs,
  mockGetRoute,
  mockGetSettings,
  mockGetSystemStatus,
  mockGetTileStatus,
  mockGetWeather,
  mockListDir,
  mockReverseGeocode,
  mockSaveSettings,
  mockAssistantListen,
  mockAssistantPrepare,
  mockAssistantProcess,
  mockAssistantStatus,
  mockScanMusic,
  mockSearchNearby,
  mockSearchPlaces,
  mockSetGpsConfig,
  mockSetVolume,
} from "./mock";

export const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args);
}

export const api = {
  isTauri,

  getSettings(): Promise<Settings> {
    if (!isTauri) return Promise.resolve(mockGetSettings());
    return call<Settings>("get_settings");
  },

  saveSettings(settings: Settings): Promise<Settings> {
    if (!isTauri) return Promise.resolve(mockSaveSettings(settings));
    return call<Settings>("save_settings", { settings });
  },

  getSystemStatus(): Promise<SystemStatus> {
    if (!isTauri) return Promise.resolve(mockGetSystemStatus());
    return call<SystemStatus>("get_system_status");
  },

  getAppInfo(): Promise<AppInfo> {
    if (!isTauri) return Promise.resolve(mockGetAppInfo());
    return call<AppInfo>("get_app_info");
  },

  getGpsState(): Promise<GpsState> {
    if (!isTauri) return Promise.resolve(mockGetGpsState());
    return call<GpsState>("get_gps_state");
  },

  setGpsConfig(mode: string, port: string | null, baud: number): Promise<GpsState> {
    if (!isTauri) return Promise.resolve(mockSetGpsConfig(mode, port, baud));
    return call<GpsState>("set_gps_config", { mode, port, baud });
  },

  listSerialPorts(): Promise<SerialPortInfo[]> {
    if (!isTauri) {
      return Promise.resolve([
        { name: "/dev/ttyUSB0", kind: "usb", manufacturer: "u-blox AG" },
        { name: "/dev/ttyACM0", kind: "usb", manufacturer: "Garmin" },
      ]);
    }
    return call<SerialPortInfo[]>("list_serial_ports");
  },

  searchNearby(category: string, lat: number, lon: number): Promise<Place[]> {
    if (!isTauri) return mockSearchNearby(category, lat, lon);
    return call<Place[]>("search_nearby", { category, lat, lon });
  },

  searchPlaces(query: string, lat?: number, lon?: number): Promise<Place[]> {
    if (!isTauri) return mockSearchPlaces(query);
    return call<Place[]>("search_places", { query, lat, lon });
  },

  reverseGeocode(lat: number, lon: number): Promise<Place | null> {
    if (!isTauri) return mockReverseGeocode(lat, lon);
    return call<Place | null>("reverse_geocode", { lat, lon });
  },

  getRoute(
    fromLat: number,
    fromLon: number,
    toLat: number,
    toLon: number,
  ): Promise<RoutePlan> {
    if (!isTauri) return mockGetRoute(fromLat, fromLon, toLat, toLon);
    return call<RoutePlan>("get_route", { fromLat, fromLon, toLat, toLon });
  },

  getWeather(lat: number, lon: number, name?: string): Promise<Weather> {
    if (!isTauri) return mockGetWeather(lat, lon, name);
    return call<Weather>("get_weather", { lat, lon, name });
  },

  assistantStatus(): Promise<AssistantStatus> {
    if (!isTauri) return Promise.resolve(mockAssistantStatus());
    return call<AssistantStatus>("assistant_status");
  },

  assistantPrepare(): Promise<AssistantStatus> {
    if (!isTauri) return mockAssistantPrepare();
    return call<AssistantStatus>("assistant_prepare");
  },

  assistantListen(seconds?: number): Promise<string> {
    if (!isTauri) return mockAssistantListen();
    return call<string>("assistant_listen", { seconds });
  },

  assistantProcess(transcript: string, context?: string): Promise<AssistantReply> {
    if (!isTauri) return mockAssistantProcess(transcript);
    return call<AssistantReply>("assistant_process", { transcript, context });
  },

  scanMusic(dirs?: string[]): Promise<MusicLibrary> {
    if (!isTauri) return mockScanMusic();
    return call<MusicLibrary>("scan_music", { dirs });
  },

  openMusicFolder(path: string): Promise<void> {
    if (!isTauri) return Promise.resolve();
    return call<void>("open_music_folder", { path });
  },

  getMediaBaseUrl(): Promise<string | null> {
    if (!isTauri) return Promise.resolve(null);
    return call<string | null>("get_media_base_url");
  },

  getTileStatus(): Promise<TileStatus> {
    if (!isTauri) return Promise.resolve(mockGetTileStatus());
    return call<TileStatus>("get_tile_status");
  },

  openMapsFolder(): Promise<void> {
    if (!isTauri) return Promise.resolve();
    return call<void>("open_maps_folder");
  },

  getBluetoothDevices(): Promise<BluetoothDevice[]> {
    if (!isTauri) return mockGetBluetoothDevices();
    return call<BluetoothDevice[]>("get_bluetooth_devices");
  },

  listDir(path?: string | null): Promise<DirListing> {
    if (!isTauri) return Promise.resolve(mockListDir(path));
    return call<DirListing>("list_dir", { path });
  },

  homeDirectory(): Promise<string> {
    if (!isTauri) return Promise.resolve("/home/demo");
    return call<string>("home_directory");
  },

  setSystemVolume(percent: number): Promise<void> {
    if (!isTauri) {
      mockSetVolume(percent);
      return Promise.resolve();
    }
    return call<void>("set_system_volume", { percent });
  },

  openSystemSettings(panel?: string): Promise<void> {
    if (!isTauri) return Promise.resolve();
    return call<void>("open_system_settings", { panel });
  },

  openExternal(url: string): Promise<void> {
    if (!isTauri) {
      if (url.startsWith("http")) window.open(url, "_blank", "noopener");
      return Promise.resolve();
    }
    return call<void>("open_external", { url });
  },

  setUiScale(scale: number): Promise<Settings> {
    if (!isTauri) {
      const settings = mockGetSettings();
      settings.uiScale = scale;
      return Promise.resolve(mockSaveSettings(settings));
    }
    return call<Settings>("set_ui_scale", { scale });
  },

  setFullscreen(enabled: boolean): Promise<Settings> {
    if (!isTauri) {
      const settings = mockGetSettings();
      settings.fullscreen = enabled;
      return Promise.resolve(mockSaveSettings(settings));
    }
    return call<Settings>("set_fullscreen", { enabled });
  },

  quitApp(): Promise<void> {
    if (!isTauri) return Promise.resolve();
    return call<void>("quit_app");
  },

  restartApp(): Promise<void> {
    if (!isTauri) {
      window.location.reload();
      return Promise.resolve();
    }
    return call<void>("restart_app");
  },

  getLogs(lines = 250): Promise<string> {
    if (!isTauri) return Promise.resolve(mockGetLogs());
    return call<string>("get_logs", { lines });
  },
};

export function assetUrl(path: string | null | undefined): string | null {
  if (!path) return null;
  if (!isTauri) return null;
  try {
    return convertFileSrc(path);
  } catch {
    return null;
  }
}

export async function detectHomeMusicDir(): Promise<string | null> {
  try {
    const listing = await api.listDir(null);
    const match = listing.entries.find((entry) =>
      ["música", "musica", "music"].includes(entry.name.toLowerCase()),
    );
    return match?.path ?? null;
  } catch {
    return null;
  }
}
