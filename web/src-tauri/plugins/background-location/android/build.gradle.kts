import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.lucasmace.backgroundlocation"
    compileSdk = 37

    defaultConfig {
        minSdk = 21

        consumerProguardFiles("consumer-rules.pro")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

dependencies {

    implementation("androidx.core:core-ktx:1.9.0")
    implementation("androidx.appcompat:appcompat:1.6.0")
    // Runs our job every ~15 minutes, even when the app is closed.
    implementation("androidx.work:work-runtime-ktx:2.10.0")
    // Google's battery-friendly location service (uses GPS, Wi-Fi and cell towers).
    implementation("com.google.android.gms:play-services-location:21.3.0")
    // Lets Kotlin code wait for Google's location result with `await()`.
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-play-services:1.9.0")
    implementation(project(":tauri-android"))
}
