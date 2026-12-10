package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.MessageDigest;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

/** Separate the LAN address-update proof from either reusable bearer credential. */
final class LanRenewalProof {
    private final byte[] key;
    final String grant;

    LanRenewalProof(String windowsToken, String phoneToken) throws GeneralSecurityException {
        MessageDigest sha = MessageDigest.getInstance("SHA-256");
        byte[] verifier = sha.digest(windowsToken.getBytes(StandardCharsets.UTF_8));
        grant = hex(sha.digest(hex(verifier).getBytes(StandardCharsets.US_ASCII)));
        key = mac(verifier, phoneToken);
    }

    String sign(String role, String host, String nonce, String challenge) throws GeneralSecurityException {
        return hex(mac(key, String.join("\n", "Asterion Control LAN v1", role, host, nonce, challenge)));
    }

    boolean matches(String supplied, String role, String host, String nonce, String challenge)
            throws GeneralSecurityException {
        return MessageDigest.isEqual(supplied.getBytes(StandardCharsets.US_ASCII),
            sign(role, host, nonce, challenge).getBytes(StandardCharsets.US_ASCII));
    }

    static String hex(byte[] data) {
        StringBuilder text = new StringBuilder(data.length * 2);
        for (byte b : data) {
            text.append(Character.forDigit((b & 255) >>> 4, 16));
            text.append(Character.forDigit(b & 15, 16));
        }
        return text.toString();
    }

    private static byte[] mac(byte[] key, String message) throws GeneralSecurityException {
        Mac mac = Mac.getInstance("HmacSHA256");
        mac.init(new SecretKeySpec(key, "HmacSHA256"));
        return mac.doFinal(message.getBytes(StandardCharsets.UTF_8));
    }
}
