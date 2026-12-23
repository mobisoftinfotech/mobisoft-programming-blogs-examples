#!/usr/bin/env bash
# Build the WASM package.
#   pkg/       size-optimised (opt-level z + wasm-opt -Oz): what ships; committed, so the demo runs without Rust
#   pkg-speed/ speed-optimised (opt-level 3 + wasm-opt -Oz), only for the benchmark
set -euo pipefail
cd "$(dirname "$0")/.."
command -v wasm-pack >/dev/null || { echo "wasm-pack not found. Install Rust (https://rustup.rs), then run: cargo install wasm-pack" >&2; exit 1; }
# Keep local folder names out of the binary. \x1f separates the flags, so paths may contain spaces.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"$'\x1f'"--remap-path-prefix=$PWD=/pii-shield"
build() {
  local profile=$1 out=$2
  wasm-pack build crates/pii-wasm --target web --profile "$profile" --out-dir "../../$out" --out-name pii_shield
  rm -f "$out/.gitignore"   # wasm-pack ignores its whole output folder
  # npm package name is pii-shield (the crate is pii-wasm)
  node -e "const f='$out/package.json',p=require('./'+f);p.name='pii-shield';p.files=[...new Set([...(p.files||[]),'pii_shield_bg.wasm','pii_shield.js','pii_shield.d.ts'])];require('fs').writeFileSync(f,JSON.stringify(p,null,2))"
  local raw gz
  raw=$(wc -c < "$out/pii_shield_bg.wasm" | tr -d ' ')
  gz=$(gzip -9 -c "$out/pii_shield_bg.wasm" | wc -c | tr -d ' ')
  echo "$out: $raw bytes raw, $gz bytes gzipped"
}
build wasm-size pkg
build wasm-speed pkg-speed
