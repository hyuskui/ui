package dev.hyuskui.secure;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyPermanentlyInvalidatedException;
import android.security.keystore.KeyProperties;
import android.security.keystore.StrongBoxUnavailableException;
import android.security.keystore.UserNotAuthenticatedException;
import android.util.Log;

import androidx.biometric.BiometricManager;
import androidx.biometric.BiometricPrompt;

import java.io.ByteArrayOutputStream;
import java.io.DataInputStream;
import java.io.DataOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.security.InvalidKeyException;
import java.security.KeyFactory;
import java.security.KeyPairGenerator;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.security.PrivateKey;
import java.security.PublicKey;
import java.security.SecureRandom;
import java.security.spec.MGF1ParameterSpec;
import java.security.spec.X509EncodedKeySpec;
import java.util.Arrays;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;

import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;
import javax.crypto.spec.OAEPParameterSpec;
import javax.crypto.spec.PSource;
import javax.crypto.spec.SecretKeySpec;

/**
 * Secure storage and biometric authentication for registry/android/keystore.rs.
 *
 * Rust starts a request with one of the static methods, which returns a request id, then polls
 * {@link #take(int)} until the answer arrives. Keystore and file work runs on one background
 * thread, BiometricPrompt on the UI thread in {@link HyuskuiSecurePrompt}, and no Java thread ever
 * calls into Rust. An answer is a byte array: a status byte, then the value or a UTF-8 message.
 *
 * How values are kept:
 * - Unprotected items are encrypted with AES-256-GCM under one Keystore key per accessibility
 *   ("when unlocked" adds setUnlockedDeviceRequired on Android 9+). The item's name is the GCM
 *   associated data, so a file copied under another name fails to decrypt.
 * - Protected items get their own Keystore RSA-2048 key pair that needs the person to
 *   authenticate for every use of the private key. The value is encrypted with a fresh AES-256
 *   key in memory, and that key is wrapped with the public key, so storing needs no prompt.
 *   Reading unwraps it with the private key inside a BiometricPrompt CryptoObject: the Keystore
 *   (TEE or StrongBox) only performs that decryption after it has seen the match.
 * - Keys go in StrongBox when the device has one, else the TEE. Files live in
 *   getNoBackupFilesDir(), so a backup never restores ciphertext without the key it needs.
 *
 * Status bytes, shared with keystore.rs: 0 ok, 1 not found, 2 cancelled, 3 not recognized,
 * 4 locked out, 5 not enrolled, 6 not available, 7 passcode not set, 8 invalidated, 9 storage.
 */
public final class HyuskuiSecure {
    static final byte OK = 0;
    static final byte NOT_FOUND = 1;
    static final byte CANCELLED = 2;
    static final byte FAILED = 3;
    static final byte LOCKED_OUT = 4;
    static final byte NOT_ENROLLED = 5;
    static final byte NOT_AVAILABLE = 6;
    static final byte PASSCODE_NOT_SET = 7;
    static final byte INVALIDATED = 8;
    static final byte STORAGE = 9;

    private static final int PROTECT_NONE = 0;
    private static final int PROTECT_BIOMETRICS = 1;
    private static final int PROTECT_PRESENCE = 2;

    private static final String KEYSTORE = "AndroidKeyStore";
    private static final String TAG = "HyuskuiSecure";
    /** How long the prompt's Activity gets to open before the request gives up. */
    private static final long PROMPT_OPEN_MS = 5000;
    private static final String PREFIX = "dev.hyuskui.secure.";
    private static final String DATA_KEY_UNLOCKED = PREFIX + "data.unlocked";
    private static final String DATA_KEY_ALWAYS = PREFIX + "data.always";
    private static final String OAEP = "RSA/ECB/OAEPWithSHA-256AndMGF1Padding";
    /** The Keystore's OAEP uses SHA-1 for MGF1 unless told otherwise; match it in software. */
    private static final OAEPParameterSpec OAEP_SPEC = new OAEPParameterSpec(
        "SHA-256", "MGF1", MGF1ParameterSpec.SHA1, PSource.PSpecified.DEFAULT);
    private static final int FORMAT = 1;

