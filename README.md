# CarOS

**CarOS convierte una tablet Ubuntu en un centro de infoentretenimiento táctil para el coche**, con una experiencia inspirada en Android Auto: inicio con mapa en vivo, navegación, música local, clima, teléfono/Bluetooth, datos del viaje y ajustes, todo en una sola aplicación ligera.

Reconstruido desde cero sobre **Tauri 2 + Svelte 5 + Rust**, pensado para pantallas táctiles de 10 pulgadas y hardware modesto.

![Inicio de CarOS](docs/screenshots/home.png)

## Características

- **Inicio tipo Android Auto** con mapa en vivo, búsqueda grande, accesos a Casa/Trabajo, clima, reproductor, viaje y estado del teléfono.
- **Navegación** con búsqueda de lugares (Photon), cálculo de rutas (OSRM), ruta dibujada en el mapa, lista de pasos, ETA, distancia restante, avisos de giro y seguimiento del vehículo.
- **Selección tocando el mapa**: coloca una chincheta, obtiene la dirección y permite ir, guardar como Casa/Trabajo o añadir a favoritos. Casa y Trabajo quedan marcados con chinchetas fijas.
- **GPS real o simulado**: receptor NMEA por puerto serie USB (`ttyUSB`, `ttyACM`, Bluetooth/rfcomm) y modo demo automático cuando no hay hardware.
- **Mapas online y offline**: estilo vectorial oscuro/claro de OpenFreeMap y soporte de `.mbtiles` locales (raster y vector OpenMapTiles) mediante un servidor HTTP interno.
- **Música local**: escaneo de carpetas, metadatos (ID3/FLAC/OGG/MP4…), carátulas embebidas, reproducción con búsqueda/seek, cola, aleatorio, repetición y control de volumen.
- **Clima** actual, por horas y 7 días con Open-Meteo, siguiendo el GPS o una ciudad fija.
- **Teléfono y Bluetooth**: estado del adaptador, dispositivos emparejados, marcador y apertura del marcador del sistema.
- **Asistente de voz local**: reconocimiento Vosk en español para navegar, buscar gasolineras/atracciones cercanas, controlar música y volumen, clima y tema. LLM en la nube **opcional** solo cuando el comando local no se entiende.
- **Cuadro de viaje** con velocímetro, distancia, tiempo en movimiento, media/máxima, rumbo, altitud y precisión.
- **Ajustes** completos: tema día/noche, escala de interfaz, unidades, estilo de mapa, mapas offline, servidor OSRM, GPS, voz, música, pantalla completa, inhibición de reposo, diagnóstico y registro.
- **Modo kiosco** a pantalla completa, pensado para arranque automático en la tablet.
- **Bajo consumo**: sin frameworks de UI pesados, sin fuentes externas, un solo mapa instanciado, actualizaciones a 1 Hz y estilos CSS ligeros.

## Capturas

| Inicio | Navegación |
| --- | --- |
| ![Inicio](docs/screenshots/home.png) | ![Navegación](docs/screenshots/navigation.png) |

| Ruta y navegación | Música |
| --- | --- |
| ![Ruta](docs/screenshots/route.png) | ![Música](docs/screenshots/media.png) |

| Clima | Ajustes |
| --- | --- |
| ![Clima](docs/screenshots/weather.png) | ![Ajustes](docs/screenshots/settings.png) |

| Teléfono | Asistente local |
| --- | --- |
| ![Teléfono](docs/screenshots/phone.png) | ![Asistente](docs/screenshots/assistant.png) |

| Asistente: lugares cercanos | Mapa offline de Tailandia |
| --- | --- |
| ![Asistente con gasolineras](docs/screenshots/assistant-places.png) | ![Mapa offline](docs/screenshots/offline-map.png) |

## Hardware objetivo

La aplicación está dimensionada para una **Surface Go 3** (o tablet equivalente) con Ubuntu:

| Componente | Objetivo |
|---|---|
| Pantalla | 10,5" · 1920 × 1280 (3:2), táctil |
| CPU | Intel Pentium Gold 6500Y / Core i3-10100Y (2 núcleos, 4 hilos) |
| RAM | 4–8 GB LPDDR3 |
| Almacenamiento | eMMC 64–128 GB |
| SO | Ubuntu 24.04 LTS (recomendado), kernel `linux-surface` para táctil/cámara |
| GPU | Intel UHD 615 — suficiente para MapLibre con teselas vectoriales |

La interfaz es adaptable desde **1024 × 600** hasta **1920 × 1280** y funciona igual con ratón, teclado o dedo. En pantallas HiDPI conviene usar la escala de interfaz de Ajustes.

## Requisitos de compilación

- Ubuntu 22.04/24.04 (o Debian 13) con los prerequisitos de Tauri 2.
- Node.js 20+ (probado con Node 24).
- Rust 1.85+ (probado con 1.85.1).
- WebKitGTK 4.1 y GStreamer con códecs para reproducción de audio.

