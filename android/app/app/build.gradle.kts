// AGP 9 compiles Kotlin itself; no separate Kotlin plugin. The Compose
// compiler plugin works with that built-in Kotlin (T16, D2).
plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

// Set in gradle.properties; also the version RuntimeSetup's layout check names.
val youtubedlAndroidVersion = providers.gradleProperty("youtubedlAndroidVersion").get()
// T20: the app's version, set once in gradle.properties; Settings > About
// shows it through BuildConfig.
val appVersionName = providers.gradleProperty("appVersionName").get()
val appVersionCode = providers.gradleProperty("appVersionCode").get().toInt()
// One ABI per APK. Debug defaults to the emulator (x86_64), release to the
// phone (arm64-v8a, after `build-rust.sh arm64 release`). `-PappAbi=...`
// overrides both: `-PappAbi=arm64-v8a` for a debug build on the phone,
// `-PappAbi=x86_64` for a release-like APK (R8, release signing) for the
// emulator smoke test (after `build-rust.sh x86_64 ...`).
val appAbi = providers.gradleProperty("appAbi").orNull

// T20: the user-owned release key (L10) lives outside the repo, as these
// Gradle properties in Gradle's user home (GRADLE_USER_HOME/gradle.properties).
// A missing one fails only release tasks (checkReleaseSigning below), so a
// machine without the key still configures and builds debug.
val releaseSigningProperties = listOf(
    "MUSIC_APP_RELEASE_STORE_FILE",
    "MUSIC_APP_RELEASE_STORE_PASSWORD",
    "MUSIC_APP_RELEASE_KEY_ALIAS",
    "MUSIC_APP_RELEASE_KEY_PASSWORD",
).associateWith { providers.gradleProperty(it).orNull?.takeIf(String::isNotBlank) }
val missingReleaseSigning = releaseSigningProperties.filterValues { it == null }.keys.toList()

android {
    namespace = "com.kiza2.musicapp"
    compileSdk = 37

    defaultConfig {
        applicationId = "com.kiza2.musicapp"
        // AAudio, which cpal's Android backend uses.
        minSdk = 26
        targetSdk = 37
        versionCode = appVersionCode
        versionName = appVersionName
        buildConfigField("String", "YOUTUBEDL_ANDROID_VERSION", "\"$youtubedlAndroidVersion\"")
    }

    signingConfigs {
        create("release") {
            if (missingReleaseSigning.isEmpty()) {
                storeFile = file(releaseSigningProperties.getValue("MUSIC_APP_RELEASE_STORE_FILE")!!)
                storePassword = releaseSigningProperties.getValue("MUSIC_APP_RELEASE_STORE_PASSWORD")
                keyAlias = releaseSigningProperties.getValue("MUSIC_APP_RELEASE_KEY_ALIAS")
                keyPassword = releaseSigningProperties.getValue("MUSIC_APP_RELEASE_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        debug {
            ndk { abiFilters += appAbi ?: "x86_64" }
        }
        release {
            ndk { abiFilters += appAbi ?: "arm64-v8a" }
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.getByName("release")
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

val checkReleaseSigning = tasks.register("checkReleaseSigning") {
    val missing = missingReleaseSigning
    doLast {
        if (missing.isNotEmpty()) {
            throw GradleException(
                "Release signing: missing Gradle properties ${missing.joinToString()}. " +
                    "Set them in GRADLE_USER_HOME/gradle.properties (the key is user-owned, never in the repo).",
            )
        }
    }
}
tasks.configureEach {
    if (name == "preReleaseBuild") dependsOn(checkReleaseSigning)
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
    // cleartext CRL fetches revocation checks need (upstream #221). Only
    // reached over JNI, so proguard-rules.pro keeps it from R8.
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

    // T21: JVM unit tests (`testDebugUnitTest`) of the update check's pure
    // half. android.jar's org.json is a stub off the device, so the tests get
    // the reference implementation; the app uses the platform's.
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20250517")
}
