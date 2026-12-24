package dev.hyuskui.qr;

import android.Manifest;
import android.app.Activity;
import android.app.Fragment;
import android.app.FragmentManager;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.graphics.ImageFormat;
import android.hardware.camera2.CameraAccessException;
import android.hardware.camera2.CameraCaptureSession;
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraDevice;
import android.hardware.camera2.CameraManager;
import android.hardware.camera2.CaptureRequest;
import android.hardware.camera2.params.StreamConfigurationMap;
import android.media.Image;
import android.media.ImageReader;
import android.net.Uri;
import android.os.Handler;
import android.os.HandlerThread;
import android.provider.Settings;
import android.util.Log;
import android.util.Size;

import com.google.zxing.DecodeHintType;
import com.google.zxing.PlanarYUVLuminanceSource;
import com.google.zxing.ResultPoint;
import com.google.zxing.common.BitMatrix;
import com.google.zxing.common.DecoderResult;
import com.google.zxing.common.DetectorResult;
import com.google.zxing.common.HybridBinarizer;
import com.google.zxing.qrcode.decoder.Decoder;
import com.google.zxing.qrcode.detector.Detector;

import java.nio.ByteBuffer;
import java.util.Arrays;
import java.util.Collections;
import java.util.EnumMap;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * The camera behind registry/android/qr_scanner.rs: Camera2 frames for the preview and ZXing for
 * reading QR codes. Nothing is recorded or saved; each frame is dropped once the next arrives.
 *
 * Rust polls {@link #takeFrame()} and {@link #takeCode()} on GPUI's thread. No Java thread ever
 * calls into Rust, so the camera and decoder threads only leave their results here.
 */
public final class HyuskuiQrScanner {
    private static final String TAG = "HyuskuiQrScanner";
    private static final String PREFS = "hyuskui.qr";
    private static final String ASKED = "asked";
    private static final String FRAGMENT = "hyuskui-qr-permission";
    /** Frames near this size are big enough to read a code across the room and cheap to convert. */
    private static final int WANT_WIDTH = 1280;
    private static final int WANT_HEIGHT = 720;
    private static final int HEADER = 12;

    /** Camera access, as {@link #access(Activity)} reports it. */
    public static final int GRANTED = 0;
    public static final int NOT_ASKED = 1;
    public static final int ASK_AGAIN = 2;
    public static final int DENIED = 3;
    public static final int NO_CAMERA = 4;

    private static final Object LOCK = new Object();
    private static final AtomicBoolean ASKING = new AtomicBoolean(false);
    private static final AtomicBoolean DECODING = new AtomicBoolean(false);
    private static final ExecutorService DECODER = Executors.newSingleThreadExecutor();

    private static HandlerThread thread;
    private static Handler handler;
    private static CameraDevice camera;
    private static CameraCaptureSession session;
    private static CaptureRequest.Builder request;
    private static ImageReader reader;
    private static boolean opening;
    private static boolean torch;
    private static boolean hasTorch;
    private static int rotation;
    /** Bumped by every start and stop, so callbacks from an older camera know to stand down. */
    private static int generation;

    private static byte[] frame;
    private static String code;
    /** The frame the code was read from, so the brackets land on the code as it was. */
    private static byte[] codeFrame;
    /** Set once a code is taken: no more frames or reads until {@link #resume()}. */
    private static boolean paused;
    /** Bumped by {@link #resume()}, so a read that started before it is dropped. */
    private static int reads;

    private HyuskuiQrScanner() {}

    /** Whether the app may use the camera, may ask, or has been told no for good. */
    public static int access(Activity activity) {
        if (!activity.getPackageManager().hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)) {
            return NO_CAMERA;
        }
        if (activity.checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
            // A grant for "Only this time" runs out, and Android then asks afresh; forget the earlier
            // answer so the scanner offers the prompt again instead of Settings.
            SharedPreferences prefs = prefs(activity);
            if (prefs.getBoolean(ASKED, false)) prefs.edit().putBoolean(ASKED, false).apply();
            return GRANTED;
        }
        if (!prefs(activity).getBoolean(ASKED, false)) return NOT_ASKED;
        // After a first "Don't allow" Android still shows its prompt and says so here; after the
        // second it never shows it again, and only Settings can turn the camera on.
        return activity.shouldShowRequestPermissionRationale(Manifest.permission.CAMERA) ? ASK_AGAIN : DENIED;
    }

    /** Shows Android's camera prompt. {@link #asking()} turns false once it closes. */
    public static void requestAccess(final Activity activity) {
        if (!ASKING.compareAndSet(false, true)) return;
        activity.runOnUiThread(new Runnable() {
            @Override public void run() {
                FragmentManager fragments = activity.getFragmentManager();
                if (fragments.findFragmentByTag(FRAGMENT) != null) return;
                fragments.beginTransaction().add(new PermissionFragment(), FRAGMENT).commitAllowingStateLoss();
            }
        });
    }

    /** True while Android's camera prompt is up. */
    public static boolean asking() {
        return ASKING.get();
    }

    /** The app's page in Settings, where the camera can be turned back on. */
    public static void openSettings(Activity activity) {
        Intent intent = new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                Uri.fromParts("package", activity.getPackageName(), null));
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        activity.startActivity(intent);
    }

    /**
     * Opens the back camera and starts reading codes. Safe to call again: it does nothing while the
     * camera is open or opening, and reopens it after Android took it away (the app went to the
     * background, or another app wanted it).
     */
    public static boolean start(Activity activity) {
        synchronized (LOCK) {
            if (camera != null || opening) return true;
            if (activity.checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
                return false;
            }
            if (thread == null) {
                thread = new HandlerThread("hyuskui-qr-camera");
                thread.start();
                handler = new Handler(thread.getLooper());
            }
            CameraManager manager = (CameraManager) activity.getSystemService(Context.CAMERA_SERVICE);
            try {
                String id = backCamera(manager);
                if (id == null) return false;
                CameraCharacteristics info = manager.getCameraCharacteristics(id);
                Integer sensor = info.get(CameraCharacteristics.SENSOR_ORIENTATION);
                // The app runs in portrait, so turning the sensor's image upright takes its mounting angle.
                rotation = sensor == null ? 90 : sensor;
                Boolean flash = info.get(CameraCharacteristics.FLASH_INFO_AVAILABLE);
                hasTorch = flash != null && flash;
                Size size = pick(info.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP));
                reader = ImageReader.newInstance(size.getWidth(), size.getHeight(), ImageFormat.YUV_420_888, 3);
                final int mine = ++generation;
                reader.setOnImageAvailableListener(new ImageReader.OnImageAvailableListener() {
                    @Override public void onImageAvailable(ImageReader r) {
                        onImage(r, mine);
                    }
                }, handler);
                opening = true;
                code = null;
                manager.openCamera(id, new CameraDevice.StateCallback() {
                    @Override public void onOpened(CameraDevice device) {
                        synchronized (LOCK) {
                            opening = false;
                            if (mine != generation) {
                                device.close();
                                return;
                            }
                            camera = device;
                        }
                        startSession(device, mine);
                    }

                    @Override public void onDisconnected(CameraDevice device) {
                        closed(device);
                    }

                    @Override public void onError(CameraDevice device, int error) {
                        Log.w(TAG, "camera error " + error);
                        closed(device);
                    }
                }, handler);
                return true;
            } catch (CameraAccessException | SecurityException | IllegalArgumentException e) {
                Log.w(TAG, "couldn't open the camera", e);
                opening = false;
                return false;
            }
        }
    }

    /** Closes the camera and forgets the last frame and code. */
    public static void stop() {
        synchronized (LOCK) {
            generation++;
            opening = false;
            torch = false;
            if (session != null) session.close();
            if (camera != null) camera.close();
            if (reader != null) {
                // Close on the camera thread, after any frame it is copying: closing the reader
                // frees that frame's buffers.
                final ImageReader old = reader;
                if (handler != null) {
                    handler.post(new Runnable() {
                        @Override public void run() {
                            old.close();
                        }
                    });
                } else {
                    old.close();
                }
            }
            session = null;
            camera = null;
            reader = null;
            request = null;
            frame = null;
            code = null;
            codeFrame = null;
            paused = false;
        }
    }

    /** True once frames are flowing, or while the camera is opening. */
    public static boolean running() {
        synchronized (LOCK) {
            return camera != null || opening;
        }
    }

    public static boolean hasTorch() {
        return hasTorch;
    }

    public static void setTorch(boolean on) {
        synchronized (LOCK) {
            torch = on;
            if (session == null || request == null) return;
            request.set(CaptureRequest.FLASH_MODE, on ? CaptureRequest.FLASH_MODE_TORCH : CaptureRequest.FLASH_MODE_OFF);
            try {
                session.setRepeatingRequest(request.build(), null, handler);
            } catch (CameraAccessException | IllegalStateException e) {
                Log.w(TAG, "couldn't switch the torch", e);
            }
        }
    }

    /**
     * The newest camera frame since the last call, or null. Twelve bytes of header (width, height
     * and the clockwise rotation that makes it upright, big-endian) then the NV21 pixels.
     */
    public static byte[] takeFrame() {
        synchronized (LOCK) {
            byte[] out = frame;
            frame = null;
            return out;
        }
    }

    /**
     * A code read since the last call, or null: its text on the first line, then its four corners
     * (top-left, top-right, bottom-right, bottom-left as the code reads) as x and y fractions of the
     * upright frame, separated by spaces.
     */
    public static String takeCode() {
        synchronized (LOCK) {
            String out = code;
            code = null;
            if (out != null) paused = true;
            return out;
        }
    }

    /** Looks for codes again after {@link #takeCode()} returned one, forgetting any read since. */
    public static void resume() {
        synchronized (LOCK) {
            paused = false;
            reads++;
            code = null;
            codeFrame = null;
        }
    }

    /** The frame the last code from {@link #takeCode()} was read from, laid out as {@link #takeFrame()}'s. */
    public static byte[] takeCodeFrame() {
        synchronized (LOCK) {
            byte[] out = codeFrame;
            codeFrame = null;
            return out;
        }
    }

    private static void closed(CameraDevice device) {
        synchronized (LOCK) {
            device.close();
            if (camera == device) {
                camera = null;
                session = null;
                request = null;
            }
            opening = false;
        }
    }

    private static String backCamera(CameraManager manager) throws CameraAccessException {
        String first = null;
        for (String id : manager.getCameraIdList()) {
            if (first == null) first = id;
            Integer facing = manager.getCameraCharacteristics(id).get(CameraCharacteristics.LENS_FACING);
            if (facing != null && facing == CameraCharacteristics.LENS_FACING_BACK) return id;
        }
        return first;
    }

    /** The output size closest to 1280x720, preferring the camera's own aspect. */
    private static Size pick(StreamConfigurationMap map) {
        Size best = new Size(WANT_WIDTH, WANT_HEIGHT);
        if (map == null) return best;
        Size[] sizes = map.getOutputSizes(ImageFormat.YUV_420_888);
        if (sizes == null || sizes.length == 0) return best;
        long want = (long) WANT_WIDTH * WANT_HEIGHT;
        long bestScore = Long.MAX_VALUE;
        for (Size s : sizes) {
            long score = Math.abs((long) s.getWidth() * s.getHeight() - want);
            if (s.getWidth() * 9 != s.getHeight() * 16) score += want / 2;
            if (score < bestScore) {
                bestScore = score;
                best = s;
            }
        }
        return best;
    }

    private static void startSession(final CameraDevice device, final int mine) {
        try {
            final ImageReader target;
            synchronized (LOCK) {
                if (mine != generation || reader == null) return;
                target = reader;
            }
            device.createCaptureSession(Collections.singletonList(target.getSurface()),
                    new CameraCaptureSession.StateCallback() {
                        @Override public void onConfigured(CameraCaptureSession s) {
                            synchronized (LOCK) {
                                if (mine != generation) {
                                    s.close();
                                    return;
                                }
                                try {
                                    CaptureRequest.Builder b = device.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW);
                                    b.addTarget(target.getSurface());
                                    b.set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_PICTURE);
                                    b.set(CaptureRequest.FLASH_MODE,
                                            torch ? CaptureRequest.FLASH_MODE_TORCH : CaptureRequest.FLASH_MODE_OFF);
                                    s.setRepeatingRequest(b.build(), null, handler);
                                    session = s;
                                    request = b;
                                } catch (CameraAccessException | IllegalStateException e) {
                                    Log.w(TAG, "couldn't start the preview", e);
                                }
                            }
                        }

                        @Override public void onConfigureFailed(CameraCaptureSession s) {
                            Log.w(TAG, "camera session failed");
                        }
                    }, handler);
        } catch (CameraAccessException | IllegalStateException e) {
            Log.w(TAG, "couldn't start the camera session", e);
        }
    }

    private static void onImage(ImageReader r, int mine) {
        Image image;
        try {
            image = r.acquireLatestImage();
        } catch (IllegalStateException e) {
            return;
        }
        if (image == null) return;
        synchronized (LOCK) {
            if (paused) {
                image.close();
                return;
            }
        }
        int w;
        int h;
        byte[] out;
        try {
            w = image.getWidth();
            h = image.getHeight();
            out = new byte[HEADER + w * h * 3 / 2];
            Image.Plane[] planes = image.getPlanes();
            copyY(planes[0], w, h, out);
            copyVu(planes[1], planes[2], w, h, out);
        } catch (IllegalStateException e) {
            // The camera closed while this frame waited.
            return;
        } finally {
            image.close();
        }
        ByteBuffer.wrap(out, 0, HEADER).putInt(w).putInt(h).putInt(rotation);
        final int read;
        synchronized (LOCK) {
            if (mine != generation) return;
            frame = out;
            read = reads;
        }
        // One decode at a time on its own thread; frames that arrive meanwhile only feed the preview.
        if (DECODING.compareAndSet(false, true)) {
            final byte[] pixels = out;
            final int width = w;
            final int height = h;
            final int turn = rotation;
            DECODER.execute(new Runnable() {
                @Override public void run() {
                    try {
                        String found = decode(pixels, width, height, turn);
                        if (found != null) {
                            synchronized (LOCK) {
                                if (mine == generation && read == reads && !paused) {
                                    code = found;
                                    codeFrame = pixels;
                                }
                            }
                        }
                    } finally {
                        DECODING.set(false);
                    }
                }
            });
        }
    }

    private static void copyY(Image.Plane plane, int w, int h, byte[] out) {
        ByteBuffer buffer = plane.getBuffer();
        int stride = plane.getRowStride();
        for (int row = 0; row < h; row++) {
            buffer.position(row * stride);
            buffer.get(out, HEADER + row * w, w);
        }
    }

    /** Interleaves the chroma planes as NV21 (V then U), whatever layout the camera hands over. */
    private static void copyVu(Image.Plane u, Image.Plane v, int w, int h, byte[] out) {
        ByteBuffer ub = u.getBuffer();
        ByteBuffer vb = v.getBuffer();
        int rowStride = u.getRowStride();
        int pixelStride = u.getPixelStride();
        int base = HEADER + w * h;
        for (int row = 0; row < h / 2; row++) {
            for (int col = 0; col < w / 2; col++) {
                int at = row * rowStride + col * pixelStride;
                int to = base + row * w + col * 2;
                out[to] = vb.get(at);
                out[to + 1] = ub.get(at);
            }
        }
    }

    /** Reads a QR code in the frame's luminance, or returns null. */
    private static String decode(byte[] frame, int w, int h, int turn) {
        try {
            PlanarYUVLuminanceSource source = new PlanarYUVLuminanceSource(
                    Arrays.copyOfRange(frame, HEADER, HEADER + w * h), w, h, 0, 0, w, h, false);
            BitMatrix bits = new HybridBinarizer(source).getBlackMatrix();
            Map<DecodeHintType, Object> hints = new EnumMap<>(DecodeHintType.class);
            hints.put(DecodeHintType.CHARACTER_SET, "UTF-8");
            DetectorResult found = new Detector(bits).detect(hints);
            DecoderResult result = new Decoder().decode(found.getBits(), hints);
            String text = result.getText();
            if (text == null || text.isEmpty()) return null;
            return text.replace('\n', ' ') + "\n" + corners(found, w, h, turn);
        } catch (Exception e) {
            // NotFoundException, ChecksumException and FormatException: no readable code in this frame.
            return null;
        }
    }

    /**
     * ZXing finds the centers of the three finder patterns, each 3.5 modules in from the code's
     * edge. Step out from them along the code's own axes to its outer corners.
     */
    private static String corners(DetectorResult found, int w, int h, int turn) {
        ResultPoint[] p = found.getPoints();
        int modules = found.getBits().getWidth();
        float span = Math.max(1, modules - 7);
        // bottom-left, top-left, top-right
        float blx = p[0].getX(), bly = p[0].getY();
        float tlx = p[1].getX(), tly = p[1].getY();
        float trx = p[2].getX(), try_ = p[2].getY();
        float ux = (trx - tlx) / span * 3.5f, uy = (try_ - tly) / span * 3.5f;
        float vx = (blx - tlx) / span * 3.5f, vy = (bly - tly) / span * 3.5f;
        float[] xs = {
            tlx - ux - vx, trx + ux - vx, trx + blx - tlx + ux + vx, blx - ux + vx,
        };
        float[] ys = {
            tly - uy - vy, try_ + uy - vy, try_ + bly - tly + uy + vy, bly - uy + vy,
        };
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < 4; i++) {
            float x = xs[i], y = ys[i];
            float ox, oy;
            // Into the upright frame, as fractions of its width and height.
            switch (turn) {
                case 90: ox = (h - y) / h; oy = x / w; break;
                case 180: ox = (w - x) / w; oy = (h - y) / h; break;
                case 270: ox = y / h; oy = (w - x) / w; break;
                default: ox = x / w; oy = y / h; break;
            }
            if (i > 0) out.append(' ');
            out.append(ox).append(' ').append(oy);
        }
        return out.toString();
    }

    private static SharedPreferences prefs(Context context) {
        return context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    /**
     * NativeActivity never hears onRequestPermissionsResult, so a fragment with no view asks and
     * hears the answer, then removes itself.
     */
    public static final class PermissionFragment extends Fragment {
        private static final int REQUEST = 0x5143;

        @Override public void onCreate(android.os.Bundle saved) {
            super.onCreate(saved);
            prefs(getActivity()).edit().putBoolean(ASKED, true).apply();
            requestPermissions(new String[] {Manifest.permission.CAMERA}, REQUEST);
        }

        @Override public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] results) {
            ASKING.set(false);
            if (getFragmentManager() != null) {
                getFragmentManager().beginTransaction().remove(this).commitAllowingStateLoss();
            }
        }
    }
}
