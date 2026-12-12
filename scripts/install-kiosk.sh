#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
AUTOSTART_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"
DESKTOP_FILE="$AUTOSTART_DIR/caros.desktop"

if [[ "${1:-}" == "--uninstall" ]]; then
  rm -f "$DESKTOP_FILE"
  echo "Autostart de CarOS eliminado."
  exit 0
fi

mkdir -p "$AUTOSTART_DIR"
cat > "$DESKTOP_FILE" <<'EOF'
[Desktop Entry]
Type=Application
Name=CarOS
Comment=Centro multimedia y navegación para el coche
Exec=caros
Terminal=false
X-GNOME-Autostart-enabled=true
StartupNotify=false
EOF

chmod 644 "$DESKTOP_FILE"
echo "Creado $DESKTOP_FILE"
echo
echo "CarOS arrancará al iniciar sesión. Para desactivarlo:"
echo "  $0 --uninstall"
echo
echo "Si la ventana aparece en blanco con WebKitGTK, edita el .desktop y usa:"
echo '  Exec=env WEBKIT_DISABLE_DMABUF_RENDERER=1 caros'
