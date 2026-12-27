package dev.hyuskui.nfc;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.nfc.FormatException;
import android.nfc.NdefMessage;
import android.nfc.NfcAdapter;
import android.nfc.Tag;
import android.nfc.TagLostException;
import android.nfc.tech.MifareClassic;
import android.nfc.tech.Ndef;
import android.nfc.tech.NdefFormatable;
import android.nfc.tech.TagTechnology;
import android.provider.Settings;
import android.util.Log;

import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ConcurrentLinkedQueue;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;

/**
 * NFC for registry/android/nfc.rs: reads and writes NDEF tags with reader mode, which is on only
 * while a read or write runs.
 *
 * <p>Each request has an id from Rust. Tag I/O happens on the binder thread Android calls with the
 * tag; the result waits in a queue, and nativeWake, bound by Rust, tells GPUI's thread to take it.
 * Before reader mode goes off, the tag is ignored until it leaves, or Android would dispatch it as
 * soon as it's written and open its link.
 */
public final class HyuskuiNfc {
    private static final String TAG = "HyuskuiNfc";

    // Statuses, as registry/android/nfc.rs reads them.
    private static final int OK = 0, LOST = 1, NOT_NDEF = 2, READ_ONLY = 3, TOO_LARGE = 4, INVALID = 5,
            FAILED = 6;

    private static final int FLAGS = NfcAdapter.FLAG_READER_NFC_A | NfcAdapter.FLAG_READER_NFC_B
            | NfcAdapter.FLAG_READER_NFC_F | NfcAdapter.FLAG_READER_NFC_V;

    /** How long the handled tag must be out of range before Android sees it again. */
    private static final int DEBOUNCE_MS = 1000;
    /** How long reader mode stays on when the tag couldn't be ignored. */
    private static final long LINGER_MS = 1500;

    /** The id of the request waiting for a tag, or 0. */
    private static final AtomicLong current = new AtomicLong();

    private static final ConcurrentLinkedQueue<byte[]> RESULTS = new ConcurrentLinkedQueue<>();

    private HyuskuiNfc() {}

    /** 0: no NFC hardware. 1: turned off. 2: ready. */
    public static int availability(Context context) {
        NfcAdapter adapter = NfcAdapter.getDefaultAdapter(context);
        return adapter == null ? 0 : adapter.isEnabled() ? 2 : 1;
    }

    /** Waits for a tag to read, or to write {@code message} (NDEF bytes) to when it isn't null. */
    public static void start(final Activity activity, final long id, final byte[] message) {
        current.set(id);
        activity.runOnUiThread(() -> {
            if (current.get() != id) return;
            final AtomicBoolean claimed = new AtomicBoolean();
            try {
                NfcAdapter.getDefaultAdapter(activity).enableReaderMode(activity, tag -> {
                    if (current.get() != id || !claimed.compareAndSet(false, true)) return;
                    handle(activity, id, tag, message);
                }, FLAGS, null);
            } catch (RuntimeException e) {
                Log.w(TAG, "Couldn't start reader mode", e);
                if (current.compareAndSet(id, 0)) publish(result(id, FAILED, false, -1, 0, reason(e)));
            }
        });
    }

    /** Ends the request that's waiting. Rust has already answered it. */
    public static void cancel(final Activity activity) {
        current.set(0);
        activity.runOnUiThread(() -> stop(activity));
    }

    /** The next result for Rust, or null. */
    public static byte[] take() {
        return RESULTS.poll();
    }

    public static void openSettings(Activity activity) {
        launch(activity, new Intent(Settings.ACTION_NFC_SETTINGS));
    }

    /** Opens a web link. Tags hold anyone's input, so other schemes are refused. */
    public static boolean openLink(Activity activity, String link) {
        Uri uri = Uri.parse(link).normalizeScheme();
        if (!"https".equals(uri.getScheme()) && !"http".equals(uri.getScheme())) return false;
        launch(activity, new Intent(Intent.ACTION_VIEW, uri).addCategory(Intent.CATEGORY_BROWSABLE));
        return true;
    }

    private static void launch(final Activity activity, final Intent intent) {
        activity.runOnUiThread(() -> {
            try {
                activity.startActivity(intent);
            } catch (ActivityNotFoundException | SecurityException e) {
                Log.w(TAG, "Nothing to open " + intent.getAction(), e);
            }
        });
    }

    private static void stop(Activity activity) {
        // A newer request may have started since this was posted: leave its reader mode on.
        if (current.get() != 0) return;
        NfcAdapter adapter = NfcAdapter.getDefaultAdapter(activity);
        if (adapter == null) return;
        try {
            adapter.disableReaderMode(activity);
        } catch (RuntimeException e) {
            Log.w(TAG, "Couldn't stop reader mode", e);
        }
    }

