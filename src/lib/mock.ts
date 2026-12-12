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
  RouteStep,
  Settings,
  SystemStatus,
  TileStatus,
  Track,
  Weather,
} from "./types";
import { defaultSettings } from "./types";

const HOME: Place = {
  id: "home",
  name: "Casa",
  label: "Sukhumvit Soi 11, Bangkok",
  lat: 13.7303,
  lon: 100.521,
  category: "casa",
};

const WORK: Place = {
  id: "work",
  name: "Trabajo",
  label: "Siam Paragon, Bangkok",
  lat: 13.7466,
  lon: 100.5347,
  category: "trabajo",
};

const PLACES: Place[] = [
  {
    id: "siam",
    name: "Siam Paragon",
    label: "991 Rama I Rd, Pathum Wan, Bangkok",
    lat: 13.7466,
    lon: 100.5347,
    category: "centro comercial",
  },
  {
    id: "airport",
    name: "Aeropuerto Suvarnabhumi",
    label: "Bang Phli, Samut Prakan, Bangkok",
    lat: 13.69,
    lon: 100.7501,
    category: "aeropuerto",
  },
  {
    id: "chatuchak",
    name: "Mercado de Chatuchak",
    label: "Kamphaeng Phet 2 Rd, Bangkok",
    lat: 13.7999,
    lon: 100.55,
    category: "mercado",
  },
  {
    id: "wat-arun",
    name: "Wat Arun",
    label: "158 Thanon Wang Doem, Bangkok Yai",
    lat: 13.7437,
    lon: 100.489,
    category: "templo",
  },
  {
    id: "khao-san",
    name: "Khao San Road",
    label: "Khao San Rd, Phra Nakhon, Bangkok",
    lat: 13.759,
    lon: 100.497,
    category: "calle",
  },
  {
    id: "central-world",
    name: "Central World",
    label: "999/9 Rama I Rd, Pathum Wan, Bangkok",
    lat: 13.7469,
    lon: 100.539,
    category: "centro comercial",
  },
  {
    id: "lumphini",
    name: "Parque Lumphini",
    label: "Rama IV Rd, Pathum Wan, Bangkok",
    lat: 13.7317,
    lon: 100.5418,
    category: "parque",
  },
  {
    id: "bangkok-hospital",
    name: "Hospital Bumrungrad",
    label: "33 Sukhumvit 3, Watthana, Bangkok",
    lat: 13.7455,
    lon: 100.552,
    category: "hospital",
  },
];

let mockSettings: Settings = {
  ...defaultSettings(),
  onboarded: true,
  fullscreen: false,
  music: { dirs: ["/home/demo/Música"], volume: 0.7 },
  places: { home: HOME, work: WORK },
  recent: [PLACES[0], PLACES[3], PLACES[1]],
  favorites: [HOME, WORK, PLACES[2]],
  weather: { mode: "fixed", lat: 13.7563, lon: 100.5018, name: "Bangkok" },
};

export function mockGetSettings(): Settings {
  return structuredClone(mockSettings);
}

export function mockSaveSettings(settings: Settings): Settings {
  mockSettings = structuredClone(settings);
  return structuredClone(mockSettings);
}

export function mockGetGpsState(): GpsState {
  if (mockSettings.gps.mode === "off") {
    return {
      status: "disabled",
      fix: null,
      error: null,
      port: null,
      source: "serial",
      updatedAt: Date.now(),
    };
  }
  const now = Date.now();
  const angle = (now / 1000) * 0.018;
  const lat = 13.7466 + Math.sin(angle) * 0.0028;
  const lon = 100.5347 + Math.cos(angle) * 0.0032;
  return {
    status: "ok",
    fix: {
      lat,
      lon,
      speedKmh: 34 + Math.sin(now / 4000) * 6,
      heading: (angle * 180) / Math.PI + 90,
      altitudeM: 4,
      accuracyM: 6,
      satellites: 11,
      hdop: 0.8,
      valid: true,
      updatedAt: now,
    },
    error: null,
    port: "/dev/ttyUSB0",
    source: "demo",
    updatedAt: now,
  };
}

export function mockSetGpsConfig(mode: string, port: string | null, baud: number): GpsState {
  mockSettings.gps = { mode: mode as Settings["gps"]["mode"], port, baud };
  return mockGetGpsState();
}

