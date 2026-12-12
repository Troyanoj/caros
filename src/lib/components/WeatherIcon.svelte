<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import type { IconName } from "$lib/icons";
  import { weatherCondition, type WeatherIconName } from "$lib/weather";

  let {
    code,
    isDay = true,
    size = 28,
    class: className = "",
  }: { code: number; isDay?: boolean; size?: number; class?: string } = $props();

  const mapped: Record<WeatherIconName, IconName> = {
    sun: "sun",
    moon: "moon",
    "cloud-sun": "cloud-sun",
    "cloud-moon": "cloud-moon",
    cloud: "cloud",
    fog: "fog",
    drizzle: "drizzle",
    rain: "rain",
    snow: "snow",
    storm: "storm",
  };

  const condition = $derived(weatherCondition(code, isDay));
</script>

<span class="weather-icon {condition.tone} {className}" style={`--icon-size:${size}px`}>
  <Icon name={mapped[condition.icon]} size={size} stroke={1.7} />
</span>

<style>
  .weather-icon {
    display: inline-grid;
    place-items: center;
    color: #ffd166;
  }

  .weather-icon.cloud {
    color: #b9c8dc;
  }

  .weather-icon.rain {
    color: #7dd3fc;
  }

  .weather-icon.storm {
    color: #c4b5fd;
  }

  .weather-icon.snow {
    color: #dbeafe;
  }

  .weather-icon.fog {
    color: #cbd5e1;
  }
</style>
