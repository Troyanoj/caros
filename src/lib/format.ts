export function formatDistance(meters: number, units: "metric" | "imperial" = "metric"): string {
  if (!Number.isFinite(meters) || meters < 0) return "—";
  if (units === "imperial") {
    const miles = meters / 1609.344;
    if (miles < 0.1) return `${Math.round(meters * 3.28084)} ft`;
    return `${miles < 10 ? miles.toFixed(1) : Math.round(miles)} mi`;
  }
  if (meters < 1000) return `${Math.max(0, Math.round(meters / 10) * 10)} m`;
  const km = meters / 1000;
  return `${km < 10 ? km.toFixed(1) : Math.round(km)} km`;
}

export function formatSpeed(kmh: number, units: "metric" | "imperial" = "metric"): string {
  if (units === "imperial") return `${Math.round(kmh * 0.621371)}`;
  return `${Math.round(kmh)}`;
}

export function speedUnit(units: "metric" | "imperial" = "metric"): string {
  return units === "imperial" ? "mph" : "km/h";
}

export function formatDuration(seconds: number, compact = false): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "—";
  const totalMinutes = Math.round(seconds / 60);
  if (totalMinutes < 1) return compact ? "<1 min" : "menos de 1 min";
  const hours = Math.floor(totalMinutes / 60);
  const minutes = totalMinutes % 60;
  if (hours <= 0) return `${minutes} min`;
  if (minutes === 0) return `${hours} h`;
  return `${hours} h ${minutes} min`;
}

export function formatTrackTime(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const total = Math.floor(seconds);
  const minutes = Math.floor(total / 60);
  const rest = total % 60;
  if (minutes >= 60) {
    const hours = Math.floor(minutes / 60);
    return `${hours}:${String(minutes % 60).padStart(2, "0")}:${String(rest).padStart(2, "0")}`;
  }
  return `${minutes}:${String(rest).padStart(2, "0")}`;
}

export function formatEta(seconds: number, clock24h = true): string {
  const arrival = new Date(Date.now() + seconds * 1000);
  return formatTime(arrival, clock24h);
}

export function formatTemp(celsius: number, units: "metric" | "imperial" = "metric"): string {
  if (units === "imperial") return `${Math.round((celsius * 9) / 5 + 32)}°`;
  return `${Math.round(celsius)}°`;
}

export function formatTime(value: Date | string | number, clock24h = true): string {
  const date = value instanceof Date ? value : new Date(value);
  if (Number.isNaN(date.getTime())) return "—";
  return date.toLocaleTimeString("es-ES", {
    hour: "2-digit",
    minute: "2-digit",
    hour12: !clock24h,
  });
}

export function formatHour(value: string, clock24h = true): string {
  const time = value.length >= 16 ? value.slice(11, 16) : value;
  if (!time.includes(":")) return "—";
  const [hourText, minute] = time.split(":");
  if (clock24h) return `${hourText.padStart(2, "0")}:${minute}`;
  const hour = Number(hourText);
  const suffix = hour >= 12 ? "p. m." : "a. m.";
  const normalized = hour % 12 === 0 ? 12 : hour % 12;
  return `${normalized}:${minute} ${suffix}`;
}

export function formatDateLong(date: Date): string {
  const text = date.toLocaleDateString("es-ES", {
    weekday: "long",
    day: "numeric",
    month: "long",
  });
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export function formatDay(dateString: string): string {
  const date = new Date(`${dateString}T12:00:00`);
  if (Number.isNaN(date.getTime())) return dateString;
  const today = new Date();
  const todayKey = today.toISOString().slice(0, 10);
  const tomorrow = new Date(today.getTime() + 86_400_000).toISOString().slice(0, 10);
  if (dateString === todayKey) return "Hoy";
  if (dateString === tomorrow) return "Mañana";
  const text = date.toLocaleDateString("es-ES", { weekday: "short" });
  return text.charAt(0).toUpperCase() + text.slice(1).replace(".", "");
}

export function greeting(date = new Date()): string {
  const hour = date.getHours();
  if (hour < 6) return "Buenas noches";
  if (hour < 12) return "Buenos días";
  if (hour < 20) return "Buenas tardes";
  return "Buenas noches";
}

export function formatUptime(seconds: number): string {
  const days = Math.floor(seconds / 86_400);
  const hours = Math.floor((seconds % 86_400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  if (days > 0) return `${days} d ${hours} h`;
  if (hours > 0) return `${hours} h ${minutes} min`;
  return `${minutes} min`;
}

export function formatGb(value: number): string {
  return `${value.toFixed(1)} GB`;
}

export function compactNumber(value: number): string {
  return new Intl.NumberFormat("es-ES", { notation: "compact", maximumFractionDigits: 1 }).format(value);
}

export function compassLabel(degrees: number): string {
  const labels = ["N", "NE", "E", "SE", "S", "SO", "O", "NO"];
  const index = Math.round(((degrees % 360) + 360) % 360 / 45) % 8;
  return labels[index];
}

export function initials(value: string): string {
  return value
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0]?.toUpperCase() ?? "")
    .join("");
}

export function weatherWindDirection(degrees: number): string {
  const labels = ["N", "NE", "E", "SE", "S", "SO", "O", "NO"];
  const index = Math.round(((degrees % 360) + 360) % 360 / 45) % 8;
  return labels[index];
}
