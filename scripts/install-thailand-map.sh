#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE="$ROOT/data/tiles/thailand.mbtiles"
DEST="${XDG_DATA_HOME:-$HOME/.local/share}/caros/maps"

if [[ ! -f "$SOURCE" ]]; then
  echo "No se encontró $SOURCE" >&2
  echo "Coloca el MBTiles de Tailandia en data/tiles/thailand.mbtiles." >&2
  exit 1
fi

mkdir -p "$DEST"
cp "$SOURCE" "$DEST/thailand.mbtiles"
echo "Mapa instalado en $DEST/thailand.mbtiles"
echo "Reinicia CarOS y activa «Priorizar mapas offline» en Ajustes."
