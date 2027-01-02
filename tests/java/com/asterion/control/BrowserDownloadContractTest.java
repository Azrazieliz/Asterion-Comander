package com.asterion.control;
public final class BrowserDownloadContractTest {
    private static int checks;
    private static void expect(boolean actual,boolean expected){
        checks++;if(actual!=expected)throw new AssertionError("case "+checks);
    }
    public static void main(String[] args)throws Exception{
        String id="browser-12345678-1234-1234-1234-123456789abc";
        for(String pkg:new String[]{BrowserDownloadContract.NEXUS}){
            expect(BrowserDownloadContract.canDispatch(pkg,"download","https://example.com/file",id),true);
            expect(BrowserDownloadContract.canDispatch(pkg,"download","http://example.com/file",id),false);
            expect(BrowserDownloadContract.canDispatch(pkg,"diagnostics","https://example.com/file",id),false);
            expect(BrowserDownloadContract.canDispatch(pkg,"download","file:///tmp/secret",id),false);
            expect(BrowserDownloadContract.canDispatch(pkg,"download","https://user:pass@example.com/",id),false);
            expect(BrowserDownloadContract.canDispatch(pkg,"download","https://example.com/"+"x".repeat(3501),id),false);
            expect(BrowserDownloadContract.canDispatch(pkg,"download","https://example.com/file","other-request"),false);
        }
        expect(BrowserDownloadContract.canDispatch("com.other.app","download","https://example.com/file",id),false);
        for(String pkg:new String[]{BrowserDownloadContract.LEGACY_DOWNLOADER,BrowserDownloadContract.LEGACY_ACCEPTANCE}){
            expect(BrowserDownloadContract.canDispatch(pkg,"download","https://example.com/file",id),false);
            expect(BrowserDownloadContract.canReadReceipt(pkg),true);
        }
        expect(BrowserDownloadContract.canReadReceipt(BrowserDownloadContract.NEXUS),true);
        expect(BrowserDownloadContract.canReadReceipt("com.asterion.nexus.fake"),false);
        expect(BrowserDownloadContract.canReadReceipt(null),false);
        for(String s:new String[]{"completed","failed","rejected","cancelled","canceled"})expect(BrowserDownloadContract.terminal(s),true);
        for(String s:new String[]{"accepted","running","cancel_requested","outcome_unknown","unavailable",null})expect(BrowserDownloadContract.terminal(s),false);
        expect(BrowserDownloadContract.completedLength(3,3)==3,true);
        expect(BrowserDownloadContract.completedLength(3,-1)==3,true);
        expect(BrowserDownloadContract.completedLength(-1,0)==0,true);
        expect(BrowserDownloadContract.completedLength(-1,-1)==-1,true);
        try{BrowserDownloadContract.completedLength(2,3);throw new AssertionError("Accepted inconsistent completed count");}
        catch(java.io.IOException expected){checks++;}
        byte[] abc="abc".getBytes(java.nio.charset.StandardCharsets.UTF_8);
        BrowserDownloadContract.DestinationEvidence exact=BrowserDownloadContract.readDestination(new java.io.ByteArrayInputStream(abc),3,()->false);
        expect(exact.bytes==3&&exact.sha256.equals("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),true);
        BrowserDownloadContract.DestinationEvidence unknown=BrowserDownloadContract.readDestination(new java.io.ByteArrayInputStream(abc),-1,()->false);
        expect(unknown.bytes==exact.bytes&&unknown.sha256.equals(exact.sha256),true);
        for(int wrong:new int[]{2,4}){
            try{BrowserDownloadContract.readDestination(new java.io.ByteArrayInputStream(abc),wrong,()->false);throw new AssertionError("Accepted wrong destination length");}
            catch(java.io.IOException expected){checks++;}
        }
        try{BrowserDownloadContract.readDestination(new java.io.ByteArrayInputStream(abc),3,()->true);throw new AssertionError("Accepted canceled readback");}
        catch(java.util.concurrent.CancellationException expected){checks++;}
        BrowserDownloadContract.DestinationEvidence empty=BrowserDownloadContract.readDestination(new java.io.ByteArrayInputStream(new byte[0]),0,()->false);
        expect(empty.bytes==0&&empty.sha256.equals("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),true);
        // A chosen local copy is reopened independently after the writer closes.
        // Its checksum is compared with the actual saved source, not a row ID.
        java.nio.file.Path local=java.nio.file.Files.createTempFile("browser-copy-", ".bin");
        try{
            byte[] bulk=new byte[178393];new java.util.Random(42).nextBytes(bulk);
            BrowserDownloadContract.DestinationEvidence copied;
            try(java.io.OutputStream dest=java.nio.file.Files.newOutputStream(local)){
                copied=BrowserDownloadContract.copyTo(new java.io.ByteArrayInputStream(bulk),dest,bulk.length,()->false);
            }
            try(java.io.InputStream reopened=java.nio.file.Files.newInputStream(local)){
                expect(BrowserDownloadContract.verifyCopy(reopened,copied,()->false).bytes==bulk.length,true);
            }
            bulk[731]^=1;java.nio.file.Files.write(local,bulk);
            try(java.io.InputStream reopened=java.nio.file.Files.newInputStream(local)){
                try{BrowserDownloadContract.verifyCopy(reopened,copied,()->false);throw new AssertionError("accepted changed copy");}
                catch(java.io.IOException expected){checks++;}
            }
            for(long wrong:new long[]{bulk.length-1,bulk.length+1}){
                try{BrowserDownloadContract.copyTo(new java.io.ByteArrayInputStream(bulk),java.io.OutputStream.nullOutputStream(),wrong,()->false);
                    throw new AssertionError("copied wrong extent");}
                catch(java.io.IOException expected){checks++;}
            }
            try{BrowserDownloadContract.copyTo(new java.io.ByteArrayInputStream(bulk),java.io.OutputStream.nullOutputStream(),bulk.length,()->true);
                throw new AssertionError("accepted cancelled copy");}
            catch(java.util.concurrent.CancellationException stopped){checks++;}
        }finally{java.nio.file.Files.deleteIfExists(local);}
        String origin="https://example.com",original=origin+"/dir/request";
        expect(origin.equals(BrowserDownloadContract.httpsOriginOf("https://EXAMPLE.COM:443/file")),true);
        expect((origin+"/dir/file").equals(BrowserDownloadContract.authenticatedRedirect(original,"file",origin)),true);
        expect((origin+":443/file").equals(BrowserDownloadContract.authenticatedRedirect(original,"https://example.com:443/file",origin)),true);
        // A Location containing only a query inherits the complete raw
        // request path, NOT its parent directory (RFC 3986 section 5.2.2).
        String encodedPath=origin+"/dir/caf%C3%A9%2Fnotes";
        expect((encodedPath+"?download=1&name=R%26D").equals(BrowserDownloadContract.authenticatedRedirect(
            encodedPath+"?preview=1#old","?download=1&name=R%26D",origin)),true);
        expect((origin+"?download=1").equals(BrowserDownloadContract.authenticatedRedirect(
            origin+"?preview=1","?download=1",origin)),true);
        expect((encodedPath+"?").equals(BrowserDownloadContract.authenticatedRedirect(
            encodedPath+"?preview=1","?",origin)),true);
        expect(BrowserDownloadContract.authenticatedRedirect(original,"#again",origin)==null,true);
        expect(BrowserDownloadContract.authenticatedRedirect(original+"?download=1","?download=1",origin)==null,true);
        for(String target:new String[]{"//cdn.example.com/file","https://example.com:8443/file","http://example.com/file",
            "https://example.com@evil.example/file","https://evil.example/?example.com","data:text/plain,file","\\evil.example",""}){
            expect(BrowserDownloadContract.authenticatedRedirect(original,target,origin)==null,true);
        }
        expect("https://cdn.example.net/file".equals(BrowserDownloadContract.publicRedirect(original,"//cdn.example.net/file")),true);
        expect("http://example.com/file".equals(BrowserDownloadContract.publicRedirect(original,"http://example.com/file")),true);
        expect((encodedPath+"?download=1").equals(BrowserDownloadContract.publicRedirect(encodedPath+"?preview=1","?download=1")),true);
        for(String target:new String[]{"https://user:pass@example.com/file","file:///tmp/other","data:text/plain,file","#again","\\evil.example",""})
            expect(BrowserDownloadContract.publicRedirect(original,target)==null,true);
        expect(BrowserDownloadContract.previewSampleSize(1280,720)==1,true);
        expect(BrowserDownloadContract.previewSampleSize(1281,720)==2,true);
        expect(BrowserDownloadContract.previewSampleSize(4000,3000)==4,true);
        expect(BrowserDownloadContract.previewSampleSize(127,24000)==32,true);
        expect(BrowserDownloadContract.previewSampleSize(24001,10)==0,true);
        expect(BrowserDownloadContract.previewSampleSize(22000,22000)==0,true);
        expect(BrowserDownloadContract.previewSampleSize(Integer.MAX_VALUE,Integer.MAX_VALUE)==0,true);
        expect(BrowserDownloadContract.previewSampleSize(0,-1)==0,true);
        String sha="a".repeat(64),architecture="native-download-v11",schema="nexus.control.download-publication/1";
        expect(BrowserDownloadContract.verifiedNativePublication(architecture,"",sha,sha,"Books","Books",2,2,2,1,4096,sha),false);
        expect(BrowserDownloadContract.verifiedNativePublication(architecture,schema,sha,sha,"Books","Books",2,2,2,1,4096,sha),true);
        expect(BrowserDownloadContract.verifiedNativePublication(architecture,schema,sha,sha,"Books","Books",2,2,1,1,4096,sha),false);
        expect(BrowserDownloadContract.verifiedNativePublication(architecture,schema,sha,sha,"Games","Books",2,2,2,1,4096,sha),false);
        System.out.println("BrowserDownloadContract: "+checks+" assertions passed");
    }
}
