package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;

/** Current signed declaration only. The transport remains the existing
 * AppBridge, and no workflow invocation is available from this review. */
final class ControlPartnerDependencyReview {
    record Pack(String pkg,String label,String peer,JSONObject observed){}
    record Action(Pack pack,String name,JSONObject contract,String digest){}
    static Pack read(android.content.Context owner,String pkg,String label)throws Exception{
        if(!ControlSecurityPolicy.canTool(owner,"control_phone_app_invoke"))throw new SecurityException("Partner metadata review not authorized");
        return read(owner,pkg,label,AppBridge.approvedExternalIdentity(owner,pkg));
    }
    static Pack read(android.content.Context owner,String pkg,String label,String peer)throws Exception{
        if(!ControlSecurityPolicy.canTool(owner,"control_phone_app_invoke")||peer==null)
            throw new SecurityException("Original partner metadata review not authorized");
        JSONObject pack=AppBridge.capabilitiesPinned(owner,pkg,peer);
        if(!ControlSecurityPolicy.canTool(owner,"control_phone_app_invoke")||!peer.equals(AppBridge.approvedExternalIdentity(owner,pkg))||!pkg.equals(pack.opt("package"))||
            !Boolean.TRUE.equals(pack.opt("ok"))||!Boolean.TRUE.equals(pack.opt("owner_approved"))||
            !Boolean.TRUE.equals(pack.opt("capabilities_available"))||!NexusLibraryProtocol.sha(pack.optString("authority_revision")))
            throw new SecurityException("Current signed capability metadata unavailable");
        return new Pack(pkg,label,peer,pack);
    }
    /** Local approval/installed identity only; no provider call. Two
     * sequential metadata reads do not imply an atomic provider snapshot. */
    static void current(android.content.Context owner,Pack pack)throws Exception{
        if(!ControlSecurityPolicy.canTool(owner,"control_phone_app_invoke")||
            !pack.peer.equals(AppBridge.approvedExternalIdentity(owner,pack.pkg)))
            throw new SecurityException("The selected installed partner approval changed");
    }
    static List<Action> actions(Pack pack)throws Exception{
        JSONArray actions=pack.observed.getJSONArray("actions");List<Action> rows=new ArrayList<>();
        for(int i=0;i<actions.length();i++){
            JSONObject row=actions.getJSONObject(i);String name=row.getString("name");JSONObject typed=row.optJSONObject("typed_contract");
            if(typed==null||!AppBridge.uniqueAction(actions,name))continue;
            JSONObject exact=PartnerTypedContract.sanitize(typed);
            rows.add(new Action(pack,name,exact,ControlCognitiveTasks.requestSha256(exact)));
        }
        return List.copyOf(rows);
    }
    static boolean same(Action a,Action b){
        return a.pack.pkg.equals(b.pack.pkg)&&a.pack.peer.equals(b.pack.peer)&&a.name.equals(b.name)&&a.digest.equals(b.digest)&&
            a.pack.observed.optString("authority_revision").equals(b.pack.observed.optString("authority_revision"));
    }
    static Action revalidate(android.content.Context owner,Action expected,Pack current)throws Exception{
        for(Action a:actions(current))if(same(expected,a))return a;
        throw new SecurityException("The selected signed action contract or installed approval changed");
    }
    static List<PartnerSchemaCompatibility.Binding> declared(Action from,Action to)throws Exception{
        if(!from.pack.pkg.equals(to.pack.pkg)||!from.pack.observed.optString("authority_revision").equals(to.pack.observed.optString("authority_revision"))||
            !to.name.equals(from.contract.opt("follow_up_action")))return List.of();
        JSONArray rows=from.contract.getJSONArray("follow_up_bindings");List<PartnerSchemaCompatibility.Binding> result=new ArrayList<>();
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);result.add(new PartnerSchemaCompatibility.Binding(row.getString("fromOutputPath"),row.getString("toInputPath"),true));}
        return List.copyOf(result);
    }
    static PartnerSchemaCompatibility.Shape output(Action a)throws Exception{return shape(a.contract.getJSONObject("output"));}
    static PartnerSchemaCompatibility.Shape input(Action a)throws Exception{return shape(a.contract.getJSONObject("input"));}
    private static PartnerSchemaCompatibility.Shape shape(JSONObject schema)throws Exception{
        String type=schema.getString("type");Map<String,PartnerSchemaCompatibility.Shape> fields=new TreeMap<>();Set<String> required=new TreeSet<>();
        if("object".equals(type)){
            JSONObject children=schema.getJSONObject("properties");for(var keys=children.keys();keys.hasNext();){String k=keys.next();fields.put(k,shape(children.getJSONObject(k)));}
            JSONArray declared=schema.getJSONArray("required");for(int i=0;i<declared.length();i++)required.add(declared.getString(i));
        }
        PartnerSchemaCompatibility.Shape item="array".equals(type)?shape(schema.getJSONObject("items")):null;
        JSONArray enumeration=schema.optJSONArray("enum");List<PartnerSchemaCompatibility.Scalar> values=new ArrayList<>();
        for(int i=0;enumeration!=null&&i<enumeration.length();i++){
            Object v=enumeration.get(i);String kind=v instanceof Integer||v instanceof Long?"integer":v instanceof Number?"number":v instanceof Boolean?"boolean":v instanceof String?"string":"null";
            // Match the existing transport enum value representation exactly.
            String serialized=new JSONObject().put("v",v).toString();
            if("boolean".equals(kind)||"null".equals(kind))serialized=String.valueOf(v);
            values.add(new PartnerSchemaCompatibility.Scalar(kind,serialized,v instanceof Number n?n.doubleValue():0,v instanceof String s?s.length():0));
        }
        return new PartnerSchemaCompatibility.Shape(type,fields,required,item,schema.optDouble("minimum",Double.NEGATIVE_INFINITY),schema.optDouble("maximum",Double.POSITIVE_INFINITY),
            schema.optInt("array".equals(type)?"minItems":"minLength",0),schema.optInt("array".equals(type)?"maxItems":"maxLength",0),List.copyOf(values));
    }
}
