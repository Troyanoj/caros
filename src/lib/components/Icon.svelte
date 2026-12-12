<script lang="ts">
  import { ICON_PATHS, type IconName } from "$lib/icons";

  let {
    name,
    size = 24,
    stroke = 1.8,
    class: className = "",
  }: { name: IconName; size?: number; stroke?: number; class?: string } = $props();
</script>

<svg
  class={className}
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {@html ICON_PATHS[name]}
</svg>
