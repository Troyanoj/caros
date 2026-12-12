# Arquitectura

## Visión general

CarOS es una aplicación de escritorio **Tauri 2**:

- **Frontend:** SvelteKit + Svelte 5 (runes), TypeScript, MapLibre GL JS.
- **Backend:** Rust con comandos Tauri, Tokio, Axum, SQLite (MBTiles), Serialport, Lofty y Reqwest.
- **Empaquetado:** `.deb` para Ubuntu.

El frontend se sirve como SPA estática (`adapter-static`, `ssr = false`) dentro de WebKitGTK. No hay servidor Node en producción.

## Decisiones de rendimiento

- **Un solo mapa** MapLibre, montado una vez y reutilizado entre Inicio, Navegación y Viaje; el resto de pantallas se dibujan encima.
- **Teselas vectoriales** de OpenFreeMap en online (sin API key); en offline se sirven MBTiles
  locales, tanto raster como vectoriales OpenMapTiles con glifos incluidos.
- **Un único intervalo GPS** a 1 Hz y cámara limitada a ~1 actualización cada 1,2 s.
- **Sin librerías de iconos ni fuentes externas**: SVG inline y fuentes del sistema.
- **Lista de música paginada** (240 pistas visibles, carga incremental) para no bloquear el DOM en tablets modestas.
- **Timeout de arranque** de 5 s por comando para que una lectura lenta del sistema no deje la app en la pantalla de carga.

## Estado en el frontend

- `app.svelte.ts`: ajustes, tema, sistema, toasts, navegación entre vistas.
- `gps.svelte.ts`: polling del backend, simulación demo, estadísticas del viaje.
- `nav.svelte.ts`: búsqueda, ruta, progreso, giro actual, ETA y voz.
- `map.svelte.ts`: controlador de MapLibre, cámara, marcadores y ruta.
- `player.svelte.ts`: biblioteca, reproducción, cola, MediaSession.
- `weather.svelte.ts`: clima, caché y ubicación.

Cuando la app se abre fuera de Tauri (por ejemplo con `vite dev` en un navegador), `api.ts` usa `mock.ts` para que la interfaz sea navegable sin backend.

## Backend Rust

| Módulo | Responsabilidad |
|---|---|
| `gps.rs` | Parser NMEA con checksum, hilo lector de puerto serie, detección de dispositivos, modo demo |
| `net.rs` | Photon (búsqueda), OSRM (rutas), Open-Meteo (clima), caché en memoria |
| `media.rs` | Escaneo recursivo, metadatos y carátulas con Lofty |
| `media_server.rs` | HTTP local para audio con `Range` |
| `assistant.rs` | Vosk local, captura de micrófono, comandos locales, LLM opcional |
| `tiles.rs` | HTTP local para MBTiles raster, esquema `tiles` o `map`+`images`, caché LRU |
| `system.rs` | Batería, red, Bluetooth, volumen, memoria, temperatura, ventana, logs |
| `settings.rs` | Persistencia JSON con validación |
| `state.rs` | Estado compartido y `systemd-inhibit` |

## Rutas de datos

| Dato | Ruta |
|---|---|
| Configuración | `~/.config/caros/settings.json` |
| Log | `~/.local/share/caros/caros.log` |
| Mapas offline | `~/.local/share/caros/maps/*.mbtiles` |
| Carátulas | `~/.cache/caros/covers/` |
| Vosk (voz local) | `~/.local/share/caros/vosk/` |

Se respetan `XDG_CONFIG_HOME`, `XDG_DATA_HOME` y `XDG_CACHE_HOME`.

## Red y seguridad

- Las peticiones externas se hacen **desde Rust**, no desde el WebView, para controlar el `User-Agent` y evitar CORS.
- El servidor de audio solo sirve archivos con extensiones de audio/imagen y valida la ruta canónica.
- El servidor de teselas solo escucha en `127.0.0.1` y en un puerto aleatorio.
- `csp` está desactivado para permitir que MapLibre cargue estilos, glifos, sprites y teselas; la app no carga contenido remoto arbitrario.
- No hay cuentas, telemetría ni envío de datos del usuario.

## Limitaciones conocidas

- El teléfono depende de BlueZ y de un manejador `tel:` del sistema; CarOS no implementa una pila de telefonía propia.
- Las rutas usan el servidor público de OSRM por defecto (solo demo); para uso real configura una instancia propia.
- Los MBTiles vectoriales no se renderizan con el estilo raster offline.
- No hay descarga automática de mapas offline; se aporta el archivo `.mbtiles`.
- La voz usa `speechSynthesis` de WebKit; si no hay voces instaladas, las indicaciones son solo visuales.
- El asistente local necesita descargar una vez el modelo Vosk (~47 MB comprimidos, ~85 MB en disco). El LLM en la nube es opcional y está desactivado por defecto.
