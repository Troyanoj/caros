export type View = "home" | "map" | "media" | "phone" | "weather" | "trip" | "settings";
export type Theme = "auto" | "dark" | "light";
export type GpsMode = "auto" | "off";
export type MapStyle = "dark" | "light";

export interface Place {
  id: string;
  name: string;
  label: string;
  lat: number;
  lon: number;
  category: string;
  distanceM?: number;
}

export interface SavedPlaces {
  home: Place | null;
  work: Place | null;
}

export interface GpsSettings {
  mode: GpsMode;
  port: string | null;
  baud: number;
}

export interface MapSettings {
  style: MapStyle;
  preferOffline: boolean;
}

export interface RoutingSettings {
  server: string;
  profile: "driving" | "cycling" | "foot";
}

export interface WeatherSettings {
  mode: "fixed" | "gps";
  lat: number;
  lon: number;
  name: string;
}

export interface MusicSettings {
  dirs: string[];
  volume: number;
}

export interface AssistantSettings {
  enabled: boolean;
  listenSeconds: number;
  cloudEnabled: boolean;
  cloudBaseUrl: string;
  cloudModel: string;
  cloudApiKey: string;
}

export interface AssistantStatus {
  enabled: boolean;
  ready: boolean;
  libraryReady: boolean;
  modelReady: boolean;
  modelSizeMb: number;
  listenSeconds: number;
  cloudEnabled: boolean;
  engine: string;
}

export interface AssistantReply {
  transcript: string;
  intent: string;
  action: string;
  query: string | null;
  category: string | null;
  autoRoute: boolean;
  speech: string;
  source: "local" | "cloud" | string;
  places: Place[];
}

export interface Settings {
  version: number;
  onboarded: boolean;
  theme: Theme;
  uiScale: number;
  fullscreen: boolean;
  keepAwake: boolean;
  voiceGuidance: boolean;
  clock24h: boolean;
  units: "metric" | "imperial";
  gps: GpsSettings;
  map: MapSettings;
  routing: RoutingSettings;
  weather: WeatherSettings;
  music: MusicSettings;
  assistant: AssistantSettings;
  places: SavedPlaces;
  recent: Place[];
  favorites: Place[];
}

export interface GpsFix {
  lat: number;
  lon: number;
  speedKmh: number;
  heading: number;
  altitudeM: number | null;
  accuracyM: number | null;
  satellites: number | null;
  hdop: number | null;
  valid: boolean;
  updatedAt: number;
}

export interface GpsState {
  status: "disabled" | "no_device" | "searching" | "ok" | "error" | "demo" | string;
  fix: GpsFix | null;
  error: string | null;
  port: string | null;
  source: string;
  updatedAt: number;
}

export interface SystemStatus {
  batteryPercent: number | null;
  batteryState: string;
  onAc: boolean;
  networkOnline: boolean;
  networkIface: string | null;
  wifiSsid: string | null;
  bluetoothAvailable: boolean;
  bluetoothPowered: boolean;
  volumePercent: number | null;
  volumeMuted: boolean;
  memoryTotalMb: number;
  memoryUsedMb: number;
  storageFreeGb: number;
  cpuModel: string;
  cpuTempC: number | null;
  uptimeS: number;
  hostname: string;
  kernel: string;
}

export interface BluetoothDevice {
  mac: string;
  name: string;
  connected: boolean;
  paired: boolean;
}

export interface AppInfo {
  version: string;
  platform: string;
  arch: string;
  hostname: string;
  cpuModel: string;
  totalRamMb: number;
  kernel: string;
  debug: boolean;
}

export interface RouteStep {
  distanceM: number;
  durationS: number;
  instruction: string;
  name: string;
  maneuver: string;
  geometry: [number, number][];
}

export interface RoutePlan {
  distanceM: number;
  durationS: number;
  geometry: [number, number][];
  steps: RouteStep[];
  bbox: [number, number, number, number];
  source: string;
}

export interface WeatherCurrent {
  time: string;
  tempC: number;
  feelsC: number;
  code: number;
  isDay: boolean;
  windKmh: number;
  windDir: number;
  humidity: number;
  precipMm: number;
}

export interface WeatherHour {
  time: string;
  tempC: number;
  code: number;
  precipProb: number;
}

export interface WeatherDay {
  date: string;
  minC: number;
  maxC: number;
  code: number;
  precipProb: number;
  sunrise: string;
  sunset: string;
  uv: number;
}

export interface Weather {
  current: WeatherCurrent;
  hourly: WeatherHour[];
  daily: WeatherDay[];
  timezone: string;
  lat: number;
  lon: number;
  name: string;
  updatedAt: number;
  stale: boolean;
}

export interface Track {
  id: string;
  path: string;
  title: string;
  artist: string;
  album: string;
  genre: string | null;
  year: number | null;
  trackNumber: number | null;
  duration: number;
  coverPath: string | null;
  fileName: string;
}

export interface MusicLibrary {
  tracks: Track[];
  dirs: string[];
  errors: string[];
  scannedAt: number;
}

export interface TileStatus {
  running: boolean;
  url: string | null;
  mbtilesFound: boolean;
  file: string | null;
  tileCount: number;
  format: string;
  name: string;
  minzoom: number | null;
  maxzoom: number | null;
  error: string | null;
}

export interface DirEntryInfo {
  name: string;
  path: string;
}

export interface DirListing {
  path: string;
  parent: string | null;
  entries: DirEntryInfo[];
}

export interface SerialPortInfo {
  name: string;
  kind: string;
  manufacturer: string | null;
}

export interface Toast {
  id: number;
  message: string;
  kind: "info" | "success" | "warning" | "error";
  timeout: number;
}

export interface TripState {
  distanceM: number;
  movingS: number;
  maxKmh: number;
  avgKmh: number;
  startedAt: number;
}

export const defaultSettings = (): Settings => ({
  version: 1,
  onboarded: false,
  theme: "auto",
  uiScale: 1,
  fullscreen: true,
  keepAwake: true,
  voiceGuidance: true,
  clock24h: true,
  units: "metric",
  gps: { mode: "auto", port: null, baud: 9600 },
  map: { style: "dark", preferOffline: true },
  routing: { server: "https://router.project-osrm.org", profile: "driving" },
  weather: { mode: "fixed", lat: 13.7563, lon: 100.5018, name: "Bangkok" },
  music: { dirs: [], volume: 0.7 },
  assistant: {
    enabled: true,
    listenSeconds: 6,
    cloudEnabled: false,
    cloudBaseUrl: "https://api.openai.com/v1",
    cloudModel: "gpt-4o-mini",
    cloudApiKey: "",
  },
  places: { home: null, work: null },
  recent: [],
  favorites: [],
});
