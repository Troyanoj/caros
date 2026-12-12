# Instalación en Ubuntu

## 1. Requisitos

Probado en Ubuntu 24.04 LTS y Debian 13, sobre una Surface Go 3. Para la pantalla táctil y los sensores de la Surface se recomienda el kernel [linux-surface](https://github.com/linux-surface/linux-surface).

```bash
sudo apt update
sudo apt install -y \
  build-essential curl wget file libssl-dev libgtk-3-dev libwebkit2gtk-4.1-dev \
  librsvg2-dev patchelf libxdo-dev \
  gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
  gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly gstreamer1.0-libav alsa-utils
```

Instala Rust:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version   # 1.85 o superior
```

## 2. Compilar

```bash
git clone <tu-repositorio> caros
cd caros
npm install
npm run check
npm run app:test
npm run app:build
```

El `.deb` se genera en `src-tauri/target/release/bundle/deb/`.

## 3. Instalar

```bash
sudo apt install ./src-tauri/target/release/bundle/deb/CarOS_0.3.2_amd64.deb
caros
```

El paquete instala el ejecutable, el icono y la entrada de menú. Las dependencias de WebKitGTK y GStreamer se resuelven automáticamente con `apt`.

> **Compatibilidad de glibc:** este `.deb` se compiló en Debian 13 y requiere `glibc 2.39` (Ubuntu 24.04+). Para Ubuntu 22.04, compila en la propia tablet o usa el workflow de GitHub Actions, que compila en Ubuntu 22.04.

## 4. Kiosco y arranque automático

```bash
./scripts/install-kiosk.sh
```

Crea `~/.config/autostart/caros.desktop`. CarOS arranca a pantalla completa según el ajuste guardado. Para salir del kiosco, usa **Ajustes → Salir** o `F11` con teclado.

Para que la pantalla no se apague, CarOS usa `systemd-inhibit --what=idle` mientras el ajuste **Evitar que se apague la pantalla** está activo. Comprueba que `systemd-inhibit` existe:

```bash
command -v systemd-inhibit
```

## 5. GPS USB

```bash
sudo usermod -aG dialout "$USER"
# cerrar sesión y volver a entrar
ls -l /dev/ttyUSB* /dev/ttyACM*
```

En **Ajustes → GPS** selecciona el puerto y 9600 baudios (o deja detección automática). Si no hay GPS, CarOS pasa a modo demo y lo indica en la barra superior.

## 6. Audio

La reproducción usa el servidor HTTP interno de CarOS y la salida de audio de GStreamer. Comprueba la salida activa:

```bash
wpctl status
pactl info
```

Si no hay sonido, instala los plugins que falten y reinicia la sesión:

```bash
sudo apt install gstreamer1.0-plugins-good gstreamer1.0-plugins-ugly gstreamer1.0-libav
```

## 7. Problemas conocidos

| Síntoma | Solución |
|---|---|
| Ventana en blanco con WebKitGTK | `WEBKIT_DISABLE_DMABUF_RENDERER=1 caros` |
| No aparecen teselas online | Comprueba red; OpenFreeMap debe ser accesible |
| No carga el `.mbtiles` | Debe ser raster (PNG/JPEG), no vectorial; revisa Ajustes → Diagnóstico |
| GPS sin señal | Puerto, baudios y grupo `dialout`; prueba `sudo cat /dev/ttyUSB0` |
| Sin audio | Salida PipeWire/PulseAudio y plugins GStreamer |
| El mapa va lento | Tema oscuro, escala 100 %, cerrar otras apps; la GPU Intel UHD 615 es limitada |

Logs: `~/.local/share/caros/caros.log`.
