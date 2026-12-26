package com.asterion.control;

import org.json.*;
import java.util.*;
import java.util.regex.Pattern;

/** Optional bounded declarative v1 partner data contract. No URI, evaluator,
 * defaults, executable source, arbitrary schema reference or authority is
 * admitted. All partner actions still require the existing exact review. */
final class PartnerTypedContract {
    static final String SCHEMA="asterion.partner.typed-action/1";
    private static final Pattern FIELD=Pattern.compile("[A-Za-z][A-Za-z0-9_.-]{0,63}");
    private static final Pattern ACTION=Pattern.compile("[a-z][a-z0-9_.-]{0,79}");
    private static final Set<String> SHAPE=Set.of("type","properties","required","additionalProperties","items","enum","minimum","maximum","minLength","maxLength","minItems","maxItems");
    private PartnerTypedContract(){}
    private static boolean integer(Object v){return v instanceof Integer||v instanceof Long;}
    private static boolean finite(Object v){return v instanceof Number&&Double.isFinite(((Number)v).doubleValue());}
    private static boolean scalar(Object v,String type){
        return switch(type){
            case "integer"->integer(v);
            case "number"->finite(v);
            case "boolean"->v instanceof Boolean;
            case "string"->v instanceof String s&&s.length()<=1024;
            case "null"->v==JSONObject.NULL;
            default->false;
        };
    }
    private static void keys(JSONObject x,Set<String> allowed)throws JSONException{
        for(var it=x.keys();it.hasNext();)if(!allowed.contains(it.next()))throw new JSONException("Unsupported typed partner contract element");
    }
    private static int bounded(JSONObject x,String key,int fallback,int maximum)throws JSONException{
        if(!x.has(key))return fallback;
        Object v=x.get(key);if(!integer(v)||((Number)v).longValue()<0||((Number)v).longValue()>maximum)
            throw new JSONException("Invalid typed partner bound");
        return ((Number)v).intValue();
    }
    private static JSONObject shape(JSONObject raw,int depth,int[] budget)throws JSONException{
        if(depth>5||--budget[0]<0)throw new JSONException("Typed partner shape exceeds bounded extent");
        keys(raw,SHAPE);String kind=raw.getString("type");
        JSONObject out=new JSONObject().put("type",kind);
        if("object".equals(kind)){
            keys(raw,Set.of("type","properties","required","additionalProperties"));
            if(!Boolean.FALSE.equals(raw.opt("additionalProperties")))throw new JSONException("Typed record must declare closed fields");
            JSONObject fields=raw.getJSONObject("properties");JSONArray required=raw.getJSONArray("required");
            if(fields.length()>20||required.length()>fields.length())throw new JSONException("Typed partner field extent");
            TreeSet<String> names=new TreeSet<>();
            for(var it=fields.keys();it.hasNext();){String k=it.next();if(!FIELD.matcher(k).matches())throw new JSONException("Invalid typed field name");names.add(k);}
            JSONObject vetted=new JSONObject();
            for(String k:names)vetted.put(k,shape(fields.getJSONObject(k),depth+1,budget));
            TreeSet<String> needed=new TreeSet<>();
            for(int i=0;i<required.length();i++){String k=required.getString(i);if(!names.contains(k)||!needed.add(k))throw new JSONException("Invalid required field");}
            return out.put("properties",vetted).put("required",new JSONArray(needed)).put("additionalProperties",false);
        }
        if("array".equals(kind)){
            keys(raw,Set.of("type","items","minItems","maxItems"));
            int max=bounded(raw,"maxItems",32,64),min=bounded(raw,"minItems",0,64);
            if(min>max)throw new JSONException("Typed array limits");
            return out.put("items",shape(raw.getJSONObject("items"),depth+1,budget)).put("minItems",min).put("maxItems",max);
        }
        if(!Set.of("integer","number","boolean","string","null").contains(kind))throw new JSONException("Unknown typed partner data kind");
        Set<String> allowed=new HashSet<>(Set.of("type","enum"));
        if("string".equals(kind))allowed.addAll(Set.of("minLength","maxLength"));
        if("integer".equals(kind)||"number".equals(kind))allowed.addAll(Set.of("minimum","maximum"));
        keys(raw,allowed);
        if("string".equals(kind)){
            int max=bounded(raw,"maxLength",256,1024),min=bounded(raw,"minLength",0,1024);
            if(min>max)throw new JSONException("Typed string limits");
            out.put("minLength",min).put("maxLength",max);
        }
        if("number".equals(kind)||"integer".equals(kind)){
            for(String k:new String[]{"minimum","maximum"})if(raw.has(k)){
                Object v=raw.get(k);if(!finite(v)||"integer".equals(kind)&&!integer(v))throw new JSONException("Invalid typed numeric bound");
                out.put(k,v);
            }
            if(out.has("minimum")&&out.has("maximum")&&out.getDouble("minimum")>out.getDouble("maximum"))throw new JSONException("Typed numeric limits");
        }
        if(raw.has("enum")){
            JSONArray values=raw.getJSONArray("enum");
            if(values.length()==0||values.length()>20)throw new JSONException("Typed enum extent");
            JSONArray valid=new JSONArray();Set<String> seen=new HashSet<>();
            for(int i=0;i<values.length();i++){
                Object v=values.get(i);if(!scalar(v,kind)||!accepts(out,v)||!seen.add(new JSONObject().put("v",v).toString()))throw new JSONException("Invalid typed enum member");
                valid.put(v);
            }
            out.put("enum",valid);
        }
        return out;
    }
    static boolean accepts(JSONObject s,Object v)throws JSONException{
        String type=s.getString("type");
        if("object".equals(type)){
            if(!(v instanceof JSONObject o))return false;
            JSONObject fields=s.getJSONObject("properties");JSONArray required=s.getJSONArray("required");
            for(int i=0;i<required.length();i++)if(!o.has(required.getString(i)))return false;
            for(var it=o.keys();it.hasNext();){String k=it.next();JSONObject field=fields.optJSONObject(k);if(field==null||!accepts(field,o.get(k)))return false;}
        }else if("array".equals(type)){
            if(!(v instanceof JSONArray a)||a.length()<s.getInt("minItems")||a.length()>s.getInt("maxItems"))return false;
            for(int i=0;i<a.length();i++)if(!accepts(s.getJSONObject("items"),a.get(i)))return false;
        }else{
            if(!scalar(v,type))return false;
            if(v instanceof String x&&(x.length()<s.optInt("minLength",0)||x.length()>s.optInt("maxLength",1024)))return false;
            if(v instanceof Number n){
                if(s.has("minimum")&&n.doubleValue()<s.getDouble("minimum"))return false;
                if(s.has("maximum")&&n.doubleValue()>s.getDouble("maximum"))return false;
            }
        }
        JSONArray values=s.optJSONArray("enum");
        if(values!=null){String raw=new JSONObject().put("v",v).toString();for(int i=0;i<values.length();i++)if(raw.equals(new JSONObject().put("v",values.get(i)).toString()))return true;return false;}
        return true;
    }
    static JSONObject sanitize(JSONObject original)throws JSONException{
        keys(original,Set.of("schema","input","output","effect_class","follow_up_action","follow_up_bindings"));
        if(!SCHEMA.equals(original.optString("schema")))throw new JSONException("Unsupported typed partner contract version");
        int[] budget={128};
        JSONObject input=shape(original.getJSONObject("input"),0,budget),output=shape(original.getJSONObject("output"),0,budget);
        if(!"object".equals(input.optString("type"))||!"object".equals(output.optString("type")))
            throw new JSONException("Typed partner payload and result must be closed records");
        String effect=original.optString("effect_class","unspecified");
        if(!Set.of("observation","action","unspecified").contains(effect))throw new JSONException("Invalid declared effect class");
        JSONObject result=new JSONObject().put("schema",SCHEMA).put("input",input).put("output",output).put("effect_class",effect);
        if(original.has("follow_up_action")){
            String follow=original.getString("follow_up_action");
            if(!ACTION.matcher(follow).matches())throw new JSONException("Invalid follow-up action role");
            JSONArray mappings=original.getJSONArray("follow_up_bindings");
            if(mappings.length()>20)throw new JSONException("Follow-up mapping extent");
            JSONArray safe=new JSONArray();Set<String> destinations=new HashSet<>();
            for(int i=0;i<mappings.length();i++){
                JSONObject m=mappings.getJSONObject(i);keys(m,Set.of("fromOutputPath","toInputPath"));
                String from=m.getString("fromOutputPath"),to=m.getString("toInputPath");
                if(!pointer(from)||!pointer(to)||!destinations.add(to)||at(output,from)==null)throw new JSONException("Invalid follow-up data role");
                safe.put(new JSONObject().put("fromOutputPath",from).put("toInputPath",to));
            }
            result.put("follow_up_action",follow).put("follow_up_bindings",safe);
        }else if(original.has("follow_up_bindings"))throw new JSONException("Follow-up mapping lacks the advertised action role");
        return result;
    }
    private static boolean pointer(String x){
        if(!x.startsWith("/")||x.length()>384)return false;
        for(String p:x.substring(1).split("/",-1))if(!FIELD.matcher(p).matches())return false;
        return true;
    }
    private static JSONObject at(JSONObject s,String path){
        if(!pointer(path))return null;
        for(String p:path.substring(1).split("/")){JSONObject fields=s.optJSONObject("properties");if(fields==null)return null;s=fields.optJSONObject(p);if(s==null)return null;}
        return s;
    }
}
