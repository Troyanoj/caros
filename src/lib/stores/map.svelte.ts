import type {
  GeoJSONSource,
  Map as MapLibreMap,
  Marker,
  StyleSpecification,
} from "maplibre-gl";
import type { MapStyle, Place, RoutePlan } from "$lib/types";

const STYLE_URLS: Record<MapStyle, string> = {
  dark: "https://tiles.openfreemap.org/styles/dark",
  light: "https://tiles.openfreemap.org/styles/positron",
};

function buildRasterStyle(style: MapStyle, offlineUrl: string): StyleSpecification {
  const dark = style !== "light";
  return {
    version: 8,
    name: "CarOS offline",
    sources: {
      base: {
        type: "raster",
        tiles: [`${offlineUrl}/tiles/{z}/{x}/{y}`],
        tileSize: 256,
        minzoom: 0,
        maxzoom: 19,
        attribution: "Mapa offline · © OpenStreetMap contributors",
      },
    },
    layers: [
      {
        id: "background",
        type: "background",
        paint: { "background-color": dark ? "#05070c" : "#e7edf6" },
      },
      {
        id: "base",
        type: "raster",
        source: "base",
        paint: {
          "raster-fade-duration": 0,
          "raster-resampling": "linear",
        },
      },
    ],
  };
}

