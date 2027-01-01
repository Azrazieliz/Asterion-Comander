package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Set;

/** Exact existing Nexus Control Library v1 contract at the inspected
 * Nexus provider source. This does not pretend the provider exposes a
 * broad catalog, arbitrary originals or reusable write authorization. */
final class NexusOperationalLibraryProtocol {
    static final String REQUEST_NATIVE="asterion.control.library.v1.request_native_revision";
    static final String REQUEST_ORIGINAL="asterion.control.library.v1.request_original";
    static final String REQUEST_WRITE="asterion.control.library.v1.request_write";
    static final String REQUEST_ASSET="asterion.control.library.v1.request_asset";
    static final String REQUEST_ANIMATION="asterion.control.library.v1.request_animation";
    static final String REQUEST_ANIMATION_RESULT="asterion.control.library.v1.request_animation_result";
    static final String CREATE="asterion.control.library.v1.create",RECEIPT="asterion.control.library.v1.receipt";
    static final long OWNER_WRITE_MAX=Long.MAX_VALUE; // exact positive extent, owner grant and actual free storage bind each create
    private static final Map<String,String> MIME=Map.ofEntries(Map.entry("K01","application/x-asterion"),Map.entry("asset.receipt","application/json"),Map.entry("asset.E01","image/png"),Map.entry("asset.E02","image/png"),Map.entry("asset.E03","model/gltf-binary"),Map.entry("asset.E04","video/quicktime"),Map.entry("asset.E04.motion","model/gltf-binary"),Map.entry("asset.E05","audio/wav"),Map.entry("asset.E06","audio/wav"),Map.entry("asset.E07","text/plain"),Map.entry("E04.edit","application/json"),Map.entry("E04.mov","video/quicktime"),Map.entry("E04.apng","image/apng"));
    private NexusOperationalLibraryProtocol(){}
    static boolean nativeRevision(String type){return type!=null&&type.matches("native\\.(K0[2-6]|E0[1-7]|E09)");}
    static final class Item {
        final String id,revision,type,sha,mime,parentId,parentRevision;final long bytes;
        Item(JSONObject source)throws Exception{
            type=NexusLibraryProtocol.text(source,"type");boolean original="original".equals(type), independent="library.original".equals(type), nativeRevision=nativeRevision(type);
            if(original)NexusLibraryProtocol.keys(source,"itemId","revision","type","bytes","sha256","mime","parentItemId","parentRevision");else NexusLibraryProtocol.keys(source,"itemId","revision","type","bytes","sha256","mime");
            id=NexusLibraryProtocol.text(source,"itemId");revision=NexusLibraryProtocol.text(source,"revision");sha=NexusLibraryProtocol.text(source,"sha256");mime=NexusLibraryProtocol.text(source,"mime");bytes=NexusLibraryProtocol.integer(source,"bytes");
            NexusLibraryProtocol.require((original||independent||nativeRevision||MIME.containsKey(type))&&NexusLibraryProtocol.sha(id)&&NexusLibraryProtocol.sha(revision)&&NexusLibraryProtocol.sha(sha)&&bytes>=(("K01".equals(type)||nativeRevision)?200:1)&&bytes<=NexusLibraryProtocol.MAX_READ,"Exact advertised Nexus item pin required");
            NexusLibraryProtocol.require(mime.length()<=128&&mime.matches("[A-Za-z0-9.+_-]+/[A-Za-z0-9.+_-]+")&&(original||independent||nativeRevision&&"application/x-asterion".equals(mime)||mime.equals(MIME.get(type))),"Nexus item MIME changed");
            parentId=original?NexusLibraryProtocol.text(source,"parentItemId"):null;parentRevision=original?NexusLibraryProtocol.text(source,"parentRevision"):null;
            NexusLibraryProtocol.require(!original||NexusLibraryProtocol.sha(parentId)&&NexusLibraryProtocol.sha(parentRevision),"Exact original parent pin required");
        }
        JSONObject metadata()throws Exception{JSONObject row=new JSONObject().put("itemId",id).put("revision",revision).put("type",type).put("bytes",bytes).put("sha256",sha).put("mime",mime);if(parentId!=null)row.put("parentItemId",parentId).put("parentRevision",parentRevision);return row;}
        boolean same(Item other){return other!=null&&id.equals(other.id)&&revision.equals(other.revision)&&type.equals(other.type)&&sha.equals(other.sha)&&bytes==other.bytes&&mime.equals(other.mime)&&java.util.Objects.equals(parentId,other.parentId)&&java.util.Objects.equals(parentRevision,other.parentRevision);}
    }
    static Map<String,Item> inventory(JSONObject reply,String mode)throws Exception{
        NexusLibraryProtocol.keys(reply,"contract","items");NexusLibraryProtocol.require(NexusLibraryProtocol.CONTRACT.equals(NexusLibraryProtocol.text(reply,"contract")),"Nexus scope contract changed");
        JSONArray array=reply.getJSONArray("items");NexusLibraryProtocol.require(array.length()>0&&array.length()<=64,"Unsupported Nexus scope item extent");Map<String,Item> byId=new LinkedHashMap<>();
        for(int i=0;i<array.length();i++){Item item=new Item(array.getJSONObject(i));NexusLibraryProtocol.require(byId.put(item.id,item)==null,"Duplicate Nexus source identity");}
        if(REQUEST_NATIVE.equals(mode)){
            NexusLibraryProtocol.require(byId.size()==1&&byId.values().stream().allMatch(item->nativeRevision(item.type)&&item.parentId==null),"Only one exact native revision can be selected in this scope");
        }else if(REQUEST_ORIGINAL.equals(mode)){
            NexusLibraryProtocol.require(byId.values().stream().allMatch(item->"library.original".equals(item.type)&&item.parentId==null),"Only independently approved Library originals are available");
        }else if(NexusLibraryProtocol.READ.equals(mode)){
            NexusLibraryProtocol.require(byId.values().stream().allMatch(item->"K01".equals(item.type)||"original".equals(item.type)),"Read scope cannot include specialist delivery");
            for(Item item:byId.values())if(item.parentId!=null){Item parent=byId.get(item.parentId);NexusLibraryProtocol.require(parent!=null&&"K01".equals(parent.type)&&parent.revision.equals(item.parentRevision),"Original not linked to exact owner-approved Character");}
            NexusLibraryProtocol.require(byId.values().stream().anyMatch(item->"K01".equals(item.type)),"Owner-selected Character source required");
        }else if(REQUEST_ASSET.equals(mode)){
            NexusLibraryProtocol.require(byId.size()==2&&byId.values().stream().filter(item->"asset.receipt".equals(item.type)).count()==1&&byId.values().stream().allMatch(item->item.type.startsWith("asset.")),"Indivisible Nexus specialist asset/manifest required");
        }else if(REQUEST_ANIMATION.equals(mode)||REQUEST_ANIMATION_RESULT.equals(mode)){
            NexusLibraryProtocol.require(byId.size()==2&&byId.values().stream().filter(item->"E04.edit".equals(item.type)).count()==1&&byId.values().stream().anyMatch(item->"E04.mov".equals(item.type)||"E04.apng".equals(item.type)),"Indivisible Nexus animation delivery required");
        }else throw new SecurityException("Unadvertised Nexus read mode");
        return java.util.Collections.unmodifiableMap(byId);
    }
    static final class WriteRequest{
        final String operationId,profile,namespace,revision,sha;final long bytes;
        WriteRequest(String operationId,String profile,String namespace,String revision,long bytes,String sha){
            this.operationId=operationId;this.profile=profile;this.namespace=namespace;this.revision=revision;this.bytes=bytes;this.sha=sha;
            String uuid="[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}";
            NexusLibraryProtocol.require(operationId.matches(uuid)&&namespace.matches(uuid)&&profile.matches("K0[1-7]")&&NexusLibraryProtocol.sha(revision)&&NexusLibraryProtocol.sha(sha)&&bytes>=200&&bytes<=OWNER_WRITE_MAX,"Existing Nexus owner-write extent and native Knowledge identity required");
        }
        static WriteRequest parse(JSONObject row)throws Exception{
            NexusLibraryProtocol.keys(row,"operationId","profile","namespace","revision","bytes","sha256");
            return new WriteRequest(NexusLibraryProtocol.text(row,"operationId"),NexusLibraryProtocol.text(row,"profile"),NexusLibraryProtocol.text(row,"namespace"),NexusLibraryProtocol.text(row,"revision"),NexusLibraryProtocol.integer(row,"bytes"),NexusLibraryProtocol.text(row,"sha256"));
        }
        boolean same(WriteRequest other){return other!=null&&operationId.equals(other.operationId)&&profile.equals(other.profile)&&namespace.equals(other.namespace)&&revision.equals(other.revision)&&sha.equals(other.sha)&&bytes==other.bytes;}
        JSONObject json()throws Exception{return new JSONObject().put("operationId",operationId).put("profile",profile).put("namespace",namespace).put("revision",revision).put("bytes",bytes).put("sha256",sha);}
        JSONObject verifyReceipt(JSONObject receipt,String ownerProject)throws Exception{
            NexusLibraryProtocol.keys(receipt,"contract","state","operationId","projectId","collectionId","itemId","profile","namespace","revision","sha256","bytes");
            NexusLibraryProtocol.require(NexusLibraryProtocol.CONTRACT.equals(receipt.opt("contract"))&&"committed".equals(receipt.opt("state"))&&operationId.equals(receipt.opt("operationId"))&&ownerProject.equals(receipt.opt("projectId"))&&receipt.optString("collectionId").matches("nexus-control-v1-[0-9a-f]{64}")&&NexusLibraryProtocol.sha(receipt.optString("itemId"))&&profile.equals(receipt.opt("profile"))&&namespace.equals(receipt.opt("namespace"))&&revision.equals(receipt.opt("revision"))&&sha.equals(receipt.opt("sha256"))&&NexusLibraryProtocol.integer(receipt,"bytes")==bytes,"Exact committed Nexus Knowledge receipt required");
            return new JSONObject(receipt.toString());
        }
    }
}
