package com.asterion.control;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.security.*;
import java.util.concurrent.atomic.AtomicInteger;
/** Only the two original packaged data assets are read; this test has no network access. */
public final class BrowserFilterBundleTest {
    private static final Path ASSETS=Path.of("android/app/src/browserData/assets");
    private static void mustReject(int index,byte[] pack)throws Exception{
        AtomicInteger closed=new AtomicInteger();
        try(InputStream ignored=BrowserFilterBundle.open(name->new ByteArrayInputStream(pack){
            @Override public void close()throws IOException{closed.incrementAndGet();super.close();}
        },index)){throw new AssertionError("Invalid bundle accepted");}
        catch(IOException expected){if(closed.get()!=1)throw new AssertionError("Asset stream leaked");}
    }
    public static void main(String[] args)throws Exception{
        var bundle=MessageDigest.getInstance("SHA-256");
        String[] names={"browser/BrowserEasyList.gzip","browser/BrowserEasyPrivacy.gzip"};
        for(int i=0;i<names.length;i++){
            int n=i;
            byte[] pack=Files.readAllBytes(ASSETS.resolve(names[i]));
            try(InputStream source=BrowserFilterBundle.open(name->{
                if(!name.equals(names[n]))throw new AssertionError("Wrong title");
                return Files.newInputStream(ASSETS.resolve(name));
            },i)){
                byte[] original=source.readAllBytes();bundle.update(original);
                if(original.length!=(i==0?2157430:1530354))throw new AssertionError("Length mismatch");
            }
            mustReject(i,Arrays.copyOf(pack,pack.length-1));
            mustReject(i,Arrays.copyOf(pack,pack.length+1));
            mustReject(1-i,pack);
            pack[pack.length/2]^=1;mustReject(i,pack);
        }
        String got=HexFormat.of().formatHex(bundle.digest());
        if(!"a8e04dcb0ea6cac658f0d473f761a732ac01d53116e74e93a87601fc8c43432c".equals(got))
            throw new AssertionError("Not exact EasyList + EasyPrivacy pair");
        System.out.println("Pinned list pair: original bytes and digest verified; 8 damaged/truncated/swapped sources rejected");
    }
}