    private static final AtomicInteger NEXT_ID = new AtomicInteger(1);
    private static final Map<Integer, byte[]> ANSWERS = new ConcurrentHashMap<>();
    private static final Set<Integer> FORGOTTEN = ConcurrentHashMap.newKeySet();
    private static final ExecutorService WORK = Executors.newSingleThreadExecutor();
    /** Prompts waiting for HyuskuiSecurePrompt, by request id. */
    static final Map<Integer, Pending> PROMPTS = new ConcurrentHashMap<>();

    private HyuskuiSecure() {}

    /** What a prompt is for, and what to do once it succeeds. */
    static final class Pending {
        final String title;
        final String subtitle;
        final int authenticators;
        /** Set for a protected read: the cipher the Keystore unlocks on a match. */
        final Cipher cipher;
        final byte[] wrapped;
        final byte[] iv;
        final byte[] sealed;
        final byte[] aad;
        /** Set on the UI thread once HyuskuiSecurePrompt has opened for it. */
        boolean shown;

        Pending(String title, String subtitle, int authenticators, Cipher cipher, byte[] wrapped, byte[] iv,
                byte[] sealed, byte[] aad) {
            this.title = title;
            this.subtitle = subtitle;
            this.authenticators = authenticators;
            this.cipher = cipher;
            this.wrapped = wrapped;
            this.iv = iv;
            this.sealed = sealed;
            this.aad = aad;
        }
    }

    // Answers

    /** The answer to request `id`, or null while it's still running. Each answer is taken once. */
    public static byte[] take(int id) {
        synchronized (ANSWERS) {
            return ANSWERS.remove(id);
        }
    }

    /** Rust stopped waiting for `id`: drop its answer now, or when it comes. */
    public static void forget(int id) {
        synchronized (ANSWERS) {
            byte[] answer = ANSWERS.remove(id);
            if (answer != null) Arrays.fill(answer, (byte) 0);
            else FORGOTTEN.add(id);
        }
    }

    static void answer(int id, byte status, byte[] data) {
        byte[] out = new byte[1 + (data == null ? 0 : data.length)];
        out[0] = status;
        if (data != null) {
            System.arraycopy(data, 0, out, 1, data.length);
            Arrays.fill(data, (byte) 0);
        }
        // One lock with forget(), so an answer can't land just after Rust gave up on it.
        synchronized (ANSWERS) {
            if (FORGOTTEN.remove(id)) {
                Arrays.fill(out, (byte) 0);
                return;
            }
            ANSWERS.put(id, out);
        }
    }

    static void answer(int id, byte status) {
        answer(id, status, null);
    }

    static void fail(int id, byte status, String message) {
        answer(id, status, message.getBytes(StandardCharsets.UTF_8));
    }

    // Availability

