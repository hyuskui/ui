package dev.hyuskui.secure;

import android.os.Bundle;

import androidx.annotation.NonNull;
import androidx.biometric.BiometricManager;
import androidx.biometric.BiometricPrompt;
import androidx.core.content.ContextCompat;
import androidx.fragment.app.FragmentActivity;

/**
 * A see-through Activity that hosts BiometricPrompt for {@link HyuskuiSecure}. BiometricPrompt
 * needs a FragmentActivity, which the app's NativeActivity is not. It opens over the app, shows
 * the prompt at once, hands the result back by request id and closes. It always answers, even if
 * the system ends it, so Rust is never left waiting.
 *
 * Declare it in the manifest, not exported, with configChanges so rotating doesn't restart it.
 */
public class HyuskuiSecurePrompt extends FragmentActivity {
    static final String EXTRA_ID = "dev.hyuskui.secure.id";

    private int id;
    private boolean answered;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        id = getIntent().getIntExtra(EXTRA_ID, 0);
        // Left in PROMPTS until answered, so an instance recreated after a configuration change
        // asks again rather than finding nothing.
        final HyuskuiSecure.Pending pending = HyuskuiSecure.PROMPTS.get(id);
        if (pending == null) {
            // Recreated after the process died, or opened by mistake: nothing to ask.
            // Nobody is waiting, and request ids start again at 1 in a new process: don't answer.
            answered = true;
            finish();
            return;
        }
        pending.shown = true;

        BiometricPrompt.PromptInfo.Builder info = new BiometricPrompt.PromptInfo.Builder()
            .setTitle(pending.title)
            .setAllowedAuthenticators(pending.authenticators)
            // A protected read already says why; don't ask to confirm after a face match.
            .setConfirmationRequired(false);
        if (pending.subtitle != null && !pending.subtitle.isEmpty()) info.setSubtitle(pending.subtitle);
        // The device credential brings its own way out; a biometric-only prompt needs Cancel.
        if ((pending.authenticators & BiometricManager.Authenticators.DEVICE_CREDENTIAL) == 0) {
            info.setNegativeButtonText(getString(android.R.string.cancel));
        }

        BiometricPrompt prompt = new BiometricPrompt(this, ContextCompat.getMainExecutor(this),
            new BiometricPrompt.AuthenticationCallback() {
                @Override
                public void onAuthenticationSucceeded(@NonNull BiometricPrompt.AuthenticationResult result) {
                    answered = true;
                    HyuskuiSecure.PROMPTS.remove(id);
                    HyuskuiSecure.succeeded(id, pending, result);
                    finish();
                }

                @Override
                public void onAuthenticationFailed() {
                    // A finger or face that didn't match. The prompt says so and lets them try
                    // again; it ends with onAuthenticationError (lockout or cancel) if they don't.
                }

                @Override
                public void onAuthenticationError(int code, @NonNull CharSequence message) {
                    answered = true;
                    HyuskuiSecure.PROMPTS.remove(id);
                    HyuskuiSecure.errored(id, code);
                    finish();
                }
            });

        if (pending.cipher != null) {
            prompt.authenticate(info.build(), new BiometricPrompt.CryptoObject(pending.cipher));
        } else {
            prompt.authenticate(info.build());
        }
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        if (!answered && !isChangingConfigurations()) {
            answered = true;
            HyuskuiSecure.PROMPTS.remove(id);
            HyuskuiSecure.answer(id, HyuskuiSecure.CANCELLED);
        }
    }

    @Override
    public void finish() {
        super.finish();
        overridePendingTransition(0, 0);
    }
}
