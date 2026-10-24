#!/usr/bin/env bash
# Throwaway: build music-ffi for the emulator, generate its Kotlin bindings,
# and stage both where the Gradle app picks them up. Run from anywhere.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
target=x86_64-linux-android
abi=x86_64
lib="$here/rust/target/$target/debug/libmusic_ffi.so"
shim="$here/rust/target/$target/debug/ytdlp_shim"
app="$here/app/app/src/main"

(cd "$here/rust" && cargo build -j 2 --target "$target")
# 0.6: separate workspace member, built explicitly (not a dependency of
# music-ffi, so the first build above does not produce it).
(cd "$here/rust/ytdlp-shim" && cargo build -j 2 --target "$target")

(cd "$here/uniffi-bindgen" && cargo run -j 2 -q -- generate \
    --library "$lib" --language kotlin --out-dir "$app/kotlin")

mkdir -p "$app/jniLibs/$abi"
cp "$lib" "$app/jniLibs/$abi/"
# Disguised as a .so so AGP's useLegacyPackaging extracts it into
# nativeLibraryDir, the only app-owned location Android lets be executable --
# same trick youtubedl-android's own libpython.so/libffmpeg.so rely on.
cp "$shim" "$app/jniLibs/$abi/libytdlpshim.so"
echo "staged $(basename "$lib"), libytdlpshim.so, and bindings under $app"
