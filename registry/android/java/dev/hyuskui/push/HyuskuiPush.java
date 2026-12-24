package dev.hyuskui.push;

import android.Manifest;
import android.app.Activity;
import android.app.AlarmManager;
import android.app.Application;
import android.app.Fragment;
import android.app.FragmentManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.util.Log;

import org.json.JSONException;
import org.json.JSONObject;

import java.util.Map;
import java.util.concurrent.ConcurrentLinkedQueue;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Notifications for registry/android/push.rs: the POST_NOTIFICATIONS permission, a notification
 * channel, local notifications scheduled with AlarmManager, and taps. FCM lives apart in
 * HyuskuiFirebase.java, so an app without Firebase can leave that file out.
 *
 * Everything that happens becomes a JSON event in a queue; nativeWake, bound by Rust when it
 * starts, tells GPUI's thread to take them. Events that arrive before Rust starts (the tap that
 * launched the app, a token FCM handed over at startup) wait in the queue.
 */
public final class HyuskuiPush {
    private static final String TAG = "HyuskuiPush";
    static final String PREFS = "hyuskui.push";
    private static final String SCHEDULED = "scheduled:";
    private static final String ASKED = "asked";
    private static final String LAUNCH_MESSAGE = "launch_message";
    private static final String CHANNEL_ID = "channel_id";
    private static final String CHANNEL_NAME = "channel_name";
    private static final String FRAGMENT = "hyuskui-push-permission";
    static final String EXTRA_NOTIFICATION = "dev.hyuskui.push.notification";

    private static final ConcurrentLinkedQueue<String> EVENTS = new ConcurrentLinkedQueue<>();
    private static final AtomicInteger STARTED = new AtomicInteger();
    private static volatile boolean listening;

    private HyuskuiPush() {}

    /**
     * Rust is listening: creates the channel, notes which activities are on screen, and reports
     * an FCM notification the system showed whose tap launched the app.
     */
    public static void start(Activity activity, String channelId, String channelName) {
        Context context = activity.getApplicationContext();
        prefs(context).edit().putString(CHANNEL_ID, channelId).putString(CHANNEL_NAME, channelName).apply();
        ensureChannel(context);
        if (!listening) {
            activity.getApplication().registerActivityLifecycleCallbacks(new Foreground());
            // This activity was already started when Rust came up.
            STARTED.incrementAndGet();
            listening = true;
            // A notification FCM showed by itself opens the launcher activity with its data as
            // extras, marked by google.message_id. Recents hands the same intent back later, even
            // after the process is gone, so each message counts once. Any app can open the launcher
            // with the same extras, so the tap is marked unverified.
            Intent intent = activity.getIntent();
            Bundle extras = intent == null ? null : intent.getExtras();
            String message = extras == null ? null : extras.getString("google.message_id");
            SharedPreferences prefs = prefs(context);
            if (message != null && !message.equals(prefs.getString(LAUNCH_MESSAGE, null))) {
                prefs.edit().putString(LAUNCH_MESSAGE, message).apply();
                JSONObject notification = fromExtras(extras);
                try {
                    notification.put("unverified", true);
                } catch (JSONException ignored) {
                }
                emit(tapEvent(notification, true));
            }
        }
        wake();
    }

    /** The events waiting for Rust as a JSON array, or null when there are none. */
    public static String take() {
        StringBuilder out = new StringBuilder();
        for (String event; (event = EVENTS.poll()) != null; ) {
            out.append(out.length() == 0 ? "[" : ",").append(event);
        }
        return out.length() == 0 ? null : out.append(']').toString();
    }

    /** Reports the permission, asking first when {@code prompt} is set. */
    public static void permission(final Activity activity, final int request, boolean prompt) {
        String status = status(activity);
        if (!prompt || !"not_determined".equals(status) || Build.VERSION.SDK_INT < 33) {
            emitPermission(request, status);
            return;
        }
        activity.runOnUiThread(new Runnable() {
            @Override public void run() {
                FragmentManager fragments = activity.getFragmentManager();
                PermissionFragment fragment = new PermissionFragment();
                Bundle args = new Bundle();
                args.putInt("request", request);
                fragment.setArguments(args);
                fragments.beginTransaction().add(fragment, FRAGMENT + request).commitAllowingStateLoss();
            }
        });
    }

    /**
     * "granted", "denied", or "not_determined" when Android will still show its prompt: before
     * the first answer, and once more after a first "Don't allow".
     */
    static String status(Activity activity) {
        NotificationManager manager = activity.getSystemService(NotificationManager.class);
        if (Build.VERSION.SDK_INT < 33) {
            return manager.areNotificationsEnabled() ? "granted" : "denied";
        }
        if (activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) {
            // Granted, then turned off for the app in Settings.
            return manager.areNotificationsEnabled() ? "granted" : "denied";
        }
        if (!prefs(activity).getBoolean(ASKED, false)) return "not_determined";
        return activity.shouldShowRequestPermissionRationale(Manifest.permission.POST_NOTIFICATIONS)
                ? "not_determined" : "denied";
    }

