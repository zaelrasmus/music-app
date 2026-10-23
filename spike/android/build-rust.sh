#!/usr/bin/env bash
# Throwaway: build music-ffi for the emulator, generate its Kotlin bindings,
# and stage both where the Gradle app picks them up. Run from anywhere.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
target=x86_64-linux-android
abi=x86_64
lib="$here/rust/target/$target/debug/libmusic_ffi.so"
app="$here/app/app/src/main"

(cd "$here/rust" && cargo build -j 2 --target "$target")

(cd "$here/uniffi-bindgen" && cargo run -j 2 -q -- generate \
    --library "$lib" --language kotlin --out-dir "$app/kotlin")

mkdir -p "$app/jniLibs/$abi"
cp "$lib" "$app/jniLibs/$abi/"
echo "staged $(basename "$lib") and bindings under $app"
