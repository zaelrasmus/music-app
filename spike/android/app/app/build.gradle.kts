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
            // The emulator only. Real-phone check adds arm64-v8a.
            abiFilters += listOf("x86_64")
        }
    }
}

dependencies {
    // UniFFI's Kotlin bindings load the library through JNA.
    implementation("net.java.dev.jna:jna:5.19.1@aar")
}
