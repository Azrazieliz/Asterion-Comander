package com.asterion.control;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.concurrent.CancellationException;

/** Host execution of production byte verification and artifact identity only.
 * No Android provider, native parser, signer, or physical rendering is exercised. */
public final class EH05ArtifactStreamTest {
    private static int checks;
    private interface Run {void run()throws Exception;}
    private static void check(boolean value){checks++;if(!value)throw new AssertionError("check "+checks);}
    private static void fails(Class<? extends Exception> kind,Run run)throws Exception{
        checks++;try{run.run();throw new AssertionError("Expected "+kind.getSimpleName());}
        catch(Exception actual){if(!kind.isInstance(actual))throw actual;}
    }
    public static void main(String[] args)throws Exception{
        byte[] source=new byte[4*1024*1024+73];new java.util.Random(745).nextBytes(source);
        String hash=AssistantArtifact.digest(source);ByteArrayOutputStream out=new ByteArrayOutputStream();long[] observed={0};
        check(NexusVerifiedStream.copy(new ByteArrayInputStream(source),out,source.length,hash,()->{},(done,total)->{
            check(done>observed[0]&&done<=total&&total==source.length);observed[0]=done;
        })==source.length);
        check(Arrays.equals(source,out.toByteArray()));check(observed[0]==source.length);
        check(NexusVerifiedStream.verify(new ByteArrayInputStream(source),source.length,hash,()->{},null)==source.length);
        fails(EOFException.class,()->NexusVerifiedStream.copy(new ByteArrayInputStream(source),new ByteArrayOutputStream(),source.length+1,hash,()->{},null));
        fails(IOException.class,()->NexusVerifiedStream.copy(new ByteArrayInputStream(source),new ByteArrayOutputStream(),source.length-1,hash,()->{},null));
        fails(SecurityException.class,()->NexusVerifiedStream.copy(new ByteArrayInputStream(source),new ByteArrayOutputStream(),source.length,"0".repeat(64),()->{},null));
        fails(IOException.class,()->NexusVerifiedStream.copy(new InputStream(){public int read(){return 0;}public int read(byte[] b,int off,int len){return 0;}},new ByteArrayOutputStream(),source.length,hash,()->{},null));
        fails(IOException.class,()->NexusVerifiedStream.copy(new ByteArrayInputStream(source),new OutputStream(){public void write(int v)throws IOException{throw new IOException("storage lost");}},source.length,hash,()->{},null));
        boolean[] revoked={false};ByteArrayOutputStream cancelled=new ByteArrayOutputStream();
        fails(CancellationException.class,()->NexusVerifiedStream.copy(new ByteArrayInputStream(source),cancelled,source.length,hash,()->{if(revoked[0])throw new CancellationException();},(done,total)->revoked[0]=true));
        check(cancelled.size()==NexusVerifiedStream.BUFFER);
        // Revocation at the last progress callback cannot publish the result.
        revoked[0]=false;
        fails(CancellationException.class,()->NexusVerifiedStream.copy(new ByteArrayInputStream(source),new ByteArrayOutputStream(),source.length,hash,()->{if(revoked[0])throw new CancellationException();},(done,total)->{if(done==total)revoked[0]=true;}));
        AssistantArtifact parent=AssistantArtifact.create("csv","id,note\n01,original");
        check(parent!=null&&parent.parentSha256.isEmpty());check(parent.sha256.equals(AssistantArtifact.digest(parent.data())));
        byte[] edited="id,note\r\n01,\"edited, text\"\r\n".getBytes(StandardCharsets.UTF_8);String editHash=AssistantArtifact.digest(edited);
        AssistantArtifact child=AssistantArtifact.editedCsv(parent,edited,editHash);
        check(child.parentSha256.equals(parent.sha256)&&child.sha256.equals(editHash));
        check(child.verified(edited));edited[0]=0;check(!child.verified(edited));
        byte[] detached=child.data();detached[0]=0;check(child.data()[0]!=0);
        fails(IllegalArgumentException.class,()->AssistantArtifact.editedCsv(parent,edited,editHash));
        fails(IllegalArgumentException.class,()->AssistantArtifact.editedCsv(AssistantArtifact.create("text","x"),child.data(),child.sha256));
        check(AssistantArtifact.create("text","\ud800")==null);
        System.out.println("EH05 stream and artifact identity checks: "+checks);
    }
}
