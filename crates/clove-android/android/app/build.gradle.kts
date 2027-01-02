// Packs the Rust library, which `build.ps1` puts into `src/main/jniLibs`, into an APK.

import java.util.Properties

plugins {
    id("com.android.application")
}

// Where Cargo checked out gpui-mobile, whose Java classes the app is built with.
val gpuiMobile = providers.gradleProperty("gpuiMobile").get()

// The version of the app stands in one place, where its changelog is.
val appVersion = providers
    .fileContents(layout.projectDirectory.file("../../../clove-mobile/Cargo.toml"))
    .asText
    .map { Regex("""(?m)^version = "(.+)"""").find(it)!!.groupValues[1] }

// The key of the releases lives outside the repository. Every update has to be signed with the
// same one, or Android refuses it.
val releaseKey = providers.environmentVariable("KIRANFIN_HOME")
    .orElse(providers.systemProperty("user.home").map { "$it/.kiranfin" })
    .map { file("$it/keys/de.kiranfin.clovemail") }
    .get()

android {
    namespace = "de.kiranfin.clovemail"
    compileSdk = 36

    defaultConfig {
        // Cannot change after the first install.
        applicationId = "de.kiranfin.clovemail"
        minSdk = 31
        // From 35 on Android draws the app from edge to edge.
        targetSdk = 35
        // Counted by the store, which offers an update only for a higher number.
        versionCode = providers.gradleProperty("versionCode").map(String::toInt).getOrElse(1)
        versionName = appVersion.get()
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    signingConfigs {
        // Without the key or its password the build of a release fails. It never falls back
        // to the debug key, which could not be changed later without losing all data.
        create("release") {
            val secrets = Properties()
            releaseKey.resolve("signing.properties")
                .takeIf { it.exists() }
                ?.reader()
                ?.use(secrets::load)
            storeFile = releaseKey.resolve("release.jks")
            storePassword = secrets.getProperty("storePassword")
            keyAlias = "release"
            keyPassword = storePassword
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.getByName("release")
            isMinifyEnabled = false
        }
        // Installed over USB beside the real app, with data and passwords of its own.
        create("dev") {
            initWith(getByName("release"))
            applicationIdSuffix = ".dev"
            signingConfig = signingConfigs.getByName("debug")
            matchingFallbacks += "release"
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    packaging {
        // The fork builds its own library beside ours, which already holds all of it.
        jniLibs {
            excludes += "**/libgpui_mobile.so"
        }
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
            java.srcDir("$gpuiMobile/src/android/java")
            java.srcDir("$gpuiMobile/src/packages/clipboard/java")
        }
    }
}

dependencies {
    // Has to be the version of the crate `rustls-platform-verifier-android` in Cargo.lock.
    implementation("org.rustls:rustls-platform-verifier:0.2.0")
    implementation("androidx.core:core:1.12.0")
    implementation("androidx.core:core-splashscreen:1.0.1")
}
