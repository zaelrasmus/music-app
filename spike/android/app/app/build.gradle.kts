// AGP 9 compiles Kotlin itself; no separate Kotlin plugin.
plugins {
    id("com.android.application")
}

android {
    namespace = "com.kiza2.musicspike"
    compileSdk = 37

    defaultConfig {
        applicationId = "com.kiza2.musicspike"
        // AAudio, which cpal's Android backend uses.
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = "0.1"
        ndk {
            // One ABI per APK: the emulator by default, a phone with
            // `-PspikeAbi=arm64-v8a` (after `build-rust.sh arm64 release`).
            abiFilters += listOf(project.findProperty("spikeAbi")?.toString() ?: "x86_64")
        }
    }

    packaging {
        jniLibs {
            // youtubedl-android's ffmpeg ships as lib*.so files that are
            // really an executable and a zipped lib dir (see FFmpeg.kt); both
            // need a real extracted file under applicationInfo.nativeLibraryDir,
            // not the compressed-in-APK mmap AGP defaults to.
            useLegacyPackaging = true
        }
    }
}

dependencies {
    // UniFFI's Kotlin bindings load the library through JNA.
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    // ffmpeg does not ship a complete dependency closure to exec standalone
    // (missing libcrypto/libssl/libexpat/libandroid-posix-semaphore); the
    // python package supplies them, same as upstream's own YoutubeDL.execute().
    implementation("io.github.junkfood02.youtubedl-android:ffmpeg:0.18.1")
    implementation("io.github.junkfood02.youtubedl-android:library:0.18.1")
    // 0.5: MediaSessionService + SimpleBasePlayer for background playback and
    // notification controls. media3-common brings guava (Futures).
    implementation("androidx.media3:media3-session:1.11.1")
    implementation("androidx.media3:media3-common:1.11.1")
}
