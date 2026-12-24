package dev.hyuskui.share;

import android.app.Activity;
import android.app.Application;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.Parcelable;
import android.util.Log;

import androidx.core.content.ContextCompat;

import java.security.SecureRandom;
import java.util.HashMap;

/**
 * The Android Sharesheet for registry/android/share.rs.
 *
 * <p>Rust opens the sheet with {@link #share}, which returns a request id, then polls
 * {@link #take} until the sheet closes. Android never calls into Rust.
 *
 * <p>Android says which app was picked, through the chooser's IntentSender, but not when the
 * sheet is dismissed. So the request also ends when this activity comes back to the front with
 * nothing picked. Answers: "shared\t&lt;package&gt;", "unknown" or "error\t&lt;message&gt;".
 *
 * <p>The pick arrives as a broadcast. The receiver isn't exported on any API level
 * (ContextCompat adds a signature permission below API 33), and each sheet carries a random
 * nonce, so no other app can report a pick.
 */
public final class HyuskuiShare {
    private static final String TAG = "HyuskuiShare";
    private static final String CHOSEN = "dev.hyuskui.share.CHOSEN";
    /** How long after coming back to wait for a pick that hasn't arrived yet. */
    private static final long SETTLE_MS = 500;
    private static final String NONCE = "dev.hyuskui.share.NONCE";
    private static final SecureRandom random = new SecureRandom();

    private static final Object lock = new Object();
    private static final HashMap<Integer, String> answers = new HashMap<>();
    private static int nextId = 1;

    // The open sheet's request, touched on the UI thread only.
    private static int open = 0;
    private static long nonce;
    private static String chosen;
    private static boolean left;
    private static boolean listening;

    private HyuskuiShare() {}

    /** Opens the share sheet. Empty strings are left out. */
    public static int share(final Activity activity, final String text, final String url, final String subject) {
        final int id;
        synchronized (lock) {
            id = nextId++;
        }
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    open(activity, id, text, url, subject);
                } catch (Throwable t) {
                    Log.w(TAG, "Couldn't open the share sheet", t);
                    answer(id, "error\t" + t.getMessage());
                }
            }
        });
        return id;
    }

    /** The answer to request {@code id}, or null while the sheet is still open. */
    public static String take(int id) {
        synchronized (lock) {
            return answers.remove(id);
        }
    }

    private static void answer(int id, String text) {
        synchronized (lock) {
            answers.put(id, text);
        }
    }

    private static void open(Activity activity, int id, String text, String url, String subject) {
        listen(activity);
        if (open != 0) {
            // A sheet that never reported back: end it before opening the next.
            answer(open, "unknown");
        }
        StringBuilder body = new StringBuilder();
        if (!text.isEmpty()) body.append(text);
        if (!url.isEmpty()) body.append(body.length() > 0 ? "\n" : "").append(url);

        Intent send = new Intent(Intent.ACTION_SEND);
        send.setType("text/plain");
        send.putExtra(Intent.EXTRA_TEXT, body.toString());
        if (!subject.isEmpty()) {
            send.putExtra(Intent.EXTRA_SUBJECT, subject);
            // The Sharesheet's preview shows it as the title.
            send.putExtra(Intent.EXTRA_TITLE, subject);
        }

        nonce = random.nextLong();
        Intent picked = new Intent(CHOSEN).setPackage(activity.getPackageName()).putExtra(NONCE, nonce);
        int flags = PendingIntent.FLAG_UPDATE_CURRENT;
        // The system fills in the chosen app, so the intent must be mutable.
        if (Build.VERSION.SDK_INT >= 31) flags |= PendingIntent.FLAG_MUTABLE;
        PendingIntent callback = PendingIntent.getBroadcast(activity, id, picked, flags);

        open = id;
        chosen = null;
        left = false;
        activity.startActivity(Intent.createChooser(send, null, callback.getIntentSender()));
    }

    /** Listens once for picks and for the activity coming back. */
    private static void listen(Activity activity) {
        if (listening) return;
        listening = true;
        Context app = activity.getApplicationContext();
        BroadcastReceiver receiver = new BroadcastReceiver() {
            @Override
            public void onReceive(Context context, Intent intent) {
                String target;
                try {
                    if (open == 0 || intent.getLongExtra(NONCE, 0) != nonce) return;
                    Parcelable component = intent.getParcelableExtra(Intent.EXTRA_CHOSEN_COMPONENT);
                    target = component instanceof ComponentName ? ((ComponentName) component).getPackageName() : "";
                } catch (RuntimeException e) {
                    // Extras that don't unparcel.
                    Log.w(TAG, "Ignored a malformed pick", e);
                    return;
                }
                Log.d(TAG, "Shared to " + target);
                chosen = target;
                finish();
            }
        };
        IntentFilter filter = new IntentFilter(CHOSEN);
        ContextCompat.registerReceiver(app, receiver, filter, ContextCompat.RECEIVER_NOT_EXPORTED);
        ((Application) app).registerActivityLifecycleCallbacks(new Application.ActivityLifecycleCallbacks() {
            @Override
            public void onActivityPaused(Activity a) {
                if (open != 0) left = true;
            }

            @Override
            public void onActivityResumed(Activity a) {
                if (open == 0 || !left) return;
                final int id = open;
                // A pick's broadcast can land just after the activity is back.
                new Handler(Looper.getMainLooper()).postDelayed(new Runnable() {
                    @Override
                    public void run() {
                        if (open == id) finish();
                    }
                }, SETTLE_MS);
            }

            @Override public void onActivityCreated(Activity a, Bundle b) {}
            @Override public void onActivityStarted(Activity a) {}
            @Override public void onActivityStopped(Activity a) {}
            @Override public void onActivitySaveInstanceState(Activity a, Bundle b) {}
            @Override public void onActivityDestroyed(Activity a) {}
        });
    }

    private static void finish() {
        if (open == 0) return;
        answer(open, chosen != null ? "shared\t" + chosen : "unknown");
        open = 0;
        nonce = 0;
        chosen = null;
        left = false;
    }
}
