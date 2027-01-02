package de.kiranfin.clovemail;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.Looper;
import android.webkit.MimeTypeMap;

import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Locale;
import java.util.concurrent.CountDownLatch;

import dev.gpui.mobile.GpuiOpener;

/** Hands files and text of mails to other apps. Called from Rust. */
public final class Handover extends Activity {
    /** The numbers Rust knows. */
    private static final int DROPPED = 0;
    private static final int SAVED = 1;
    private static final int FAILED = 2;
    private static final int CHOOSE = 9030;
    private static Request pending;
    private Request request;

    private static final class Request {
        final CountDownLatch done = new CountDownLatch(1);
        final File source;
        final String name;
        int result = DROPPED;

        Request(File source, String name) {
            this.source = source;
            this.name = name;
        }

        synchronized void complete(int with) {
            if (done.getCount() == 0) return;
            result = with;
            done.countDown();
        }
    }

    private static String mimeType(String name) {
        String extension = name.substring(name.lastIndexOf('.') + 1).toLowerCase(Locale.ROOT);
        String type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(extension);
        return type == null ? "application/octet-stream" : type;
    }

    /** Opens a file in the app Android has for its kind. False if there is none. */
    public static boolean open(Activity activity, String path) {
        File file = new File(path);
        Intent intent = new Intent(Intent.ACTION_VIEW)
                .setDataAndType(GpuiOpener.uriFor(activity, file), mimeType(file.getName()))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try {
            activity.startActivity(intent);
            return true;
        } catch (ActivityNotFoundException error) {
            return false;
        }
    }

    public static void share(Activity activity, String text) {
        Intent send = new Intent(Intent.ACTION_SEND)
                .setType("text/plain")
                .putExtra(Intent.EXTRA_TEXT, text);
        activity.startActivity(
                Intent.createChooser(send, null).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
    }

    /** Asks where to and copies the file there. Blocks, so never the UI thread. */
    public static int save(Activity activity, String path, String name) throws Exception {
        if (Looper.myLooper() == Looper.getMainLooper()) {
            throw new IllegalStateException("Saving must run on a worker thread");
        }
        final Request current = new Request(new File(path), name);
        synchronized (Handover.class) {
            if (pending != null) return FAILED;
            pending = current;
        }
        try {
            activity.runOnUiThread(() -> {
                try {
                    activity.startActivity(new Intent(activity, Handover.class));
                } catch (Exception error) {
                    current.complete(FAILED);
                }
            });
            current.done.await();
            return current.result;
        } finally {
            synchronized (Handover.class) {
                if (pending == current) pending = null;
            }
        }
    }

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        synchronized (Handover.class) {
            request = pending;
        }
        // After the process ended, nobody waits for an answer.
        if (request == null) {
            finish();
            return;
        }
        if (state != null) return;
        Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType(mimeType(request.name))
                .putExtra(Intent.EXTRA_TITLE, request.name);
        try {
            startActivityForResult(intent, CHOOSE);
        } catch (ActivityNotFoundException error) {
            request.complete(FAILED);
            finish();
        }
    }

    @Override
    protected void onActivityResult(int code, int result, Intent data) {
        super.onActivityResult(code, result, data);
        if (code != CHOOSE || request == null) return;
        if (result != RESULT_OK || data == null || data.getData() == null) {
            request.complete(DROPPED);
            finish();
            return;
        }
        Uri target = data.getData();
        // A large file must not be copied on the UI thread; this activity keeps the
        // permission to write alive until it is done.
        new Thread(() -> {
            request.complete(copy(request.source, target) ? SAVED : FAILED);
            runOnUiThread(this::finish);
        }, "clove-save").start();
    }

    private boolean copy(File source, Uri target) {
        try (InputStream input = new FileInputStream(source);
             OutputStream output = getContentResolver().openOutputStream(target, "wt")) {
            if (output == null) return false;
            byte[] buffer = new byte[64 * 1024];
            int count;
            while ((count = input.read(buffer)) != -1) output.write(buffer, 0, count);
            return true;
        } catch (IOException | SecurityException error) {
            return false;
        }
    }

    @Override
    protected void onDestroy() {
        if (isFinishing() && request != null) request.complete(DROPPED);
        super.onDestroy();
    }
}
