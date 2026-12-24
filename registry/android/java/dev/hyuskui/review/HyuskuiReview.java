package dev.hyuskui.review;

import android.app.Activity;
import android.util.Log;

import com.google.android.gms.tasks.Task;
import com.google.android.play.core.review.ReviewException;
import com.google.android.play.core.review.ReviewInfo;
import com.google.android.play.core.review.ReviewManager;
import com.google.android.play.core.review.ReviewManagerFactory;

import java.util.HashMap;

/**
 * The Google Play In-App Review flow for registry/android/review.rs.
 *
 * <p>Rust starts the flow with {@link #request}, which returns a request id, then polls
 * {@link #take}. Play decides whether the card appears and never says whether it did or what the
 * person chose, so "ok" means only that the flow ran. Apps Play didn't install (sideloaded,
 * emulator, debug) usually get "ok" with nothing shown, or an error when the Play Store is missing.
 * Answers: "ok" or "error\t&lt;code&gt;\t&lt;message&gt;".
 */
public final class HyuskuiReview {
    private static final String TAG = "HyuskuiReview";

    private static final Object lock = new Object();
    private static final HashMap<Integer, String> answers = new HashMap<>();
    private static int nextId = 1;

    private HyuskuiReview() {}

    public static int request(final Activity activity) {
        final int id;
        synchronized (lock) {
            id = nextId++;
        }
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    start(activity, id);
                } catch (Throwable t) {
                    Log.w(TAG, "Couldn't start the review flow", t);
                    answer(id, "error\t-100\t" + t);
                }
            }
        });
        return id;
    }

    /** The answer to request {@code id}, or null while the flow is still running. */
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

    private static void start(final Activity activity, final int id) {
        final ReviewManager manager = ReviewManagerFactory.create(activity);
        manager.requestReviewFlow().addOnCompleteListener(new com.google.android.gms.tasks.OnCompleteListener<ReviewInfo>() {
            @Override
            public void onComplete(Task<ReviewInfo> request) {
                if (!request.isSuccessful()) {
                    Exception e = request.getException();
                    int code = e instanceof ReviewException ? ((ReviewException) e).getErrorCode() : -100;
                    Log.i(TAG, "Play couldn't start the review flow: " + code, e);
                    answer(id, "error\t" + code + "\t" + (e != null ? e.getMessage() : ""));
                    return;
                }
                manager.launchReviewFlow(activity, request.getResult())
                        .addOnCompleteListener(new com.google.android.gms.tasks.OnCompleteListener<Void>() {
                            @Override
                            public void onComplete(Task<Void> launch) {
                                Log.i(TAG, "Review flow finished");
                                answer(id, "ok");
                            }
                        });
            }
        });
    }
}
