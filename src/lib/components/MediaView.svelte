<script lang="ts">
  import { onMount } from "svelte";
  import AlbumArt from "$lib/components/AlbumArt.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { api, assetUrl } from "$lib/api";
  import { app } from "$lib/stores/app.svelte";
  import { player } from "$lib/stores/player.svelte";
  import { formatTrackTime } from "$lib/format";
  import type { Track } from "$lib/types";

  let filter = $state("");
  let visibleCount = $state(240);

  const filtered = $derived(
    filter.trim()
      ? player.tracks.filter((track) => {
          const query = filter.toLowerCase();
          return (
            track.title.toLowerCase().includes(query) ||
            track.artist.toLowerCase().includes(query) ||
            track.album.toLowerCase().includes(query)
          );
        })
      : player.tracks,
  );
  const visible = $derived(filtered.slice(0, visibleCount));
  const artists = $derived(new Set(player.tracks.map((track) => track.artist)).size);
  const albums = $derived(new Set(player.tracks.map((track) => track.album)).size);

  onMount(() => {
    if (!player.tracks.length) void player.loadLibrary();
  });

  $effect(() => {
    filter;
    visibleCount = 240;
  });

  function play(track: Track): void {
    player.playTrack(track);
  }

  function closeNowPlaying(): void {
    if (player.playing) player.pause();
  }

  function time(value: number): string {
    return formatTrackTime(value);
  }

  async function openFolder(): Promise<void> {
    const dir = app.settings.music.dirs[0];
    if (!dir) {
      app.openFolderPicker("music");
      return;
    }
    try {
      await api.openMusicFolder(dir);
    } catch (error) {
      app.toast(String(error), "error");
    }
  }

  function rescan(): void {
    void player.loadLibrary(true);
  }
</script>