    private static void emitPermission(int request, String status) {
        try {
            emit(new JSONObject().put("type", "permission").put("request", request).put("status", status));
        } catch (JSONException ignored) {
        }
    }

    /** Asks FCM for a registration token, if Firebase is in this build. */
    public static void register(Activity activity) {
        try {
            Class.forName("dev.hyuskui.push.HyuskuiFirebase")
                    .getMethod("register", Context.class)
                    .invoke(null, activity.getApplicationContext());
        } catch (ClassNotFoundException missing) {
            registerFailed("FCM isn't in this build. Add HyuskuiFirebase.java and firebase-messaging.", true);
        } catch (Exception e) {
            registerFailed("FCM couldn't start: " + e, false);
        }
    }

    static void registerFailed(String error, boolean unavailable) {
        Log.w(TAG, "Push registration failed: " + error);
        try {
            emit(new JSONObject().put("type", "register_failed").put("error", error).put("unavailable", unavailable));
        } catch (JSONException ignored) {
        }
    }

    static void token(String token) {
        try {
            emit(new JSONObject().put("type", "token").put("value", token));
        } catch (JSONException ignored) {
        }
    }

    /** Schedules {"id", "title", "body", "delay", "data"} and answers {"type": "scheduled"}. */
    public static void schedule(Activity activity, int request, String json) {
        JSONObject answer = new JSONObject();
        try {
            answer.put("type", "scheduled").put("request", request);
            JSONObject spec = new JSONObject(json);
            String id = spec.getString("id");
            long at = System.currentTimeMillis() + Math.round(spec.optDouble("delay", 0) * 1000);
            spec.put("at", at);
            spec.remove("delay");
            Context context = activity.getApplicationContext();
            prefs(context).edit().putString(SCHEDULED + id, spec.toString()).apply();
            arm(context, spec);
        } catch (Exception e) {
            try {
                answer.put("error", "The notification couldn't be scheduled: " + e.getMessage());
            } catch (JSONException ignored) {
            }
        }
        emit(answer);
    }

