package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.zip.ZipFile;

/** Exact, paged inspection of this application's locally built source archive. */
final class ControlSelfSource {
    private ControlSelfSource(){}
    static JSONObject index(Context app)throws Exception{
        try(InputStream input=app.getAssets().open("control/self-source-index.json")){
            return new JSONObject(new String(input.readAllBytes(),StandardCharsets.UTF_8));}
    }
    static JSONObject list(Context app,JSONObject request)throws Exception{
        JSONObject index=index(app);JSONArray files=index.getJSONArray("sources"),selected=new JSONArray();
        int start=request.optInt("start",0),limit=request.optInt("limit",40);String prefix=request.optString("prefix","");
        if(start<0||limit<1)throw new IllegalArgumentException("invalid_source_page");int matched=0,next=start;
        for(int i=0;i<files.length();i++){JSONObject row=files.getJSONObject(i);if(!row.getString("path").startsWith(prefix))continue;
            if(matched++<start)continue;if(selected.length()>=limit)break;selected.put(row);next++;}
        return new JSONObject().put("identity",index.getString("identity")).put("sources",selected).put("next",next)
            .put("total_sources",files.length()).put("source_authority",index.getString("sourceAuthority"));
    }
    static synchronized JSONObject source(Context app,String path)throws Exception{
        JSONObject index=index(app),selected=null;JSONArray files=index.getJSONArray("sources");
        for(int i=0;i<files.length();i++){JSONObject row=files.getJSONObject(i);if(path.equals(row.getString("path"))){selected=row;break;}}
        if(selected==null)throw new SecurityException("source_path_not_in_compiled_application");String identity=index.getString("identity");
        if(!identity.matches("[a-f0-9]{64}"))throw new SecurityException("invalid_built_source_identity");
        File cached=new File(app.getCodeCacheDir(),"control-self-source-"+identity+".zip");
        byte[] content=loadVerified(app,cached,path,selected);
        return new JSONObject(selected.toString()).put("identity",identity).put("content",new String(content,StandardCharsets.UTF_8))
            .put("uri","asterion-control-source:"+path).put("revision",identity);
    }
    private static byte[] loadVerified(Context app,File cached,String path,JSONObject selected)throws Exception{
        if(cached.isFile()){
            try{return readVerified(cached,path,selected);}
            catch(IOException|SecurityException damaged){
                // Retry from the bundled bytes once; keep the prior cache
                // until a replacement has passed the same exact receipt.
            }
        }
        File pending=File.createTempFile("self-source-",".pending",app.getCodeCacheDir());
        try{
            try(InputStream input=app.getAssets().open("control/self-source.zip");
                FileOutputStream output=new FileOutputStream(pending)){
                input.transferTo(output);output.getFD().sync();
            }
            byte[] content=readVerified(pending,path,selected);
            java.nio.file.Files.move(pending.toPath(),cached.toPath(),
                java.nio.file.StandardCopyOption.ATOMIC_MOVE,java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            return content;
        }finally{if(pending.exists())pending.delete();}
    }
    private static byte[] readVerified(File file,String path,JSONObject selected)throws Exception{
        byte[] content;
        try(ZipFile archive=new ZipFile(file)){java.util.zip.ZipEntry entry=archive.getEntry(path);
            if(entry==null||entry.getSize()!=selected.getLong("bytes"))throw new SecurityException("built_source_extent_changed");
            if(entry.getSize()>Integer.MAX_VALUE-1)throw new IllegalStateException("source_requires_streamed_analysis");
            try(InputStream input=archive.getInputStream(entry)){content=input.readNBytes((int)entry.getSize()+1);}}
        if(content.length!=selected.getLong("bytes"))throw new SecurityException("built_source_extent_changed");StringBuilder digest=new StringBuilder();
        for(byte b:MessageDigest.getInstance("SHA-256").digest(content))digest.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        if(!digest.toString().equals(selected.getString("sha256")))throw new SecurityException("built_source_digest_changed");
        return content;
    }
}
