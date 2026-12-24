package com.asterion.generated.protocol;
import org.json.*;
import java.util.ArrayList;
import java.util.Collections;
import java.nio.charset.StandardCharsets;

/** Generated from an inferred original event/output protocol. Pure replay;
 * results describe the learned mechanism, not permission to cause effects. */
public final class Protocol {
    public static final String MODEL_DIGEST="@@MODEL_DIGEST@@";
    private static final JSONObject MODEL=parse(@@MODEL_EXPR@@), PLAN=parse(@@PLAN_EXPR@@);
    private Protocol(){}
    private static JSONObject parse(String hex){
        try{
            byte[] b=new byte[hex.length()/2];
            for(int i=0;i<b.length;i++)b[i]=(byte)Integer.parseInt(hex.substring(i*2,i*2+2),16);
            return new JSONObject(new String(b,StandardCharsets.UTF_8));
        }catch(Exception e){throw new ExceptionInInitializerError(e);}
    }
    public static String title(){return PLAN.optString("title");}
    public static String objective(){return PLAN.optString("objective");}
    public static String layout(){return PLAN.optString("layoutStyle");}
    public static String accent(){return PLAN.optString("accent");}
    public static int stateCount(){return MODEL.optJSONArray("states").length();}
    public static int initialState(){return MODEL.optInt("initialState");}
    public static String stateName(int state)throws JSONException{
        return PLAN.getJSONArray("stateLabels").getString(state);
    }
    public static String actionGroup(int state,Object event)throws JSONException{
        JSONArray groups=PLAN.getJSONArray("stateActions").getJSONArray(state);String wanted=canonical(event);
        for(int i=0;i<groups.length();i++){JSONObject row=groups.getJSONObject(i);if(wanted.equals(canonical(row.get("event"))))return row.getString("group");}
        throw new IllegalStateException("Missing inferred event presentation");
    }
    public static JSONArray transitions(int state)throws JSONException{
        if(state<0||state>=stateCount())throw new IllegalArgumentException("Unknown protocol state");
        return new JSONArray(MODEL.getJSONArray("states").getJSONObject(state).getJSONArray("transitions").toString());
    }
    private static boolean exact(Object value)throws JSONException{
        if(value==null||JSONObject.NULL.equals(value)||value instanceof String||value instanceof Boolean)return true;
        if(value instanceof Integer||value instanceof Long||value instanceof Byte||value instanceof Short){
            long n=((Number)value).longValue();return n>=-9007199254740991L&&n<=9007199254740991L;
        }
        if(value instanceof JSONArray array){for(int i=0;i<array.length();i++)if(!exact(array.get(i)))return false;return true;}
        if(value instanceof JSONObject object){for(java.util.Iterator<String> it=object.keys();it.hasNext();)if(!exact(object.get(it.next())))return false;return true;}
        return false;
    }
    private static String canonical(Object v)throws JSONException{
        if(v==null||JSONObject.NULL.equals(v))return "null";
        if(v instanceof String s)return JSONObject.quote(s);
        if(v instanceof Boolean||v instanceof Number)return v.toString();
        if(v instanceof JSONArray a){ArrayList<String> items=new ArrayList<>();for(int i=0;i<a.length();i++)items.add(canonical(a.get(i)));return "["+String.join(",",items)+"]";}
        if(v instanceof JSONObject o){ArrayList<String> keys=new ArrayList<>();for(java.util.Iterator<String> it=o.keys();it.hasNext();)keys.add(it.next());Collections.sort(keys);ArrayList<String> items=new ArrayList<>();for(String k:keys)items.add(JSONObject.quote(k)+":"+canonical(o.get(k)));return "{"+String.join(",",items)+"}";}
        throw new IllegalArgumentException("Unsupported JSON source value");
    }
    public static String json(Object value)throws JSONException{if(!exact(value))throw new IllegalArgumentException("Unsupported exact protocol JSON");return canonical(value);}
    public static JSONObject step(int state,Object event)throws JSONException{
        JSONArray rows=transitions(state);
        if(exact(event)){
            String key=canonical(event);
            for(int i=0;i<rows.length();i++){
                JSONObject t=rows.getJSONObject(i);
                if(canonical(t.get("event")).equals(key))
                    return new JSONObject().put("state",t.getInt("nextState")).put("known",true).put("output",t.get("output"));
            }
        }
        return new JSONObject().put("state",state).put("known",false);
    }
}
