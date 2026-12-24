package dev.hyuskui.push;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;

import org.json.JSONException;
import org.json.JSONObject;

/**
 * Receives notification taps for registry/android/push.rs. A notification this app shows opens it
 * with the notification's JSON; an FCM notification sent with
 * {@code click_action: "dev.hyuskui.push.OPEN"} opens it with the message's data as extras. Keep it
 * unexported (android:exported="false"): both come from inside the app, and no other app can
 * start it with a made-up tap. The payload is still the sender's text, so URLs go through the
 * deep link Router.
 *
 * It never shows a window: it hands the tap to Rust, brings the app's launcher activity to the
 * front, which starts the app if it wasn't running, and finishes.
 */
public class HyuskuiPushActivity extends Activity {
    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        Intent intent = getIntent();
        // Recents and a recreated activity hand back the intent that started it: not a new tap.
        boolean replayed = state != null || (intent.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0;
        if (!replayed) {
            JSONObject notification = notification(intent);
            if (notification != null) HyuskuiPush.tapped(notification);
        }
        Intent launch = getPackageManager().getLaunchIntentForPackage(getPackageName());
        if (launch != null) startActivity(launch);
        finish();
        overridePendingTransition(0, 0);
    }

    private static JSONObject notification(Intent intent) {
        String json = intent.getStringExtra(HyuskuiPush.EXTRA_NOTIFICATION);
        if (json != null) {
            try {
                return new JSONObject(json);
            } catch (JSONException e) {
                return null;
            }
        }
        Bundle extras = intent.getExtras();
        return extras == null ? null : HyuskuiPush.fromExtras(extras);
    }
}
