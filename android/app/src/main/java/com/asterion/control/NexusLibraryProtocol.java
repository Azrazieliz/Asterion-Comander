package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Exact public Control Library contract from Nexus b89fb67a, unchanged at 71e4c7bc. No corpus,
 * private database, executable-discovery or offline-retention authority is inferred. */
final class NexusLibraryProtocol {
    static final String CONTRACT="asterion.control.library/1";
    static final String PACKAGE="com.asterion.nexus", AUTHORITY=PACKAGE+".control-library";
    static final String CONSENT=PACKAGE+".NexusControlLibraryConsentActivity";
    static final String READ="asterion.control.library.v1.request_read";
    static final String WRITE="asterion.control.library.v1.request_write";
    static final String LIST="asterion.control.library.v1.list";
    static final String CLOSE="asterion.control.library.v1.close";
    static final String CREATE="asterion.control.library.v1.create";
    static final String RECEIPT="asterion.control.library.v1.receipt";
    static final long TTL=15*60_000L,MAX_READ=512L*1024*1024,MAX_WRITE=64L*1024*1024;
    private NexusLibraryProtocol(){}

    static void require(boolean value,String reason){if(!value)throw new SecurityException(reason);}
    static boolean sha(String value){return value!=null&&value.matches("[0-9a-f]{64}");}
    static String text(JSONObject value,String name)throws Exception{
        Object raw=value.get(name);require(raw instanceof String,"Library text required");return (String)raw;
    }
    static long integer(JSONObject value,String name)throws Exception{
        Object raw=value.get(name);require(raw instanceof Integer||raw instanceof Long,"Library integer required");
        return ((Number)raw).longValue();
    }
    static void keys(JSONObject value,String...names){
        Set<String> actual=new HashSet<>();value.keys().forEachRemaining(actual::add);
        require(actual.equals(Set.of(names)),"Unsupported Library record");
    }
    static String hash(byte[] bytes)throws Exception{
        return hex(MessageDigest.getInstance("SHA-256").digest(bytes));
    }
    static String hex(byte[] bytes){
        StringBuilder out=new StringBuilder(bytes.length*2);
        for(byte b:bytes)out.append("0123456789abcdef".charAt((b&255)>>>4)).append("0123456789abcdef".charAt(b&15));
        return out.toString();
    }
    static JSONObject copy(JSONObject value)throws Exception{return new JSONObject(value.toString());}

    static final class Grant {
        private final String token;
        final String mode;
        final long expiresAt,issuedAt,issuedElapsed,deadlineElapsed;
        private Grant(String token,String mode,long expires,long now,long elapsed){
            this.token=token;this.mode=mode;expiresAt=expires;issuedAt=now;issuedElapsed=elapsed;
            deadlineElapsed=Math.addExact(elapsed,expires-now);
        }
        static Grant accept(JSONObject reply,String mode,long now,long elapsed)throws Exception{
            keys(reply,"contract","authority","scope","expires_at_ms");
            require(READ.equals(mode)||WRITE.equals(mode),"Unsupported consent mode");
            require(CONTRACT.equals(text(reply,"contract"))&&AUTHORITY.equals(text(reply,"authority")),
                "Library contract or authority changed");
            String token=text(reply,"scope");long expiry=integer(reply,"expires_at_ms");
            require(sha(token)&&now>0&&elapsed>=0&&expiry>now&&expiry-now<=TTL,"Invalid or expired Library scope");
            return new Grant(token,mode,expiry,now,elapsed);
        }
        boolean active(long now,long elapsed){
            return now>=issuedAt&&now<expiresAt&&elapsed>=issuedElapsed&&elapsed<deadlineElapsed;
        }
        String token(){return token;} // Never include in logs, receipts, backups or public status.
        String readAddress(Item item){
            require(READ.equals(mode),"Read consent required");
            return "content://"+AUTHORITY+"/v1/read/"+token+"/"+item.id+"/"+item.revision;
        }
    }