    /** Runs on a binder thread. */
    private static void handle(final Activity activity, long id, Tag tag, byte[] message) {
        byte[] result;
        try {
            result = message == null ? read(id, tag) : write(id, tag, message);
        } catch (TagLostException | SecurityException e) {
            // SecurityException: "Tag is out of date", it left and came back.
            result = result(id, LOST, false, -1, 0, null);
        } catch (FormatException e) {
            result = result(id, INVALID, false, -1, 0, null);
        } catch (IOException | RuntimeException e) {
            Log.w(TAG, "Tag I/O failed", e);
            result = result(id, FAILED, false, -1, 0, reason(e));
        }
        // One step, so a request started meanwhile is never cleared.
        boolean wanted = current.compareAndSet(id, 0);
        // A newer request has reader mode on: nothing to clean up, and no one to tell.
        if (!wanted && current.get() != 0) return;
        // Cancelled while the tag was being handled: still ignore it, so a write that had already
        // happened doesn't open its link.
        boolean ignored = false;
        try {
            ignored = NfcAdapter.getDefaultAdapter(activity).ignore(tag, DEBOUNCE_MS, null, null);
        } catch (RuntimeException e) {
            Log.w(TAG, "Couldn't ignore the tag", e);
        }
        final boolean done = ignored;
        activity.runOnUiThread(() -> {
            if (done) {
                stop(activity);
            } else {
                activity.getWindow().getDecorView().postDelayed(() -> stop(activity), LINGER_MS);
            }
        });
        if (wanted && result != null) publish(result);
    }

    private static byte[] read(long id, Tag tag) throws IOException, FormatException {
        Ndef ndef = Ndef.get(tag);
        if (ndef == null) {
            // Blank and not yet formatted: empty, and writing formats it.
            if (NdefFormatable.get(tag) != null) return result(id, OK, true, -1, 0, null);
            return result(id, NOT_NDEF, false, -1, 0, null);
        }
        try {
            ndef.connect();
            NdefMessage message = ndef.getNdefMessage();
            return result(id, OK, ndef.isWritable(), ndef.getMaxSize(), kind(ndef),
                    message == null ? null : message.toByteArray());
        } catch (IOException e) {
            throw lost(ndef, e);
        } finally {
            close(ndef);
        }
    }

    /** Null if the request was cancelled before anything was written. */
    private static byte[] write(long id, Tag tag, byte[] bytes) throws IOException, FormatException {
        NdefMessage message = new NdefMessage(bytes);
        Ndef ndef = Ndef.get(tag);
        if (ndef != null) {
            try {
                ndef.connect();
                int capacity = ndef.getMaxSize();
                if (!ndef.isWritable()) return result(id, READ_ONLY, false, capacity, kind(ndef), null);
                if (bytes.length > capacity) return result(id, TOO_LARGE, true, capacity, kind(ndef), null);
                if (current.get() != id) return null;
                ndef.writeNdefMessage(message);
                return result(id, OK, true, capacity, kind(ndef), null);
            } catch (IOException e) {
                throw lost(ndef, e);
            } finally {
                close(ndef);
            }
        }
        NdefFormatable blank = NdefFormatable.get(tag);
        if (blank == null) return result(id, NOT_NDEF, false, -1, 0, null);
        try {
            blank.connect();
            if (current.get() != id) return null;
            blank.format(message);
            return result(id, OK, true, -1, 0, null);
        } catch (IOException e) {
            throw lost(blank, e);
        } finally {
            close(blank);
        }
    }

    /**
     * Connecting and writing throw a plain IOException when the tag leaves: asked before the tag is
     * closed, it says whether that's what happened.
     */
    private static IOException lost(TagTechnology tech, IOException e) {
        return tech.isConnected() ? e : new TagLostException();
    }

    /** 1 to 4: an NFC Forum tag type. 5: MIFARE Classic. 0: Android doesn't say. */
    private static int kind(Ndef ndef) {
        String type = ndef.getType();
        if (Ndef.NFC_FORUM_TYPE_1.equals(type)) return 1;
        if (Ndef.NFC_FORUM_TYPE_2.equals(type)) return 2;
        if (Ndef.NFC_FORUM_TYPE_3.equals(type)) return 3;
        if (Ndef.NFC_FORUM_TYPE_4.equals(type)) return 4;
        for (String tech : ndef.getTag().getTechList()) {
            if (MifareClassic.class.getName().equals(tech)) return 5;
        }
        return 0;
    }

    /**
     * id (8 bytes), status, writable, capacity (4 bytes, -1 unknown), kind, then the NDEF message
     * read, or the reason a FAILED request failed.
     */
    private static byte[] result(long id, int status, boolean writable, int capacity, int kind, byte[] data) {
        int length = data == null ? 0 : data.length;
        ByteBuffer out = ByteBuffer.allocate(15 + length);
        out.putLong(id).put((byte) status).put((byte) (writable ? 1 : 0)).putInt(capacity).put((byte) kind);
        if (data != null) out.put(data);
        return out.array();
    }

    private static byte[] reason(Exception e) {
        String message = e.getMessage();
        if (message == null) message = "Couldn't use the tag";
        return message.getBytes(StandardCharsets.UTF_8);
    }

    private static void publish(byte[] result) {
        RESULTS.add(result);
        try {
            nativeWake();
        } catch (UnsatisfiedLinkError notListening) {
            Log.w(TAG, "Rust isn't listening for tags", notListening);
        }
    }

    private static void close(TagTechnology tech) {
        try {
            tech.close();
        } catch (IOException | RuntimeException e) {
            Log.d(TAG, "Closing the tag: " + e);
        }
    }

    private static native void nativeWake();
}
