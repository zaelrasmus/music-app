#!/usr/bin/env bash
# Builds music-ffi and ytdlp-shim for one Android ABI, generates the Kotlin
# bindings, and stages all three where the Gradle app picks them up.
# Run from anywhere.
#
#   build-rust.sh                  emulator (x86_64), debug
#   build-rust.sh arm64 release    a real phone (arm64-v8a), stripped release
#
# Needs the NDK in NDK_HOME or ANDROID_NDK_HOME, and the Rust target
# (`rustup target add x86_64-linux-android aarch64-linux-android`).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
# The paths below go to Windows programs (cargo, uniffi-bindgen): D:/..., not
# Git Bash's /d/..., which MSYS_NO_PATHCONV=1 (needed for adb) leaves as is.
if command -v cygpath >/dev/null; then here="$(cygpath -m "$here")"; fi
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

ndk="${NDK_HOME:-${ANDROID_NDK_HOME:-}}"
if [ -z "$ndk" ]; then
    echo "set NDK_HOME or ANDROID_NDK_HOME to the Android NDK" >&2
    exit 2
fi
# Cargo on Windows wants D:/... rather than Git Bash's /d/...
if command -v cygpath >/dev/null; then ndk="$(cygpath -m "$ndk")"; fi
prebuilt=("$ndk"/toolchains/llvm/prebuilt/*)
bin="${prebuilt[0]}/bin"
if [ ! -d "$bin" ]; then
    echo "no LLVM toolchain under $ndk/toolchains/llvm/prebuilt" >&2
    exit 2
fi
case "$bin" in
    *windows*) clang_ext=.cmd exe_ext=.exe ;;
    *) clang_ext= exe_ext= ;;
esac
# API 26 is the floor for AAudio, which cpal's Android backend uses; it must
# match the app's minSdk.
api=26
env_target="${target//-/_}"
upper_target="$(echo "$env_target" | tr '[:lower:]' '[:upper:]')"
export "CARGO_TARGET_${upper_target}_LINKER=$bin/$target$api-clang$clang_ext"
export "CC_$env_target=$bin/$target$api-clang$clang_ext"
export "AR_$env_target=$bin/llvm-ar$exe_ext"

lib="$here/rust/target/$target/$profile/libmusic_ffi.so"
shim="$here/rust/target/$target/$profile/ytdlp_shim"
app="$here/app/app/src/main"

(cd "$here/rust" && cargo build -j 2 --target "$target" "${flags[@]}")
# A separate workspace member, built explicitly: it is not a dependency of
# music-ffi, so the build above does not produce it.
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
