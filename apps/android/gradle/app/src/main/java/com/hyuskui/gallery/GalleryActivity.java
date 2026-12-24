package com.hyuskui.gallery;

import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.SurfaceHolder;

import androidx.core.splashscreen.SplashScreen;

import dev.gpui.mobile.GpuiInputActivity;

/**
 * gpui-mobile's NativeActivity with IME, which never shows a black window at launch.
 *
 * NativeActivity hands its window surface to Rust, so nothing draws in the window until wgpu has
 * set up and GPUI has presented a frame. This holds the splash screen until that first frame
 * (gpui-mobile's own GpuiActivity lets go once its renderer exists, which can be seconds before),
 * and tells Android the window is drawn only once GPUI has presented a frame for it.
 */
public class GalleryActivity extends GpuiInputActivity {
    /**
     * How long Android waits for GPUI's redraw before showing the window anyway. A repaint takes
     * a frame on a phone, but seconds on a busy emulator.
     */
    private static final long REDRAW_TIMEOUT_MS = 4000;
    private static final long POLL_MS = 8;

    private final Handler handler = new Handler(Looper.getMainLooper());

    @Override protected void onCreate(Bundle state) {
        SplashScreen.installSplashScreen(this).setKeepOnScreenCondition(() -> presents() == 0);
        super.onCreate(state);
    }

    /**
     * Back that GPUI leaves unhandled (Back on the demo list) sends the app to the background, the
     * way Android 12 and later treat any root activity, so it comes back warm instead of destroyed.
     */
    @SuppressWarnings("deprecation")
    @Override public void onBackPressed() {
        moveTaskToBack(true);
    }

    /**
     * GPUI starts once per process, on the thread it first ran on. If this activity is destroyed
     * anyway, the process lives on and a new activity in it would start GPUI on a new thread, which
     * GPUI refuses with a panic. Ending the process makes the next launch a cold start. The
     * manifest's configChanges keeps configuration changes, such as an app language, from getting
     * here.
     */
    @Override protected void onDestroy() {
        super.onDestroy();
        android.os.Process.killProcess(android.os.Process.myPid());
    }

    /**
     * Android calls this when it wants the window drawn, as when the splash screen lets go, and
     * shows the window when drawingFinished runs. gpui-mobile does not repaint on it, and a frame it
     * presented before the window was shown can be lost, so ask GPUI for a new frame and wait for it.
     */
    @Override public void surfaceRedrawNeededAsync(SurfaceHolder holder, Runnable drawingFinished) {
        surfaceRedrawNeeded(holder);
        final long before = requestRedraw();
        final long deadline = SystemClock.uptimeMillis() + REDRAW_TIMEOUT_MS;
        handler.post(new Runnable() {
            @Override public void run() {
                if (presents() > before || SystemClock.uptimeMillis() >= deadline) {
                    drawingFinished.run();
                } else {
                    handler.postDelayed(this, POLL_MS);
                }
            }
        });
    }

    private static long presents() {
        try {
            return nativePresents();
        } catch (UnsatisfiedLinkError error) {
            // The library is not loaded yet.
            return 0;
        }
    }

    private static long requestRedraw() {
        try {
            return nativeRequestRedraw();
        } catch (UnsatisfiedLinkError error) {
            return 0;
        }
    }

    /** Frames GPUI has presented, counted by src/lib.rs. */
    private static native long nativePresents();

    /** Asks GPUI for a fresh frame; returns the present count to wait past. */
    private static native long nativeRequestRedraw();
}
