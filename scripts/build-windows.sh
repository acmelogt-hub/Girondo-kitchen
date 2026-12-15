#!/usr/bin/env bash
# Compila la versión para Windows desde Linux (cargo-xwin) y arma dist/girondo-kitchen-windows.zip.
# Requisitos: cargo-xwin (cargo install cargo-xwin) y el target x86_64-pc-windows-msvc (rustup target add).
set -euo pipefail

cd "$(dirname "$0")/.."

NOMBRE="girondo-kitchen-windows"
EXE="target/x86_64-pc-windows-msvc/release/girondo-kitchen.exe"
STAGE="dist/$NOMBRE"
ZIP="dist/$NOMBRE.zip"

cargo xwin build --release --target x86_64-pc-windows-msvc

rm -rf "$STAGE" "$ZIP"
mkdir -p "$STAGE/licencias"
cp "$EXE" "$STAGE/girondo-kitchen.exe"
cp scripts/windows/LEEME.txt "$STAGE/LEEME.txt"
cp assets/fonts/LICENSE-SpecialElite.txt assets/fonts/OFL-*.txt "$STAGE/licencias/"

python3 - "$STAGE" "$ZIP" <<'PY'
import os, sys, zipfile
carpeta, destino = sys.argv[1], sys.argv[2]
base = os.path.dirname(carpeta)
with zipfile.ZipFile(destino, "w", zipfile.ZIP_DEFLATED) as z:
    for raiz, _, archivos in os.walk(carpeta):
        for a in sorted(archivos):
            ruta = os.path.join(raiz, a)
            z.write(ruta, os.path.relpath(ruta, base))
print("Creado", destino)
PY
