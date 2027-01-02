package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

/** Existing Rounder-owned, read-only inventory contract. No file opening,
 * account credentials, new folder scope or generated partner actions. */
final class RounderInventoryContract {
    static final String PACKAGE="com.openlocal.office",META="rounder.inventory.meta",PAGE="rounder.inventory.page";
    private RounderInventoryContract(){}
    record Scope(String root,String account,long generation,long entries){}
    record Row(String path,String type,boolean folder,Long bytes){}
    record Page(List<Row> rows,String next,boolean more,long seen){}
    record Observation(String state,JSONObject body){}
    static boolean supports(JSONObject pack){
        try{
            if(pack==null||!PACKAGE.equals(pack.opt("package"))||!Boolean.TRUE.equals(pack.opt("ok"))||
                !Boolean.TRUE.equals(pack.opt("owner_approved"))||!Boolean.TRUE.equals(pack.opt("capabilities_available"))||
                !pack.optString("authority_revision").matches("[a-f0-9]{64}"))return false;
            JSONArray actions=pack.getJSONArray("actions");
            return AppBridge.uniqueAction(actions,META)&&AppBridge.uniqueAction(actions,PAGE);
        }catch(Exception invalid){return false;}
    }
    static JSONObject invocation(String revision,String action,String request,Scope scope,String after)throws Exception{
        if(!revision.matches("[a-f0-9]{64}")||!request.matches("rounder-inventory-[a-f0-9]{32}")||
            (!META.equals(action)&&!PAGE.equals(action)))throw new SecurityException("Invalid inventory operation identity");
        JSONObject payload=new JSONObject();
        if(PAGE.equals(action)){
            if(scope==null||after==null||!after.isEmpty()&&!descendant(scope.root,after))throw new SecurityException("Invalid original inventory scope");
            payload.put("generation",scope.generation).put("after",after).put("format","json");
        }
        return new JSONObject().put("package",PACKAGE).put("action",action).put("request_id",request)
            .put("expected_authority_revision",revision).put("payload",payload);
    }
    static Observation observe(JSONObject envelope,String request,String action)throws Exception{
        if(envelope==null||!PACKAGE.equals(envelope.opt("package"))||!request.equals(envelope.opt("request_id"))||
            envelope.has("action")&&!action.equals(envelope.opt("action")))throw new SecurityException("Inventory receipt identity differs");
        JSONObject receipt=envelope.optJSONObject("result");
        if(receipt==null){
            if(Boolean.FALSE.equals(envelope.opt("ok"))&&"outcome_unknown".equals(envelope.opt("status")))
                return new Observation("unknown",null);
            // Do not retry unbound refusals or expose provider strings.
            return new Observation("unavailable",null);
        }
        if(!(receipt.opt("ok") instanceof Boolean ok)||!ok.equals(envelope.opt("ok"))||
            !(receipt.opt("status") instanceof String state)||!state.equals(envelope.opt("status"))||
            !request.equals(receipt.opt("request_id"))||
            receipt.has("package")&&!PACKAGE.equals(receipt.opt("package"))||
            receipt.has("action")&&!action.equals(receipt.opt("action")))
            throw new SecurityException("Inventory provider receipt identity differs");
        JSONObject result=receipt.optJSONObject("result");
        if(ok&&working(state))return new Observation("pending",null);
        if(ok&&"completed".equals(state)&&result!=null){
            if(working(result.optString("status")))return new Observation("pending",null);
            if("completed".equals(result.opt("status")))return new Observation("completed",result);
        }
        if(META.equals(action)&&result!=null&&"failed".equals(result.opt("status"))&&"index_error".equals(result.opt("reason")))
            return new Observation(Boolean.TRUE.equals(result.opt("index_building"))?"pending":"index_failed",null);
        return new Observation("unavailable",null);
    }
    private static boolean working(String state){return java.util.Set.of("accepted","queued","running","in_progress").contains(state);}
    private static long integer(JSONObject value,String name,long minimum)throws Exception{
        Object number=value.opt(name);
        if(!(number instanceof Integer||number instanceof Long)||((Number)number).longValue()<minimum)
            throw new SecurityException("Inventory integer missing or invalid");
        return ((Number)number).longValue();
    }
    private static boolean unicode(String text){
        return text!=null&&StandardCharsets.UTF_8.newEncoder().canEncode(text)&&text.indexOf(0)<0;
    }
    private static boolean canonicalPath(String path){
        if(!unicode(path)||!path.startsWith("/"))return false;
        if("/".equals(path))return true;
        for(String part:path.substring(1).split("/",-1))if(part.isEmpty()||".".equals(part)||"..".equals(part))return false;
        return true;
    }
    private static String childPrefix(String root){return "/".equals(root)?"/":root+"/";}
    private static boolean descendant(String root,String path){
        return canonicalPath(path)&&!root.equals(path)&&path.startsWith(childPrefix(root));
    }
    private static int utf8Order(String a,String b){
        return java.util.Arrays.compareUnsigned(a.getBytes(StandardCharsets.UTF_8),b.getBytes(StandardCharsets.UTF_8));
    }
    static Scope scope(JSONObject metadata)throws Exception{
        if(!Boolean.TRUE.equals(metadata.opt("complete_for_index_generation"))||
            !(metadata.opt("root") instanceof String root)||!canonicalPath(root)||
            !(metadata.opt("account_fingerprint") instanceof String account)||!account.matches("[0-9a-f]{24}"))
            throw new SecurityException("Complete approved folder inventory not established");
        return new Scope(root,account,integer(metadata,"generation",1),integer(metadata,"entries",0));
    }
    static Page page(Scope scope,String after,long seen,JSONObject data)throws Exception{
        if(scope==null||after==null||seen<0||seen>scope.entries||
            !scope.root.equals(data.opt("root"))||!scope.account.equals(data.opt("account_fingerprint"))||
            scope.generation!=integer(data,"generation",1))throw new SecurityException("Inventory account, folder or generation changed");
        JSONArray items=data.optJSONArray("items");
        if(items==null||integer(data,"count",0)!=items.length()||!(data.opt("has_more") instanceof Boolean more)||
            !(data.opt("next_after") instanceof String next)||!unicode(next))
            throw new SecurityException("Invalid inventory page contract");
        ArrayList<Row> rows=new ArrayList<>(items.length());String previous=after;
        for(int i=0;i<items.length();i++){
            JSONObject row=items.getJSONObject(i);
            if(!(row.opt("path") instanceof String path)||!descendant(scope.root,path)||utf8Order(path,previous)<=0||
                !(row.opt("parent") instanceof String parent)||!canonicalPath(parent)||
                (!scope.root.equals(parent)&&!descendant(scope.root,parent))||!path.startsWith(childPrefix(parent))||
                !(row.opt("name") instanceof String name)||!unicode(name)||
                !(row.opt("type") instanceof String type)||!unicode(type)||!(row.opt("folder") instanceof Boolean folder)||
                !row.has("size")||!row.has("modified")||!row.has("md5"))
                throw new SecurityException("Invalid or escaped inventory row");
            Object bytes=row.opt("size"),modified=row.opt("modified"),md5=row.opt("md5");
            Long size=null;
            if(bytes!=null&&bytes!=JSONObject.NULL){
                if(!(bytes instanceof Integer||bytes instanceof Long)||((Number)bytes).longValue()<-1)throw new SecurityException("Invalid inventory file size");
                size=((Number)bytes).longValue();
            }
            if(modified!=null&&modified!=JSONObject.NULL&&!(modified instanceof Integer||modified instanceof Long)||
                md5!=null&&md5!=JSONObject.NULL&&!(md5 instanceof String))throw new SecurityException("Invalid inventory metadata type");
            rows.add(new Row(path,type,folder,size));previous=path;
        }
        if(!rows.isEmpty()&&!next.equals(previous)||rows.isEmpty()&&more||items.length()>scope.entries-seen)
            throw new SecurityException("Inventory page cursor or count conflict");
        long count=seen+items.length();
        if(more&&count>=scope.entries||!more&&count!=scope.entries)throw new SecurityException("Inventory does not match complete generation count");
        return new Page(List.copyOf(rows),next,more,count);
    }
}
