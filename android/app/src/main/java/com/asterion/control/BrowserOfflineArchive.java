package com.asterion.control;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.function.BooleanSupplier;

/** Local capture staging and explicit SAF export. This does not open a
 * website through an external app or permit ordinary WebView file access. */
final class BrowserOfflineArchive {
    static final String MIME="multipart/related";
    private static final String DIRECTORY="browser-offline-stage";
    private static boolean scanned;
    private BrowserOfflineArchive(){}

    static synchronized void cleanOldStages(Context c){
        if(scanned)return;
        scanned=true;
        try{
            File[] files=new File(c.getCacheDir(),DIRECTORY).listFiles();
            if(files!=null)for(File file:files)if(file.isFile()&&file.getName().matches("page-[a-zA-Z0-9_-]+\\.mhtml"))file.delete();
        }catch(RuntimeException unavailable){/* Private cache cleanup is best effort, not a browsing startup gate. */}
    }
    static synchronized File stage(Context c)throws IOException{
        cleanOldStages(c);
        File directory=new File(c.getCacheDir(),DIRECTORY);
        if(!directory.isDirectory()&&!directory.mkdirs())throw new IOException("Archive staging unavailable");
        return File.createTempFile("page-",".mhtml",directory);
    }
    static void discard(File file){if(file!=null)file.delete();}
    static Intent destination(String filename){
        return new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType(MIME).putExtra(Intent.EXTRA_TITLE,filename).putExtra(Intent.EXTRA_LOCAL_ONLY,true)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
    }

    static BrowserDownloadContract.DestinationEvidence export(Context c,Uri destination,BrowserMhtmlArchive.Capture capture,
            BooleanSupplier cancelled)throws Exception{
        if(destination==null||!"content".equals(destination.getScheme())||destination.getAuthority()==null||
            c.checkUriPermission(destination,android.os.Process.myPid(),android.os.Process.myUid(),
                Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED)
            throw new IOException("Selected document grant unavailable");
        BrowserDownloadContract.DestinationEvidence expected=capture.evidence(),sourceEvidence;
        try(FileInputStream source=new FileInputStream(capture.file())){
            sourceEvidence=BrowserDownloadContract.readDestination(source,expected.bytes,cancelled);
        }
        if(!expected.sha256.equals(sourceEvidence.sha256))throw new IOException("Staged archive changed");
        BrowserDownloadContract.DestinationEvidence written;
        try(FileInputStream source=new FileInputStream(capture.file());
            OutputStream target=c.getContentResolver().openOutputStream(destination,"wt")){
            if(target==null)throw new IOException("Selected document unavailable");
            written=BrowserDownloadContract.copyTo(source,target,expected.bytes,cancelled);
            target.flush();
        }
        if(!expected.sha256.equals(written.sha256))throw new IOException("Archive bytes changed during export");
        try(InputStream reopened=c.getContentResolver().openInputStream(destination)){
            return BrowserDownloadContract.verifyCopy(reopened,written,cancelled);
        }
    }
}
