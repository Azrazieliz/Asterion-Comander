package com.asterion.control;

import org.json.JSONObject;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;

/** Production folder handoff against a real disposable local destination.
 * No Android provider, creative-quality or engine execution is simulated. */
public final class NexusSpecialistProjectExportHost {
    private static void require(boolean value){if(!value)throw new AssertionError("specialist project handoff");}
    private static final class LocalTree implements FolderBundle.Destination {
        final File root;int created;
        LocalTree(File root)throws IOException{this.root=root.getCanonicalFile();}
        File exact(String id)throws IOException{File file=new File(id).getCanonicalFile();if(!file.toPath().startsWith(root.toPath()))throw new SecurityException("out of fixture root");return file;}
        FolderBundle.Node node(File f){return new FolderBundle.Node(f.getPath(),f.getName(),f.isDirectory(),f.length(),f.lastModified());}
        @Override public FolderBundle.Node stat(String id)throws Exception{File f=exact(id);if(!f.exists())throw new FileNotFoundException();return node(f);}
        @Override public List<FolderBundle.Node> children(String id)throws Exception{File[] rows=exact(id).listFiles();if(rows==null)throw new IOException();List<FolderBundle.Node> out=new ArrayList<>();for(File row:rows)out.add(node(row));return out;}
        @Override public FolderBundle.Node create(String parent,String name,boolean directory)throws Exception{File f=new File(exact(parent),name);if(!(directory?f.mkdir():f.createNewFile()))throw new IOException("existing");created++;return node(f);}
        @Override public InputStream read(String id)throws Exception{return new FileInputStream(exact(id));}
        @Override public OutputStream write(String id)throws Exception{return new FileOutputStream(exact(id));}
    }
    private static void remove(File f){File[] children=f.listFiles();if(children!=null)for(File c:children)remove(c);f.delete();}
    static void run(JSONObject brief,JSONObject signed,byte[] media,NexusOperationalLibraryProtocol.Item advertised)throws Exception{run(brief,signed,media,advertised,false);}
    static void run(JSONObject brief,JSONObject signed,byte[] media,NexusOperationalLibraryProtocol.Item advertised,boolean animation)throws Exception{
        File temp=Files.createTempDirectory("nexus-delivery-fixture").toFile();try{
            File stage=new File(temp,"stage");require(stage.mkdir());File mediaFile=new File(stage,"media");Files.write(mediaFile.toPath(),media);
            byte[] receipt=NexusSpecialistDelivery.canonical(signed).getBytes(StandardCharsets.UTF_8);File manifestFile=new File(stage,"manifest");Files.write(manifestFile.toPath(),receipt);
            var metadata=new NexusOperationalLibraryProtocol.Item(NexusOperationalProtocolHost.item(NexusOperationalProtocolHost.A,advertised.revision,animation?"E04.edit":"asset.receipt","application/json",receipt.length,NexusLibraryProtocol.hash(receipt)));
            File folder=new File(temp,"project");require(folder.mkdir());LocalTree tree=new LocalTree(folder);
            var result=NexusSpecialistProjectExport.export(tree,folder.getCanonicalPath(),brief,metadata,advertised,manifestFile,mediaFile,animation,()->{});
            require(tree.created==4&&result.receipt().getBoolean("actualBytesReopened")&&!result.receipt().getBoolean("engineIntegrationEstablished"));
            require(java.util.Arrays.equals(Files.readAllBytes(new File(result.mediaId()).toPath()),media));
            require(java.util.Arrays.equals(Files.readAllBytes(new File(result.receiptId()).toPath()),receipt));
            require(NexusSpecialistProjectExport.export(tree,folder.getCanonicalPath(),brief,metadata,advertised,manifestFile,mediaFile,animation,()->{}).rootId().equals(result.rootId())&&tree.created==4);
            // Completed members are reused, but no wrong partial result is overwritten.
            Files.delete(new File(result.receiptId()).toPath());
            require(NexusSpecialistProjectExport.export(tree,folder.getCanonicalPath(),brief,metadata,advertised,manifestFile,mediaFile,animation,()->{}).mediaId().equals(result.mediaId())&&tree.created==5);
            byte[] corrupt=media.clone();corrupt[0]^=1;Files.write(new File(result.mediaId()).toPath(),corrupt);
            try{NexusSpecialistProjectExport.export(tree,folder.getCanonicalPath(),brief,metadata,advertised,manifestFile,mediaFile,animation,()->{});throw new AssertionError("wrong existing media was accepted");}catch(SecurityException expected){}
            require(java.util.Arrays.equals(Files.readAllBytes(new File(result.mediaId()).toPath()),corrupt)&&tree.created==5);
            File other=new File(temp,"other");require(other.mkdir());LocalTree otherTree=new LocalTree(other);
            try{NexusSpecialistProjectExport.export(otherTree,other.getCanonicalPath(),new JSONObject(brief.toString()).put("signature","00"),metadata,advertised,manifestFile,mediaFile,animation,()->{});throw new AssertionError("bad signed brief was exported");}catch(SecurityException expected){}
            require(otherTree.created==0);
            try{NexusSpecialistProjectExport.export(otherTree,other.getCanonicalPath(),brief,metadata,advertised,manifestFile,mediaFile,animation,()->{throw new SecurityException("revoked");});throw new AssertionError("revoked export was created");}catch(SecurityException expected){}
            require(otherTree.created==0);
            System.out.println("Actual specialist project handoff: signed receipt/media verified, exact folder readback, repeat/resume without duplicate, mutated member and revoked/invalid exports refused");
        }finally{remove(temp);}
    }
}
