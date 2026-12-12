export type WeatherIconName =
  | "sun"
  | "moon"
  | "cloud-sun"
  | "cloud-moon"
  | "cloud"
  | "fog"
  | "drizzle"
  | "rain"
  | "snow"
  | "storm";

export interface WeatherCondition {
  label: string;
  icon: WeatherIconName;
  tone: "clear" | "cloud" | "rain" | "storm" | "snow" | "fog";
}

const CONDITIONS: Record<number, WeatherCondition> = {
  0: { label: "Despejado", icon: "sun", tone: "clear" },
  1: { label: "Mayormente despejado", icon: "sun", tone: "clear" },
  2: { label: "Parcialmente nublado", icon: "cloud-sun", tone: "cloud" },
  3: { label: "Nublado", icon: "cloud", tone: "cloud" },
  45: { label: "Niebla", icon: "fog", tone: "fog" },
  48: { label: "Niebla con escarcha", icon: "fog", tone: "fog" },
  51: { label: "Llovizna ligera", icon: "drizzle", tone: "rain" },
  53: { label: "Llovizna", icon: "drizzle", tone: "rain" },
  55: { label: "Llovizna intensa", icon: "rain", tone: "rain" },
  56: { label: "Llovizna helada", icon: "drizzle", tone: "rain" },
  57: { label: "Llovizna helada intensa", icon: "rain", tone: "rain" },
  61: { label: "Lluvia ligera", icon: "rain", tone: "rain" },
  63: { label: "Lluvia", icon: "rain", tone: "rain" },
  65: { label: "Lluvia intensa", icon: "rain", tone: "rain" },
  66: { label: "Lluvia helada", icon: "rain", tone: "rain" },
  67: { label: "Lluvia helada intensa", icon: "rain", tone: "rain" },
  71: { label: "Nevada ligera", icon: "snow", tone: "snow" },
  73: { label: "Nevada", icon: "snow", tone: "snow" },
  75: { label: "Nevada intensa", icon: "snow", tone: "snow" },
  77: { label: "Granos de nieve", icon: "snow", tone: "snow" },
  80: { label: "Chubascos ligeros", icon: "rain", tone: "rain" },
  81: { label: "Chubascos", icon: "rain", tone: "rain" },
  82: { label: "Chubascos fuertes", icon: "rain", tone: "rain" },
  85: { label: "Chubascos de nieve", icon: "snow", tone: "snow" },
  86: { label: "Chubascos de nieve fuertes", icon: "snow", tone: "snow" },
  95: { label: "Tormenta", icon: "storm", tone: "storm" },
  96: { label: "Tormenta con granizo", icon: "storm", tone: "storm" },
  99: { label: "Tormenta fuerte con granizo", icon: "storm", tone: "storm" },
};

export function weatherCondition(code: number, isDay = true): WeatherCondition {
  const condition = CONDITIONS[code] ?? CONDITIONS[3];
  if (condition.icon === "sun" && !isDay) {
    return { ...condition, icon: "moon" };
  }
  if (condition.icon === "cloud-sun" && !isDay) {
    return { ...condition, icon: "cloud-moon" };
  }
  return condition;
}

export function weatherToneClass(code: number, isDay = true): string {
  const tone = weatherCondition(code, isDay).tone;
  return `tone-${tone}${isDay ? "" : " is-night"}`;
}
