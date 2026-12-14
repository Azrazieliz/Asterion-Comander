package com.asterion.control;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HexFormat;
import java.util.concurrent.atomic.AtomicBoolean;

final class EH05OriginalTextTest {
    interface Attempt{void run()throws Exception;}
    private static int checks;
    static void expect(boolean accepted){checks++;if(!accepted)throw new AssertionError("check "+checks);}
    static void reject(Class<? extends Exception> type,Attempt attempt)throws Exception{
        checks++;
        try{attempt.run();throw new AssertionError("unexpected success "+checks);}
        catch(Exception failure){if(!type.isInstance(failure))throw failure;}
    }
    static String digest(byte[] raw)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(raw));}
    static String read(byte[] raw,String mime)throws Exception{
        return NexusOriginalText.read(new ByteArrayInputStream(raw),mime,raw.length,digest(raw),()->{},null);
    }
    public static void main(String[] args)throws Exception{
        String original="<script>literal</script>\r\n\t\u00e9 \u65e5\u672c\u8a9e \ud83d\ude00\n";
        byte[] raw=original.getBytes(StandardCharsets.UTF_8);
        for(String mime:new String[]{"text/plain","text/markdown","text/csv"})expect(original.equals(read(raw,mime)));
        expect(NexusOriginalText.supports("text/plain",NexusOriginalText.MAX_BYTES));
        expect(!NexusOriginalText.supports("text/plain",NexusOriginalText.MAX_BYTES+1));
        expect(!NexusOriginalText.supports("text/html",raw.length));
        expect(!NexusOriginalText.supports("application/x-asterion",raw.length));
        reject(IOException.class,()->read(new byte[]{(byte)0xc3,0x28},"text/plain"));
        reject(IOException.class,()->read(new byte[]{'a',0,'b'},"text/plain"));
        reject(IOException.class,()->read(new byte[0],"text/plain"));
        reject(SecurityException.class,()->NexusOriginalText.read(new ByteArrayInputStream(raw),"text/plain",raw.length,"0".repeat(64),()->{},null));
        reject(IOException.class,()->NexusOriginalText.read(new ByteArrayInputStream(raw),"text/plain",raw.length+1,digest(raw),()->{},null));
        reject(IOException.class,()->NexusOriginalText.read(new ByteArrayInputStream(raw),"text/plain",raw.length-1,digest(raw),()->{},null));
        AtomicBoolean revoked=new AtomicBoolean(false);
        reject(SecurityException.class,()->NexusOriginalText.read(new ByteArrayInputStream(raw),"text/plain",raw.length,digest(raw),
            ()->{if(revoked.get())throw new SecurityException("scope withdrawn");},(done,total)->{if(done==total)revoked.set(true);}));
        String large="x".repeat(NexusOriginalText.MAX_BYTES);
        expect(large.equals(read(large.getBytes(StandardCharsets.UTF_8),"text/plain")));
        System.out.println("EH05 related original text checks: "+checks);
    }
}
