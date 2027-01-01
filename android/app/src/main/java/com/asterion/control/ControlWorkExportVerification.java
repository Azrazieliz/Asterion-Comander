package com.asterion.control;

import java.io.IOException;
import java.io.InputStream;
import java.security.MessageDigest;
import java.util.HexFormat;

/** Exact destination bytes, including an empty generated source file.
 * A provider's successful close is never proof of a persisted file. */
final class ControlWorkExportVerification {
    private ControlWorkExportVerification(){}
    static String digest(byte[] expected)throws Exception{
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(expected));
    }
    static void verify(InputStream reopened,long extent,String digest,NexusVerifiedStream.Gate gate)throws Exception{
        if(reopened==null||extent<0||digest==null||!digest.matches("[0-9a-f]{64}"))
            throw new IOException("Exact export destination is not readable");
        if(extent>0){NexusVerifiedStream.verify(reopened,extent,digest,gate);return;}
        gate.check();
        if(reopened.read()!=-1||!digest.equals(digest(new byte[0])))throw new IOException("Empty output bytes changed");
        gate.check();
    }
}
