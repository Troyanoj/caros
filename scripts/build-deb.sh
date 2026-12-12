#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! command -v node >/dev/null 2>&1; then
  echo "Falta Node.js 20+." >&2
  exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "Falta Rust 1.85+ (rustup)." >&2
  exit 1
fi

echo "==> Instalando dependencias del frontend"
npm ci

echo "==> Comprobando Svelte/TypeScript"
npm run check

echo "==> Pruebas Rust"
npm run app:test

echo "==> Generando paquete .deb"
npm run app:build

mkdir -p "$ROOT/dist"
cp src-tauri/target/release/bundle/deb/*.deb "$ROOT/dist/"

echo
echo "Paquete listo en:"
ls -lh "$ROOT/dist/"*.deb
