#!/usr/bin/env bash
# Throwaway: build music-ffi, generate its Kotlin bindings, and stage both
# where the Gradle app picks them up. Run from anywhere.
#
#   build-rust.sh                  emulator (x86_64), debug
#   build-rust.sh arm64 release    a real phone (arm64-v8a), stripped release
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
case "${1:-x86_64}" in
    x86_64) target=x86_64-linux-android abi=x86_64 ;;
    arm64) target=aarch64-linux-android abi=arm64-v8a ;;
    *) echo "unknown ABI '$1' (x86_64 or arm64)" >&2; exit 2 ;;
esac
case "${2:-debug}" in
    debug) profile=debug flags=() ;;
    release) profile=release flags=(--release) ;;
    *) echo "unknown profile '$2' (debug or release)" >&2; exit 2 ;;
esac
lib="$here/rust/target/$target/$profile/libmusic_ffi.so"
shim="$here/rust/target/$target/$profile/ytdlp_shim"
app="$here/app/app/src/main"

(cd "$here/rust" && cargo build -j 2 --target "$target" "${flags[@]}")
# 0.6: separate workspace member, built explicitly (not a dependency of
# music-ffi, so the first build above does not produce it).
(cd "$here/rust/ytdlp-shim" && cargo build -j 2 --target "$target" "${flags[@]}")

(cd "$here/uniffi-bindgen" && cargo run -j 2 -q -- generate \
    --library "$lib" --language kotlin --out-dir "$app/kotlin")

mkdir -p "$app/jniLibs/$abi"
cp "$lib" "$app/jniLibs/$abi/"
# Disguised as a .so so AGP's useLegacyPackaging extracts it into
# nativeLibraryDir, the only app-owned location Android lets be executable --
# same trick youtubedl-android's own libpython.so/libffmpeg.so rely on.
cp "$shim" "$app/jniLibs/$abi/libytdlpshim.so"
echo "staged $(basename "$lib") ($abi, $profile), libytdlpshim.so, and bindings under $app"
