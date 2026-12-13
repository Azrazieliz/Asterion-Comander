package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import javax.crypto.SecretKey;
import javax.crypto.spec.SecretKeySpec;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.FileTime;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Actual encrypted storage transactions with synthetic owner material only. */
public final class ControlCognitiveIncrementalStoreTest {
    private static final SecretKey KEY=new SecretKeySpec(new byte[16],"AES");
    private static int assertions;
    interface Checked {void run()throws Exception;}
    private static void check(boolean value,String detail){assertions++;if(!value)throw new AssertionError(detail);}
    private static void rejects(Checked op,String detail)throws Exception{
        try{op.run();}catch(Exception expected){assertions++;return;}throw new AssertionError(detail);
    }
    private static ControlCognitiveStore open(Path path,boolean incremental)throws Exception{return new ControlCognitiveStore(path.toFile(),KEY,incremental);}
    private static List<Path> pages(Path root)throws Exception{
        try(var stream=Files.newDirectoryStream(root,"cognition-page-*.sealed")){List<Path> paths=new ArrayList<>();for(Path p:stream)paths.add(p);paths.sort(Path::compareTo);return paths;}
    }
    private static JSONObject source(String id,String conversation,String text)throws Exception{
        return new JSONObject().put("id",id).put("kind","conversation").put("conversation_id",conversation).put("project","Control").put("text",text).put("revision","source-r1");
    }
    private static JSONObject memory(String id,String source,int start,int end)throws Exception{
        return new JSONObject().put("id",id).put("project","Control").put("sourceSpan",new JSONObject().put("source_id",source).put("start",start).put("end",end));
    }
    public static void main(String[] args)throws Exception{
        Path root=Files.createDirectories(Path.of(args[0]));Path snapshot=root.resolve("cognition.v1.sealed");
        String text="prior ".repeat(90000)+"développement durable";String second="other ".repeat(10000)+"independent source";
        ControlCognitiveStore old=open(root,false);old.apply("source.put",source("old","original",text),"conversation:original");
        old.apply("memory.put",memory("exact","old",text.indexOf("développement"),text.length()),"conversation:original");
        byte[] legacy=Files.readAllBytes(snapshot);check(legacy[5]=='2',"legacy fixture was not V2");
        ControlCognitiveStore incremental=open(root,true);
        incremental.apply("preferences",new JSONObject().put("quiet",true),"owner");
        byte[] manifest=Files.readAllBytes(snapshot);check(manifest[5]=='3',"migration did not atomically publish V3");
        check(manifest.length<legacy.length/8,"metadata root still contains the original source payload");
        check(pages(root).size()==1,"expected one retained immutable source extent");Path first=pages(root).get(0);byte[] ciphertext=Files.readAllBytes(first);
        FileTime marker=FileTime.fromMillis(1350000000000L);Files.setLastModifiedTime(first,marker);
        check(incremental.metadataSnapshot().getString("storage_backend").equals("encrypted_incremental_source_pages"),"storage backend identity");
        check(incremental.recall("durable","Control",1).getJSONObject(0).getString("text").equals("développement durable"),"exact cited passage lost during migration");
        for(int i=0;i<8;i++)incremental.apply("preferences",new JSONObject().put("quiet",i%2==0),"owner");
        check(Arrays.equals(ciphertext,Files.readAllBytes(first)),"unrelated commits changed authenticated source bytes");
        check(Files.getLastModifiedTime(first).equals(marker),"unrelated commits rewrote the retained source extent");
        check(open(root,false).sourceSnapshot("old").getString("text").equals(text),"compatibility constructor cannot read committed V3");
        open(root,false).apply("preferences",new JSONObject().put("visible",true),"owner");
        check(Files.readAllBytes(snapshot)[5]=='3'&&Files.getLastModifiedTime(first).equals(marker),"compatibility writer downgraded or recopied V3");
        incremental.apply("source.put",source("new","independent",second),"conversation:independent");
        incremental.apply("memory.put",memory("independent","new",second.indexOf("independent"),second.length()),"conversation:independent");
        check(pages(root).size()==2&&Files.getLastModifiedTime(first).equals(marker),"adding one source recopied existing pages");
        Path other=pages(root).stream().filter(p->!p.equals(first)).findFirst().orElseThrow();
        Path orphan=root.resolve("cognition-page-"+"0".repeat(64)+".sealed");Files.write(orphan,new byte[]{1,2,3});
        byte[] intact=Files.readAllBytes(snapshot);Files.delete(snapshot);
        rejects(()->open(root,true),"missing root silently initialized an empty store over retained originals");
        rejects(()->incremental.apply("preferences",new JSONObject().put("quiet",true),"owner"),"existing instance replaced a lost root with empty state");
        check(Files.exists(orphan)&&Files.exists(first)&&Files.exists(other)&&!Files.exists(snapshot),"missing root authorized ciphertext deletion or replacement");
        Files.write(snapshot,intact);byte[] damaged=intact.clone();damaged[damaged.length-1]^=1;Files.write(snapshot,damaged);
        rejects(()->open(root,true),"bad manifest accepted");
        check(Files.exists(orphan)&&Files.exists(first)&&Files.exists(other),"unauthenticated root authorized garbage collection");
        Files.write(snapshot,intact);open(root,true);check(!Files.exists(orphan),"crash orphan was retained after authenticated recovery");
        // Damage a selected authenticated page: no new memory or empty state is
        // substituted, and metadata remains independently recoverable.
        byte[] firstIntact=Files.readAllBytes(first),bad=firstIntact.clone();bad[bad.length-9]^=1;Files.write(first,bad);
        rejects(()->incremental.recall("durable","Control",1),"page corruption became accepted evidence");
        check(Arrays.equals(intact,Files.readAllBytes(snapshot)),"failed read rewrote the committed manifest");
        Files.write(first,firstIntact);
        JSONObject deleted=incremental.deleteConversation("original");
        check(deleted.getBoolean("retained_storage_cleanup_complete"),"source deletion left pending storage cleanup");
        check(!Files.exists(first)&&Files.exists(other)&&pages(root).size()==1,"deletion failed to remove exclusive extent or erased independent evidence");
        check(incremental.recall("durable","Control",1).length()==0,"deleted source remains retrievable");
        check(open(root,true).recall("independent","Control",1).length()==1,"unrelated retained source disappeared");
        rejects(()->incremental.apply("source.put",source("old","original",text),"conversation:original"),"tombstone allowed stale resurrection");
        byte[] otherIntact=Files.readAllBytes(other);Files.delete(other);
        rejects(()->open(root,true),"missing committed page silently initialized an empty store");
        check(Files.exists(snapshot),"missing page removed root");Files.write(other,otherIntact);
        open(root,true).deleteConversation("independent");check(pages(root).isEmpty(),"last deletion retained encrypted originals");
        check(open(root,true).metadataSnapshot().getJSONObject("sources").isEmpty(),"restart resurrected removed originals");
        Path fresh=root.resolve("first-transaction");ControlCognitiveStore initialized=open(fresh,true);
        check(Files.readAllBytes(fresh.resolve("cognition.v1.sealed"))[5]=='3'&&initialized.metadataSnapshot().getLong("revision")==0,"first source transaction has no authenticated rollback root");
        Path uncommitted=fresh.resolve("cognition-page-"+"9".repeat(64)+".sealed");Files.write(uncommitted,new byte[]{1,2,3});
        check(open(fresh,true).metadataSnapshot().getJSONObject("sources").isEmpty()&&!Files.exists(uncommitted),"authenticated first-transaction rollback did not remove only its orphan");
        System.out.println("incremental encrypted source persistence assertions passed: "+assertions);
    }
}