    static final class Item {
        final String id,revision,type,sha256,mime,parentId,parentRevision;
        final long bytes;
        private final String serialized;
        Item(JSONObject source)throws Exception{
            type=text(source,"type");
            if("original".equals(type))keys(source,"itemId","revision","type","bytes","sha256","mime","parentItemId","parentRevision");
            else keys(source,"itemId","revision","type","bytes","sha256","mime");
            require("K01".equals(type)||"original".equals(type),"Unadvertised Library type");
            id=text(source,"itemId");revision=text(source,"revision");sha256=text(source,"sha256");mime=text(source,"mime");
            bytes=integer(source,"bytes");
            require(sha(id)&&sha(revision)&&sha(sha256)&&bytes>=("K01".equals(type)?200:1)&&bytes<=MAX_READ,
                "Invalid Library source pin");
            require(mime.length()<=128&&mime.matches("[A-Za-z0-9.+_-]+/[A-Za-z0-9.+_-]+"),"Invalid MIME");
            if("K01".equals(type))require("application/x-asterion".equals(mime),"Character MIME changed");
            parentId=source.has("parentItemId")?text(source,"parentItemId"):null;
            parentRevision=source.has("parentRevision")?text(source,"parentRevision"):null;
            require(parentId==null||sha(parentId)&&sha(parentRevision),"Invalid parent source pin");
            serialized=source.toString();
        }
        JSONObject json()throws Exception{return new JSONObject(serialized);}
        boolean same(Item other){return other!=null&&id.equals(other.id)&&revision.equals(other.revision)&&
            type.equals(other.type)&&bytes==other.bytes&&sha256.equals(other.sha256)&&mime.equals(other.mime)&&
            java.util.Objects.equals(parentId,other.parentId)&&java.util.Objects.equals(parentRevision,other.parentRevision);}
    }
    static Map<String,Item> inventory(JSONObject reply)throws Exception{
        require(reply.toString().getBytes(StandardCharsets.UTF_8).length<=64*1024,"Library inventory limit");
        keys(reply,"contract","items");require(CONTRACT.equals(text(reply,"contract")),"Library contract changed");
        JSONArray rows=reply.getJSONArray("items");require(rows.length()>0&&rows.length()<=64,"Library scope inventory");
        Map<String,Item> items=new LinkedHashMap<>();
        for(int i=0;i<rows.length();i++){
            Item item=new Item(rows.getJSONObject(i));require(items.put(item.id,item)==null,"Duplicate Library identity");
        }
        for(Item item:items.values())if(item.parentId!=null){
            Item parent=items.get(item.parentId);require(parent!=null&&"K01".equals(parent.type)&&
                parent.revision.equals(item.parentRevision),"Related original is outside selected Character scope");
        }
        return java.util.Collections.unmodifiableMap(items);
    }

    static JSONObject writeRequest(JSONObject value)throws Exception{
        keys(value,"operationId","profile","namespace","revision","bytes","sha256");
        String uuid="[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}";
        require(text(value,"operationId").matches(uuid)&&text(value,"namespace").matches(uuid)&&
            text(value,"profile").matches("K0[1-7]")&&sha(text(value,"revision"))&&sha(text(value,"sha256")),
            "Invalid signed artifact request");
        long bytes=integer(value,"bytes");require(bytes>=200&&bytes<=MAX_WRITE,"Artifact exceeds Nexus contract");
        return copy(value);
    }
    static JSONObject receipt(JSONObject reply,JSONObject request)throws Exception{
        writeRequest(request);
        keys(reply,"contract","state","operationId","projectId","collectionId","itemId","profile","namespace","revision","sha256","bytes");
        require(CONTRACT.equals(text(reply,"contract"))&&"committed".equals(text(reply,"state")),"Artifact is not committed");
        for(String field:List.of("operationId","profile","namespace","revision","sha256"))
            require(text(reply,field).equals(text(request,field)),"Receipt names another artifact");
        require(integer(reply,"bytes")==integer(request,"bytes")&&sha(text(reply,"itemId"))&&
            text(reply,"collectionId").matches("nexus-control-v1-[0-9a-f]{64}")&&
            text(reply,"projectId").matches("[A-Za-z0-9][A-Za-z0-9_-]{0,63}"),"Receipt scope mismatch");
        return copy(reply);
    }
    static boolean sameRequest(JSONObject a,JSONObject b)throws Exception{
        writeRequest(a);writeRequest(b);
        for(String field:List.of("operationId","profile","namespace","revision","sha256"))
            if(!text(a,field).equals(text(b,field)))return false;
        return integer(a,"bytes")==integer(b,"bytes");
    }

    /** Receipt recovery never authorizes a second CREATE after uncertain dispatch. */
    static final class WriteState {
        private final JSONObject request;
        private String state="prepared";
        WriteState(JSONObject request)throws Exception{this.request=writeRequest(request);}
        JSONObject request()throws Exception{return copy(request);}
        void begin(){require("prepared".equals(state),"Artifact dispatch cannot be replayed");state="outcome-unknown";}
        JSONObject accept(JSONObject result)throws Exception{
            require("outcome-unknown".equals(state)||"committed".equals(state),"No artifact dispatch to reconcile");
            JSONObject verified=receipt(result,request);state="committed";return verified;
        }
        String state(){return state;}
        void notCommitted(){require("outcome-unknown".equals(state),"No pending receipt");}
        JSONObject status()throws Exception{return new JSONObject().put("operationId",request.getString("operationId"))
            .put("state",state).put("dispatchRetrySafe",false).put("receiptRecovery",true);}
    }
}
