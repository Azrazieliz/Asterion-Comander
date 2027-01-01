package com.asterion.control;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.Binder;
import android.os.ParcelFileDescriptor;
import android.os.Process;
import android.provider.OpenableColumns;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.util.function.BooleanSupplier;

/**
 * One-shot, app-owned camera output. Android grants only the unguessable
 * output URI to the selected camera activity; no gallery, other cache files
 * or background camera stream is exposed. Photos are never project memory.
 */
public final class ControlCameraCaptureProvider extends ContentProvider {
    private static final String DIRECTORY="assistant-camera-transient";
    private static final int URI_FLAGS=Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
    private static ControlCameraCaptureLease captures;
    private static synchronized ControlCameraCaptureLease leases(Context context){
        if(captures==null)captures=new ControlCameraCaptureLease(new File(context.getCacheDir(),DIRECTORY));
        return captures;
    }
    private static String authority(Context context){return context.getPackageName()+".camera.capture";}
    private static String name(Context context,Uri uri){
        if(uri==null||!"content".equals(uri.getScheme())||!authority(context).equals(uri.getAuthority())||
            uri.getQuery()!=null||uri.getFragment()!=null||uri.getPathSegments().size()!=1)return null;
        String name=uri.getLastPathSegment();return ControlCameraCaptureLease.nameAllowed(name)?name:null;
    }
    static void clearOrphans(Context context){leases(context).clearOrphans();}
    static Uri allocate(Context context)throws IOException{
        return new Uri.Builder().scheme("content").authority(authority(context))
            .appendPath(leases(context).issue()).build();
    }
    static boolean ready(Context context,Uri uri){return leases(context).ready(name(context,uri));}
    static boolean sealedReady(Context context,Uri uri){return leases(context).sealedReady(name(context,uri));}
    static void revoke(Context context,Uri uri){
        String name=name(context,uri);if(name==null)return;
        leases(context).review(name);
        try{context.revokeUriPermission(uri,URI_FLAGS);}catch(RuntimeException ignored){}
    }
    static void discard(Context context,Uri uri){
        String name=name(context,uri);if(name==null)return;
        if(leases(context).discard(name))revoke(context,uri);
    }
    static void freezeIfCaptured(Context context,Uri uri,BooleanSupplier cancelled)throws Exception{
        String name=name(context,uri);if(name==null)return;
        if(context.checkSelfPermission(android.Manifest.permission.CAMERA)!=PackageManager.PERMISSION_GRANTED)
            throw new SecurityException("camera_permission_revoked");
        leases(context).freeze(name,cancelled);
    }
    @Override public boolean onCreate(){return true;}
    @Override public String getType(Uri uri){return name(getContext(),uri)==null?null:"image/jpeg";}
    @Override public ParcelFileDescriptor openFile(Uri uri,String mode)throws FileNotFoundException{
        ControlCameraCaptureLease lease=leases(getContext());
        synchronized(lease){
            try{
                // OS URI grants still apply; additionally require the
                // exact external write or internal sealed-read phase.
                File file=lease.open(name(getContext(),uri),Binder.getCallingUid()==Process.myUid(),mode);
                int access=switch(mode){
                    case "r" -> ParcelFileDescriptor.MODE_READ_ONLY;
                    case "w","wt" -> ParcelFileDescriptor.MODE_WRITE_ONLY|ParcelFileDescriptor.MODE_TRUNCATE;
                    case "rw" -> ParcelFileDescriptor.MODE_READ_WRITE;
                    case "rwt" -> ParcelFileDescriptor.MODE_READ_WRITE|ParcelFileDescriptor.MODE_TRUNCATE;
                    default -> throw new FileNotFoundException("camera_mode_not_allowed");
                };
                return ParcelFileDescriptor.open(file,access);
            }catch(IOException unavailable){throw new FileNotFoundException("camera_capture_unavailable");}
        }
    }
    @Override public Cursor query(Uri uri,String[] projection,String selection,String[] args,String sort){
        ControlCameraCaptureLease lease=leases(getContext());
        synchronized(lease){
            try{
                File file=lease.metadata(name(getContext(),uri),Binder.getCallingUid()==Process.myUid());
                String[] columns=projection==null?new String[]{OpenableColumns.DISPLAY_NAME,OpenableColumns.SIZE}:projection;
                MatrixCursor cursor=new MatrixCursor(columns,1);Object[] row=new Object[columns.length];
                for(int i=0;i<columns.length;i++){
                    if(OpenableColumns.DISPLAY_NAME.equals(columns[i]))row[i]="Control camera photo.jpg";
                    else if(OpenableColumns.SIZE.equals(columns[i]))row[i]=file.length();
                }
                cursor.addRow(row);return cursor;
            }catch(IOException unavailable){return null;}
        }
    }
    @Override public Uri insert(Uri uri,ContentValues values){throw new UnsupportedOperationException();}
    @Override public int update(Uri uri,ContentValues values,String selection,String[] args){throw new UnsupportedOperationException();}
    @Override public int delete(Uri uri,String selection,String[] args){throw new UnsupportedOperationException();}
}