    /**
     * What the device can authenticate with: 0 none, 1 passcode only, then 10 + kind when ready
     * and 20 + kind when not enrolled, where kind is 1 fingerprint, 2 face, 3 iris, 4 several.
     */
    public static int availability(Activity activity) {
        BiometricManager manager = BiometricManager.from(activity);
        int strong = manager.canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_STRONG);
        int kind = kind(activity);
        if (strong == BiometricManager.BIOMETRIC_SUCCESS) return 10 + Math.max(kind, 1);
        if (strong == BiometricManager.BIOMETRIC_ERROR_NONE_ENROLLED && kind != 0) return 20 + kind;
        return passcodeSet(activity) ? 1 : 0;
    }

    private static int kind(Context context) {
        PackageManager pm = context.getPackageManager();
        boolean finger = pm.hasSystemFeature(PackageManager.FEATURE_FINGERPRINT);
        boolean face = Build.VERSION.SDK_INT >= 29 && pm.hasSystemFeature(PackageManager.FEATURE_FACE);
        boolean iris = Build.VERSION.SDK_INT >= 29 && pm.hasSystemFeature(PackageManager.FEATURE_IRIS);
        int count = (finger ? 1 : 0) + (face ? 1 : 0) + (iris ? 1 : 0);
        if (count > 1) return 4;
        if (finger) return 1;
        if (face) return 2;
        if (iris) return 3;
        return 0;
    }

    private static boolean passcodeSet(Context context) {
        android.app.KeyguardManager keyguard =
            (android.app.KeyguardManager) context.getSystemService(Context.KEYGUARD_SERVICE);
        return keyguard != null && keyguard.isDeviceSecure();
    }

    /** Whether the device can protect an item this way now, or the status that says why not. */
    private static byte canProtect(Context context, int protection) {
        if (!passcodeSet(context)) return PASSCODE_NOT_SET;
        if (protection == PROTECT_PRESENCE && Build.VERSION.SDK_INT < 30) return NOT_AVAILABLE;
        if (protection == PROTECT_BIOMETRICS) {
            int strong = BiometricManager.from(context)
                .canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_STRONG);
            if (strong == BiometricManager.BIOMETRIC_ERROR_NONE_ENROLLED) return NOT_ENROLLED;
            if (strong != BiometricManager.BIOMETRIC_SUCCESS) return NOT_AVAILABLE;
        }
        return OK;
    }

    // Requests

    /** Shows BiometricPrompt, with the device credential too when `policy` is 1. */
    public static int authenticate(final Activity activity, String title, String reason, int policy) {
        int id = NEXT_ID.getAndIncrement();
        int authenticators = BiometricManager.Authenticators.BIOMETRIC_STRONG;
        if (policy == 1) {
            // Android 9 and 10 can't pair a strong biometric with the device credential.
            authenticators = Build.VERSION.SDK_INT >= 30
                ? BiometricManager.Authenticators.BIOMETRIC_STRONG | BiometricManager.Authenticators.DEVICE_CREDENTIAL
                : BiometricManager.Authenticators.BIOMETRIC_WEAK | BiometricManager.Authenticators.DEVICE_CREDENTIAL;
        }
        int can = BiometricManager.from(activity).canAuthenticate(authenticators);
        if (can != BiometricManager.BIOMETRIC_SUCCESS) {
            answer(id, unavailable(can, activity));
            return id;
        }
        prompt(activity, id, new Pending(title, reason, authenticators, null, null, null, null, null));
        return id;
    }

    private static byte unavailable(int canAuthenticate, Context context) {
        switch (canAuthenticate) {
            case BiometricManager.BIOMETRIC_ERROR_NONE_ENROLLED:
                return passcodeSet(context) ? NOT_ENROLLED : PASSCODE_NOT_SET;
            default:
                return NOT_AVAILABLE;
        }
    }

    /**
     * Stores `value` under `key`. `protection` 0 none, 1 biometrics (invalidated when enrollment
     * changes), 2 biometrics or device credential; `accessible` 0 when unlocked, 1 after first
     * unlock. Never prompts.
     */
    public static int set(final Activity activity, final String key, final byte[] value, final int protection,
                          final int accessible) {
        final int id = NEXT_ID.getAndIncrement();
        final Context context = activity.getApplicationContext();
        WORK.execute(new Runnable() {
            @Override public void run() {
                String alias = null;
                try {
                    if (protection != PROTECT_NONE) {
                        byte can = canProtect(context, protection);
                        if (can != OK) {
                            answer(id, can);
                            return;
                        }
                    }
                    byte[] aad = aad(key, protection, accessible);
                    ByteArrayOutputStream bytes = new ByteArrayOutputStream();
                    DataOutputStream out = new DataOutputStream(bytes);
                    out.writeByte(FORMAT);
                    out.writeByte(protection);
                    out.writeByte(accessible);
                    if (protection == PROTECT_NONE) {
                        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
                        cipher.init(Cipher.ENCRYPT_MODE, dataKey(context, accessible));
                        cipher.updateAAD(aad);
                        byte[] sealed = cipher.doFinal(value);
                        writeBlock(out, cipher.getIV());
                        writeBlock(out, sealed);
                    } else {
                        // A key pair under a new alias each time, so the item it replaces stays
                        // readable until the new one is safely on disk.
                        alias = itemAlias(key) + "." + Long.toHexString(new SecureRandom().nextLong());
                        PublicKey publicKey = itemKey(context, alias, protection, accessible);
                        KeyGenerator generator = KeyGenerator.getInstance("AES");
                        generator.init(256, new SecureRandom());
                        SecretKey contentKey = generator.generateKey();
                        Cipher aes = Cipher.getInstance("AES/GCM/NoPadding");
                        aes.init(Cipher.ENCRYPT_MODE, contentKey);
                        aes.updateAAD(aad);
                        byte[] sealed = aes.doFinal(value);
                        Cipher rsa = Cipher.getInstance(OAEP);
                        rsa.init(Cipher.ENCRYPT_MODE, publicKey, OAEP_SPEC);
                        byte[] raw = contentKey.getEncoded();
                        byte[] wrapped = rsa.doFinal(raw);
                        Arrays.fill(raw, (byte) 0);
                        writeBlock(out, alias.getBytes(StandardCharsets.UTF_8));
                        writeBlock(out, wrapped);
                        writeBlock(out, aes.getIV());
                        writeBlock(out, sealed);
                    }
                    out.flush();
                    write(file(context, key), bytes.toByteArray());
                    String keep = alias;
                    alias = null;
                    try {
                        // Only now let go of the keys of the item this one replaced.
                        deleteItemKeys(key, keep);
                    } catch (Exception e) {
                        // Saved; a leftover key pair opens nothing without its file.
                        Log.w(TAG, "Couldn't delete an old key: " + e.getClass().getSimpleName());
                    }
                    answer(id, OK);
                } catch (Exception e) {
                    storage(id, "Couldn't save the item", e);
                } finally {
                    if (alias != null) {
                        try {
                            deleteKey(alias);
                        } catch (Exception ignored) {
                            // A stray key pair holds nothing without its file.
                        }
                    }
                    Arrays.fill(value, (byte) 0);
                }
            }
        });
        return id;
    }

    /** Reads `key`. A protected item shows BiometricPrompt with `reason` under `title` first. */
    public static int get(final Activity activity, final String key, final String title, final String reason) {
        final int id = NEXT_ID.getAndIncrement();
        final Context context = activity.getApplicationContext();
        WORK.execute(new Runnable() {
            @Override public void run() {
                try {
                    File file = file(context, key);
                    if (!file.exists()) {
                        answer(id, NOT_FOUND);
                        return;
                    }
                    DataInputStream in = new DataInputStream(new java.io.ByteArrayInputStream(read(file)));
                    int format = in.readByte();
                    int protection = in.readByte();
                    if (format != FORMAT) {
                        fail(id, STORAGE, "The saved item is in a format this app doesn't read.");
                        return;
                    }
                    int accessible = in.readByte();
                    byte[] aad = aad(key, protection, accessible);
                    if (protection == PROTECT_NONE) {
                        byte[] iv = readBlock(in);
                        byte[] sealed = readBlock(in);
                        String alias = accessible == 1 ? DATA_KEY_ALWAYS : DATA_KEY_UNLOCKED;
                        if (!keyStore().containsAlias(alias)) {
                            // Restored from a backup, or the app's keys were wiped.
                            invalidate(context, key);
                            answer(id, INVALIDATED);
                            return;
                        }
                        answer(id, OK, open(alias, iv, sealed, aad));
                        return;
                    }
                    String alias = new String(readBlock(in), StandardCharsets.UTF_8);
                    byte[] wrapped = readBlock(in);
                    byte[] iv = readBlock(in);
                    byte[] sealed = readBlock(in);
                    KeyStore store = keyStore();
                    if (!store.containsAlias(alias)) {
                        invalidate(context, key);
                        answer(id, INVALIDATED);
                        return;
                    }
                    Cipher rsa = Cipher.getInstance(OAEP);
                    try {
                        rsa.init(Cipher.DECRYPT_MODE, (PrivateKey) store.getKey(alias, null), OAEP_SPEC);
                    } catch (KeyPermanentlyInvalidatedException | java.security.UnrecoverableKeyException e) {
                        // Biometrics changed (or the screen lock was removed) since it was stored.
                        // Anything else (the device is locked, say) passes: keep the item.
                        if (!permanentlyInvalidated(e)) throw e;
                        invalidate(context, key);
                        answer(id, INVALIDATED);
                        return;
                    }
                    int authenticators = protection == PROTECT_BIOMETRICS
                        ? BiometricManager.Authenticators.BIOMETRIC_STRONG
                        : BiometricManager.Authenticators.BIOMETRIC_STRONG
                            | BiometricManager.Authenticators.DEVICE_CREDENTIAL;
                    int can = BiometricManager.from(context).canAuthenticate(authenticators);
                    if (can != BiometricManager.BIOMETRIC_SUCCESS) {
                        answer(id, unavailable(can, context));
                        return;
                    }
                    prompt(activity, id, new Pending(title, reason, authenticators, rsa, wrapped, iv, sealed, aad));
                } catch (Exception e) {
                    storage(id, "Couldn't read the item", e);
                }
            }
        });
        return id;
    }

    /** Whether `key` holds an item: status 0 when it does, 1 when not. Never prompts. */
    public static int contains(final Activity activity, final String key) {
        final int id = NEXT_ID.getAndIncrement();
        final Context context = activity.getApplicationContext();
        WORK.execute(new Runnable() {
            @Override public void run() {
                answer(id, file(context, key).exists() ? OK : NOT_FOUND);
            }
        });
        return id;
    }

    public static int delete(final Activity activity, final String key) {
        final int id = NEXT_ID.getAndIncrement();
        final Context context = activity.getApplicationContext();
        WORK.execute(new Runnable() {
            @Override public void run() {
                try {
                    invalidate(context, key);
                    answer(id, OK);
                } catch (Exception e) {
                    storage(id, "Couldn't delete the item", e);
                }
            }
        });
        return id;
    }

    // Prompt results, called by HyuskuiSecurePrompt on the UI thread

    static void prompt(final Activity activity, final int id, Pending pending) {
        PROMPTS.put(id, pending);
        activity.runOnUiThread(new Runnable() {
            @Override public void run() {
                Intent intent = new Intent(activity, HyuskuiSecurePrompt.class);
                intent.putExtra(HyuskuiSecurePrompt.EXTRA_ID, id);
                intent.addFlags(Intent.FLAG_ACTIVITY_NO_ANIMATION);
                try {
                    activity.startActivity(intent);
                    activity.overridePendingTransition(0, 0);
                } catch (RuntimeException e) {
                    // Not declared in the manifest.
                    if (PROMPTS.remove(id) != null) {
                        fail(id, NOT_AVAILABLE, "Couldn't show the prompt. Declare HyuskuiSecurePrompt in the manifest.");
                    }
                    return;
                }
                // Android drops an Activity start from an app in the background without saying so.
                new Handler(Looper.getMainLooper()).postDelayed(new Runnable() {
                    @Override public void run() {
                        Pending pending = PROMPTS.get(id);
                        if (pending != null && !pending.shown && PROMPTS.remove(id) != null) {
                            fail(id, NOT_AVAILABLE, "Couldn't show the prompt while the app is in the background.");
                        }
                    }
                }, PROMPT_OPEN_MS);
            }
        });
    }

    static void succeeded(int id, Pending pending, BiometricPrompt.AuthenticationResult result) {
        if (pending.cipher == null) {
            answer(id, OK);
            return;
        }
        byte[] raw = null;
        try {
            BiometricPrompt.CryptoObject crypto = result.getCryptoObject();
            Cipher rsa = crypto != null ? crypto.getCipher() : null;
            if (rsa == null) {
                fail(id, STORAGE, "The prompt didn't unlock the key.");
                return;
            }
            raw = rsa.doFinal(pending.wrapped);
            Cipher aes = Cipher.getInstance("AES/GCM/NoPadding");
            aes.init(Cipher.DECRYPT_MODE, new SecretKeySpec(raw, "AES"), new GCMParameterSpec(128, pending.iv));
            aes.updateAAD(pending.aad);
            answer(id, OK, aes.doFinal(pending.sealed));
        } catch (Exception e) {
            storage(id, "Couldn't unlock the item", e);
        } finally {
            if (raw != null) Arrays.fill(raw, (byte) 0);
        }
    }

    static void errored(int id, int code) {
        switch (code) {
            case BiometricPrompt.ERROR_USER_CANCELED:
            case BiometricPrompt.ERROR_NEGATIVE_BUTTON:
            case BiometricPrompt.ERROR_CANCELED:
            case BiometricPrompt.ERROR_TIMEOUT:
                answer(id, CANCELLED);
                break;
            case BiometricPrompt.ERROR_LOCKOUT:
            case BiometricPrompt.ERROR_LOCKOUT_PERMANENT:
                answer(id, LOCKED_OUT);
                break;
            case BiometricPrompt.ERROR_NO_BIOMETRICS:
                answer(id, NOT_ENROLLED);
                break;
            case BiometricPrompt.ERROR_NO_DEVICE_CREDENTIAL:
                answer(id, PASSCODE_NOT_SET);
                break;
            case BiometricPrompt.ERROR_HW_NOT_PRESENT:
            case BiometricPrompt.ERROR_HW_UNAVAILABLE:
                answer(id, NOT_AVAILABLE);
                break;
            default:
                answer(id, FAILED);
        }
    }

    // Keys

    private static KeyStore keyStore() throws Exception {
        KeyStore store = KeyStore.getInstance(KEYSTORE);
        store.load(null);
        return store;
    }

    private static boolean strongBox(Context context) {
        return Build.VERSION.SDK_INT >= 28
            && context.getPackageManager().hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE);
    }

    /** The AES-256-GCM key for unprotected items, made on first use. */
    private static SecretKey dataKey(Context context, int accessible) throws Exception {
        String alias = accessible == 1 ? DATA_KEY_ALWAYS : DATA_KEY_UNLOCKED;
        KeyStore store = keyStore();
        if (store.containsAlias(alias)) return (SecretKey) store.getKey(alias, null);
        boolean strong = strongBox(context);
        while (true) {
            KeyGenParameterSpec.Builder spec = new KeyGenParameterSpec.Builder(
                alias, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                .setKeySize(256)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE);
            if (Build.VERSION.SDK_INT >= 28) {
                if (accessible == 0) spec.setUnlockedDeviceRequired(true);
                if (strong) spec.setIsStrongBoxBacked(true);
            }
            try {
                KeyGenerator generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE);
                generator.init(spec.build());
                return generator.generateKey();
            } catch (Exception e) {
                if (strong && isStrongBoxUnavailable(e)) {
                    strong = false;
                    continue;
                }
                throw e;
            }
        }
    }

    /**
     * A new RSA key pair for a protected item, replacing any earlier one, and its public key as
     * a plain software key: public-key encryption never needs the Keystore or a prompt.
     */
    private static PublicKey itemKey(Context context, String alias, int protection, int accessible) throws Exception {
        boolean strong = strongBox(context);
        while (true) {
            KeyGenParameterSpec.Builder spec = new KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_DECRYPT)
                .setKeySize(2048)
                .setDigests(KeyProperties.DIGEST_SHA256)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_RSA_OAEP)
                .setUserAuthenticationRequired(true)
                // Biometrics only: a new or removed finger or face kills the key, so someone who
                // learns the PIN can't enroll their own finger and read it.
                .setInvalidatedByBiometricEnrollment(protection == PROTECT_BIOMETRICS);
            if (Build.VERSION.SDK_INT >= 30) {
                // 0: every use of the key needs its own authentication, through a CryptoObject.
                spec.setUserAuthenticationParameters(0, protection == PROTECT_BIOMETRICS
                    ? KeyProperties.AUTH_BIOMETRIC_STRONG
                    : KeyProperties.AUTH_BIOMETRIC_STRONG | KeyProperties.AUTH_DEVICE_CREDENTIAL);
            } else {
                // Before Android 11, -1 means "a biometric, for each use".
                spec.setUserAuthenticationValidityDurationSeconds(-1);
            }
            if (Build.VERSION.SDK_INT >= 28) {
                if (accessible == 0) spec.setUnlockedDeviceRequired(true);
                if (strong) spec.setIsStrongBoxBacked(true);
            }
            try {
                KeyPairGenerator generator = KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_RSA, KEYSTORE);
                generator.initialize(spec.build());
                PublicKey hardware = generator.generateKeyPair().getPublic();
                return KeyFactory.getInstance(hardware.getAlgorithm())
                    .generatePublic(new X509EncodedKeySpec(hardware.getEncoded()));
            } catch (Exception e) {
                if (strong && isStrongBoxUnavailable(e)) {
                    strong = false;
                    continue;
                }
                throw e;
            }
        }
    }

    private static boolean permanentlyInvalidated(Throwable e) {
        for (Throwable t = e; t != null; t = t.getCause()) {
            if (t instanceof KeyPermanentlyInvalidatedException) return true;
        }
        return false;
    }

    private static boolean isStrongBoxUnavailable(Exception e) {
        return Build.VERSION.SDK_INT >= 28 && (e instanceof StrongBoxUnavailableException
            || e.getCause() instanceof StrongBoxUnavailableException);
    }

    private static byte[] open(String alias, byte[] iv, byte[] sealed, byte[] aad) throws Exception {
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE, (SecretKey) keyStore().getKey(alias, null), new GCMParameterSpec(128, iv));
        cipher.updateAAD(aad);
        return cipher.doFinal(sealed);
    }

    private static String itemAlias(String key) {
        return PREFIX + "item." + hash(key);
    }

    private static void deleteKey(String alias) throws Exception {
        KeyStore store = keyStore();
        if (store.containsAlias(alias)) store.deleteEntry(alias);
    }

    private static void invalidate(Context context, String key) throws Exception {
        File file = file(context, key);
        if (file.exists() && !file.delete()) throw new IOException("Couldn't remove " + file.getName());
        deleteItemKeys(key, null);
    }

    /** Deletes every key pair made for `key` except `keep`. */
    private static void deleteItemKeys(String key, String keep) throws Exception {
        KeyStore store = keyStore();
        String prefix = itemAlias(key);
        for (String alias : java.util.Collections.list(store.aliases())) {
            if ((alias.equals(prefix) || alias.startsWith(prefix + ".")) && !alias.equals(keep)) {
                store.deleteEntry(alias);
            }
        }
    }

    /**
     * The associated data each item is sealed with: its header and its name, so a file copied
     * under another name, or with its header changed, won't open.
     */
    private static byte[] aad(String key, int protection, int accessible) {
        byte[] name = key.getBytes(StandardCharsets.UTF_8);
        byte[] out = new byte[3 + name.length];
        out[0] = FORMAT;
        out[1] = (byte) protection;
        out[2] = (byte) accessible;
        System.arraycopy(name, 0, out, 3, name.length);
        return out;
    }

    private static void storage(int id, String what, Exception e) {
        if (e instanceof UserNotAuthenticatedException) {
            answer(id, CANCELLED);
            return;
        }
        if (e instanceof InvalidKeyException && e.getMessage() != null
            && e.getMessage().contains("Keystore operation failed")) {
            // The device is locked and the key needs it unlocked (setUnlockedDeviceRequired).
            fail(id, STORAGE, "The item can't be read while the device is locked.");
            return;
        }
        // The exception names the problem, never the value.
        fail(id, STORAGE, what + ": " + e.getClass().getSimpleName()
            + (e.getMessage() != null ? " (" + e.getMessage() + ")" : ""));
    }

    // Files

    private static File file(Context context, String key) {
        File dir = new File(context.getNoBackupFilesDir(), "hyuskui-secure");
        if (!dir.exists()) dir.mkdirs();
        return new File(dir, hash(key));
    }

    private static String hash(String key) {
        try {
            byte[] digest = MessageDigest.getInstance("SHA-256").digest(key.getBytes(StandardCharsets.UTF_8));
            StringBuilder hex = new StringBuilder();
            for (int i = 0; i < 16; i++) hex.append(String.format("%02x", digest[i]));
            return hex.toString();
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    private static void writeBlock(DataOutputStream out, byte[] block) throws IOException {
        out.writeInt(block.length);
        out.write(block);
    }

    private static byte[] readBlock(DataInputStream in) throws IOException {
        int length = in.readInt();
        if (length < 0 || length > (1 << 24)) throw new IOException("A damaged item");
        byte[] block = new byte[length];
        in.readFully(block);
        return block;
    }

    /** Writes through a temporary file and a rename, so a crash never leaves half an item. */
    private static void write(File file, byte[] bytes) throws IOException {
        File tmp = new File(file.getParentFile(), file.getName() + ".tmp");
        FileOutputStream out = new FileOutputStream(tmp);
        try {
            out.write(bytes);
            out.getFD().sync();
        } finally {
            out.close();
        }
        if (!tmp.renameTo(file)) throw new IOException("Couldn't save " + file.getName());
    }

    private static byte[] read(File file) throws IOException {
        FileInputStream in = new FileInputStream(file);
        try {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buffer = new byte[4096];
            int n;
            while ((n = in.read(buffer)) > 0) out.write(buffer, 0, n);
            return out.toByteArray();
        } finally {
            in.close();
        }
    }
}
