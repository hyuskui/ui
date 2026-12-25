plugins {
    id("com.android.application")
}

// gpui-mobile's Java host classes ship inside the crate. run-android.sh passes the checkout cargo
// resolved, so the Java and the Rust always come from the same revision.
val gpuiMobile = file(
    providers.gradleProperty("gpuiMobileDir").orNull
        ?: error("Pass -PgpuiMobileDir=<gpui-mobile checkout>; run-android.sh does this."),
)

android {
    namespace = "com.example.myapp"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.example.myapp"
        minSdk = 26
        targetSdk = 36
        // `cargo hyuskui deploy` passes -PversionCode and -PversionName.
        versionCode = providers.gradleProperty("versionCode").orNull?.toInt() ?: 1
        versionName = providers.gradleProperty("versionName").orNull ?: "0.1.0"
        ndk { abiFilters += listOf("arm64-v8a") }
    }

    // No signingConfig for release: `cargo hyuskui deploy` signs the bundle with your upload key.

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
            java.srcDir(File(gpuiMobile, "src/android/java"))
        }
    }

    // cargo-ndk copies every shared library cargo builds, gpui-mobile's too, but it is linked into
    // libmyapp.so already and nothing loads it.
    packaging { jniLibs { excludes += "**/libgpui_mobile.so" } }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    lint { abortOnError = false }
}

dependencies {
    // HyuskuiActivity holds the splash screen until GPUI's first frame is on screen.
    implementation("androidx.core:core-splashscreen:1.0.1")
}
