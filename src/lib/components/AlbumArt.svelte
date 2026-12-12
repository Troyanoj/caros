<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";

  let {
    src = null,
    title = "CarOS",
    artist = "",
    size = 64,
    radius = 16,
    class: className = "",
  }: {
    src?: string | null;
    title?: string;
    artist?: string;
    size?: number;
    radius?: number;
    class?: string;
  } = $props();

  let failed = $state(false);

  const seed = $derived(
    Array.from(title).reduce((total, char) => total + char.charCodeAt(0), 0),
  );
  const palettes = [
    ["#1e3a5f", "#2f7bb5"],
    ["#4a1942", "#a33b7a"],
    ["#143a33", "#2f8f72"],
    ["#4a2b12", "#b5712f"],
    ["#2b1d4f", "#7353b8"],
    ["#3e1b1b", "#b34b4b"],
  ];
  const palette = $derived(palettes[seed % palettes.length]);
</script>

<div
  class="album-art {className}"
  style={`--size:${size}px; --radius:${radius}px; --from:${palette[0]}; --to:${palette[1]}`}
>
  {#if src && !failed}
    <img src={src} alt={`Portada de ${title}`} onerror={() => (failed = true)} />
  {:else}
    <div class="album-fallback">
      <Icon name="music" size={Math.round(size * 0.34)} stroke={1.6} />
      {#if artist && size >= 90}
        <span>{artist.slice(0, 20)}</span>
      {/if}
    </div>
  {/if}
</div>

<style>
  .album-art {
    width: var(--size);
    height: var(--size);
    min-width: var(--size);
    border-radius: var(--radius);
    overflow: hidden;
    background: linear-gradient(145deg, var(--from), var(--to));
    box-shadow: 0 10px 26px rgba(0, 0, 0, 0.28);
    position: relative;
  }

  .album-art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .album-fallback {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    color: rgba(255, 255, 255, 0.86);
    background:
      radial-gradient(circle at 24% 18%, rgba(255, 255, 255, 0.22), transparent 32%),
      linear-gradient(145deg, var(--from), var(--to));
    padding: 6px;
    text-align: center;
  }

  .album-fallback span {
    font-size: 0.55rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    opacity: 0.8;
    line-height: 1.1;
  }
</style>
