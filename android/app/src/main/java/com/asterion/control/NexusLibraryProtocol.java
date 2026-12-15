package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Set;

/** Nexus owner-selected K01 read contract, matched to Nexus 60e7188d.
 * The private corpus, other offer types and create rights are never used. */
final class NexusLibraryProtocol {
    static final String CONTRACT="asterion.control.library/1";
    static final String PACKAGE="com.asterion.nexus", AUTHORITY=PACKAGE+".control-library";
    static final String CONSENT=PACKAGE+".NexusControlLibraryConsentActivity";
    static final String READ="asterion.control.library.v1.request_read";
    static final String LIST="asterion.control.library.v1.list";
    static final String CLOSE="asterion.control.library.v1.close";
    static final long TTL=15*60_000L,MAX_READ=512L*1024*1024;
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

    static final class Grant {
        final String token;
        final long expiresAt,issuedAt,issuedElapsed,deadlineElapsed;
        private Grant(String token,long expires,long now,long elapsed){
            this.token=token;expiresAt=expires;issuedAt=now;issuedElapsed=elapsed;
            deadlineElapsed=Math.addExact(elapsed,expires-now);
        }
        static Grant accept(JSONObject reply,long now,long elapsed)throws Exception{
            keys(reply,"contract","authority","scope","expires_at_ms");
            require(CONTRACT.equals(text(reply,"contract"))&&AUTHORITY.equals(text(reply,"authority")),
                "Library contract or authority changed");
            String token=text(reply,"scope");long expiry=integer(reply,"expires_at_ms");
            require(sha(token)&&now>0&&elapsed>=0&&expiry>now&&expiry-now<=TTL,"Invalid or expired Library scope");
            return new Grant(token,expiry,now,elapsed);
        }
        boolean active(long now,long elapsed){
            return now>=issuedAt&&now<expiresAt&&elapsed>=issuedElapsed&&elapsed<deadlineElapsed;
        }
        String readAddress(Item item){
            return "content://"+AUTHORITY+"/v1/read/"+token+"/"+item.id+"/"+item.revision;
        }
    }

    static final class Item {
        final String id,revision,type,sha256,mime,parentId,parentRevision;
        final long bytes;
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
        }
        boolean same(Item other){return other!=null&&id.equals(other.id)&&revision.equals(other.revision)&&
            type.equals(other.type)&&bytes==other.bytes&&sha256.equals(other.sha256)&&mime.equals(other.mime)&&
            java.util.Objects.equals(parentId,other.parentId)&&java.util.Objects.equals(parentRevision,other.parentRevision);}
    }
    static Item selection(JSONObject reply)throws Exception{
        require(reply.toString().getBytes(StandardCharsets.UTF_8).length<=64*1024,"Library inventory limit");
        keys(reply,"contract","items");require(CONTRACT.equals(text(reply,"contract")),"Library contract changed");
        JSONArray rows=reply.getJSONArray("items");require(rows.length()>0&&rows.length()<=2,"Library scope inventory");
        Map<String,Item> items=new LinkedHashMap<>();
        for(int i=0;i<rows.length();i++){
            Item item=new Item(rows.getJSONObject(i));require(items.put(item.id,item)==null,"Duplicate Library identity");
        }
        Item selected=null;
        for(Item item:items.values())if(item.parentId==null){
            require("K01".equals(item.type)&&selected==null,"Expected one owner-selected Character");
            selected=item;
        }else{
            Item parent=items.get(item.parentId);require(parent!=null&&"K01".equals(parent.type)&&
                parent.revision.equals(item.parentRevision),"Related original is outside selected Character scope");
        }
        require(selected!=null,"No owner-selected Character");
        return selected;
    }
}