export async function mockSearchPlaces(query: string): Promise<Place[]> {
  await delay(280);
  const normalized = query.toLowerCase().trim();
  if (normalized.length < 2) return [];
  const results = PLACES.filter(
    (place) =>
      place.name.toLowerCase().includes(normalized) ||
      place.label.toLowerCase().includes(normalized) ||
      place.category.toLowerCase().includes(normalized),
  );
  if (results.length === 0) {
    return [
      {
        id: `mock-${normalized}`,
        name: query.trim(),
        label: "Resultado de demostración, Bangkok",
        lat: 13.7466 + (Math.random() - 0.5) * 0.02,
        lon: 100.5347 + (Math.random() - 0.5) * 0.02,
        category: "lugar",
      },
    ];
  }
  return results;
}

export async function mockReverseGeocode(lat: number, lon: number): Promise<Place | null> {
  await delay(150);
  return {
    id: `reverse-${lat}-${lon}`,
    name: "Bangkok",
    label: "Krung Thep Maha Nakhon, Tailandia",
    lat,
    lon,
    category: "ciudad",
  };
}

export async function mockGetRoute(
  fromLat: number,
  fromLon: number,
  toLat: number,
  toLon: number,
): Promise<RoutePlan> {
  await delay(500);
  const points: [number, number][] = [];
  const segments = 32;
  const dLon = toLon - fromLon;
  const dLat = toLat - fromLat;
  for (let i = 0; i <= segments; i += 1) {
    const t = i / segments;
    const curve = Math.sin(t * Math.PI) * 0.0035;
    points.push([fromLon + dLon * t - dLat * curve, fromLat + dLat * t + dLon * curve]);
  }

  const distanceM = polylineLength(points);
  const durationS = distanceM / 13.5;
  const fractions = [0, 0.24, 0.52, 0.76, 0.92, 1];
  const names = ["Sukhumvit Rd", "Rama I Rd", "Ratchadamri Rd", "Phloen Chit Rd", "Destino"];
  const maneuvers = ["depart", "turn-left", "turn-right", "straight", "turn-right", "arrive"];
  const instructions = [
    "Sal hacia Sukhumvit Rd",
    "Gira a la izquierda por Rama I Rd",
    "Gira a la derecha por Ratchadamri Rd",
    "Continúa por Phloen Chit Rd",
    "Gira a la derecha hacia el destino",
    "Llegaste a tu destino",
  ];
  const steps: RouteStep[] = fractions.slice(0, -1).map((fraction, index) => {
    const next = fractions[index + 1];
    const start = Math.floor(fraction * segments);
    const end = Math.max(start + 1, Math.floor(next * segments));
    return {
      distanceM: distanceM * (next - fraction),
      durationS: durationS * (next - fraction),
      instruction: instructions[index],
      name: names[index],
      maneuver: maneuvers[index],
      geometry: points.slice(start, end + 1),
    };
  });

  const lons = points.map((point) => point[0]);
  const lats = points.map((point) => point[1]);
  return {
    distanceM,
    durationS,
    geometry: points,
    steps,
    bbox: [Math.min(...lons), Math.min(...lats), Math.max(...lons), Math.max(...lats)],
    source: "OSRM (demo)",
  };
}

export async function mockGetWeather(lat: number, lon: number, name?: string): Promise<Weather> {
  await delay(260);
  const now = new Date();
  const codes = [1, 2, 3, 61, 80, 2, 1];
  const hourly = Array.from({ length: 24 }, (_, index) => {
    const time = new Date(now.getTime() + index * 3600_000);
    return {
      time: time.toISOString().slice(0, 16),
      tempC: 30 + Math.sin((index / 24) * Math.PI * 2 - 1.2) * 3.2,
      code: codes[index % codes.length],
      precipProb: index > 8 && index < 16 ? 35 : 12,
    };
  });
  const daily = Array.from({ length: 7 }, (_, index) => {
    const date = new Date(now.getTime() + index * 86_400_000);
    return {
      date: date.toISOString().slice(0, 10),
      minC: 25 + (index % 2),
      maxC: 32 + (index % 3),
      code: codes[index % codes.length],
      precipProb: 20 + index * 6,
      sunrise: `${date.toISOString().slice(0, 10)}T06:12`,
      sunset: `${date.toISOString().slice(0, 10)}T18:03`,
      uv: 8.4,
    };
  });
  return {
    current: {
      time: now.toISOString().slice(0, 16),
      tempC: 31,
      feelsC: 35,
      code: 2,
      isDay: now.getHours() >= 6 && now.getHours() < 18,
      windKmh: 9,
      windDir: 210,
      humidity: 68,
      precipMm: 0,
    },
    hourly,
    daily,
    timezone: "Asia/Bangkok",
    lat,
    lon,
    name: name ?? mockSettings.weather.name ?? "Bangkok",
    updatedAt: Date.now(),
    stale: false,
  };
}

