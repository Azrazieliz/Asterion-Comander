package __GENERATED_PACKAGE__;

import org.json.*;
import java.util.*;
import java.net.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import javax.net.ssl.HttpsURLConnection;

/** Executes only the exact independently reviewed original GET contract
 * and its inferred typed parameter/response binding. No ambient URLs,
 * credentials, arbitrary redirect, write method or implicit request. */
final class SourceEffectClient {
    static final class EffectError extends IOException{
        final boolean transientFailure;EffectError(String message,boolean retry){super(message);transientFailure=retry;}
    }
    private static String key(String x){return x.replace("~1","/").replace("~0","~");}
    static Object get(Object value,String pointer)throws Exception{
        if(pointer.isEmpty())return value;if(!pointer.startsWith("/"))throw new EffectError("Invalid reviewed source value path",false);
        for(String part:pointer.substring(1).split("/",-1)){String k=key(part);if(value instanceof Map<?,?> m&&m.containsKey(k))value=m.get(k);else if(value instanceof List<?> list&&k.matches("0|[1-9][0-9]*"))value=list.get(Integer.parseInt(k));else throw new EffectError("Original source value path unavailable",false);}return value;
    }
    @SuppressWarnings("unchecked") static Map<String,Object> bind(Map<String,Object> input,String pointer,Object value)throws Exception{
        Map<String,Object> root=(Map<String,Object>)AppModel.fromJson(AppModel.toJson(input));if(!pointer.startsWith("/"))throw new EffectError("Invalid source-bound response path",false);
        String[] parts=pointer.substring(1).split("/",-1);Map<String,Object> at=root;for(int i=0;i<parts.length-1;i++){String k=key(parts[i]);Object next=at.get(k);if(next==null){next=new LinkedHashMap<String,Object>();at.put(k,next);}if(!(next instanceof Map))throw new EffectError("Source-bound response parent is not a record",false);at=(Map<String,Object>)next;}
        String last=key(parts[parts.length-1]);if(at.containsKey(last))throw new EffectError("Source-bound response field may not be overridden",false);at.put(last,value);return root;
    }
    static Object project(Object x,JSONObject shape)throws Exception{
        Object result=x;String kind=shape.getString("kind");
        if("record".equals(kind)){if(!(x instanceof Map<?,?> m))throw new EffectError("Original service response is not a record",false);Map<String,Object> out=new LinkedHashMap<>();JSONObject fields=shape.getJSONObject("fields");Iterator<String> keys=fields.keys();while(keys.hasNext()){String k=keys.next();if(!m.containsKey(k))throw new EffectError("Original service omitted a required response field",false);out.put(k,project(m.get(k),fields.getJSONObject(k)));}result=out;}
        else if("array".equals(kind)){if(!(x instanceof List<?> a)||a.size()>4096)throw new EffectError("Original service collection exceeds admitted extent",false);List<Object> out=new ArrayList<>();for(Object value:a)out.add(project(value,shape.getJSONObject("items")));result=out;}
        if(!AppModel.matches(shape,result))throw new EffectError("Original service response violates reviewed typed projection",false);return result;
    }
    private static String encode(Object x)throws Exception{if(!(x instanceof String||x instanceof Boolean||x instanceof Number))throw new EffectError("Original request parameter must be scalar",false);StringBuilder out=new StringBuilder();for(byte raw:String.valueOf(x).getBytes(StandardCharsets.UTF_8)){int b=raw&255;if(b>=65&&b<=90||b>=97&&b<=122||b>=48&&b<=57||b==45||b==46||b==95||b==126)out.append((char)b);else out.append(String.format(Locale.ROOT,"%%%02X",b));}return out.toString();}
    static Map<String,Object> fetch(JSONObject reviewed,Map<String,Object> input)throws Exception{
        JSONObject network=reviewed.getJSONObject("network");if(!"GET".equals(network.getString("method"))||!network.optBoolean("readOnlyContractMethod")||!reviewed.optBoolean("complete")||reviewed.optBoolean("networkExecutionAuthorized",true))throw new EffectError("Unreviewed source network contract",false);
        String base=network.getString("originalServiceBaseUrl"),path=network.getString("originalPathTemplate");URI origin=URI.create(base);if(!"https".equals(origin.getScheme())||origin.getUserInfo()!=null||origin.getFragment()!=null||origin.getQuery()!=null||!origin.getRawAuthority().equals(network.getString("approvedOrigin")))throw new EffectError("Reviewed HTTPS origin changed",false);
        List<String> query=new ArrayList<>();JSONArray params=network.getJSONArray("requestParameterBindings");for(int i=0;i<params.length();i++){JSONObject param=params.getJSONObject(i);String name=param.getString("name");Object value=get(input,param.getString("originalInputField"));
            if(!AppModel.matches(param.getJSONObject("schema"),value))throw new EffectError("Original service parameter violates source type",false);
            if("path".equals(param.getString("location")))path=path.replace("{"+name+"}",encode(value));else if("query".equals(param.getString("location")))query.add(encode(name)+"="+encode(value));else throw new EffectError("Unreviewed service parameter location",false);}
        if(path.contains("{")||path.contains("}")||path.contains("..")||!path.startsWith("/"))throw new EffectError("Unresolved original service path",false);
        URI destination=URI.create(base.replaceAll("/+$","")+path+(query.isEmpty()?"":"?"+String.join("&",query)));
        if(!"https".equals(destination.getScheme())||!origin.getRawAuthority().equals(destination.getRawAuthority())||destination.getUserInfo()!=null||destination.getFragment()!=null)throw new EffectError("Request would leave exact reviewed origin",false);
        HttpsURLConnection connection=(HttpsURLConnection)destination.toURL().openConnection();connection.setRequestMethod("GET");connection.setConnectTimeout(15000);connection.setReadTimeout(20000);connection.setInstanceFollowRedirects(false);connection.setRequestProperty("Accept","application/json");connection.setUseCaches(false);
        try{
            int status=connection.getResponseCode();if(status!=200)throw new EffectError("Reviewed service returned HTTP "+status,status==408||status==429||status>=500&&status<600);
            String content=connection.getContentType();if(content==null||!content.toLowerCase(Locale.ROOT).startsWith("application/json"))throw new EffectError("Reviewed service did not return JSON",false);
            String raw=AppModel.read(connection.getInputStream());JSONTokener json=new JSONTokener(raw);Object response=AppModel.fromJson(json.nextValue());if(json.nextClean()!=0)throw new EffectError("Original service response contains trailing data",false);Object projected=project(get(response,network.getString("responseValuePath")),network.getJSONObject("targetInputProjection"));
            return bind(input,network.getString("targetOriginalInputField"),projected);
        }catch(java.net.SocketTimeoutException e){throw new EffectError("Network timed out",true);}catch(UnknownHostException e){throw new EffectError("Reviewed service unavailable",true);}finally{connection.disconnect();}
    }
}
