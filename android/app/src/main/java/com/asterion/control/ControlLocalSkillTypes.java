package com.asterion.control;

import org.json.*;

/** Shared local type admission; never contacts a registry. Matches native
 * observed heterogeneous contracts while keeping upstream-owned ports out of
 * manually reviewed data. This is input admission, not a qualification claim. */
final class ControlLocalSkillTypes {
    private ControlLocalSkillTypes(){}
    static void typed(Object value,JSONObject shape,int depth)throws Exception{typed(value,shape,depth,"input");}
    private static String child(String path,String field){return path+"/"+field.replace("~","~0").replace("/","~1");}
    private static void typed(Object value,JSONObject shape,int depth,String path)throws Exception{
        if(depth>64)throw new IllegalArgumentException(path+": input nesting exceeds the current host capacity");
        String kind=shape.getString("kind");
        if("supplied-by-upstream".equals(kind))throw new IllegalArgumentException(path+": this value must come from its linked upstream computation");
        if(JSONObject.NULL.equals(value)&&shape.optBoolean("nullable"))return;
        switch(kind){
            case "record":{
                if(!(value instanceof JSONObject record))break;
                JSONObject fields=shape.getJSONObject("fields");
                for(var it=record.keys();it.hasNext();){String field=it.next();if(!fields.has(field))throw new IllegalArgumentException(child(path,field)+": unknown input field");typed(record.get(field),fields.getJSONObject(field),depth+1,child(path,field));}
                for(var it=fields.keys();it.hasNext();){String field=it.next();JSONObject spec=fields.getJSONObject(field);if(!record.has(field)&&!spec.optBoolean("optional"))throw new IllegalArgumentException(child(path,field)+": required input is missing");}return;
            }
            case "array":{
                if(!(value instanceof JSONArray array))break;
                JSONObject item=shape.getJSONObject("item");for(int i=0;i<array.length();i++)typed(array.get(i),item,depth+1,child(path,Integer.toString(i)));return;
            }
            case "union":{
                JSONArray variants=shape.getJSONArray("variants");
                // A failed alternative says only that this value does not
                // match that observed shape. It must not eliminate the other
                // independent shapes acquired by the native computation.
                for(int i=0;i<variants.length();i++)try{typed(value,variants.getJSONObject(i),depth+1,path);return;}catch(IllegalArgumentException notThisVariant){}
                throw new IllegalArgumentException(path+": value does not match any native type alternative");
            }
            case "number":if(value instanceof Number number&&Double.isFinite(number.doubleValue()))return;break;
            case "integer":if(value instanceof Byte||value instanceof Short||value instanceof Integer||value instanceof Long||value instanceof java.math.BigInteger n&&n.bitLength()<64)return;break;
            case "boolean":if(value instanceof Boolean)return;break;
            case "string":if(value instanceof String)return;break;
            case "null":if(JSONObject.NULL.equals(value))return;break;
            case "unobserved":if(value!=null)return;break;
        }
        throw new IllegalArgumentException(path+": expected "+kind);
    }
}
