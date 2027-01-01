package com.asterion.control;

import org.json.JSONObject;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.text.Normalizer;
import java.util.*;

/** Actual owner-chosen project folder handoff using Control's existing checked
 * document-tree destination. The media, exact signed brief and Nexus's signed
 * receipt are independently reopened; receipt is written last. No Library
 * membership, engine integration, execution or new media store is implied. */
final class NexusSpecialistProjectExport {
    private NexusSpecialistProjectExport(){}
    static final String BRIEF="Nexus-signed-brief.json",RECEIPT="Nexus-signed-delivery.json";
    record Result(String rootId,String rootName,String mediaId,String mediaName,String mime,String receiptId,JSONObject receipt){}
    interface Source{InputStream open()throws Exception;}
    record Part(String name,long bytes,String sha,Source source){}
    static String filename(String mime)throws Exception{return "Nexus-media."+switch(mime){
        case "image/png"->"png";case "image/apng"->"apng";case "model/gltf-binary"->"glb";case "video/quicktime"->"mov";case "audio/wav"->"wav";case "text/plain"->"txt";default->throw new SecurityException("Unadvertised specialist media format");};}
    private static String key(String name){return Normalizer.normalize(name,Normalizer.Form.NFC).toLowerCase(Locale.ROOT);}
    private static FolderBundle.Node exactChild(FolderBundle.Destination dest,String parent,String name,boolean directory)throws Exception{
        FolderBundle.Node selected=null;Set<String> ids=new HashSet<>();
        for(FolderBundle.Node node:dest.children(parent)){if(!ids.add(node.id)||node.id.equals(parent))throw new SecurityException("Destination contains aliased document IDs");if(key(node.name).equals(key(name))){
            if(selected!=null||!node.name.equals(name)||node.directory!=directory)throw new SecurityException("Ambiguous or incompatible destination name");selected=node;
        }}
        if(selected!=null&&!selected.same(dest.stat(selected.id)))throw new SecurityException("Destination identity changed");
        return selected;
    }
    private static void reopen(FolderBundle.Destination dest,FolderBundle.Node node,Part expected,NexusVerifiedStream.Gate gate)throws Exception{
        gate.check();try(InputStream input=dest.read(node.id)){if(input==null)throw new IOException("Saved destination unreadable");NexusVerifiedStream.verify(input,expected.bytes,expected.sha,gate);}gate.check();
    }
    private static FolderBundle.Node transfer(FolderBundle.Destination dest,FolderBundle.Node root,Part part,Set<String> seen,NexusVerifiedStream.Gate gate)throws Exception{
        gate.check();FolderBundle.Node prior=exactChild(dest,root.id,part.name,false);
        if(prior!=null){if(!seen.add(prior.id))throw new SecurityException("Destination returned a repeated identity");reopen(dest,prior,part,gate);return prior;}
        FolderBundle.Node created=FolderBundle.checkedCreate(dest,root,part.name,false,seen);gate.check();
        try(InputStream input=part.source.open();OutputStream output=dest.write(created.id)){
            if(input==null||output==null)throw new IOException("Exact selected file handoff unavailable");NexusVerifiedStream.copy(input,output,part.bytes,part.sha,gate);output.flush();
        }
        reopen(dest,created,part,gate);return created;
    }
    static Result export(FolderBundle.Destination dest,String parentId,JSONObject requested,NexusSpecialistDelivery pair,boolean animation,NexusVerifiedStream.Gate gate)throws Exception{
        return export(dest,parentId,requested,pair.manifest.item,pair.media.item,pair.manifest.exactFile(),pair.media.exactFile(),animation,gate);
    }
    static Result export(FolderBundle.Destination dest,String parentId,JSONObject requested,NexusOperationalLibraryProtocol.Item metadata,NexusOperationalLibraryProtocol.Item output,File manifest,File media,boolean animation,NexusVerifiedStream.Gate gate)throws Exception{
        gate.check();NexusLibraryProtocol.require(manifest.isFile()&&media.isFile()&&manifest.length()==metadata.bytes&&media.length()==output.bytes,"Exact transient specialist pair required");
        // Verify current staged manifest and request before creating anything.
        try(InputStream in=new FileInputStream(manifest)){NexusVerifiedStream.verify(in,metadata.bytes,metadata.sha,gate);}
        JSONObject signed=new JSONObject(Files.readString(manifest.toPath(),StandardCharsets.UTF_8));
        JSONObject body=NexusSpecialistDelivery.verify(requested,signed,metadata,output,animation);
        byte[] brief=NexusSpecialistDelivery.canonical(requested).getBytes(StandardCharsets.UTF_8);
        Part request=new Part(BRIEF,brief.length,NexusLibraryProtocol.hash(brief),()->new ByteArrayInputStream(brief));
        Part result=new Part(filename(output.mime),output.bytes,output.sha,()->new FileInputStream(media));
        Part receipt=new Part(RECEIPT,metadata.bytes,metadata.sha,()->new FileInputStream(manifest));
        String rootName=FolderBundle.segment("Nexus-"+metadata.sha);
        FolderBundle.Node parent=dest.stat(parentId);NexusLibraryProtocol.require(parent!=null&&parent.directory&&parent.id.equals(parentId),"Owner-selected writable project folder required");
        Set<String> seen=new HashSet<>();seen.add(parent.id);FolderBundle.Node root=exactChild(dest,parent.id,rootName,true);
        if(root==null)root=FolderBundle.checkedCreate(dest,parent,rootName,true,seen);else if(!seen.add(root.id))throw new SecurityException("Project folder alias");
        // A resumed export may reuse only exact existing members. Do not write
        // into a folder with foreign files or touch an unverified partial file.
        Map<String,Part> allowed=Map.of(request.name,request,result.name,result,receipt.name,receipt);
        Set<String> priorIds=new HashSet<>();Set<String> priorNames=new HashSet<>();
        for(FolderBundle.Node member:dest.children(root.id)){
            Part expected=allowed.get(member.name);
            if(member.directory||expected==null||!priorIds.add(member.id)||!priorNames.add(member.name)||seen.contains(member.id))throw new SecurityException("Existing project delivery has unrelated or aliased content");
            // A mismatched previous receipt or incomplete member prevents any
            // new write to this directory, not just the final marker.
            reopen(dest,member,expected,gate);
        }
        FolderBundle.Node requestNode=transfer(dest,root,request,seen,gate);
        FolderBundle.Node mediaNode=transfer(dest,root,result,seen,gate);
        FolderBundle.Node receiptNode=transfer(dest,root,receipt,seen,gate); // completion marker written after both actual outputs
        gate.check();FolderBundle.Node currentRoot=exactChild(dest,parent.id,rootName,true);
        NexusLibraryProtocol.require(currentRoot!=null&&root.id.equals(currentRoot.id),"Delivery left the selected project folder");
        List<FolderBundle.Node> finalRows=dest.children(root.id);
        NexusLibraryProtocol.require(finalRows.size()==3&&finalRows.stream().noneMatch(n->n.directory)&&finalRows.stream().map(n->n.id).collect(java.util.stream.Collectors.toSet()).equals(Set.of(requestNode.id,mediaNode.id,receiptNode.id)),"Project delivery membership changed");
        // Reopen after all publication writes; never report completion just
        // because the provider returned a created-document ID.
        reopen(dest,requestNode,request,gate);reopen(dest,mediaNode,result,gate);reopen(dest,receiptNode,receipt,gate);
        JSONObject verified=new JSONObject().put("schema","asterion.control.nexus-project-handoff/1").put("project",body.getJSONObject("brief").getString("project"))
            .put("revision",output.revision).put("signedBriefSha256",request.sha).put("signedReceiptSha256",metadata.sha).put("signedReceiptBytes",metadata.bytes)
            .put("mediaSha256",output.sha).put("mediaBytes",output.bytes).put("mime",output.mime)
            .put("actualProjectFolderVerified",true).put("actualBytesReopened",true).put("engineIntegrationEstablished",false)
            .put("trainingAuthorized",false).put("qualityAccepted",false);
        gate.check();return new Result(root.id,rootName,mediaNode.id,result.name,output.mime,receiptNode.id,verified);
    }
}
