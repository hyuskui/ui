package dev.hyuskui.push;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

import org.json.JSONException;
import org.json.JSONObject;

/**
 * Shows a scheduled notification when its alarm goes off, and sets the alarms again after a reboot
 * or an app update, which clear them. Not exported: only AlarmManager and the system reach it.
 */
public class HyuskuiPushReceiver extends BroadcastReceiver {
    static final String FIRE = "dev.hyuskui.push.FIRE";
    static final String EXTRA_ID = "dev.hyuskui.push.id";

    @Override
    public void onReceive(Context context, Intent intent) {
        String action = intent.getAction();
        if (FIRE.equals(action)) {
            JSONObject spec = HyuskuiPush.takeScheduled(context, intent.getStringExtra(EXTRA_ID));
            if (spec == null) return;
            try {
                JSONObject notification = new JSONObject()
                        .put("id", spec.getString("id"))
                        .put("title", spec.optString("title"))
                        .put("body", spec.optString("body"))
                        .put("data", spec.optJSONObject("data") == null ? new JSONObject() : spec.getJSONObject("data"))
                        .put("remote", false);
                HyuskuiPush.deliver(context, notification);
            } catch (JSONException ignored) {
            }
        } else if (Intent.ACTION_BOOT_COMPLETED.equals(action) || Intent.ACTION_MY_PACKAGE_REPLACED.equals(action)) {
            HyuskuiPush.rearm(context);
        }
    }
}
