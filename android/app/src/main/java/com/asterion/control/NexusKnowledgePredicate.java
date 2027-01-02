package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import org.json.JSONTokener;

/** Owner-selected exact field predicate for the pinned native package query.
 * Transport constructs only the existing read-only predicate algebra; it does
 * not interpret package data as instructions or implement a second matcher. */
final class NexusKnowledgePredicate {
    private final String kind,path,operation,filterJson;
    private NexusKnowledgePredicate(String kind,String path,String operation,String filterJson){this.kind=kind;this.path=path;this.operation=operation;this.filterJson=filterJson;}
    String kind(){return kind;}
    String path(){return path;}
    JSONObject filter()throws Exception{return new JSONObject(filterJson);}
    String summary(){return kind+" · "+path+" · "+operation;}
    static NexusKnowledgePredicate create(String kind,String path,String op,boolean text,String literal)throws Exception{
        if(!NexusNativeKnowledgeSession.KINDS.contains(kind)||!pointer(path)||!java.util.Set.of("present","eq","ne","lt","le","gt","ge").contains(op))throw new IllegalArgumentException("Select an exact native category, JSON Pointer and predicate");
        JSONObject operand=new JSONObject().put("path",path),filter=new JSONObject().put("op",op);
        if("present".equals(op))filter.put("value",operand);
        else{
            if(literal==null||literal.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>ProjectSourceText.availableHeap()/64)throw new IllegalArgumentException("Exact predicate literal exceeds current resource grant");
            Object value=text?literal:typed(literal);
            if(JSONObject.NULL.equals(value))throw new IllegalArgumentException("Native comparisons treat null as unknown; choose a concrete observed value");
            if(java.util.Set.of("lt","le","gt","ge").contains(op)&&!(value instanceof Number)&&!(value instanceof JSONObject rational&&rational.length()==2&&rational.has("numerator")&&rational.has("denominator")))throw new IllegalArgumentException("Numeric comparisons require a typed number or exact rational object");
            filter.put("left",operand).put("right",new JSONObject().put("literal",value));
        }
        return new NexusKnowledgePredicate(kind,path,op,filter.toString());
    }
    private static Object typed(String value)throws Exception{
        JSONTokener parser=new JSONTokener(value);if(value.isBlank())throw new IllegalArgumentException("Enter a typed JSON literal");
        Object parsed=parser.nextValue();if(parser.nextClean()!=0)throw new IllegalArgumentException("Enter one complete typed JSON literal");
        // Android's lenient JSON parser accepts bare words as strings. A
        // typed text literal must therefore be explicitly JSON quoted.
        if(parsed instanceof String&&!value.strip().startsWith("\""))throw new IllegalArgumentException("Quote JSON strings or select exact text");
        if(parsed instanceof Number n&&!Double.isFinite(n.doubleValue()))throw new IllegalArgumentException("Finite typed number required");
        return parsed;
    }
    private static boolean pointer(String input){
        if(input==null||!input.startsWith("/")||input.indexOf(0)>=0)return false;for(int i=0;i<input.length();i++)if(input.charAt(i)=='~'){if(++i>=input.length()||input.charAt(i)!='0'&&input.charAt(i)!='1')return false;}
        return true;
    }
    /** Display the exact field returned by native matching. No inferred
     * equality/ordering result is substituted for the native predicate. */
    Object field(JSONObject original)throws Exception{
        Object value=original;for(String encoded:path.substring(1).split("/",-1)){
            String token=encoded.replace("~1","/").replace("~0","~");
            if(value instanceof JSONObject record){if(!record.has(token))throw new SecurityException("Native match did not include requested exact field");value=record.get(token);}
            else if(value instanceof JSONArray rows){if(!token.matches("0|[1-9][0-9]*"))throw new SecurityException("Native match field list index differs");try{value=rows.get(Integer.parseInt(token));}catch(Exception invalid){throw new SecurityException("Native match field list index absent");}}
            else throw new SecurityException("Native match field path differs");
        }
        if(value==null||JSONObject.NULL.equals(value))throw new SecurityException("Native match field is absent or unknown");
        return value;
    }
}