```bash
sudo apt update
sudo apt install -y \
  build-essential curl wget file libssl-dev libgtk-3-dev libwebkit2gtk-4.1-dev \
  librsvg2-dev patchelf libxdo-dev \
  gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
  gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly gstreamer1.0-libav alsa-utils
```

Instala Rust con [rustup](https://rustup.rs/) si no lo tienes:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

## Desarrollo

```bash
npm install
npm run app:dev      # Tauri + Vite en ventana (no pantalla completa)
npm run check        # Svelte + TypeScript
npm run app:test     # pruebas Rust
npm run app:build    # .deb de release
```

El binario de release arranca a pantalla completa según los ajustes guardados. Para depurar en ventana:

```bash
CAROS_WINDOWED=1 ./src-tauri/target/release/caros
```

## Instalación en Ubuntu

Genera el paquete:

```bash
npm run app:build
```

El resultado queda en:

```text
src-tauri/target/release/bundle/deb/CarOS_0.3.2_amd64.deb
```

y se copia también a `dist/CarOS_0.3.2_amd64.deb`.

Instálalo con:

```bash
sudo apt install ./CarOS_0.3.2_amd64.deb
caros
```

El paquete declara las dependencias de WebKitGTK y de los códecs GStreamer necesarios para el audio. El binario generado en este entorno requiere **glibc 2.39 o superior**, por lo que encaja con Ubuntu 24.04 y posteriores. Para Ubuntu 22.04 (glibc 2.35), usa el workflow de GitHub Actions incluido (compila en Ubuntu 22.04) o compila desde fuente en la propia tablet.

### Arranque automático / kiosco

```bash
sudo apt install ./CarOS_0.3.2_amd64.deb
./scripts/install-kiosk.sh
```

El script crea `~/.config/autostart/caros.desktop` para que CarOS arranque al iniciar sesión. La app entra en pantalla completa según el ajuste **Sistema → Pantalla completa** y mantiene la pantalla despierta mientras está abierta (si el ajuste está activo).

## Primer uso

1. **GPS**: elige *Receptor real* si tienes un GPS USB; si no, CarOS usará el modo demo tras unos segundos.
2. **Ubicación**: usa el GPS o busca una ciudad para el clima.
3. **Música**: añade una carpeta desde Ajustes; se escanea en segundo plano.
4. **Mapas**: online funciona sin configuración. Para offline, copia un `.mbtiles` raster o vector OpenMapTiles en la carpeta de mapas.
5. **Tema**: Automático, Oscuro o Claro; el mapa acompaña al tema elegido.

## GPS

CarOS lee sentencias NMEA (`RMC`, `GGA`, `GSA`, `VTG`) por puerto serie a **9600 baudios** (configurable: 4800–115200).

```bash
sudo usermod -aG dialout "$USER"
# cierra sesión y vuelve a entrar
ls -l /dev/ttyUSB* /dev/ttyACM*
```

Después, en **Ajustes → GPS**, selecciona el puerto y la velocidad, o deja *Detección automática*. El modo **Demo** simula la posición y la velocidad para probar la app sin hardware.

## Seleccionar un destino en el mapa

Toca cualquier punto del mapa (en Inicio o en Mapa). CarOS coloca una chincheta roja,
consulta la dirección y abre una ficha con:

- **Ir**: calcula la ruta y empieza la navegación.
- **Casa** / **Trabajo**: guarda el punto y coloca una chincheta fija.
- **Favorito**: lo añade a favoritos.

![Selección de un punto en el mapa](docs/screenshots/map-pick.png)

## Mapas offline

CarOS acepta **raster** (PNG/JPEG) y **vectorial OpenMapTiles** (PBF). El mapa de Tailandia
incluido en el proyecto (`data/tiles/thailand.mbtiles`, z4–14, actualizado en octubre de 2026)
es vectorial y ya es compatible.

1. Consigue un `.mbtiles` de la zona que quieras.
2. Cópialo en:

```text
~/.local/share/caros/maps/
```

3. Reinicia CarOS. El servidor interno de teselas se inicia en un puerto local aleatorio y se muestra el estado en **Ajustes → Navegación y mapas**.
4. Activa **Priorizar mapas offline**.

También puedes indicar un archivo con la variable de entorno `CAROS_MBTILES=/ruta/al/mapa.mbtiles`. Los MBTiles vectoriales deben usar el esquema OpenMapTiles (`place`, `poi`, `transportation`,
`transportation_name`, `building`, `water`, `waterway`, `landuse`). El mapa de Tailandia incluido
cumple ese esquema y cubre z4–14 con 259.090 teselas.

El archivo está en:

```text
data/tiles/thailand.mbtiles          (763 MB)
dist/maps/thailand.mbtiles           (copia preparada para descargar)
```

Instálalo con:

```bash
./scripts/install-thailand-map.sh
# o manualmente:
mkdir -p ~/.local/share/caros/maps
cp data/tiles/thailand.mbtiles ~/.local/share/caros/maps/
```

Después activa **Ajustes → Navegación y mapas → Priorizar mapas offline** y reinicia CarOS.

## Música

Formatos admitidos: **MP3, M4A, AAC, OGG, OGA, OPUS, FLAC y WAV**. CarOS lee metadatos y carátulas embebidas con `lofty`; las carátulas se cachean en `~/.cache/caros/covers`.

El audio se sirve por HTTP local con soporte de `Range`, lo que permite pausar, reanudar y buscar dentro de la pista sin cargar el archivo completo en memoria. En Ubuntu, la reproducción depende de GStreamer y de la salida de audio activa (PipeWire/PulseAudio/ALSA). El paquete instala los plugins habituales.

Si no se oye nada:

```bash
wpctl status
wpctl set-default <id-del-sink>
```

## Asistente de voz

CarOS incluye un asistente **local y privado**:

- La primera vez descarga un modelo de voz español de unos **47 MB** (Vosk) y lo guarda en `~/.local/share/caros/vosk/`; ocupa unos **85 MB** en disco. Después funciona sin Internet.
- Pulsa el botón **Asistente** de la barra superior o `Ctrl+Espacio`, y habla durante los segundos configurados.
- Ejemplos: «navega a casa», «muéstrame la gasolinera más cercana», «atracciones cerca», «pon música», «sube el volumen», «qué tiempo hace», «cuánto falta».
- La captura de micrófono usa `arecord`/`parecord`; el paquete instala `alsa-utils`.
- Si activas **Ajustes → Asistente → LLM en la nube**, solo se enviará la transcripción y el contexto del coche cuando ningún comando local coincida. Puedes desactivarlo y seguir usando el asistente 100 % local.
- La API key se guarda en `~/.config/caros/settings.json`; no hay telemetría.

Guía detallada y lista de comandos: [docs/ASSISTANT.md](docs/ASSISTANT.md).

## Teléfono y Bluetooth

CarOS detecta el adaptador Bluetooth y los dispositivos emparejados a través de BlueZ. El marcador abre el manejador `tel:` del sistema mediante `xdg-open`; para llamar de verdad necesitas un teléfono enlazado con soporte de telefonía (oFono/ModemManager) o una aplicación de VoIP que registre `tel:`.

El botón **Abrir Bluetooth** lanza la configuración de Ubuntu (`gnome-control-center bluetooth`, `blueman-manager` o la alternativa disponible).

## Rendimiento en la tablet

- Usa el tema **Oscuro** de noche y no abuses de la escala de interfaz al 150 %.
- El mapa online usa teselas vectoriales; con poca RAM, mantén una sola pestaña/app abierta.
- Desactiva el ahorro de energía agresivo del gobernador de CPU si notes tirones.
- Si la ventana aparece en blanco con WebKitGTK en algunas GPUs Intel, prueba:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 caros
```

- Para arrancar siempre en kiosco, añade esa variable al `.desktop` de autostart si fuera necesario.

## Diagnóstico

- **Ajustes → Diagnóstico** muestra el estado de backend, GPS, red, mapas, música, Bluetooth y almacenamiento.
- **Ver registro** abre las últimas líneas del log.
- Log en disco: `~/.local/share/caros/caros.log`.
- Configuración: `~/.config/caros/settings.json`.
- Mapas: `~/.local/share/caros/maps/`.
- Carátulas: `~/.cache/caros/covers/`.

Para restablecer la configuración: **Ajustes → Diagnóstico → Restablecer ajustes**.

## Estructura del proyecto

```text
src/                       Frontend Svelte 5
  lib/components/          Pantallas y componentes táctiles
  lib/stores/              Estado reactivo (app, GPS, navegación, mapa, música, clima)
  lib/api.ts               Puente tipado con Rust (+ modo mock para navegador)
  lib/mock.ts              Datos de demostración fuera de Tauri
src-tauri/src/
  lib.rs                   Arranque, comandos y ventana
  gps.rs                   NMEA, puerto serie y simulación
  net.rs                   Photon, OSRM y Open-Meteo
  media.rs                 Escaneo, metadatos y carátulas
  media_server.rs          Servidor HTTP de audio con Range
  tiles.rs                 Servidor de MBTiles offline
  system.rs                Batería, red, Bluetooth, volumen, pantalla
  settings.rs/state.rs     Persistencia y estado compartido
docs/                      Guías de instalación, arquitectura y mapas
scripts/                   Compilación e instalación kiosco
packaging/                 Autostart de ejemplo
```

## Servicios y atribuciones

- Mapas: © OpenStreetMap contributors, teselas vectoriales de [OpenFreeMap](https://openfreemap.org/).
- Búsqueda: [Photon](https://photon.komoot.io/) (Komoot).
- Rutas: [OSRM](https://project-osrm.org/). El servidor público de demostración **no debe usarse en producción**; configura tu propia instancia en Ajustes.
- Clima: [Open-Meteo](https://open-meteo.com/).
- La app no incluye cuentas, publicidad ni telemetría.

## Licencia

MIT. Consulta las licencias de OpenStreetMap, OpenFreeMap, Photon, OSRM y Open-Meteo antes de redistribuir datos o usar sus servicios a gran escala.