function buildVectorStyle(style: MapStyle, offlineUrl: string): StyleSpecification {
  const dark = style !== "light";
  const background = dark ? "#0a0f17" : "#eef3f8";
  const land = dark ? "#111923" : "#e5edf3";
  const water = dark ? "#123246" : "#b9d9ea";
  const waterLine = dark ? "#1b4a62" : "#8fc3dc";
  const building = dark ? "#1a2432" : "#d7e0e9";
  const minor = dark ? "#445163" : "#c4cfdb";
  const major = dark ? "#6d7f94" : "#ffffff";
  const casing = dark ? "#080d14" : "#b7c4d2";
  const label = dark ? "#ced9e7" : "#17293c";
  const halo = dark ? "#0a0f17" : "#ffffff";
  const gray = dark ? "#26313f" : "#d6dfe7";

  const majorFilter = [
    "match",
    ["get", "class"],
    ["motorway", "trunk", "primary", "secondary", "tertiary"],
    true,
    false,
  ];
  const minorFilter = [
    "match",
    ["get", "class"],
    ["minor", "service", "track", "path", "residential"],
    true,
    false,
  ];

  return {
    version: 8,
    name: "CarOS offline vector",
    glyphs: `${offlineUrl}/glyphs/{fontstack}/{range}.pbf`,
    sources: {
      openmaptiles: {
        type: "vector",
        tiles: [`${offlineUrl}/tiles/{z}/{x}/{y}`],
        minzoom: 4,
        maxzoom: 14,
        attribution: "© OpenStreetMap contributors · MBTiles local",
      },
    },
    layers: [
      {
        id: "background",
        type: "background",
        paint: { "background-color": background },
      },
      {
        id: "landuse",
        type: "fill",
        source: "openmaptiles",
        "source-layer": "landuse",
        paint: {
          "fill-color": [
            "match",
            ["get", "class"],
            "park",
            dark ? "#153528" : "#c9e7d5",
            "forest",
            dark ? "#123126" : "#c4dfd0",
            "grass",
            dark ? "#17382a" : "#d2ead7",
            "cemetery",
            dark ? "#26313a" : "#d9e1e5",
            "residential",
            dark ? "#0f1620" : "#edf2f6",
            "commercial",
            dark ? "#141b26" : "#eef1f5",
            "industrial",
            dark ? "#151a22" : "#e6eaee",
            "school",
            dark ? "#1a2430" : "#e7eef3",
            "hospital",
            dark ? "#1a2230" : "#e8edf2",
            "pitch",
            dark ? "#17352a" : "#d6ecdc",
            land,
          ],
          "fill-opacity": 0.8,
        },
      },
      {
        id: "water",
        type: "fill",
        source: "openmaptiles",
        "source-layer": "water",
        paint: { "fill-color": water },
      },
      {
        id: "waterway",
        type: "line",
        source: "openmaptiles",
        "source-layer": "waterway",
        minzoom: 6,
        paint: {
          "line-color": waterLine,
          "line-width": ["interpolate", ["linear"], ["zoom"], 6, 0.5, 14, 3],
        },
      },
      {
        id: "building",
        type: "fill",
        source: "openmaptiles",
        "source-layer": "building",
        minzoom: 13,
        paint: {
          "fill-color": building,
          "fill-opacity": dark ? 0.45 : 0.65,
        },
      },
      {
        id: "road-casing-major",
        type: "line",
        source: "openmaptiles",
        "source-layer": "transportation",
        minzoom: 5,
        filter: majorFilter,
        layout: { "line-cap": "round", "line-join": "round" },
        paint: {
          "line-color": casing,
          "line-width": ["interpolate", ["linear"], ["zoom"], 5, 3, 10, 7, 14, 13],
          "line-opacity": 0.9,
        },
      },
      {
        id: "road-major",
        type: "line",
        source: "openmaptiles",
        "source-layer": "transportation",
        minzoom: 5,
        filter: majorFilter,
        layout: { "line-cap": "round", "line-join": "round" },
        paint: {
          "line-color": [
            "match",
            ["get", "class"],
            "motorway",
            dark ? "#b9824f" : "#f0b35c",
            "trunk",
            dark ? "#a77950" : "#f3c274",
            "primary",
            dark ? "#8d98a8" : "#ffffff",
            "secondary",
            dark ? "#7b8798" : "#f7fafc",
            dark ? "#667487" : "#eef3f7",
          ],
          "line-width": ["interpolate", ["linear"], ["zoom"], 5, 1.5, 10, 4, 14, 9],
        },
      },
      {
        id: "road-casing-minor",
        type: "line",
        source: "openmaptiles",
        "source-layer": "transportation",
        minzoom: 9,
        filter: minorFilter,
        layout: { "line-cap": "round", "line-join": "round" },
        paint: {
          "line-color": casing,
          "line-width": ["interpolate", ["linear"], ["zoom"], 9, 1.5, 14, 5],
          "line-opacity": 0.75,
        },
      },
      {
        id: "road-minor",
        type: "line",
        source: "openmaptiles",
        "source-layer": "transportation",
        minzoom: 9,
        filter: minorFilter,
        layout: { "line-cap": "round", "line-join": "round" },
        paint: {
          "line-color": minor,
          "line-width": ["interpolate", ["linear"], ["zoom"], 9, 0.8, 14, 3],
        },
      },
      {
        id: "road-label",
        type: "symbol",
        source: "openmaptiles",
        "source-layer": "transportation_name",
        minzoom: 10,
        layout: {
          "symbol-placement": "line",
          "text-field": ["coalesce", ["get", "name"], ["get", "ref"]],
          "text-font": ["Noto Sans Regular"],
          "text-size": ["interpolate", ["linear"], ["zoom"], 10, 9, 14, 12],
          "text-rotation-alignment": "map",
          "text-padding": 2,
        },
        paint: {
          "text-color": label,
          "text-halo-color": halo,
          "text-halo-width": 1.2,
        },
      },
      {
        id: "place-label",
        type: "symbol",
        source: "openmaptiles",
        "source-layer": "place",
        minzoom: 4,
        layout: {
          "text-field": ["coalesce", ["get", "name"], ["get", "name:latin"]],
          "text-font": ["Noto Sans Regular"],
          "text-size": [
            "interpolate",
            ["linear"],
            ["zoom"],
            4,
            12,
            10,
            15,
            14,
            19,
          ],
          "text-max-width": 8,
          "text-anchor": "bottom",
          "text-padding": 4,
        },
        paint: {
          "text-color": label,
          "text-halo-color": halo,
          "text-halo-width": 1.5,
        },
      },
      {
        id: "poi-label",
        type: "symbol",
        source: "openmaptiles",
        "source-layer": "poi",
        minzoom: 13,
        layout: {
          "text-field": ["get", "name"],
          "text-font": ["Noto Sans Regular"],
          "text-size": 11,
          "text-max-width": 7,
          "text-offset": [0, 0.4],
          "text-anchor": "top",
          "text-padding": 3,
        },
        paint: {
          "text-color": label,
          "text-halo-color": halo,
          "text-halo-width": 1.2,
        },
      },
      {
        id: "country-label",
        type: "symbol",
        source: "openmaptiles",
        "source-layer": "place",
        filter: ["==", ["get", "class"], "country"],
        minzoom: 4,
        maxzoom: 8,
        layout: {
          "text-field": ["get", "name"],
          "text-font": ["Noto Sans Regular"],
          "text-size": 16,
          "text-transform": "uppercase",
          "text-letter-spacing": 0.12,
        },
        paint: {
          "text-color": label,
          "text-opacity": 0.65,
          "text-halo-color": halo,
          "text-halo-width": 1,
        },
      },
    ],
  } as unknown as StyleSpecification;
}