<div class="media-view">
  <div class="media-bg"></div>

  <section class="now-playing">
    <div class="cover-stage">
      <AlbumArt
        src={player.currentCover}
        title={player.current?.title ?? "CarOS"}
        artist={player.current?.artist ?? ""}
        size={310}
        radius={30}
        class="hero-cover"
      />
      {#if player.playing}
        <div class="playing-badge"><span class="eq"><i></i><i></i><i></i><i></i></span> En reproducción</div>
      {/if}
    </div>

    <div class="now-meta">
      <span class="label">Reproduciendo ahora</span>
      <h1>{player.current?.title ?? "Nada en reproducción"}</h1>
      <p>{player.current?.artist ?? "Elige una canción de tu biblioteca"}</p>
      {#if player.current?.album}
        <span class="now-album">{player.current.album}{player.current.year ? ` · ${player.current.year}` : ""}</span>
      {/if}
    </div>

    <div class="seek-block">
      <input
        class="seek"
        type="range"
        min="0"
        max={Math.max(1, player.duration || player.current?.duration || 1)}
        step="0.5"
        value={player.progress}
        style={`--fill:${player.progressFraction * 100}%`}
        oninput={(event) => player.seekTo(Number((event.currentTarget as HTMLInputElement).value))}
        aria-label="Posición de la canción"
      />
      <div class="seek-times">
        <span>{time(player.progress)}</span>
        <span>{time(player.duration || player.current?.duration || 0)}</span>
      </div>
    </div>

    <div class="transport">
      <button
        class="transport-btn"
        class:active={player.shuffle}
        onclick={() => player.toggleShuffle()}
        aria-label="Aleatorio"
      >
        <Icon name="shuffle" size={22} />
      </button>
      <button class="transport-btn" onclick={() => player.previous()} aria-label="Anterior">
        <Icon name="skip-back" size={26} />
      </button>
      <button class="transport-play" onclick={() => player.toggle()} aria-label={player.playing ? "Pausar" : "Reproducir"}>
        <Icon name={player.playing ? "pause" : "play"} size={34} />
      </button>
      <button class="transport-btn" onclick={() => player.next()} aria-label="Siguiente">
        <Icon name="skip-forward" size={26} />
      </button>
      <button
        class="transport-btn"
        class:active={player.repeat !== "off"}
        onclick={() => player.cycleRepeat()}
        aria-label="Repetir"
      >
        <Icon name={player.repeat === "one" ? "repeat-1" : "repeat"} size={22} />
      </button>
    </div>

    <div class="volume">
      <Icon
        name={player.volume === 0 ? "volume-x" : player.volume < 0.45 ? "volume-1" : "volume"}
        size={20}
      />
      <input
        type="range"
        min="0"
        max="1"
        step="0.01"
        value={player.volume}
        style={`--fill:${player.volume * 100}%`}
        oninput={(event) => player.setVolume(Number((event.currentTarget as HTMLInputElement).value))}
        aria-label="Volumen"
      />
      <span>{Math.round(player.volume * 100)}%</span>
    </div>
  </section>

  <section class="library">
    <div class="library-head">
      <div>
        <span class="label">Biblioteca</span>
        <h2>Tu música</h2>
        <p>
          {player.tracks.length} {player.tracks.length === 1 ? "canción" : "canciones"}
          {#if artists} · {artists} {artists === 1 ? "artista" : "artistas"} · {albums} {albums === 1 ? "álbum" : "álbumes"}{/if}
        </p>
      </div>
      <div class="library-actions">
        <button class="icon-btn" onclick={openFolder} aria-label="Abrir carpeta de música">
          <Icon name="folder-open" size={20} />
        </button>
        <button class="icon-btn" onclick={rescan} aria-label="Volver a escanear" disabled={player.loading}>
          <Icon name="refresh" size={20} class={player.loading ? "spin" : ""} />
        </button>
        <button class="icon-btn accent" onclick={() => app.openFolderPicker("music")} aria-label="Añadir carpeta">
          <Icon name="plus" size={20} />
        </button>
      </div>
    </div>

    <div class="library-search">
      <Icon name="search" size={20} />
      <input bind:value={filter} type="search" placeholder="Buscar por canción, artista o álbum…" />
      {#if filter}
        <button class="clear" onclick={() => (filter = "")} aria-label="Limpiar">
          <Icon name="x" size={16} />
        </button>
      {/if}
    </div>

    {#if player.loading && !player.tracks.length}
      <div class="library-state">
        <span class="spinner"></span>
        <div>
          <strong>Escaneando tu música…</strong>
          <p>Esto puede tardar unos segundos la primera vez.</p>
        </div>
      </div>
    {:else if !app.settings.music.dirs.length}
      <div class="library-state empty">
        <div class="empty-icon"><Icon name="folder" size={26} /></div>
        <div>
          <strong>No hay carpetas de música</strong>
          <p>Añade la carpeta donde guardas tus canciones para empezar.</p>
          <button class="btn btn-primary" onclick={() => app.openFolderPicker("music")}>
            <Icon name="plus" size={18} /> Añadir carpeta
          </button>
        </div>
      </div>
    {:else if player.error}
      <div class="library-state error">
        <Icon name="alert-triangle" size={24} />
        <div>
          <strong>No se pudo leer la biblioteca</strong>
          <p>{player.error}</p>
          <button class="btn btn-soft" onclick={rescan}>Reintentar</button>
        </div>
      </div>
    {:else if !player.tracks.length}
      <div class="library-state empty">
        <div class="empty-icon"><Icon name="music" size={26} /></div>
        <div>
          <strong>No hay canciones</strong>
          <p>Revisa la carpeta configurada o añade otra ubicación.</p>
          <button class="btn btn-soft" onclick={() => app.openFolderPicker("music")}>
            <Icon name="folder-open" size={18} /> Elegir carpeta
          </button>
        </div>
      </div>
    {:else if filtered.length === 0}
      <div class="library-state empty">
        <Icon name="search" size={24} />
        <div>
          <strong>Sin coincidencias</strong>
          <p>Prueba con otro título, artista o álbum.</p>
        </div>
      </div>
    {:else}
      <div class="track-list scroll-y">
        {#each visible as track, index (track.id)}
          <button
            class="track"
            class:playing={player.current?.id === track.id}
            onclick={() => play(track)}
            ondblclick={() => play(track)}
          >
            <span class="track-index">
              {#if player.current?.id === track.id && player.playing}
                <span class="eq"><i></i><i></i><i></i><i></i></span>
              {:else}
                {String(index + 1).padStart(2, "0")}
              {/if}
            </span>
            <AlbumArt
              src={assetUrl(track.coverPath)}
              title={track.title}
              size={46}
              radius={11}
            />
            <span class="track-text">
              <strong>{track.title}</strong>
              <small>{track.artist}{track.album ? ` · ${track.album}` : ""}</small>
            </span>
            <span class="track-duration">{time(track.duration)}</span>
            <span class="track-play"><Icon name={player.current?.id === track.id && player.playing ? "pause" : "play"} size={20} /></span>
          </button>
        {/each}
        {#if filtered.length > visibleCount}
          <button class="load-more" onclick={() => (visibleCount += 240)}>
            Mostrar más · {filtered.length - visibleCount} restantes
          </button>
        {/if}
      </div>
    {/if}
  </section>
</div>

<style>
  .media-view {
    pointer-events: auto;
    position: relative;
    display: grid;
    grid-template-columns: minmax(340px, 0.86fr) minmax(420px, 1.14fr);
    gap: 22px;
    height: 100%;
    padding: calc(var(--status-h) + 14px) var(--page-pad) calc(var(--dock-h) + 20px);
    overflow: hidden;
  }

  .media-bg {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(circle at 16% 26%, rgba(var(--accent-rgb), 0.13), transparent 34%),
      radial-gradient(circle at 88% 80%, rgba(167, 139, 250, 0.1), transparent 34%);
    pointer-events: none;
  }

  .now-playing {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-width: 0;
    padding: 22px;
    overflow-y: auto;
    scrollbar-width: none;
    border-radius: 30px;
    background: var(--surface);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-soft);
    backdrop-filter: blur(18px);
  }

  .cover-stage {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    padding: 8px 0 16px;
  }

  :global(.hero-cover) {
    box-shadow: 0 30px 70px rgba(0, 0, 0, 0.45);
  }

  .playing-badge {
    position: absolute;
    bottom: 4px;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 12px;
    border-radius: 999px;
    background: rgba(6, 10, 17, 0.78);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: var(--text-2);
    font-size: 0.68rem;
    font-weight: 700;
    letter-spacing: 0.04em;
    backdrop-filter: blur(10px);
  }

  :global(.theme-light) .playing-badge {
    background: rgba(255, 255, 255, 0.86);
    border-color: rgba(15, 35, 60, 0.1);
  }

  .now-meta {
    width: 100%;
    text-align: center;
  }

  .now-meta h1 {
    margin: 6px 0 4px;
    font-size: clamp(1.45rem, 2.2vw, 2.1rem);
    line-height: 1.08;
    font-weight: 800;
    letter-spacing: -0.03em;
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .now-meta p {
    color: var(--text-2);
    font-size: 1rem;
    font-weight: 550;
  }

  .now-album {
    display: inline-block;
    margin-top: 4px;
    color: var(--text-3);
    font-size: 0.78rem;
  }

  .seek-block {
    width: 100%;
    margin-top: 18px;
  }

  .seek-block input {
    height: 30px;
  }

  .seek-times {
    display: flex;
    justify-content: space-between;
    margin-top: -2px;
    color: var(--text-3);
    font-size: 0.7rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .transport {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    margin-top: 10px;
  }

  .transport-btn {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border-radius: 15px;
    color: var(--text-2);
    background: transparent;
    transition: color 0.12s ease, background 0.12s ease;
  }

  .transport-btn.active {
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.1);
  }

  .transport-btn:active {
    background: var(--surface-2);
  }

  .transport-play {
    display: grid;
    place-items: center;
    width: 76px;
    height: 76px;
    border-radius: 50%;
    background: linear-gradient(150deg, #5ad8ff, #2f7ef0);
    color: #061018;
    box-shadow: 0 16px 36px rgba(47, 126, 240, 0.32);
    transition: transform 0.12s ease;
  }

  .transport-play:active {
    transform: scale(0.94);
  }

  .volume {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    margin-top: 12px;
    color: var(--text-3);
  }

  .volume input {
    flex: 1;
  }

  .volume span {
    width: 38px;
    text-align: right;
    font-size: 0.72rem;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .library {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    padding: 20px;
    border-radius: 30px;
    background: var(--surface);
    border: 1px solid var(--border);
    backdrop-filter: blur(18px);
    box-shadow: var(--shadow-soft);
  }

  .library-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
  }

  .library-head h2 {
    margin: 2px 0 2px;
    font-size: 1.35rem;
    font-weight: 780;
    letter-spacing: -0.025em;
  }

  .library-head p {
    color: var(--text-3);
    font-size: 0.76rem;
  }

  .library-actions {
    display: flex;
    gap: 8px;
  }

  .library-actions .icon-btn {
    width: 44px;
    height: 44px;
    border-radius: 13px;
  }

  .library-search {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 14px 0 10px;
    padding: 0 14px;
    min-height: 48px;
    border-radius: 14px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text-3);
  }

  .library-search input {
    flex: 1;
    min-height: 46px;
    border: 0;
    background: transparent;
    box-shadow: none;
    padding: 0;
    font-size: 0.9rem;
  }

  .library-search input:focus {
    box-shadow: none;
  }

  .clear {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    background: var(--surface-3);
    color: var(--text-2);
  }

  .track-list {
    flex: 1;
    min-height: 0;
    margin: 0 -6px;
    padding: 0 6px;
  }

  .track {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 8px 8px;
    border-radius: 14px;
    text-align: left;
    color: var(--text);
    border-bottom: 1px solid var(--border);
    transition: background 0.12s ease;
  }

  .track:active {
    background: var(--surface-2);
  }

  .track.playing {
    background: rgba(var(--accent-rgb), 0.08);
    border-color: transparent;
  }

  .track-index {
    width: 30px;
    color: var(--text-3);
    font-size: 0.72rem;
    font-weight: 700;
    text-align: center;
    flex: none;
    display: grid;
    place-items: center;
  }

  .track-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
    min-width: 0;
  }

  .track-text strong {
    font-size: 0.88rem;
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .track-text small {
    color: var(--text-3);
    font-size: 0.72rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .track-duration {
    color: var(--text-3);
    font-size: 0.72rem;
    font-variant-numeric: tabular-nums;
    flex: none;
  }

  .track-play {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    color: var(--accent);
    opacity: 0;
    flex: none;
  }

  .track.playing .track-play {
    opacity: 1;
  }

  .eq {
    display: inline-flex;
    align-items: flex-end;
    gap: 2px;
    height: 15px;
  }

  .eq i {
    display: block;
    width: 3px;
    height: 12px;
    border-radius: 2px;
    background: var(--accent);
    animation: equalize 0.9s ease-in-out infinite;
    transform-origin: bottom;
  }

  .eq i:nth-child(2) {
    animation-delay: 0.15s;
    height: 15px;
  }

  .eq i:nth-child(3) {
    animation-delay: 0.3s;
    height: 9px;
  }

  .eq i:nth-child(4) {
    animation-delay: 0.45s;
    height: 13px;
  }

  .load-more {
    width: 100%;
    padding: 14px;
    color: var(--accent);
    font-size: 0.8rem;
    font-weight: 650;
  }

  .library-state {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 16px;
    padding: 30px;
    color: var(--text-2);
    text-align: left;
  }

  .library-state strong {
    display: block;
    color: var(--text);
    font-size: 1rem;
    margin-bottom: 4px;
  }

  .library-state p {
    font-size: 0.82rem;
    line-height: 1.45;
    max-width: 340px;
  }

  .library-state .btn {
    margin-top: 14px;
  }

  .library-state.empty {
    flex-direction: column;
    text-align: center;
  }

  .library-state.empty p {
    margin: 0 auto;
  }

  .empty-icon {
    display: grid;
    place-items: center;
    width: 68px;
    height: 68px;
    border-radius: 22px;
    background: var(--surface-2);
    color: var(--accent);
  }

  .library-state.error {
    color: var(--amber);
  }

  .spinner {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: 3px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
    flex: none;
  }

  @media (max-width: 1080px) {
    .media-view {
      grid-template-columns: minmax(300px, 0.8fr) minmax(340px, 1.2fr);
      gap: 14px;
    }
    :global(.hero-cover) {
      transform: scale(0.82);
      margin: -22px 0;
    }
    .now-playing {
      padding: 16px;
    }
  }

  @media (max-width: 820px) {
    .media-view {
      grid-template-columns: 1fr;
      grid-template-rows: auto 1fr;
      overflow-y: auto;
    }
    .now-playing {
      display: grid;
      grid-template-columns: auto 1fr;
      grid-template-areas:
        "cover meta"
        "seek seek"
        "transport transport"
        "volume volume";
      gap: 10px 16px;
      align-items: center;
      border-radius: 24px;
      padding: 14px;
    }
    .cover-stage {
      grid-area: cover;
      padding: 0;
    }
    :global(.hero-cover) {
      --size: 96px;
      width: 96px !important;
      height: 96px !important;
      min-width: 96px !important;
      transform: none;
      margin: 0;
    }
    .now-meta {
      grid-area: meta;
      text-align: left;
    }
    .now-meta h1 {
      font-size: 1.2rem;
    }
    .seek-block {
      grid-area: seek;
      margin: 0;
    }
    .transport {
      grid-area: transport;
      margin: 0;
    }
    .transport-play {
      width: 58px;
      height: 58px;
    }
    .volume {
      grid-area: volume;
      margin: 0;
    }
    .library {
      min-height: 420px;
    }
  }

  @media (max-height: 720px) {
    .media-view {
      padding-top: calc(var(--status-h) + 8px);
    }
    :global(.hero-cover) {
      --size: 220px;
      width: 220px !important;
      height: 220px !important;
      min-width: 220px !important;
    }
    .now-playing {
      padding: 16px;
    }
    .now-meta h1 {
      font-size: 1.4rem;
    }
    .transport-play {
      width: 64px;
      height: 64px;
    }
  }
</style>
