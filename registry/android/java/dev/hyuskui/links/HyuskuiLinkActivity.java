package dev.hyuskui.links;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.nfc.NdefMessage;
import android.nfc.NdefRecord;
import android.nfc.NfcAdapter;
import android.os.Bundle;
import android.os.Parcelable;

import java.util.Arrays;
import java.util.concurrent.ConcurrentLinkedQueue;

/**
 * Receives the app's deep links for registry/android/deep_links.rs: custom scheme links,
 * verified https App Links, and links on NFC tags tapped to the phone (NDEF_DISCOVERED). The
 * manifest's link intent filters point here instead of at the GPUI
 * activity, so links work whatever activity hosts GPUI (gpui-mobile's GpuiInputActivity, its
 * GpuiActivity or your own) and need no change to it.
 *
 * It never shows a window: it keeps the link for Rust, brings the app's launcher activity to the
 * front, which starts the app if it wasn't running, and finishes. Rust takes the links on GPUI's
 * thread; nativeWake, bound by Rust when it starts listening, tells it there is one.
 */
public class HyuskuiLinkActivity extends Activity {
    private static final ConcurrentLinkedQueue<String> LINKS = new ConcurrentLinkedQueue<>();

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        Intent intent = getIntent();
        // Recents and a recreated activity hand back the intent that started it: not a new link.
        boolean replayed = state != null
                || (intent.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0;
        String link = replayed ? null : link(intent);
        if (link != null) {
            keep(link);
        }
        Intent launch = getPackageManager().getLaunchIntentForPackage(getPackageName());
        if (launch != null) {
            startActivity(launch);
        }
        finish();
        overridePendingTransition(0, 0);
    }

    /** The link an intent opens, or null. */
    private static String link(Intent intent) {
        boolean tag = NfcAdapter.ACTION_NDEF_DISCOVERED.equals(intent.getAction());
        if (!tag && !Intent.ACTION_VIEW.equals(intent.getAction())) return null;
        Uri data = intent.getData();
        if (data != null) return data.toString();
        return tag ? tagLink(intent) : null;
    }

    /** The first URI record on the tag, for a tag intent without data. */
    @SuppressWarnings("deprecation")
    private static String tagLink(Intent intent) {
        Parcelable[] messages = intent.getParcelableArrayExtra(NfcAdapter.EXTRA_NDEF_MESSAGES);
        if (messages == null) return null;
        for (Parcelable message : messages) {
            if (!(message instanceof NdefMessage)) continue;
            for (NdefRecord record : ((NdefMessage) message).getRecords()) {
                // Only URI records: toUri() also makes one up for app and other external records.
                boolean uri = record.getTnf() == NdefRecord.TNF_ABSOLUTE_URI
                        || (record.getTnf() == NdefRecord.TNF_WELL_KNOWN
                                && Arrays.equals(record.getType(), NdefRecord.RTD_URI));
                Uri link = uri ? record.toUri() : null;
                if (link != null) return link.toString();
            }
        }
        return null;
    }

    /** The links waiting for Rust, one per line, or null if there are none. */
    public static String take() {
        StringBuilder out = new StringBuilder();
        for (String link; (link = LINKS.poll()) != null; ) {
            if (out.length() > 0) out.append('\n');
            out.append(link);
        }
        return out.length() == 0 ? null : out.toString();
    }

    private static void keep(String link) {
        // Rust reads the links one per line, so a link with a line break in it could pass as two.
        for (int i = 0; i < link.length(); i++) {
            if (link.charAt(i) < 0x20 || link.charAt(i) == 0x7f) return;
        }
        LINKS.add(link);
        try {
            nativeWake();
        } catch (UnsatisfiedLinkError notYet) {
            // Rust isn't listening yet, as at a cold launch: it takes the link when it starts.
        }
    }

    private static native void nativeWake();
}
