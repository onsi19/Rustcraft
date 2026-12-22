#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust no esta instalado."
    echo "Instalalo desde https://rustup.rs"
    exit 1
fi

echo "Compilando RustCraft..."
cargo run --release
