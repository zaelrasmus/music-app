// AGP 9 compiles Kotlin itself; no separate Kotlin plugin. The Compose
// compiler plugin works with that built-in Kotlin (T16, D2).
plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

// Set in gradle.properties; also the version RuntimeSetup's layout check names.
val youtubedlAndroidVersion = providers.gradleProperty("youtubedlAndroidVersion").get()

android {
    namespace = "com.kiza2.musicapp"
    compileSdk = 37

    defaultConfig {
        applicationId = "com.kiza2.musicapp"
        // AAudio, which cpal's Android backend uses.
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = "0.1"
        buildConfigField("String", "YOUTUBEDL_ANDROID_VERSION", "\"$youtubedlAndroidVersion\"")
        ndk {
            // One ABI per APK: the emulator by default, a phone with
            // `-PappAbi=arm64-v8a` (after `build-rust.sh arm64 release`).
            abiFilters += listOf(project.findProperty("appAbi")?.toString() ?: "x86_64")
        }
    }

    buildFeatures {
        buildConfig = true
        compose = true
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

fun rustlsPlatformVerifierVersion(): String {
    val crate = "rustls-platform-verifier-android"
    val lines = file("../../rust/Cargo.lock").readLines()
    val at = lines.indexOfFirst { it.trim() == "name = \"$crate\"" }
    check(at >= 0) { "$crate not found in android/rust/Cargo.lock" }
    return lines[at + 1].trim().removePrefix("version = \"").removeSuffix("\"")
}

dependencies {
    // UniFFI's Kotlin bindings load the library through JNA.
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    // Called over JNI by rustls-platform-verifier (reqwest's TLS on Android);
    // the repository is set up in settings.gradle.kts. Must be the exact
    // version of the `rustls-platform-verifier-android` crate the Rust side
    // linked, so it is read from the lock file. Its manifest permits the
    // cleartext CRL fetches revocation checks need (upstream #221). R8 must
    // keep org.rustls.platformverifier.** once minification is on (T20).
    implementation("org.rustls:rustls-platform-verifier:${rustlsPlatformVerifierVersion()}")
    // ffmpeg does not ship a complete dependency closure to exec standalone
    // (missing libcrypto/libssl/libexpat/libandroid-posix-semaphore); the
    // python package supplies them, same as upstream's own YoutubeDL.execute().
    implementation("io.github.junkfood02.youtubedl-android:ffmpeg:$youtubedlAndroidVersion")
    implementation("io.github.junkfood02.youtubedl-android:library:$youtubedlAndroidVersion")
    // 0.5: MediaSessionService + SimpleBasePlayer for background playback and
    // notification controls. media3-common brings guava (Futures).
    implementation("androidx.media3:media3-session:1.11.1")
    implementation("androidx.media3:media3-common:1.11.1")
    // T16 (D2): Jetpack Compose with Material 3; the BOM sets every
    // androidx.compose version (2026.09.00: Compose 1.12.1, Material3 1.4.0).
    implementation(platform("androidx.compose:compose-bom:2026.09.00"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.0")
    // collectAsStateWithLifecycle: the screens stop collecting core state
    // while the activity is in the background.
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.0")
    // T17: each bottom tab keeps its own back stack, scroll and ViewModel
    // (the loaded list), and the full player is a destination above them.
    implementation("androidx.navigation:navigation-compose:2.10.2")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.11.0")
}
