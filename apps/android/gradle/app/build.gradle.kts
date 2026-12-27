plugins {
    id("com.android.application")
}

// gpui-mobile's Java host classes ship inside the crate. run-emulator.sh passes the checkout cargo
// resolved, so the Java and the Rust always come from the same revision.
val gpuiMobile = file(
    providers.gradleProperty("gpuiMobileDir").orNull
        ?: error("Pass -PgpuiMobileDir=<gpui-mobile checkout>; run-emulator.sh does this."),
)

// registry/android/push.rs: Firebase starts itself from four string resources. They come from your
// Firebase project's google-services.json, read here without the google-services plugin: put it at
// app/google-services.json (git ignores it) or pass -PgoogleServicesJson=<path>. Without one the
// app builds with FCM off, and local notifications still work.
val googleServices: Map<String, String> = run {
    val path = providers.gradleProperty("googleServicesJson").orNull
    val json = if (path != null) file(path) else file("google-services.json")
    if (!json.exists()) {
        logger.lifecycle("FCM is off: no google-services.json (app/google-services.json or -PgoogleServicesJson).")
        return@run emptyMap()
    }
    @Suppress("UNCHECKED_CAST")
    val root = groovy.json.JsonSlurper().parse(json) as Map<String, Any?>
    val project = root["project_info"] as Map<String, Any?>
    val clients = root["client"] as List<Map<String, Any?>>
    val packageOf = { c: Map<String, Any?> ->
        ((c["client_info"] as Map<String, Any?>)["android_client_info"] as Map<String, Any?>)["package_name"]
    }
    // The client for this app's package, as the plugin picks it.
    val client = clients.firstOrNull { packageOf(it) == "com.hyuskui.gallery" } ?: clients.first()
    val keys = client["api_key"] as List<Map<String, Any?>>
    mapOf(
        "google_app_id" to (client["client_info"] as Map<String, Any?>)["mobilesdk_app_id"].toString(),
        "google_api_key" to keys.first()["current_key"].toString(),
        "gcm_defaultSenderId" to project["project_number"].toString(),
        "project_id" to project["project_id"].toString(),
    )
}

android {
    namespace = "com.hyuskui.gallery"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.hyuskui.gallery"
        minSdk = 26
        targetSdk = 36
        versionCode = providers.gradleProperty("versionCode").orNull?.toInt() ?: 1
        versionName = providers.gradleProperty("versionName").orNull ?: "0.1.0"
        ndk { abiFilters += listOf("arm64-v8a") }
        googleServices.forEach { (name, value) -> resValue("string", name, value) }
    }

    // cargo ndk copies every cdylib it builds into jniLibs, gpui-mobile's own included. Nothing
    // loads that one: GalleryActivity loads only the manifest's lib_name, which links gpui-mobile
    // in statically.
    packaging { jniLibs { excludes += "**/libgpui_mobile.so" } }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
            java.srcDir(File(gpuiMobile, "src/android/java"))
            // The Java helpers of registry/android/play_billing.rs, qr_scanner.rs, deep_links.rs,
            // keystore.rs, haptics.rs, share.rs, review.rs, push.rs and nfc.rs.
            java.srcDir("../../../../registry/android/java")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    // The Firebase config above arrives as resValue strings.
    buildFeatures { resValues = true }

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
    // Firebase Cloud Messaging, for registry/android/push.rs (HyuskuiFirebase.java). Its manifest
    // adds the INTERNET and WAKE_LOCK permissions.
    implementation("com.google.firebase:firebase-messaging:26.0.3")
}
