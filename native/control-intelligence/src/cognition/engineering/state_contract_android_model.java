package __GENERATED_PACKAGE__;

import android.content.Context;
import android.util.JsonReader;
import android.util.JsonToken;
import java.io.*;
import java.util.*;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import org.json.*;

/** Native Android value bridge. Preserve exact JSON integer values and
 * distinguish missing paths from legitimate null. No domain semantics. */
final class AppModel {
    static final Object MISSING=new Object();
    final JSONObject interfacePlan, interaction, stateShape, inputShape, outputShape, ops, results;
    AppModel(Context context)throws Exception{
        interfacePlan=new JSONObject(read(context,"state_contract_interface.json"));
        String source=read(context,"state_contract_interaction_plan.json");
        if(!hash(source).equals(interfacePlan.getString("interactionPlanSourceSha256")))throw new IllegalStateException("Original route plan identity changed");
        JSONObject wrapper=new JSONObject(source);
        if(!wrapper.getString("digest").equals(interfacePlan.getString("interactionPlanDigest")))throw new IllegalStateException("Original route plan digest changed");
        interaction=wrapper.getJSONObject("body");stateShape=interfacePlan.getJSONObject("stateShape");
        inputShape=interfacePlan.getJSONObject("inputShape");outputShape=interfacePlan.getJSONObject("outputShape");
        ops=interfacePlan.getJSONObject("operations");results=interfacePlan.getJSONObject("operationResults");
    }
    static String read(Context c,String path)throws IOException{
        try(InputStream in=c.getAssets().open(path); ByteArrayOutputStream out=new ByteArrayOutputStream()){
            byte[] buf=new byte[16384];int n;while((n=in.read(buf))!=-1)out.write(buf,0,n);
            return out.toString(StandardCharsets.UTF_8.name());
        }
    }
    static String hash(String source)throws Exception{
        byte[] digest=MessageDigest.getInstance("SHA-256").digest(source.getBytes(StandardCharsets.UTF_8));StringBuilder out=new StringBuilder();for(byte b:digest)out.append(String.format(Locale.ROOT,"%02x",b&255));return out.toString();
    }
    static Object parse(String source)throws Exception{
        try(JsonReader r=new JsonReader(new StringReader(source))){r.setLenient(false);Object x=readValue(r);if(r.peek()!=JsonToken.END_DOCUMENT)throw new IOException("Unexpected trailing JSON");return x;}
    }
    static Object readValue(JsonReader r)throws Exception{
        switch(r.peek()){
            case BEGIN_OBJECT:{Map<String,Object> m=new LinkedHashMap<>();r.beginObject();while(r.hasNext()){String k=r.nextName();if(m.containsKey(k))throw new IOException("Duplicate original field: "+k);m.put(k,readValue(r));}r.endObject();return m;}
            case BEGIN_ARRAY:{List<Object> a=new ArrayList<>();r.beginArray();while(r.hasNext())a.add(readValue(r));r.endArray();return a;}
            case NULL:r.nextNull();return null;
            case BOOLEAN:return r.nextBoolean();
            case STRING:return r.nextString();
            case NUMBER:return number(r.nextString());
            default:throw new IOException("Original JSON value required");
        }
    }
    static Object number(String raw){
        if(!raw.matches("-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][+-]?[0-9]+)?"))throw new IllegalArgumentException("Invalid numeric value");
        if(raw.matches("-?(0|[1-9][0-9]*)")){BigInteger n=new BigInteger(raw);if(n.compareTo(BigInteger.valueOf(Long.MIN_VALUE))<0||n.bitLength()>64)throw new IllegalArgumentException("Integer outside native JSON range");return n.bitLength()<64?n.longValue():n;}
        double n=Double.parseDouble(raw);if(!Double.isFinite(n))throw new IllegalArgumentException("Original finite number required");return n;
    }
    static Map<String,Object> map(Object... args){Map<String,Object> m=new LinkedHashMap<>();for(int i=0;i<args.length;i+=2)m.put((String)args[i],args[i+1]);return m;}
    @SuppressWarnings("unchecked") static Map<String,Object> record(Object v){if(!(v instanceof Map<?,?>))throw new IllegalArgumentException("Original named record required");return (Map<String,Object>)v;}
    static List<?> array(Object v){if(!(v instanceof List<?> a))throw new IllegalArgumentException("Original collection required");return a;}
    static long revision(Object v){return ((Number)record(v).get("revision")).longValue();}
    static String encode(Object x)throws Exception{
        if(x==null)return "null";if(x instanceof Boolean||x instanceof BigInteger||x instanceof Long||x instanceof Integer)return String.valueOf(x);
        if(x instanceof Number n){double d=n.doubleValue();if(!Double.isFinite(d))throw new IllegalArgumentException("Nonfinite original value");return Double.toString(d);}
        if(x instanceof String s)return JSONObject.quote(s);StringBuilder out=new StringBuilder();
        if(x instanceof List<?> a){out.append('[');boolean first=true;for(Object v:a){if(!first)out.append(',');first=false;out.append(encode(v));}return out.append(']').toString();}
        Map<String,Object> m=record(x);out.append('{');boolean first=true;for(String k:new TreeSet<>(m.keySet())){if(!first)out.append(',');first=false;out.append(JSONObject.quote(k)).append(':').append(encode(m.get(k)));}return out.append('}').toString();
    }
    static boolean same(Object a,Object b)throws Exception{return encode(a).equals(encode(b));}
    static String pin(Object state)throws Exception{return hash(encode(state));}
    static BigInteger integer(Object x){return x instanceof BigInteger n?n:x instanceof Long||x instanceof Integer?BigInteger.valueOf(((Number)x).longValue()):null;}
    static boolean optional(JSONObject shape,String key){JSONArray optional=shape.optJSONArray("optionalFields");if(optional!=null)for(int i=0;i<optional.length();i++)if(key.equals(optional.optString(i)))return true;return false;}
    static boolean matches(JSONObject s,Object x)throws Exception{
        return switch(s.getString("kind")){
            case "any"->x!=MISSING;
            case "null"->x==null;
            case "boolean"->x instanceof Boolean;
            case "string"->x instanceof String;
            case "integer","unsignedInteger"->{BigInteger n=integer(x);BigInteger lower=s.has("minimum")?new BigInteger(s.get("minimum").toString()):s.getString("kind").equals("unsignedInteger")?BigInteger.ZERO:BigInteger.valueOf(Long.MIN_VALUE);BigInteger upper=s.has("maximum")?new BigInteger(s.get("maximum").toString()):s.getString("kind").equals("unsignedInteger")?BigInteger.ONE.shiftLeft(64).subtract(BigInteger.ONE):BigInteger.valueOf(Long.MAX_VALUE);yield n!=null&&n.compareTo(lower)>=0&&n.compareTo(upper)<=0;}
            case "number"->x instanceof Number n&&Double.isFinite(n.doubleValue());
            case "array"->{if(!(x instanceof List<?> a)||s.has("length")&&a.size()!=s.getInt("length"))yield false;boolean okay=true;for(Object v:a)if(!matches(s.getJSONObject("items"),v)){okay=false;break;}yield okay;}
            case "record"->{if(!(x instanceof Map<?,?> m))yield false;JSONObject f=s.getJSONObject("fields");boolean okay=true;Iterator<String> it=f.keys();while(it.hasNext()){String k=it.next();if(!m.containsKey(k)?!optional(s,k):!matches(f.getJSONObject(k),m.get(k))){okay=false;break;}}if(okay&&!s.optBoolean("additional"))for(Object k:m.keySet())if(!(k instanceof String)||!f.has((String)k)){okay=false;break;}yield okay;}
            case "union"->{JSONArray a=s.getJSONArray("options");boolean okay=false;for(int i=0;i<a.length();i++)if(matches(a.getJSONObject(i),x)){okay=true;break;}yield okay;}
            default->false;
        };
    }
    static Object get(Object x,String pointer){
        if(pointer.isEmpty())return x;if(!pointer.startsWith("/"))return MISSING;
        for(String raw:pointer.substring(1).split("/",-1)){String k=raw.replace("~1","/").replace("~0","~");
            if(x instanceof Map<?,?> m&&m.containsKey(k))x=m.get(k);
            else if(x instanceof List<?> a&&k.matches("0|[1-9][0-9]*")){try{int n=Integer.parseInt(k);if(n>=a.size())return MISSING;x=a.get(n);}catch(NumberFormatException e){return MISSING;}}
            else return MISSING;
        }return x;
    }
    static void put(Map<String,Object> m,String pointer,Object x){String[] path=pointer.substring(1).split("/",-1);for(int i=0;i<path.length;i++){String key=path[i].replace("~1","/").replace("~0","~");if(i==path.length-1)m.put(key,x);else{if(!m.containsKey(key))m.put(key,map());m=record(m.get(key));}}}
    static boolean validJournal(Map<String,Object> state){Set<Object> ids=new HashSet<>();List<?> receipts=array(state.get("receipts"));if(revision(state)!=receipts.size())return false;for(int i=0;i<receipts.size();i++){Map<String,Object> r=record(receipts.get(i));if(!(r.get("id") instanceof String id)||id.isEmpty()||!ids.add(id)||revision(r)!=i+1||((Number)r.get("expectedRevision")).longValue()!=i)return false;}return true;}
    Map<String,Object> initial(Object data)throws Exception{if(!matches(stateShape,data))throw new IllegalArgumentException("Complete original initial state required");return map("data",data,"revision",0L,"receipts",new ArrayList<>());}
    Map<String,Object> solve(Map<String,Object> state,Map<String,Object> cmd)throws Exception{
        Map<String,Object> input=map("state",state,"command",cmd);if(!matches(inputShape,input))throw new IllegalArgumentException("Invalid original state or command");
        JSONObject argShape=ops.optJSONObject((String)cmd.get("operation"));boolean prior=array(state.get("receipts")).stream().map(AppModel::record).anyMatch(r->r.get("id").equals(cmd.get("id")));
        if(argShape!=null&&validJournal(state)&&!((String)cmd.get("id")).isEmpty()&&!prior&&revision(state)==((Number)cmd.get("expectedRevision")).longValue()&&!matches(argShape,cmd.get("arguments")))return map("state",state,"status","invalid-arguments","revision",revision(state),"result",null,"error","invalid-arguments");
        Map<String,Object> out=record(source_program.solve(input));if(!matches(outputShape,out))throw new IllegalStateException("Original transition output does not match the typed source interface");
        String status=(String)out.get("status");JSONObject resultShape=results.optJSONObject((String)cmd.get("operation"));
        if(("committed".equals(status)||"replayed".equals(status))&&(resultShape==null||!matches(resultShape,out.get("result"))))throw new IllegalStateException("Original typed operation result mismatch");
        if("committed".equals(status)){if(revision(out.get("state"))!=Math.addExact(revision(state),1L)||!validJournal(record(out.get("state"))))throw new IllegalStateException("Original committed revision invariant");}
        else if(!same(out.get("state"),state))throw new IllegalStateException("Rejected or replayed command changed state");
        return out;
    }
    static String human(String key){return key.replace('_',' ').replace('-',' ').replaceAll("([a-z])([A-Z])","$1 $2");}
}
