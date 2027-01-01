package com.asterion.control;
import org.json.*;

/** Host type admission regression for actual native shape kinds. Does not
 * substitute fixtures for execution or independent skill qualification. */
public final class ControlLocalSkillTypesTest {
    private static JSONObject type(String kind)throws Exception{return new JSONObject().put("kind",kind);}
    private static JSONObject record(JSONObject fields)throws Exception{return type("record").put("fields",fields);}
    private static JSONObject alternatives(JSONObject... kinds)throws Exception{JSONArray rows=new JSONArray();for(JSONObject item:kinds)rows.put(item);return type("union").put("variants",rows);}
    private static void accept(Object v,JSONObject s)throws Exception{ControlLocalSkillTypes.typed(v,s,0);}
    private static void reject(Object v,JSONObject s)throws Exception{try{accept(v,s);throw new AssertionError("Unexpected admission of "+v);}catch(IllegalArgumentException expected){}}
    public static void main(String[] args)throws Exception{
        JSONObject union=alternatives(type("integer"),type("string"));
        accept(7L,union);accept("symbol",union);reject(Boolean.TRUE,union);
        accept(JSONObject.NULL,alternatives(type("boolean"),type("null")));reject(JSONObject.NULL,union);
        JSONObject a=record(new JSONObject().put("x",type("integer"))),b=record(new JSONObject().put("name",type("string")));
        JSONObject alternatives=alternatives(a,b);accept(new JSONObject().put("x",2),alternatives);accept(new JSONObject().put("name","blue"),alternatives);reject(new JSONObject().put("x","wrong"),alternatives);
        JSONObject list=type("array").put("item",union);accept(new JSONArray().put(3).put("λ"),list);reject(new JSONArray().put(false),list);
        JSONObject contract=record(new JSONObject().put("external",union).put("optional",type("boolean").put("optional",true).put("nullable",true)).put("linked",type("supplied-by-upstream").put("optional",true)));
        accept(new JSONObject().put("external","fresh"),contract);accept(new JSONObject().put("external",3).put("optional",JSONObject.NULL),contract);
        reject(new JSONObject().put("external",3).put("linked",9),contract);reject(new JSONObject().put("external",3).put("linked",JSONObject.NULL),contract);reject(new JSONObject().put("external",3).put("unknown",true),contract);
        System.out.println("Native heterogeneous, optional, nullable and linked skill input contracts passed");
    }
}
