package com.asterion.control;

import android.content.ClipData;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.webkit.MimeTypeMap;
import java.util.LinkedHashSet;
import java.util.Locale;

/** A user gesture opens Android's document picker. Only selected, readable
 * content URIs are forwarded to WebView; no persistent or broad file grant. */
final class BrowserFileUpload {
    private BrowserFileUpload(){}
    private static String fileMime(String extension){
        return MimeTypeMap.getSingleton().getMimeTypeFromExtension(extension.toLowerCase(Locale.ROOT));
    }
    static Intent picker(BrowserUploadAccept accept,boolean multiple){
        BrowserUploadAccept.Picker hints=accept.picker(BrowserFileUpload::fileMime);
        Intent pick=new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType(hints.baseType()).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        if(!hints.extraTypes().isEmpty())pick.putExtra(Intent.EXTRA_MIME_TYPES,hints.extraTypes().toArray(new String[0]));
        if(multiple)pick.putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true);
        return pick;
    }
    static Uri[] selection(Intent result,boolean multiple){
        if(result==null)return null;
        LinkedHashSet<Uri> selected=new LinkedHashSet<>();
        if(result.getData()!=null)selected.add(result.getData());
        ClipData clips=result.getClipData();
        if(clips!=null)for(int i=0;i<clips.getItemCount();i++){
            Uri uri=clips.getItemAt(i).getUri();
            if(uri==null)return null;
            selected.add(uri);
        }
        if(selected.isEmpty()||!multiple&&selected.size()!=1)return null;
        for(Uri uri:selected)if(!"content".equals(uri.getScheme())||uri.getAuthority()==null||uri.getAuthority().isBlank())return null;
        return selected.toArray(new Uri[0]);
    }
    static boolean readableAndAccepted(Context context,Uri[] selected,BrowserUploadAccept accept){
        if(selected==null||selected.length==0)return false;
        for(Uri uri:selected){
            if(Thread.currentThread().isInterrupted()||context.checkUriPermission(uri,android.os.Process.myPid(),
                android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED)return false;
            if(accept.unrestricted())continue;
            String mime=null,name=null;
            try{mime=context.getContentResolver().getType(uri);}
            catch(RuntimeException unavailable){/* A valid extension may still identify the requested type. */}
            if(accept.accepts(mime,null,BrowserFileUpload::fileMime))continue;
            try(Cursor cursor=context.getContentResolver().query(uri,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)){
                if(cursor!=null&&cursor.moveToFirst()){
                    int column=cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                    if(column>=0)name=cursor.getString(column);
                }
            }catch(RuntimeException unavailable){return false;}
            if(!accept.accepts(mime,name,BrowserFileUpload::fileMime))return false;
        }
        return true;
    }
}
