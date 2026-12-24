package dev.hyuskui.push;

import android.content.Context;
import android.util.Log;

import com.google.firebase.FirebaseApp;
import com.google.firebase.messaging.FirebaseMessaging;
import com.google.firebase.messaging.FirebaseMessagingService;
import com.google.firebase.messaging.RemoteMessage;

import org.json.JSONException;
import org.json.JSONObject;

import java.util.Map;

/**
 * Firebase Cloud Messaging for registry/android/push.rs, kept apart from HyuskuiPush.java so an
 * app that only needs local notifications can leave Firebase out.
 *
 * Firebase starts itself from the google_app_id, google_api_key, gcm_defaultSenderId and
 * project_id string resources, which the app's Gradle file makes from your google-services.json
 * (see /docs/android/push). Without them FCM stays off and register() says why.
 */
public final class HyuskuiFirebase {
    private static final String TAG = "HyuskuiPush";

    private HyuskuiFirebase() {}

    /** Called by HyuskuiPush.register through reflection. */
    public static void register(Context context) {
        if (FirebaseApp.getApps(context).isEmpty() && FirebaseApp.initializeApp(context) == null) {
            HyuskuiPush.registerFailed(
                    "FCM is off: this build has no Firebase config. Add your google-services.json and rebuild.", true);
            return;
        }
        FirebaseMessaging.getInstance().getToken().addOnCompleteListener(task -> {
            if (task.isSuccessful() && task.getResult() != null) {
                HyuskuiPush.token(task.getResult());
            } else {
                Exception e = task.getException();
                String why = e == null ? "unknown error" : e.getMessage();
                // SERVICE_NOT_AVAILABLE: no Google Play services, or no network.
                HyuskuiPush.registerFailed("FCM couldn't give a token: " + why, false);
            }
        });
    }

    /** Hears new tokens and messages. Declared in the manifest with the MESSAGING_EVENT filter. */
    public static final class MessagingService extends FirebaseMessagingService {
        @Override
        public void onNewToken(String token) {
            HyuskuiPush.token(token);
        }

        /**
         * Data messages always arrive here; notification messages only while the app is in the
         * foreground (in the background the system shows them itself). Either way it shows and
         * reports the notification as one sent from this device would be.
         */
        @Override
        public void onMessageReceived(RemoteMessage message) {
            Map<String, String> data = message.getData();
            RemoteMessage.Notification shown = message.getNotification();
            String title = shown != null && shown.getTitle() != null ? shown.getTitle() : data.get("title");
            String body = shown != null && shown.getBody() != null ? shown.getBody() : data.get("body");
            if (title == null && body == null) {
                Log.i(TAG, "FCM data message with no title or body: not shown");
                return;
            }
            try {
                String id = message.getMessageId() != null ? message.getMessageId() : String.valueOf(System.nanoTime());
                JSONObject notification = new JSONObject()
                        .put("id", id)
                        .put("title", title == null ? "" : title)
                        .put("body", body == null ? "" : body)
                        .put("data", new JSONObject(data))
                        .put("remote", true);
                HyuskuiPush.deliver(getApplicationContext(), notification);
            } catch (JSONException ignored) {
            }
        }
    }
}
