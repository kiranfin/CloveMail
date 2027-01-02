// Packs the Rust library, which `build.ps1` puts into `src/main/jniLibs`, into an APK.

plugins {
    id("com.android.application")
}

// Where Cargo checked out gpui-mobile, whose Java classes the app is built with.
val gpuiMobile = providers.gradleProperty("gpuiMobile").get()

android {
    namespace = "de.kiranfin.clovemail"
    compileSdk = 36

    defaultConfig {
        // Cannot change after the first install.
        applicationId = "de.kiranfin.clovemail"
        minSdk = 31
        // From 35 on Android draws the app from edge to edge.
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
    }

    buildTypes {
        release {
            // Signed with the key of the Android SDK until releases get their own.
            signingConfig = signingConfigs.getByName("debug")
            isMinifyEnabled = false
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
        }
    }
}

dependencies {
    // Has to be the version of the crate `rustls-platform-verifier-android` in Cargo.lock.
    implementation("org.rustls:rustls-platform-verifier:0.2.0")
    implementation("androidx.core:core:1.12.0")
    implementation("androidx.core:core-splashscreen:1.0.1")
}
