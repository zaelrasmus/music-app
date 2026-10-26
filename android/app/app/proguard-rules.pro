# R8 keep rules for the release build (T20). Each rule names the evidence
# that made it necessary: the code it protects is reached only by name, from
# native code or reflection, which R8 cannot see.

# JNA, which the UniFFI bindings load the Rust library through. libjnidispatch
# looks up JNA's own fields and methods by name over JNI (Pointer.peer,
# Structure, Callback...). Without it: "UnsatisfiedLinkError: Can't obtain
# peer field ID for class com.sun.jna.Pointer" at Native.<clinit>.
# The second rule also covers the generated UniFFI bindings (uniffi.music_ffi):
# their RustBuffer/status/vtable Structures (fields read by name), Callbacks
# and the UniffiLib Library (native symbols bound by method name) all extend
# or implement JNA types, so they need no rule of their own; every core call
# and event in the release smoke run went through them.
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
# Keeping all of JNA keeps its desktop-only AWT helper (Native$AWT), never
# called on Android. Without it R8 stops: "Missing class java.awt.Component
# (referenced from: long com.sun.jna.Native$AWT.getComponentID...)".
-dontwarn java.awt.**

# youtubedl-android unzips its python/ffmpeg packages with commons-compress
# (ZipUtils.unzip), whose ExtraFieldUtils registers every ZipExtraField class
# and instantiates it by reflection. Without it YoutubeDL.init fails:
# "ExceptionInInitializerError ... RuntimeException: class ng is not a
# concrete class" at ExtraFieldUtils.register.
-keep class * implements org.apache.commons.compress.archivers.zip.ZipExtraField { <init>(); }

# rustls-platform-verifier (the core's reqwest TLS) finds its Kotlin half by
# name over JNI; nothing in Kotlin references it, so R8 drops the whole
# package. Rule from its README. Without it every core HTTPS call fails:
# "ClassNotFoundException: Didn't find class
# org.rustls.platformverifier.CertificateVerifier" under
# UniffiLib.uniffi_music_ffi_fn_method_core_search_yt_music.
-keep, includedescriptorclasses class org.rustls.platformverifier.** { *; }

# Rust exports this as Java_com_kiza2_musicapp_NativeInit_init, so the class
# and method names are part of the native symbol. AGP's default
# proguard-android-optimize.txt already keeps native method names (the
# mapping showed NativeInit unrenamed without this rule); kept explicit so the
# coupling to android/rust/src/native_init.rs is visible here.
-keep class com.kiza2.musicapp.NativeInit { native <methods>; }
