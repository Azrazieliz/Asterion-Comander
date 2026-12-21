package com.asterion.control;

import android.content.Context;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.pm.Signature;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.security.MessageDigest;
import java.util.concurrent.atomic.AtomicBoolean;
import org.json.JSONObject;

/** On-demand own-package readback for the existing authenticated owner diagnostics only. */
final class ControlInstalledIdentity {
    private static final String OWN = "com.asterion.control";
    private static final AtomicBoolean READING = new AtomicBoolean(false);
    private ControlInstalledIdentity() {}

    private static final class State {
        final long version, updated;
        final String name, signer, path;
        State(Context app) throws Exception {
            if (!OWN.equals(app.getPackageName())) throw new IOException("unexpected application");
            PackageInfo p = app.getPackageManager().getPackageInfo(OWN, PackageManager.GET_SIGNING_CERTIFICATES);
            if (!OWN.equals(p.packageName) || p.applicationInfo == null || p.signingInfo == null ||
                    (p.splitNames != null && p.splitNames.length != 0) ||
                    (p.applicationInfo.splitSourceDirs != null && p.applicationInfo.splitSourceDirs.length != 0))
                throw new IOException("single installed Control APK required");
            Signature[] signatures = p.signingInfo.getApkContentsSigners();
            if (signatures == null || signatures.length != 1 || signatures[0] == null)
                throw new IOException("single current signer required");
            signer = hex(MessageDigest.getInstance("SHA-256").digest(signatures[0].toByteArray()));
            path = p.applicationInfo.sourceDir;
            version = p.getLongVersionCode(); name = p.versionName; updated = p.lastUpdateTime;
            if (path == null || name == null || version < 1 || updated <= 0)
                throw new IOException("installed Control metadata unavailable");
        }
        boolean same(State other) {
            return version == other.version && updated == other.updated && name.equals(other.name)
                    && path.equals(other.path) && signer.equals(other.signer);
        }
    }
    private static String hex(byte[] bytes) {
        char[] chars = new char[bytes.length * 2];
        final String digits = "0123456789abcdef";
        for (int i=0; i<bytes.length; i++) {
            chars[i*2] = digits.charAt((bytes[i]&255) >>> 4); chars[i*2+1] = digits.charAt(bytes[i]&15);
        }
        return new String(chars);
    }
    static JSONObject read(Context app) throws Exception {
        if (!READING.compareAndSet(false,true)) throw new IOException("Control package readback busy");
        try {
            State before = new State(app);
            File base = new File(before.path);
            long expected = base.length(), observed = 0;
            if (expected < 1 || !base.isFile()) throw new IOException("installed Control base APK unavailable");
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            try (FileInputStream input = new FileInputStream(base)) {
                byte[] buffer = new byte[128 * 1024];
                for (int n; (n = input.read(buffer)) != -1;) {
                    observed += n;
                    if (observed > expected) throw new IOException("installed Control size changed");
                    digest.update(buffer, 0, n);
                }
            }
            if (observed != expected || base.length() != expected || !before.same(new State(app)))
                throw new IOException("installed Control changed during readback");
            // Return measurements only; no key material, filesystem paths or assertion of acceptance.
            return new JSONObject().put("schema","asterion.control.installed-package/1")
                    .put("packageName",OWN).put("versionCode",before.version).put("versionName",before.name)
                    .put("signerSha256",before.signer).put("apkSha256",hex(digest.digest())).put("apkBytes",observed)
                    .put("lastUpdateTimeMs",before.updated);
        } finally { READING.set(false); }
    }
}
