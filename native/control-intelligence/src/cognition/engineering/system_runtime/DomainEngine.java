package __PACKAGE__;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Iterator;
import java.util.Map;
import java.util.TreeMap;

/** State transition implementation. The separately generated specification
 * suite is not imported by the application or used to select its output. */
public final class DomainEngine {
    public static final class Result {
        public final JSONObject response; public final JSONObject state; public final boolean changed;
        Result(JSONObject response,JSONObject state,boolean changed){this.response=response;this.state=state;this.changed=changed;}
    }
    public static JSONObject empty() throws Exception {
        JSONObject state=new JSONObject();for(String entity:Schema.ENTITIES.keySet())state.put(entity,new JSONArray());return state;
    }
    static JSONObject success() throws Exception{return new JSONObject().put("ok",true);}
    static JSONObject error(String code)throws Exception{return new JSONObject().put("ok",false).put("error",code);}
    static Result no(JSONObject state,String reason)throws Exception{return new Result(error(reason),state,false);}
    static String identity(Object value)throws Exception {if(value instanceof String)return "s:"+value;if(value instanceof Boolean)return "b:"+value; if(value instanceof Integer||value instanceof Long)return "i:"+((Number)value).longValue();throw new IllegalArgumentException("invalid identity value");}
    static boolean valid(Schema.Field field,Object value){
        if(field==null||value==null||value==JSONObject.NULL)return false;
        switch(field.kind){
            case "string":return value instanceof String;
            case "boolean":return value instanceof Boolean;
            case "integer":return (value instanceof Integer||value instanceof Long)&&((Number)value).longValue()>=Integer.MIN_VALUE&&((Number)value).longValue()<=Integer.MAX_VALUE;
            default:return false;
        }
    }
    static TreeMap<String,JSONObject> index(JSONObject state,Schema.Entity entity)throws Exception{
        JSONArray array=state.getJSONArray(entity.name);TreeMap<String,JSONObject> out=new TreeMap<>((a,b)->{byte[] x=a.getBytes(java.nio.charset.StandardCharsets.UTF_8),y=b.getBytes(java.nio.charset.StandardCharsets.UTF_8);int n=Math.min(x.length,y.length);for(int i=0;i<n;i++){int cmp=Integer.compare(x[i]&255,y[i]&255);if(cmp!=0)return cmp;}return Integer.compare(x.length,y.length);});
        for(int i=0;i<array.length();i++){JSONObject row=array.getJSONObject(i);
            String key=identity(row.get(entity.key));
            if(out.put(key,row)!=null)throw new IllegalStateException("persisted duplicate identity");
        }return out;
    }
    static JSONArray ordered(TreeMap<String,JSONObject> index){JSONArray result=new JSONArray();for(JSONObject row:index.values())result.put(row);return result;}
    static boolean equal(Object a,Object b){if(a instanceof Number&&b instanceof Number)return ((Number)a).longValue()==((Number)b).longValue();return a.equals(b);}
    static boolean referencesExist(JSONObject state,Schema.Entity entity,JSONObject row)throws Exception{
        for(Schema.Relation relation:Schema.RELATIONS)if(relation.entity.equals(entity.name)){
            Schema.Entity target=Schema.ENTITIES.get(relation.target);
            if(!index(state,target).containsKey(identity(row.get(relation.field))))return false;
        }return true;
    }
    static void validateSnapshot(JSONObject state)throws Exception{
        if(state.length()!=Schema.ENTITIES.size())throw new IllegalStateException("invalid durable domain owner count");
        for(Schema.Entity entity:Schema.ENTITIES.values()){
            for(JSONObject row:index(state,entity).values()){
                if(row.length()!=entity.fields.size())throw new IllegalStateException("invalid durable record shape");
                for(Schema.Field field:entity.fields.values())if(!valid(field,row.opt(field.name)))throw new IllegalStateException("invalid durable record field");
                if(!referencesExist(state,entity,row))throw new IllegalStateException("invalid durable relationship");
            }
        }
    }
    public static Result transition(JSONObject original,JSONObject command)throws Exception{
        String entityName=command.optString("entity",""),action=command.optString("action","");
        Schema.Entity entity=Schema.ENTITIES.get(entityName);if(entity==null)return no(original,"unknown-entity");
        String filter=command.has("field")?command.optString("field",""):null;
        String aggregate=command.has("aggregateField")?command.optString("aggregateField",""):null;
        if(!Schema.permits(action,entityName,filter,aggregate))return no(original,"unknown-operation");
        TreeMap<String,JSONObject> prior=index(original,entity);
        if(action.equals("count")||action.equals("sum")){
            Object expected=command.opt("value");
            if(filter!=null&&!valid(entity.fields.get(filter),expected))return no(original,"invalid-type");
            long total=0L;
            try{for(JSONObject row:prior.values())if(filter==null||equal(row.get(filter),expected)){
                total=Math.addExact(total,action.equals("count")?1L:row.getLong(aggregate));
            }}catch(ArithmeticException overflow){return no(original,"aggregate-overflow");}
            return new Result(success().put("value",total),original,false);
        }
        if(action.equals("list")||action.equals("find")){
            Object expected=command.opt("value");
            if(filter!=null&&!valid(entity.fields.get(filter),expected))return no(original,"invalid-type");
            JSONArray records=new JSONArray();
            for(JSONObject row:prior.values())if(filter==null||equal(row.get(filter),expected))records.put(row);
            return new Result(success().put("records",records),original,false);
        }
        JSONObject next=new JSONObject(original.toString());TreeMap<String,JSONObject> rows=index(next,entity);
        if(action.equals("create")){
            JSONObject values=command.optJSONObject("values");if(values==null)return no(original,"invalid-values");values=new JSONObject(values.toString());
            Iterator<String> keys=values.keys();while(keys.hasNext())if(!entity.fields.containsKey(keys.next()))return no(original,"invalid-field");
            for(Schema.Field field:entity.fields.values())if(field.hasInitial){
                if(values.has(field.name)&&!equal(values.get(field.name),field.initial))return no(original,"fixed-initial-field");
                values.put(field.name,field.initial);
            }
            for(Schema.Field field:entity.fields.values())if(!values.has(field.name))return no(original,"missing-field");
            for(Schema.Field field:entity.fields.values())if(!valid(field,values.opt(field.name)))return no(original,"invalid-type");
            String id=identity(values.get(entity.key));if(rows.containsKey(id))return no(original,"duplicate-key");
            JSONObject canonical=Schema.normalize(entityName,values);
            if(!referencesExist(next,entity,canonical))return no(original,"foreign-key");
            rows.put(id,canonical);
        }else{
            Object key=command.opt("key");if(!valid(entity.fields.get(entity.key),key))return no(original,"invalid-type");
            String id=identity(key);JSONObject row=rows.get(id);if(row==null)return no(original,"not-found");
            if(action.equals("delete")){
                for(Schema.Relation relation:Schema.RELATIONS)if(relation.target.equals(entityName))
                    for(JSONObject dependent:index(next,Schema.ENTITIES.get(relation.entity)).values())
                        if(equal(dependent.get(relation.field),key))return no(original,"referenced");
                rows.remove(id);
            }else if(action.equals("update")){
                JSONObject values=command.optJSONObject("values");if(values==null)return no(original,"invalid-values");
                ArrayList<String> names=new ArrayList<>();Iterator<String> it=values.keys();while(it.hasNext())names.add(it.next());Collections.sort(names);
                JSONObject candidate=new JSONObject(row.toString());
                for(String name:names){
                    Schema.Field field=entity.fields.get(name);if(field==null)return no(original,"invalid-field");
                    if(name.equals(entity.key))return no(original,"immutable-key");
                    Object value=values.opt(name);if(!valid(field,value))return no(original,"invalid-type");candidate.put(name,value);
                }
                candidate=Schema.normalize(entityName,candidate);
                if(!referencesExist(next,entity,candidate))return no(original,"foreign-key");
                rows.put(id,candidate);
            }else return no(original,"unknown-operation");
        }
        next.put(entityName,ordered(rows));validateSnapshot(next);
        return new Result(success(),next,true);
    }
}
