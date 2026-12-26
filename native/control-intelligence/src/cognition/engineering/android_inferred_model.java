package __GENERATED_PACKAGE__;

import android.content.Context;
import org.json.*;
import java.util.*;
import java.io.*;
import java.nio.charset.StandardCharsets;

final class AppModel {
    final JSONObject plan,inputShape,outputShape;
    final String stateField;
    AppModel(Context context)throws Exception{
        plan=new JSONObject(read(context.getAssets().open("interface-plan.json")));
        inputShape=plan.getJSONObject("requiredInputInterface");outputShape=plan.getJSONObject("requiredOutputInterface");
        stateField=plan.isNull("durableStateField")?null:plan.getString("durableStateField");
    }
    static String read(InputStream input)throws IOException{
        try(InputStream in=input;ByteArrayOutputStream out=new ByteArrayOutputStream()){
            byte[] buf=new byte[8192];int n;while((n=in.read(buf))!=-1){if(out.size()+n>2*1024*1024)throw new IOException("Original typed document exceeds application storage extent");out.write(buf,0,n);}return out.toString(StandardCharsets.UTF_8.name());}
    }
    static Object fromJson(Object v)throws Exception{
        if(v==null||v==JSONObject.NULL)return null;
        if(v instanceof JSONObject o){Map<String,Object> map=new LinkedHashMap<>();Iterator<String> keys=o.keys();while(keys.hasNext()){String k=keys.next();map.put(k,fromJson(o.get(k)));}return map;}
        if(v instanceof JSONArray a){List<Object> list=new ArrayList<>();for(int i=0;i<a.length();i++)list.add(fromJson(a.get(i)));return list;}
        if(v instanceof Integer||v instanceof Long||v instanceof Short||v instanceof Byte)return ((Number)v).longValue();
        if(v instanceof String||v instanceof Boolean)return v;
        if(v instanceof Double d&&Double.isFinite(d))return d;
        throw new IllegalArgumentException("Unsupported JSON data type");
    }
    static Object toJson(Object v)throws Exception{
        if(v==null)return JSONObject.NULL;
        if(v instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet()){if(!(e.getKey() instanceof String k))throw new IllegalArgumentException("Named value required");o.put(k,toJson(e.getValue()));}return o;}
        if(v instanceof List<?> list){JSONArray a=new JSONArray();for(Object x:list)a.put(toJson(x));return a;}
        if(v instanceof String||v instanceof Boolean||v instanceof Number)return v;
        throw new IllegalArgumentException("Native result is not a JSON value");
    }
    static boolean matches(JSONObject shape,Object v)throws Exception{
        String kind=shape.getString("kind");
        if("any".equals(kind))return true;if("null".equals(kind))return v==null;
        if("boolean".equals(kind))return v instanceof Boolean;
        if("string".equals(kind))return v instanceof String;
        if("integer".equals(kind)||"unsignedInteger".equals(kind)){if(!(v instanceof Long))return false;long n=(Long)v;return (!"unsignedInteger".equals(kind)||n>=0)&&(!shape.has("minimum")||n>=shape.getLong("minimum"))&&(!shape.has("maximum")||n<=shape.getLong("maximum"));}
        if("number".equals(kind))return v instanceof Number&&Double.isFinite(((Number)v).doubleValue());
        if("record".equals(kind)){if(!(v instanceof Map<?,?> m))return false;JSONObject fields=shape.getJSONObject("fields");if(!shape.optBoolean("additional")&&m.size()!=fields.length())return false;
            Iterator<String> keys=fields.keys();while(keys.hasNext()){String k=keys.next();if(!m.containsKey(k)||!matches(fields.getJSONObject(k),m.get(k)))return false;}return true;}
        if("array".equals(kind)){if(!(v instanceof List<?> a)||shape.has("length")&&a.size()!=shape.getInt("length"))return false;for(Object x:a)if(!matches(shape.getJSONObject("items"),x))return false;return true;}
        if("union".equals(kind)){JSONArray a=shape.getJSONArray("options");for(int i=0;i<a.length();i++)if(matches(a.getJSONObject(i),v))return true;return false;}
        return false;
    }
    @SuppressWarnings("unchecked") Map<String,Object> solve(Map<String,Object> input)throws Exception{
        if(!matches(inputShape,input))throw new IllegalArgumentException("Complete the required inputs with valid values.");
        Object actual=MechanismEngine.solve(input);
        if(!matches(outputShape,actual)||!(actual instanceof Map<?,?>))throw new IllegalStateException("Backend result does not match the inferred original interface.");
        return (Map<String,Object>)actual;
    }
    static String human(String key){String x=key.replace('_',' ').replace('-',' ').replaceAll("([a-z])([A-Z])","$1 $2").trim();return x.isEmpty()?"Value":Character.toUpperCase(x.charAt(0))+x.substring(1);}
}