let mockSystemStatus: SystemStatus | null = null;

export function mockGetSystemStatus(): SystemStatus {
  mockSystemStatus = {
    batteryPercent: 78,
    batteryState: "Discharging",
    onAc: false,
    networkOnline: true,
    networkIface: "wlan0",
    wifiSsid: "Casa-5G",
    bluetoothAvailable: true,
    bluetoothPowered: true,
    volumePercent: 64,
    volumeMuted: false,
    memoryTotalMb: 7874,
    memoryUsedMb: 2912,
    storageFreeGb: 38.4,
    cpuModel: "Intel(R) Pentium(R) Gold 6500Y CPU @ 1.10GHz",
    cpuTempC: 42.5,
    uptimeS: 6720,
    hostname: "surface-go3",
    kernel: "6.8.0-surface",
  };
  return structuredClone(mockSystemStatus);
}

export async function mockGetBluetoothDevices(): Promise<BluetoothDevice[]> {
  await delay(220);
  return [
    { mac: "AC:12:34:56:78:90", name: "Pixel de Jaime", connected: true, paired: true },
    { mac: "11:22:33:44:55:66", name: "Auriculares Sony WH-1000XM4", connected: false, paired: true },
  ];
}

const TRACK_DATA: Array<[string, string, string, number]> = [
  ["Midnight City", "M83", "Hurry Up, We're Dreaming", 243],
  ["Sonnentanz", "Klangkarussell", "Netzwerk", 338],
  ["Blinding Lights", "The Weeknd", "After Hours", 200],
  ["Svefn-g-englar", "Sigur Rós", "Ágætis byrjun", 594],
  ["Weightless", "Marconi Union", "Weightless", 485],
  ["Nightcall", "Kavinsky", "OutRun", 258],
  ["Teardrop", "Massive Attack", "Mezzanine", 330],
  ["Breathe", "Télépopmusik", "Genetic World", 292],
  ["Porcelain", "Moby", "Play", 241],
  ["Intro", "The xx", "xx", 128],
  ["Roads", "Portishead", "Dummy", 305],
  ["An Ending (Ascent)", "Brian Eno", "Apollo", 265],
  ["A Walk", "Tycho", "Dive", 309],
  ["Fade Into You", "Mazzy Star", "So Tonight That I Might See", 295],
];

export async function mockScanMusic(): Promise<MusicLibrary> {
  await delay(650);
  const tracks: Track[] = TRACK_DATA.map(([title, artist, album, duration], index) => ({
    id: `track-${index}`,
    path: `/home/demo/Música/${String(index + 1).padStart(2, "0")} ${title}.mp3`,
    title,
    artist,
    album,
    genre: "Electrónica",
    year: 2012,
    trackNumber: index + 1,
    duration,
    coverPath: null,
    fileName: `${String(index + 1).padStart(2, "0")} ${title}.mp3`,
  }));
  return {
    tracks,
    dirs: mockSettings.music.dirs,
    errors: [],
    scannedAt: Date.now(),
  };
}

export function mockGetTileStatus(): TileStatus {
  return {
    running: false,
    url: null,
    mbtilesFound: false,
    file: null,
    tileCount: 0,
    format: "",
    name: "",
    minzoom: null,
    maxzoom: null,
    error: null,
  };
}

export function mockListDir(path?: string | null): DirListing {
  const base = path && path !== "/" ? path : "/home/demo";
  const entries =
    base === "/home/demo"
      ? ["Música", "Descargas", "Documentos", "Imágenes", "Vídeos", "Escritorio"].map((name) => ({
          name,
          path: `${base}/${name}`,
        }))
      : ["Viajes", "Música", "Fotos"].map((name) => ({ name, path: `${base}/${name}` }));
  return {
    path: base,
    parent: base === "/home/demo" ? "/home" : "/home/demo",
    entries,
  };
}

