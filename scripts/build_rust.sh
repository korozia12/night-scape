#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT/rust"

echo "==> Building Rust WASM release (wasm32-unknown-unknown)..."
cargo build --release --target wasm32-unknown-unknown

echo "==> Building Rust native release..."
cargo build --release

mkdir -p "$ROOT/pkg" "$ROOT/downloads"
cp target/wasm32-unknown-unknown/release/night_scape.wasm "$ROOT/pkg/night_scape.wasm"

echo "==> Updating play.html (streaming WASM shell)..."
cp "$ROOT/web/play_wasm.html" "$ROOT/play.html"

echo "==> Generating standalone offline downloads/night_scape.html (embedded WASM)..."
python3 - "$ROOT/web/play_wasm.html" "$ROOT/pkg/night_scape.wasm" "$ROOT/downloads/night_scape.html" <<'PY'
import base64, sys
shell_path, wasm_path, out_path = sys.argv[1:4]
html = open(shell_path, "r", encoding="utf-8").read()
b64 = base64.b64encode(open(wasm_path, "rb").read()).decode("ascii")
inject = f'<script>window.__NS_WASM_B64__="{b64}";</script>\n<script>'
html = html.replace("<script>", inject, 1)
open(out_path, "w", encoding="utf-8").write(html)
PY

echo "==> Rebuilding downloads/night-scape-offline.zip..."
(cd "$ROOT/downloads" && rm -f night-scape-offline.zip && zip -q night-scape-offline.zip night_scape.html HOW_TO_PLAY.txt)

echo "==> Done! Artifact sizes:"
ls -lh "$ROOT/pkg/night_scape.wasm" "$ROOT/play.html" "$ROOT/downloads/night_scape.html" "$ROOT/downloads/night-scape-offline.zip" "$ROOT/rust/target/release/night-scape"