export class MapController {
  ready = $state(false);
  error = $state<string | null>(null);
  following = $state(true);
  active = $state(true);
  navigationMode = $state(false);
  pitchMode = $state<"auto" | "flat" | "tilt">("auto");
  styleName = $state<MapStyle>("dark");
  offline = $state(false);

  map: MapLibreMap | null = null;
  onPick: ((lat: number, lon: number) => void) | null = null;
  private maplibre: typeof import("maplibre-gl") | null = null;
  private carMarker: Marker | null = null;
  private carElement: HTMLDivElement | null = null;
  private destinationMarker: Marker | null = null;
  private pickedMarker: Marker | null = null;
  private suppressPick = false;
  private homeMarker: Marker | null = null;
  private workMarker: Marker | null = null;
  private route: RoutePlan | null = null;
  private lastPosition: { lat: number; lon: number } | null = null;
  private lastHeading = 0;
  private lastSpeed = 0;
  private lastCameraAt = 0;
  private styleKey = "";
  private initialised = false;

  async create(
    container: HTMLElement,
    style: MapStyle,
    center: [number, number],
  ): Promise<void> {
    if (this.initialised) return;
    this.initialised = true;
    this.styleName = style;
    this.styleKey = `online:${style}`;
    try {
      const maplibre = await import("maplibre-gl");
      this.maplibre = maplibre;
      const map = new maplibre.Map({
        container,
        style: STYLE_URLS[style],
        center,
        zoom: 14.4,
        pitch: 0,
        bearing: 0,
        minZoom: 2,
        maxZoom: 19,
        attributionControl: false,
        fadeDuration: 0,
        refreshExpiredTiles: false,
        renderWorldCopies: false,
        maxTileCacheSize: 160,
        dragRotate: false,
        pitchWithRotate: false,
        touchPitch: false,
        cooperativeGestures: false,
      });
      this.map = map;
      this.createCarMarker(maplibre);
      map.on("load", () => this.onStyleLoaded());
      map.on("style.load", () => this.onStyleLoaded());
      map.on("dragstart", () => {
        this.following = false;
        this.suppressPick = true;
      });
      map.on("dragend", () => {
        window.setTimeout(() => {
          this.suppressPick = false;
        }, 120);
      });
      map.on("click", (event) => {
        if (this.navigationMode || this.suppressPick) return;
        this.onPick?.(event.lngLat.lat, event.lngLat.lng);
      });
      map.on("error", (event) => {
        const message = event.error?.message ?? "";
        if (/style|webgl|context/i.test(message)) {
          this.error = message;
        }
        console.error("[CarOS map]", message);
      });
      this.ready = true;
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
    }
  }

  private createCarMarker(maplibre: typeof import("maplibre-gl")): void {
    if (!this.map || this.carMarker) return;
    const element = document.createElement("div");
    element.className = "car-marker";
    element.innerHTML = `
      <div class="car-marker__pulse"></div>
      <div class="car-marker__arrow" style="--heading: 0">
        <svg viewBox="0 0 24 24" width="26" height="26" aria-hidden="true">
          <path d="M12 3.2 19 20l-7-3.6L5 20 12 3.2Z" fill="currentColor"/>
        </svg>
      </div>`;
    this.carElement = element;
    this.carMarker = new maplibre.Marker({ element, anchor: "center" })
      .setLngLat([
        this.lastPosition?.lon ?? 100.5018,
        this.lastPosition?.lat ?? 13.7563,
      ])
      .addTo(this.map);
    this.carMarker.getElement().style.display = "none";
  }

  private onStyleLoaded(): void {
    if (!this.map) return;
    this.addRouteLayers();
    if (this.route) this.paintRoute(this.route);
    if (this.lastPosition) {
      this.setPosition(this.lastPosition, this.lastHeading, this.lastSpeed, false);
    }
  }

