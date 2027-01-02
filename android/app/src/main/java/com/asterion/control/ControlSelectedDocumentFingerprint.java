package com.asterion.control;

import java.io.InputStream;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.HexFormat;
import java.util.function.BooleanSupplier;

/** Verify the already admitted encoded document, with a bounded streaming
 * read and no second decode, rendering, storage, or semantic acquisition. */
final class ControlSelectedDocumentFingerprint {
    private ControlSelectedDocumentFingerprint(){}
    private static void permit(BooleanSupplier granted,BooleanSupplier stopped)throws InterruptedException{
        if(stopped.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("selected_document_original_cancelled");
        if(!granted.getAsBoolean())throw new SecurityException("selected_visual_source_grant_revoked");
    }
    static void verify(InputStream in,String expected,long bytes,BooleanSupplier granted,BooleanSupplier stopped)throws Exception{
        permit(granted,stopped);
        if(in==null||expected==null||!expected.matches("[a-f0-9]{64}")||bytes<1)throw new SecurityException("selected_document_original_unavailable");
        byte[] block=new byte[65536];long size=0;MessageDigest digest=MessageDigest.getInstance("SHA-256");
        try{
            while(size<bytes){
                permit(granted,stopped);
                int n=in.read(block,0,(int)Math.min(block.length,bytes-size));
                permit(granted,stopped);
                if(n<=0)throw new SecurityException("selected_document_original_changed");
                digest.update(block,0,n);size+=n;
            }
            int extra=in.read();
            permit(granted,stopped);
            if(extra!=-1||!expected.equals(HexFormat.of().formatHex(digest.digest())))throw new SecurityException("selected_document_original_changed");
        }finally{Arrays.fill(block,(byte)0);}
    }
}
