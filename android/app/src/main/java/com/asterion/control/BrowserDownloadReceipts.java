package com.asterion.control;

import android.content.ContentResolver;
import android.content.Context;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.net.Uri;
import android.os.Environment;
import android.os.ParcelFileDescriptor;
import android.system.Os;
import android.system.OsConstants;
import android.system.StructStat;
import android.provider.MediaStore;
import org.json.JSONArray;
import org.json.JSONObject;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.BooleanSupplier;

/** Local journal for verified foreground Browser saves, with no source URL
 * or session material. Private-tab saves leave only their owner-selected file. */
final class BrowserDownloadReceipts {
    static final String DIRECTORY=Environment.DIRECTORY_DOWNLOADS+"/Asterion Browser/";
    static final String EXACT_PENDING=MediaStore.MediaColumns.IS_PENDING+"=? AND "+
        MediaStore.MediaColumns.RELATIVE_PATH+"=? AND "+MediaStore.MediaColumns.OWNER_PACKAGE_NAME+"=?";
    static final AtomicBoolean ACTIVE=new AtomicBoolean();
    private static final String ACTIVE_KEY="active_v1",SAVED_KEY="saved_v1";
    record Row(Uri uri,String name,long bytes,String sha256){}
    record Destination(String name,boolean pending,String path){}
    private BrowserDownloadReceipts(){}
    private static SharedPreferences prefs(Context context){
        return context.getSharedPreferences("browser_origin_download_receipts",Context.MODE_PRIVATE);
    }
    static String[] pendingArgs(Context context,Destination pending){return new String[]{"1",pending.path(),context.getPackageName()};}
    private static boolean validUri(Uri uri){
        return uri!=null&&"content".equals(uri.getScheme())&&
            "media".equals(uri.getAuthority())&&uri.getQuery()==null&&uri.getFragment()==null&&
            uri.getPath()!=null&&uri.getPath().matches("/external(?:_primary)?/downloads/[1-9][0-9]{0,18}");
    }
    private static Uri scoped(Uri uri){return MediaStore.setIncludePending(uri);}
    static Destination identity(Context context,Uri uri)throws IOException{
        if(!validUri(uri))throw new IOException("Unrecognized Downloads receipt.");
        try(Cursor row=context.getContentResolver().query(scoped(uri),new String[]{
            MediaStore.MediaColumns.DISPLAY_NAME,MediaStore.MediaColumns.IS_PENDING,
            MediaStore.MediaColumns.RELATIVE_PATH,MediaStore.MediaColumns.OWNER_PACKAGE_NAME},null,null,null)){
            if(row==null)throw new IOException("Downloads query unavailable.");
            if(!row.moveToFirst())return null;
            boolean pending=row.getInt(1)==1;
            String name=row.getString(0),path=row.getString(2);
            if(name==null||name.isBlank()||name.length()>512||row.isNull(1)||
               (row.getInt(1)!=0&&!pending)||(!DIRECTORY.equals(path)&&!"Downloads/Asterion Browser/".equals(path))||
               !context.getPackageName().equals(row.getString(3))||row.moveToNext())
                throw new IOException("Downloads destination ownership changed.");
            return new Destination(name,pending,path);
        }
    }
    static void dropStillPending(Context context,Uri uri)throws IOException{
        Destination pending=identity(context,uri);
        if(pending==null||!pending.pending())return;
        int removed=context.getContentResolver().delete(scoped(uri),EXACT_PENDING,pendingArgs(context,pending));
        if(removed!=1&&identity(context,uri)!=null)throw new IOException("Pending Downloads cleanup not verified.");
    }
    static void admit(Context context,Uri uri,boolean privateSave)throws Exception{
        if(!validUri(uri))throw new IOException("Unrecognized pending Downloads destination.");
        JSONObject pending=new JSONObject().put("uri",uri.toString()).put("private_save",privateSave);
        if(!prefs(context).edit().putString(ACTIVE_KEY,pending.toString()).commit())
            throw new IOException("Could not record the pending download.");
    }
    static void beforeRelease(Context context,Uri uri,long bytes,String hash)throws Exception{
        JSONObject pending=new JSONObject(prefs(context).getString(ACTIVE_KEY,"{}"));
        if(!uri.toString().equals(pending.optString("uri")))throw new IOException("Pending receipt changed.");
        pending.put("bytes",bytes).put("sha256",hash);
        if(!prefs(context).edit().putString(ACTIVE_KEY,pending.toString()).commit())
            throw new IOException("Could not record verified download bytes.");
    }
    private static Row row(JSONObject record){
        Uri uri=Uri.parse(record.optString("uri",""));
        String hash=record.optString("sha256",""),name=record.optString("name","");
        long bytes=record.optLong("bytes",-1);
        return validUri(uri)&&hash.matches("[a-f0-9]{64}")&&bytes>=0?new Row(uri,name,bytes,hash):null;
    }
    // Called only while holding ACTIVE, with no live writer behind a pending record.
    static void recover(Context context)throws Exception{
        SharedPreferences store=prefs(context);
        String raw=store.getString(ACTIVE_KEY,"");
        if(raw.isEmpty())return;
        JSONObject current=new JSONObject(raw);
        Uri uri=Uri.parse(current.getString("uri"));
        Destination destination=identity(context,uri);
        if(destination!=null&&destination.pending()){
            dropStillPending(context,uri);
        }else if(destination!=null){
            Row output=row(current.put("name",destination.name()));
            if(output!=null){recordVisible(context,output);return;}
        }
        if(!store.edit().remove(ACTIVE_KEY).commit())throw new IOException("Could not reconcile the download journal.");
    }
    static void recordVisible(Context context,Row output)throws Exception{
        SharedPreferences store=prefs(context);
        JSONObject pending=new JSONObject(store.getString(ACTIVE_KEY,"{}"));
        if(!output.uri().toString().equals(pending.optString("uri")))throw new IOException("Pending receipt changed.");
        // A private save is explicitly retained as an Android file, not as
        // a persistent Browser receipt. Recovery applies the same rule.
        if(pending.optBoolean("private_save",false)){
            if(!store.edit().remove(ACTIVE_KEY).commit())throw new IOException("Private download cleanup not confirmed.");
            return;
        }
        JSONArray old=new JSONArray(store.getString(SAVED_KEY,"[]")),next=new JSONArray();
        next.put(new JSONObject().put("uri",output.uri().toString()).put("name",output.name())
            .put("bytes",output.bytes()).put("sha256",output.sha256()));
        for(int i=0;i<old.length()&&next.length()<40;i++){
            JSONObject candidate=old.optJSONObject(i);
            if(candidate!=null&&!output.uri().toString().equals(candidate.optString("uri")))next.put(candidate);
        }
        if(!store.edit().putString(SAVED_KEY,next.toString()).remove(ACTIVE_KEY).commit())
            throw new IOException("Could not retain the visible download receipt.");
    }
    static List<Row> saved(Context context)throws Exception{
        List<Row> result=new ArrayList<>();
        JSONArray entries=new JSONArray(prefs(context).getString(SAVED_KEY,"[]"));
        for(int i=0;i<entries.length()&&i<40;i++){
            JSONObject entry=entries.optJSONObject(i);
            if(entry==null)continue;
            Row output=row(entry);
            if(output!=null)result.add(output);
        }
        return result;
    }
    private static StructStat regular(ParcelFileDescriptor file)throws Exception{
        if(file==null)throw new IOException("Downloads descriptor unavailable.");
        StructStat stat=Os.fstat(file.getFileDescriptor());
        if(!OsConstants.S_ISREG(stat.st_mode))throw new IOException("Destination is not a regular file.");
        return stat;
    }
    private static boolean sameFile(StructStat first,StructStat second){
        return first.st_dev==second.st_dev&&first.st_ino==second.st_ino&&first.st_size==second.st_size&&
            first.st_mtime==second.st_mtime&&first.st_ctime==second.st_ctime;
    }
    static void verify(Context context,Row receipt,BooleanSupplier cancelled)throws Exception{
        Destination before=identity(context,receipt.uri());
        if(before==null||before.pending())throw new IOException("Saved file no longer available.");
        ContentResolver files=context.getContentResolver();
        ParcelFileDescriptor fd=files.openFileDescriptor(receipt.uri(),"r");
        if(fd==null)throw new IOException("Downloads descriptor unavailable.");
        try(ParcelFileDescriptor.AutoCloseInputStream input=new ParcelFileDescriptor.AutoCloseInputStream(fd)){
            StructStat opened=regular(fd);
            if(opened.st_size!=receipt.bytes())throw new IOException("Downloaded file size changed.");
            BrowserDownloadContract.DestinationEvidence check=BrowserDownloadContract.readDestination(input,receipt.bytes(),cancelled);
            if(!receipt.sha256().equals(check.sha256)||!sameFile(opened,regular(fd))||
                !before.equals(identity(context,receipt.uri())))
                throw new IOException("Saved file no longer matches the original Browser receipt.");
            try(ParcelFileDescriptor reopened=files.openFileDescriptor(receipt.uri(),"r")){
                if(!sameFile(opened,regular(reopened)))throw new IOException("The Downloads file was replaced.");
            }
        }
    }
}