  setStyle(
    style: MapStyle,
    offlineUrl: string | null,
    offlineFormat: string | null = null,
  ): void {
    const vector = /pbf|mvt/i.test(offlineFormat ?? "");
    const key = `${offlineUrl ? "offline" : "online"}:${style}:${offlineUrl ?? ""}:${vector ? "v" : "r"}`;
    if (key === this.styleKey || !this.map) {
      this.styleName = style;
      this.offline = Boolean(offlineUrl);
      return;
    }
    this.styleKey = key;
    this.styleName = style;
    this.offline = Boolean(offlineUrl);
    this.map.setStyle(
      offlineUrl
        ? vector
          ? buildVectorStyle(style, offlineUrl)
          : buildRasterStyle(style, offlineUrl)
        : STYLE_URLS[style],
      { diff: false },
    );
  }

  private addRouteLayers(): void {
    if (!this.map) return;
    if (!this.map.getSource("route")) {
      this.map.addSource("route", {
        type: "geojson",
        data: { type: "FeatureCollection", features: [] },
      });
    }
    if (!this.map.getLayer("route-casing")) {
      this.map.addLayer({
        id: "route-casing",
        type: "line",
        source: "route",
        layout: { "line-cap": "round", "line-join": "round" },
        paint: {
          "line-color": this.styleName === "light" ? "#ffffff" : "#061018",
          "line-width": ["interpolate", ["linear"], ["zoom"], 5, 6, 12, 12, 18, 18],
          "line-opacity": 0.9,
        },
      });
    }
    if (!this.map.getLayer("route-line")) {
      this.map.addLayer({
        id: "route-line",
        type: "line",
        source: "route",
        layout: { "line-cap": "round", "line-join": "round" },
        paint: {
          "line-color": this.styleName === "light" ? "#1668e3" : "#4cc9f0",
          "line-width": ["interpolate", ["linear"], ["zoom"], 5, 3, 12, 6, 18, 10],
        },
      });
    }
  }

  setRoute(route: RoutePlan, fit = true): void {
    this.route = route;
    this.paintRoute(route);
    this.setDestination([route.geometry[route.geometry.length - 1][0], route.geometry[route.geometry.length - 1][1]]);
    if (fit && this.map) {
      this.following = false;
      this.map.fitBounds(
        [
          [route.bbox[0], route.bbox[1]],
          [route.bbox[2], route.bbox[3]],
        ],
        {
          padding: { top: 150, bottom: 230, left: 90, right: 90 },
          duration: 700,
          maxZoom: 16,
        },
      );
    }
  }

  private paintRoute(route: RoutePlan): void {
    if (!this.map) return;
    const source = this.map.getSource("route") as GeoJSONSource | undefined;
    if (!source) return;
    source.setData({
      type: "Feature",
      properties: {},
      geometry: { type: "LineString", coordinates: route.geometry },
    } as never);
  }

  clearRoute(): void {
    this.route = null;
    if (this.map) {
      const source = this.map.getSource("route") as GeoJSONSource | undefined;
      source?.setData({ type: "FeatureCollection", features: [] } as never);
    }
    this.destinationMarker?.remove();
    this.destinationMarker = null;
  }

  setPicked(place: Place | null): void {
    if (!this.map || !this.maplibre) return;
    if (!place) {
      this.pickedMarker?.remove();
      this.pickedMarker = null;
      return;
    }
    if (!this.pickedMarker) {
      const element = document.createElement("div");
      element.className = "picked-marker";
      element.innerHTML = `<svg viewBox="0 0 24 24" width="26" height="26" aria-hidden="true"><path d="M12 21s7-6.1 7-11a7 7 0 1 0-14 0c0 4.9 7 11 7 11Z" fill="currentColor"/><circle cx="12" cy="10" r="2.4" fill="#061018"/></svg>`;
      this.pickedMarker = new this.maplibre.Marker({ element, anchor: "bottom" })
        .setLngLat([place.lon, place.lat])
        .addTo(this.map);
    } else {
      this.pickedMarker.setLngLat([place.lon, place.lat]);
    }
  }

  setSavedPlaces(home: Place | null, work: Place | null): void {
    this.upsertSavedMarker("home", home, "home");
    this.upsertSavedMarker("work", work, "flag");
  }

