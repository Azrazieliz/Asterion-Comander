package com.asterion.control;
import org.json.*;
/** Shared local type admission; never contacts a registry. */
final class ControlLocalSkillTypes{private ControlLocalSkillTypes(){}
    static void typed(Object v,JSONObject s,int depth)throws Exception{
        if(depth>64)throw new IllegalArgumentException("reviewed skill input exceeds nesting limit");
        if(JSONObject.NULL.equals(v)&&s.optBoolean("nullable"))return;
        switch(s.getString("kind")){
        case "record":{if(!(v instanceof JSONObject o))break;JSONObject fields=s.getJSONObject("fields");for(var it=o.keys();it.hasNext();){String k=it.next();if(!fields.has(k))throw new IllegalArgumentException("unknown reviewed input field: "+k);typed(o.get(k),fields.getJSONObject(k),depth+1);}for(var it=fields.keys();it.hasNext();){String k=it.next();if(!o.has(k)&&!fields.getJSONObject(k).optBoolean("optional"))throw new IllegalArgumentException("missing reviewed input field: "+k);}return;}
        case "array":{if(!(v instanceof JSONArray a))break;for(int i=0;i<a.length();i++)typed(a.get(i),s.getJSONObject("item"),depth+1);return;}
        case "number":if(v instanceof Number n&&Double.isFinite(n.doubleValue()))return;break;
        case "integer":if(v instanceof Byte||v instanceof Short||v instanceof Integer||v instanceof Long)return;break;
        case "boolean":if(v instanceof Boolean)return;break;
        case "string":if(v instanceof String)return;break;
        case "null":if(JSONObject.NULL.equals(v))return;break;
        case "unobserved":return;
        }
        throw new IllegalArgumentException("wrong or upstream-owned input for "+s.optString("kind"));
    }
}