export function mockGetAppInfo(): AppInfo {
  return {
    version: "0.2.0",
    platform: "linux",
    arch: "x86_64",
    hostname: "surface-go3",
    cpuModel: "Intel(R) Pentium(R) Gold 6500Y CPU @ 1.10GHz",
    totalRamMb: 7874,
    kernel: "6.8.0-surface",
    debug: true,
  };
}

export function mockGetLogs(): string {
  return [
    "[INFO] CarOS iniciado (modo demostración)",
    "[INFO] Configuración cargada: /home/demo/.config/caros/settings.json",
    "[INFO] Mapas offline: no hay archivos .mbtiles en la carpeta de mapas",
    "[INFO] GPS: usando posición simulada de Bangkok",
    "[INFO] CarOS listo",
  ].join("\n");
}

export function mockSetVolume(percent: number): void {
  if (!mockSystemStatus) mockGetSystemStatus();
  if (mockSystemStatus) mockSystemStatus.volumePercent = Math.max(0, Math.min(100, percent));
}

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function polylineLength(points: [number, number][]): number {
  let total = 0;
  for (let index = 1; index < points.length; index += 1) {
    total += haversine(points[index - 1], points[index]);
  }
  return total;
}

function haversine(a: [number, number], b: [number, number]): number {
  const radius = 6_371_000;
  const lat1 = (a[1] * Math.PI) / 180;
  const lat2 = (b[1] * Math.PI) / 180;
  const dLat = lat2 - lat1;
  const dLon = ((b[0] - a[0]) * Math.PI) / 180;
  const h = Math.sin(dLat / 2) ** 2 + Math.cos(lat1) * Math.cos(lat2) * Math.sin(dLon / 2) ** 2;
  return 2 * radius * Math.asin(Math.sqrt(h));
}

// --- Asistente (modo navegador) ---

export function mockAssistantStatus(): AssistantStatus {
  return {
    enabled: true,
    ready: true,
    libraryReady: true,
    modelReady: true,
    modelSizeMb: 46.8,
    listenSeconds: mockSettings.assistant.listenSeconds,
    cloudEnabled: mockSettings.assistant.cloudEnabled,
    engine: "Vosk español (demo)",
  };
}

export async function mockAssistantPrepare(): Promise<AssistantStatus> {
  await delay(500);
  return mockAssistantStatus();
}

export async function mockAssistantListen(): Promise<string> {
  await delay(900);
  return "muéstrame la gasolinera más cercana";
}

export async function mockAssistantProcess(
  transcript: string,
): Promise<AssistantReply> {
  await delay(250);
  const normalized = transcript.toLowerCase();
  const base = {
    transcript,
    query: null as string | null,
    category: null as string | null,
    autoRoute: false,
    source: "local",
    places: [] as Place[],
  };
  if (normalized.includes("gasolinera")) {
    return {
      ...base,
      intent: "show_places",
      action: "show_places",
      category: "fuel",
      autoRoute: normalized.includes("navega") || normalized.includes("llévame"),
      speech: "Estas son las gasolineras más cercanas.",
    };
  }
  if (normalized.includes("atraccion") || normalized.includes("atracción")) {
    return {
      ...base,
      intent: "show_places",
      action: "show_places",
      category: "attraction",
      speech: "Estas son las atracciones más cercanas.",
    };
  }
  if (normalized.includes("navega a ")) {
    const query = transcript.slice(normalized.indexOf("navega a ") + 9).trim();
    return {
      ...base,
      intent: "navigate",
      action: "navigate",
      query,
      autoRoute: true,
      speech: `Calculando la ruta a ${query}.`,
    };
  }
  if (normalized.includes("pon musica") || normalized.includes("pon música")) {
    return {
      ...base,
      intent: "media_play",
      action: "media_play",
      speech: "Reproduciendo música.",
    };
  }
  if (normalized.includes("tiempo") || normalized.includes("clima")) {
    return {
      ...base,
      intent: "weather",
      action: "weather",
      speech: "Abriendo el clima.",
    };
  }
  return {
    ...base,
    intent: "answer",
    action: "answer",
    speech: "Puedo buscar gasolineras, atracciones, navegar o controlar la música.",
  };
}

export async function mockSearchNearby(
  category: string,
  lat: number,
  lon: number,
): Promise<Place[]> {
  await delay(600);
  return PLACES.slice(0, 4).map((place) => ({
    ...place,
    category,
    distanceM: haversine([lon, lat], [place.lon, place.lat]),
  }));
}
