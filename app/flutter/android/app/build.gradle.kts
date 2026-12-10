plugins {
    id("com.android.application")
    id("kotlin-android")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "dev.sigrelay.sigrelay_memory"
    compileSdk = 36
    buildToolsVersion = "36.0.0"
    ndkVersion = "28.2.13676358"

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets.getByName("profile").jniLibs.srcDir("build/native-libs")

    defaultConfig {
        applicationId = "dev.sigrelay.sigrelay_memory"
        minSdk = 28
        targetSdk = 36
        ndk { abiFilters += "arm64-v8a" }
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    buildTypes {
        getByName("profile") {
            isDebuggable = true // fixed PROTO profile export prerequisite, verified in APK
        }
    }

    signingConfigs {
        getByName("debug") {
            storeFile = file(requireNotNull(System.getenv("SIGRELAY_DEV_KEYSTORE")))
        }
    }

}

flutter {
    source = "../.."
}

// This memory-only development shell has no release configuration.
androidComponents {
    beforeVariants(selector().withBuildType("release")) { variant ->
        variant.enable = false
    }
}
tasks.register("verifyReleaseIsolation") {
    doLast {
        check(tasks.findByName("assembleRelease") == null) { "Release variant enabled" }
    }
}

kotlin { compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) } }