  private upsertSavedMarker(
    kind: "home" | "work",
    place: Place | null,
    icon: "home" | "flag",
  ): void {
    if (!this.map || !this.maplibre) return;
    let marker = kind === "home" ? this.homeMarker : this.workMarker;
    if (!place) {
      marker?.remove();
      if (kind === "home") this.homeMarker = null;
      else this.workMarker = null;
      return;
    }
    if (!marker) {
      const element = document.createElement("div");
      element.className = `saved-marker ${kind}`;
      const svg =
        icon === "home"
          ? '<path d="M3.5 10.5 12 3l8.5 7.5"/><path d="M5.5 9.5V21h13V9.5"/><path d="M9.5 21v-6h5v6"/>'
          : '<path d="M5 21V4M5 4h11l-2 4 2 4H5"/>';
      element.innerHTML = `<svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${svg}</svg>`;
      marker = new this.maplibre.Marker({ element, anchor: "bottom" })
        .setLngLat([place.lon, place.lat])
        .addTo(this.map);
      if (kind === "home") this.homeMarker = marker;
      else this.workMarker = marker;
    } else {
      marker.setLngLat([place.lon, place.lat]);
    }
  }

  private setDestination(position: [number, number]): void {
    if (!this.map) return;
    if (!this.destinationMarker) {
      const element = document.createElement("div");
      element.className = "destination-marker";
      element.innerHTML = `<div class="destination-marker__pin"><svg viewBox="0 0 24 24" width="20" height="20"><path d="M12 21s7-6.1 7-11a7 7 0 1 0-14 0c0 4.9 7 11 7 11Z" fill="currentColor"/><circle cx="12" cy="10" r="2.4" fill="#071018"/></svg></div>`;
      import("maplibre-gl").then((maplibre) => {
        if (!this.map) return;
        this.destinationMarker = new maplibre.Marker({
          element,
          anchor: "bottom",
        })
          .setLngLat(position)
          .addTo(this.map);
      });
      return;
    }
    this.destinationMarker.setLngLat(position);
  }

  focusPlace(place: Place): void {
    if (!this.map) return;
    this.following = false;
    this.map.flyTo({
      center: [place.lon, place.lat],
      zoom: Math.max(15.5, this.map.getZoom()),
      duration: 700,
      essential: true,
    });
  }

  setNavigationMode(active: boolean): void {
    this.navigationMode = active;
  }

  setPosition(
    position: { lat: number; lon: number },
    heading: number,
    speedKmh: number,
    demo: boolean,
  ): void {
    this.lastPosition = position;
    this.lastHeading = heading;
    this.lastSpeed = speedKmh;
    if (!this.map || !this.carMarker) return;
    this.carMarker.setLngLat([position.lon, position.lat]);
    this.carMarker.getElement().style.display = "";
    const arrow = this.carElement?.querySelector<HTMLElement>(".car-marker__arrow");
    if (arrow) arrow.style.setProperty("--heading", String(heading));
    this.carElement?.classList.toggle("is-demo", demo);

    if (!this.active || !this.following) return;
    const now = Date.now();
    if (now - this.lastCameraAt < 1200) return;
    this.lastCameraAt = now;
    const pitch =
      this.pitchMode === "flat" ? 0 : this.pitchMode === "tilt" ? 50 : this.navigationMode ? 45 : 0;
    this.map.easeTo({
      center: [position.lon, position.lat],
      zoom: this.navigationMode ? 16.3 : 14.5,
      bearing: this.navigationMode ? heading : 0,
      pitch,
      duration: this.navigationMode ? 850 : 600,
    });
  }

  setActive(active: boolean): void {
    this.active = active;
    if (active && this.map) {
      requestAnimationFrame(() => this.map?.resize());
    }
  }

  recenter(): void {
    this.following = true;
    this.pitchMode = "auto";
    this.lastCameraAt = 0;
    if (this.lastPosition) {
      this.setPosition(this.lastPosition, this.lastHeading, this.lastSpeed, false);
    }
  }

  zoomBy(delta: number): void {
    if (!this.map) return;
    this.following = false;
    this.map.easeTo({ zoom: this.map.getZoom() + delta, duration: 250 });
  }

  cyclePitch(): void {
    this.pitchMode =
      this.pitchMode === "auto" ? "tilt" : this.pitchMode === "tilt" ? "flat" : "auto";
    if (!this.map) return;
    const pitch =
      this.pitchMode === "flat" ? 0 : this.pitchMode === "tilt" ? 50 : this.navigationMode ? 45 : 0;
    this.map.easeTo({ pitch, duration: 400 });
  }

  destroy(): void {
    this.map?.remove();
    this.map = null;
    this.carMarker = null;
    this.carElement = null;
    this.destinationMarker = null;
    this.pickedMarker = null;
    this.homeMarker = null;
    this.workMarker = null;
    this.ready = false;
  }
}

export const mapController = new MapController();
