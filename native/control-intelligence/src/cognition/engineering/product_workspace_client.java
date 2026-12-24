package @PACKAGE@;
import org.json.*;
import java.util.*;
import java.math.BigDecimal;

/** Source-derived record revision interface, exact identity and order.
 * Works on arbitrary original typed keyed collections, not a feature registry.
 */
public final class NativeWorkspaceClient {
    private final NativeServiceClient service;private final JSONObject contract;
    public NativeWorkspaceClient(NativeServiceClient service,JSONObject contract){this.service=service;this.contract=contract;}
    private JSONObject check(JSONObject receipt)throws Exception{
        if(!contract.getString("workspaceSchemaDigest").equals(receipt.optString("workspaceSchemaDigest"))||receipt.optLong("revision",-1)<0)
            throw new java.io.IOException("Workspace source contract mismatch");
        return receipt;
    }
    public JSONObject load()throws Exception{return check(service.request("GET","/workspace",null));}
    public JSONObject commit(JSONObject request)throws Exception{
        JSONObject receipt=check(service.request("POST","/workspace/changes",request));
        if(!request.getString("requestId").equals(receipt.optString("requestId"))||receipt.optLong("revision",-1)!=request.getLong("expectedRevision")+1)
            throw new java.io.IOException("Workspace revision receipt mismatch");
        return receipt;
    }
    private static boolean equal(Object a,Object b)throws JSONException{
        if(a==null||a==JSONObject.NULL)return b==null||b==JSONObject.NULL;
        if(a instanceof JSONObject x&&b instanceof JSONObject y){
            if(x.length()!=y.length())return false;Iterator<String> keys=x.keys();while(keys.hasNext()){String k=keys.next();if(!y.has(k)||!equal(x.get(k),y.get(k)))return false;}return true;
        }
        if(a instanceof JSONArray x&&b instanceof JSONArray y){if(x.length()!=y.length())return false;for(int i=0;i<x.length();i++)if(!equal(x.get(i),y.get(i)))return false;return true;}
        if(a instanceof Number&&b instanceof Number)return new BigDecimal(a.toString()).compareTo(new BigDecimal(b.toString()))==0;
        return a.equals(b);
    }
    private static Object scalarIdentity(Object id,String kind,boolean wholeFact)throws Exception{
        if("string".equals(kind)&&id instanceof String s&&(wholeFact||!s.isEmpty())&&s.length()<=512)return s;
        if("integer".equals(kind)&&id instanceof Number)return new BigDecimal(id.toString()).longValueExact();
        if("boolean".equals(kind)&&id instanceof Boolean)return id;
        throw new IllegalArgumentException("Invalid original collection record identity");
    }
    private static Object identity(JSONObject row,JSONObject spec)throws Exception{
        String kind=spec.getString("identityKind");
        if(!"tuple".equals(kind))return scalarIdentity(row.get(spec.getString("identityField")),kind,spec.optBoolean("wholeFactIdentity",false));
        JSONArray fields=spec.getJSONArray("identityFields"),kinds=spec.getJSONArray("identityKinds"),tuple=new JSONArray();
        for(int i=0;i<fields.length();i++)tuple.put(scalarIdentity(row.get(fields.getString(i)),kinds.getString(i),true));
        return tuple;
    }
    private static String key(Object id){return (id instanceof JSONArray?"t:":id instanceof String?"s:":id instanceof Boolean?"b:":"i:")+id;}
    private static LinkedHashMap<String,JSONObject> index(JSONArray records,JSONObject spec)throws Exception{
        LinkedHashMap<String,JSONObject> out=new LinkedHashMap<>();for(int i=0;i<records.length();i++){JSONObject row=records.getJSONObject(i);String id=key(identity(row,spec));
            if(out.put(id,row)!=null)throw new IllegalArgumentException("Duplicate original record identity");}return out;
    }
    public static JSONObject revisionRequest(JSONObject baseline,JSONObject draft,JSONObject contract,long expectedRevision,String requestId)throws Exception{
        JSONObject fields=contract.getJSONObject("collections"),previous=baseline.getJSONObject("problem"),next=draft.getJSONObject("problem");JSONArray edits=new JSONArray();Iterator<String> keys=fields.keys();
        while(keys.hasNext()){
            String collection=keys.next();JSONObject spec=fields.getJSONObject(collection);
            LinkedHashMap<String,JSONObject> old=index(previous.getJSONArray(collection),spec),now=index(next.getJSONArray(collection),spec);
            ArrayList<String> order=new ArrayList<>(old.keySet());
            for(var e:old.entrySet())if(!now.containsKey(e.getKey())){edits.put(new JSONObject().put("operation","remove").put("collection",collection).put("identity",identity(e.getValue(),spec)));order.remove(e.getKey());}
            for(var e:now.entrySet()){JSONObject before=old.get(e.getKey());if(before==null||!equal(before,e.getValue())){
                edits.put(new JSONObject().put("operation","put").put("collection",collection).put("identity",identity(e.getValue(),spec)).put("record",e.getValue()));if(before==null)order.add(e.getKey());}}
            if(!order.equals(new ArrayList<>(now.keySet()))){JSONArray desired=new JSONArray();for(JSONObject row:now.values())desired.put(identity(row,spec));edits.put(new JSONObject().put("operation","order").put("collection",collection).put("identities",desired));}
        }
        if(edits.length()>128)throw new IllegalArgumentException("Save at most 128 record edits per revision.");
        return new JSONObject().put("requestId",requestId).put("expectedRevision",expectedRevision).put("edits",edits);
    }
}
