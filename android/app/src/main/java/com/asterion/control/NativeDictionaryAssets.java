package com.asterion.control;
import android.content.Context;
import android.content.res.AssetManager;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.IOException;
import java.util.Locale;
import java.util.function.BooleanSupplier;
/** Optional original source library; no profile, user-controlled path,
 * automatic download, arbitrary file access or fallback to another model. */
final class NativeDictionaryAssets {
    private static final String ROOT="native-source/jmdict/";
    interface Source { byte[] read(int kind,int index,int bound)throws IOException; }
    static native String lookupNative(Source source,String pinned,String language,String word,long memory,int limit);
    static String name(int kind,int index)throws IOException{
        if(kind==0&&index==0)return "library.json";
        if(kind==1&&index>=0&&index<256)return String.format(Locale.ROOT,"index-%03d.gz",index);
        if(kind==2&&index>=0&&index<1024)return String.format(Locale.ROOT,"records-%04d.gz",index);
        throw new IOException("Unknown original dictionary asset");
    }
    static byte[] readBound(InputStream in,int max,BooleanSupplier cancelled)throws IOException{
        if(max<1||max>(8<<20)+4096)throw new IOException("Invalid original dictionary shard grant");
        ByteArrayOutputStream b=new ByteArrayOutputStream(Math.min(max,64<<10));byte[] buf=new byte[16384];int n;
        while((n=in.read(buf))!=-1){if(cancelled.getAsBoolean())throw new IOException("Original dictionary lookup interrupted");if(n>max-b.size())throw new IOException("Original dictionary shard exceeds byte grant");b.write(buf,0,n);}return b.toByteArray();
    }
    static JSONObject lookup(Context context,JSONObject request,BooleanSupplier cancelled)throws Exception{
        if(!NativeControlKernel.available())throw new IllegalStateException("Native kernel not loaded");
        if(request.has("path")||request.has("url")||request.has("revision")||request.has("sourceDirectory"))throw new SecurityException("Only a packaged and independently pinned dictionary is authorized");
        String language=request.getString("sourceLanguage"),word=request.getString("word");JSONObject grant=request.getJSONObject("grant");long bytes=grant.getLong("memoryBytes");int limit=request.optInt("maximumRows",16);
        if(!("ja".equals(language)||"en".equals(language))||word.isBlank()||word.length()>1024||bytes<(24L<<20)||bytes>(256L<<20)||limit<1||limit>64)throw new IllegalArgumentException("Invalid bounded lexical source query");
        AssetManager am=context.getApplicationContext().getAssets();String pin;
        try(InputStream p=am.open(ROOT+"release-pin.txt")){pin=new String(readBound(p,128,cancelled),java.nio.charset.StandardCharsets.US_ASCII).trim();}
        catch(java.io.FileNotFoundException e){throw new IOException("Optional original dictionary not included in this release",e);}
        if(!pin.matches("[0-9a-f]{64}"))throw new IOException("Missing release-pinned dictionary revision");
        Source supplier=(k,i,max)->{try(InputStream in=am.open(ROOT+name(k,i),AssetManager.ACCESS_STREAMING)){return readBound(in,max,cancelled);}};
        JSONObject reply=new JSONObject(lookupNative(supplier,pin,language,word,bytes,limit));
        if(!reply.optBoolean("ok",false))throw new IOException(reply.optString("error","Original dictionary source unavailable"));
        return reply.getJSONObject("result");
    }
}
