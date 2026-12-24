plugins {
    id("com.android.application")
}

// gpui-mobile's Java host classes ship inside the crate. run-emulator.sh passes the checkout cargo
// resolved, so the Java and the Rust always come from the same revision.
val gpuiMobile = file(
    providers.gradleProperty("gpuiMobileDir").orNull
        ?: error("Pass -PgpuiMobileDir=<gpui-mobile checkout>; run-emulator.sh does this."),
)

android {
    namespace = "com.hyuskui.gallery"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.hyuskui.gallery"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += listOf("arm64-v8a") }
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
            java.srcDir(File(gpuiMobile, "src/android/java"))
            // The Java helpers of registry/android/play_billing.rs, qr_scanner.rs, deep_links.rs,
            // keystore.rs, haptics.rs, share.rs and review.rs.
            java.srcDir("../../../../registry/android/java")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    lint { abortOnError = false }
}

dependencies {
    // GalleryActivity holds the splash screen until GPUI's first frame is on screen.
    implementation("androidx.core:core-splashscreen:1.0.1")
    // Google Play Billing, for registry/android/play_billing.rs. Its manifest adds the BILLING
    // permission.
    implementation("com.android.billingclient:billing:9.2.1")
    // ZXing reads QR codes for registry/android/qr_scanner.rs: plain Java, no Play Services.
    implementation("com.google.zxing:core:3.5.3")
    // BiometricPrompt for registry/android/keystore.rs; it brings androidx.fragment for the
    // FragmentActivity that hosts the prompt.
    implementation("androidx.biometric:biometric:1.1.0")
    // ContextCompat.registerReceiver, for registry/android/share.rs: an unexported receiver on
    // every API level.
    implementation("androidx.core:core:1.13.1")
    // Google Play's In-App Review card, for registry/android/review.rs.
    implementation("com.google.android.play:review:2.0.2")
}
