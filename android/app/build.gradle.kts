plugins {
    id("com.android.application") version "9.3.3" apply false
    // T16: Kotlin for AGP's built-in Kotlin support and the Compose compiler,
    // one version. AGP 9.3.3 alone would bring KGP 2.2.10, but with
    // `kotlin.compiler.execution.strategy=in-process` (the build loop) the
    // compiler that runs is the one Gradle 9.7 embeds, 2.4.0, and a 2.2.10
    // Compose plugin does not load into it. Declaring 2.4.0 here makes the
    // configured Kotlin the one that compiles. Recheck on a Gradle bump.
    id("org.jetbrains.kotlin.android") version "2.4.0" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.0" apply false
}
