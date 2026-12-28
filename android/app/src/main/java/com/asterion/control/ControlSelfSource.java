package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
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
            .put("total_sources",files.length()).put("source_authority",index.getString("sourceAuthority")).put("actualOwnedNativeAssetInventorySha256",index.optString("actualOwnedNativeAssetInventorySha256")).put("actualOwnedNativeAssetCount",index.optJSONArray("actualOwnedNativeAssetInventory")==null?0:index.getJSONArray("actualOwnedNativeAssetInventory").length()).put("assetBytesAreSeparateFromSourceCodeArchive",index.optBoolean("assetBytesAreSeparateFromSourceCodeArchive"));
    }
    /** One actual source archive pass for objective-driven self engineering.
     * Immutable verified snapshot may be reused across native computation
     * quanta, without rereading every file or pretending it is live Git. */
    private static java.lang.ref.SoftReference<JSONObject> sourceSnapshot=new java.lang.ref.SoftReference<>(null);
    private static boolean primary(String p){return p.startsWith("native/control-")||p.startsWith("android/app/src/")||p.startsWith("docs/control-native-intelligence/")||p.startsWith("android/")&&(p.endsWith(".gradle")||p.endsWith(".kts"))||p.startsWith("scripts/control_")&&p.endsWith(".py")||p.equals("scripts/build_control_native.py")||p.equals("scripts/verify_control_native_identity.py")||p.equals("scripts/with_control_native_identity.py")||p.equals("scripts/verify_control_wp09.py");}
    static JSONObject scope(Context app)throws Exception{
        JSONObject index=index(app);JSONArray files=index.getJSONArray("sources");long bytes=0;int selected=0;for(int i=0;i<files.length();i++){JSONObject row=files.getJSONObject(i);if(primary(row.getString("path"))){bytes=Math.addExact(bytes,row.getLong("bytes"));selected++;}}
        if(selected==0||!NexusLibraryProtocol.sha(index.optString("identity")))throw new SecurityException("Exact built intelligence source manifest unavailable.");
        return new JSONObject().put("archiveIdentity",index.getString("identity")).put("selectedPrimarySourceCount",selected).put("selectedPrimarySourceBytes",bytes).put("actualArchiveSourceCount",files.length()).put("actualBuiltAssetInventorySha256",index.optString("actualOwnedNativeAssetInventorySha256")).put("actualBuiltAssetCount",index.optJSONArray("actualOwnedNativeAssetInventory")==null?0:index.getJSONArray("actualOwnedNativeAssetInventory").length()).put("scope","Control native and Android owned source + original assessment source; shared dependency implementation outside this snapshot");
    }
    private static File archive(Context app,String identity)throws Exception{
        File cached=new File(app.getCodeCacheDir(),"control-self-source-"+identity+".zip");if(cached.isFile())return cached;
        File pending=File.createTempFile("self-source-",".pending",app.getCodeCacheDir());try{try(InputStream input=app.getAssets().open("control/self-source.zip");FileOutputStream output=new FileOutputStream(pending)){input.transferTo(output);output.getFD().sync();}java.nio.file.Files.move(pending.toPath(),cached.toPath(),java.nio.file.StandardCopyOption.ATOMIC_MOVE,java.nio.file.StandardCopyOption.REPLACE_EXISTING);}finally{if(pending.exists())pending.delete();}return cached;
    }
    static synchronized JSONObject snapshot(Context app,String expectedIdentity,java.util.function.BooleanSupplier cancelled)throws Exception{
        JSONObject index=index(app);if(!expectedIdentity.equals(index.optString("identity")))throw new SecurityException("Built self source revision changed.");JSONObject prior=sourceSnapshot.get();String assetPin=index.optString("actualOwnedNativeAssetInventorySha256");if(prior!=null&&expectedIdentity.equals(prior.optString("revision"))&&assetPin.equals(prior.optString("actualBuiltAssetInventorySha256")))return prior;
        JSONArray source=index.getJSONArray("sources"),files=new JSONArray();long bytes=0;java.util.HashSet<String> seen=new java.util.HashSet<>();
        try(ZipFile zip=new ZipFile(archive(app,expectedIdentity))){for(int i=0;i<source.length();i++){
            if(cancelled.getAsBoolean())throw new InterruptedException("self_source_snapshot_retired");JSONObject row=source.getJSONObject(i);String path=row.getString("path");if(!primary(path))continue;
            if(path.startsWith("/")||path.contains("\\")||path.contains("../")||!seen.add(path))throw new SecurityException("Invalid original own source path.");
            java.util.zip.ZipEntry entry=zip.getEntry(path);long size=row.getLong("bytes");if(entry==null||entry.getSize()!=size||size<0||size>Integer.MAX_VALUE-1)throw new SecurityException("Original own source extent changed.");byte[] content;try(InputStream in=zip.getInputStream(entry)){content=in.readNBytes((int)size+1);}
            String text=new String(content,StandardCharsets.UTF_8);if(content.length!=size||!row.getString("sha256").equals(NexusLibraryProtocol.hash(content))||!java.util.Arrays.equals(content,text.getBytes(StandardCharsets.UTF_8)))throw new SecurityException("Original own source bytes changed.");
            files.put(new JSONObject().put("path",path).put("source",text).put("sha256",row.getString("sha256")).put("language",row.getString("language")));bytes=Math.addExact(bytes,size);
        }}
        JSONObject scope=scope(app);if(!expectedIdentity.equals(scope.opt("archiveIdentity"))||files.length()!=scope.getInt("selectedPrimarySourceCount")||bytes!=scope.getLong("selectedPrimarySourceBytes"))throw new SecurityException("Self source snapshot manifest changed.");
        JSONObject result=new JSONObject().put("repositoryId","Control/actual-built-intelligence").put("revision",expectedIdentity).put("actualBuiltAssetInventorySha256",assetPin).put("actualBuiltAssetCount",scope.getInt("actualBuiltAssetCount")).put("files",files);sourceSnapshot=new java.lang.ref.SoftReference<>(result);return result;
    }
    static synchronized JSONObject source(Context app,String path)throws Exception{
        JSONObject index=index(app),selected=null;JSONArray files=index.getJSONArray("sources");
        for(int i=0;i<files.length();i++){JSONObject row=files.getJSONObject(i);if(path.equals(row.getString("path"))){selected=row;break;}}
        if(selected==null)throw new SecurityException("source_path_not_in_compiled_application");String identity=index.getString("identity");
        if(!identity.matches("[a-f0-9]{64}"))throw new SecurityException("invalid_built_source_identity");
        File cached=new File(app.getCodeCacheDir(),"control-self-source-"+identity+".zip");
        if(!cached.isFile()){
            File pending=File.createTempFile("self-source-",".pending",app.getCodeCacheDir());
            try{try(InputStream input=app.getAssets().open("control/self-source.zip");FileOutputStream output=new FileOutputStream(pending)){
                input.transferTo(output);output.getFD().sync();}
                java.nio.file.Files.move(pending.toPath(),cached.toPath(),java.nio.file.StandardCopyOption.ATOMIC_MOVE,java.nio.file.StandardCopyOption.REPLACE_EXISTING);
            }finally{if(pending.exists())pending.delete();}
        }
        byte[] content;
        try(ZipFile archive=new ZipFile(cached)){java.util.zip.ZipEntry entry=archive.getEntry(path);
            if(entry==null||entry.getSize()!=selected.getLong("bytes"))throw new SecurityException("built_source_extent_changed");
            if(entry.getSize()>Integer.MAX_VALUE-1)throw new IllegalStateException("source_requires_streamed_analysis");
            try(InputStream input=archive.getInputStream(entry)){content=input.readNBytes((int)entry.getSize()+1);}}
        if(content.length!=selected.getLong("bytes"))throw new SecurityException("built_source_extent_changed");StringBuilder digest=new StringBuilder();
        for(byte b:MessageDigest.getInstance("SHA-256").digest(content))digest.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        if(!digest.toString().equals(selected.getString("sha256")))throw new SecurityException("built_source_digest_changed");
        return new JSONObject(selected.toString()).put("identity",identity).put("content",new String(content,StandardCharsets.UTF_8))
            .put("uri","asterion-control-source:"+path).put("revision",identity);
    }
}