    /**
     * Sets the alarm for a scheduled notification. Inexact, so it needs no exact-alarm permission:
     * Android may hold it for a few minutes to save battery, longer in Doze.
     */
    static void arm(Context context, JSONObject spec) throws JSONException {
        AlarmManager alarms = context.getSystemService(AlarmManager.class);
        alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, spec.getLong("at"), alarm(context, spec.getString("id")));
    }

    private static PendingIntent alarm(Context context, String id) {
        Intent intent = new Intent(context, HyuskuiPushReceiver.class)
                .setAction(HyuskuiPushReceiver.FIRE)
                .putExtra(HyuskuiPushReceiver.EXTRA_ID, id);
        return PendingIntent.getBroadcast(context, id.hashCode(), intent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
    }

    /** Cancels a scheduled notification and removes it if it showed. */
    public static void cancel(Activity activity, String id) {
        Context context = activity.getApplicationContext();
        prefs(context).edit().remove(SCHEDULED + id).apply();
        context.getSystemService(AlarmManager.class).cancel(alarm(context, id));
        context.getSystemService(NotificationManager.class).cancel(id, 0);
    }

    /** The app's notification settings. */
    public static void openSettings(Activity activity) {
        Intent intent = new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
                .putExtra(Settings.EXTRA_APP_PACKAGE, activity.getPackageName())
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        activity.startActivity(intent);
    }

    /** A scheduled notification that is due, or null if it was cancelled. */
    static JSONObject takeScheduled(Context context, String id) {
        SharedPreferences prefs = prefs(context);
        String json = prefs.getString(SCHEDULED + id, null);
        prefs.edit().remove(SCHEDULED + id).apply();
        try {
            return json == null ? null : new JSONObject(json);
        } catch (JSONException e) {
            return null;
        }
    }

    /** Sets the alarms again after a reboot or an update, which clear them. */
    static void rearm(Context context) {
        for (Map.Entry<String, ?> entry : prefs(context).getAll().entrySet()) {
            if (!entry.getKey().startsWith(SCHEDULED)) continue;
            try {
                arm(context, new JSONObject((String) entry.getValue()));
            } catch (Exception e) {
                Log.w(TAG, "Couldn't restore " + entry.getKey(), e);
            }
        }
    }

    /**
     * A notification to show now, from an alarm or FCM: {"id", "title", "body", "data", "remote"}.
     * One policy on both platforms: in the foreground it also reaches on_notification, and it
     * still shows as a banner.
     */
    static void deliver(Context context, JSONObject notification) {
        if (listening && STARTED.get() > 0) {
            try {
                emit(new JSONObject().put("type", "received").put("notification", notification));
            } catch (JSONException ignored) {
            }
        }
        show(context, notification);
    }

    private static void show(Context context, JSONObject n) {
        ensureChannel(context);
        String id = n.optString("id");
        Intent open = new Intent(context, HyuskuiPushActivity.class)
                .putExtra(EXTRA_NOTIFICATION, n.toString())
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        // A distinct request code per notification, or a second one would reuse the first's data.
        PendingIntent tap = PendingIntent.getActivity(context, id.hashCode(), open,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        Notification notification = new Notification.Builder(context, channelId(context))
                .setSmallIcon(smallIcon(context))
                .setContentTitle(n.optString("title"))
                .setContentText(n.optString("body"))
                .setStyle(new Notification.BigTextStyle().bigText(n.optString("body")))
                .setContentIntent(tap)
                .setAutoCancel(true)
                .build();
        context.getSystemService(NotificationManager.class).notify(id, 0, notification);
    }

    /** The app's own notification icon, res/drawable/hyuskui_notification, if it has one. */
    private static int smallIcon(Context context) {
        int icon = context.getResources().getIdentifier("hyuskui_notification", "drawable", context.getPackageName());
        return icon != 0 ? icon : android.R.drawable.ic_dialog_info;
    }

    static String channelId(Context context) {
        return prefs(context).getString(CHANNEL_ID, "hyuskui.push");
    }

    private static void ensureChannel(Context context) {
        NotificationChannel channel = new NotificationChannel(channelId(context),
                prefs(context).getString(CHANNEL_NAME, "Notifications"), NotificationManager.IMPORTANCE_HIGH);
        // Creating a channel that exists changes only its name: the user's choices stay.
        context.getSystemService(NotificationManager.class).createNotificationChannel(channel);
    }

    /** A tap reached HyuskuiPushActivity. Before Rust listens, it is the tap that launched the app. */
    static void tapped(JSONObject notification) {
        emit(tapEvent(notification, !listening));
    }

    private static JSONObject tapEvent(JSONObject notification, boolean launched) {
        try {
            return new JSONObject().put("type", "tapped").put("launched", launched).put("notification", notification);
        } catch (JSONException e) {
            return new JSONObject();
        }
    }

    /** An FCM message's extras as a notification: its data, without FCM's own keys. */
    static JSONObject fromExtras(Bundle extras) {
        JSONObject data = new JSONObject();
        JSONObject n = new JSONObject();
        try {
            for (String key : extras.keySet()) {
                Object value = extras.get(key);
                if (!(value instanceof String)) continue;
                if (key.startsWith("google.") || key.startsWith("gcm.") || key.equals("from")
                        || key.equals("collapse_key") || key.startsWith(EXTRA_NOTIFICATION)) continue;
                data.put(key, value);
            }
            n.put("id", extras.getString("google.message_id", ""))
                    .put("title", extras.getString("gcm.notification.title", data.optString("title")))
                    .put("body", extras.getString("gcm.notification.body", data.optString("body")))
                    .put("data", data)
                    .put("remote", true);
        } catch (JSONException ignored) {
        }
        return n;
    }

    static void emit(JSONObject event) {
        EVENTS.add(event.toString());
        wake();
    }

    private static void wake() {
        if (!listening) return;
        try {
            nativeWake();
        } catch (UnsatisfiedLinkError notYet) {
            // Rust binds nativeWake when it starts; it takes the queue then.
        }
    }

    static SharedPreferences prefs(Context context) {
        return context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    private static native void nativeWake();

    /** Counts started activities, so a notification knows whether the app is on screen. */
    private static final class Foreground implements Application.ActivityLifecycleCallbacks {
        @Override public void onActivityStarted(Activity activity) {
            STARTED.incrementAndGet();
        }

        @Override public void onActivityStopped(Activity activity) {
            if (STARTED.decrementAndGet() < 0) STARTED.set(0);
        }

        @Override public void onActivityCreated(Activity activity, Bundle state) {}
        @Override public void onActivityResumed(Activity activity) {}
        @Override public void onActivityPaused(Activity activity) {}
        @Override public void onActivitySaveInstanceState(Activity activity, Bundle state) {}
        @Override public void onActivityDestroyed(Activity activity) {}
    }

    /**
     * NativeActivity never hears onRequestPermissionsResult, so a fragment with no view asks and
     * hears the answer, then removes itself.
     */
    public static final class PermissionFragment extends Fragment {
        @Override public void onCreate(Bundle saved) {
            super.onCreate(saved);
            if (saved != null) return;
            prefs(getActivity()).edit().putBoolean(ASKED, true).apply();
            requestPermissions(new String[] {Manifest.permission.POST_NOTIFICATIONS}, 0x5055);
        }

        @Override public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] results) {
            Activity activity = getActivity();
            if (activity != null) emitPermission(getArguments().getInt("request"), status(activity));
            if (getFragmentManager() != null) {
                getFragmentManager().beginTransaction().remove(this).commitAllowingStateLoss();
            }
        }
    }
}
