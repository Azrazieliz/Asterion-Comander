package com.asterion.control;

import android.content.ClipData;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.net.Uri;
import java.io.InputStream;
import java.util.Locale;
import java.util.function.BooleanSupplier;

/** Explicit S06 document façade. Rounder owns rendering/editing: this grants
 * only the selected, locally exported document URI to the exact approved
 * installed viewer. No guessed provider operation, write grant or file copy. */
final class RounderDocumentHandoff {
    private static final String PACKAGE=RounderInventoryContract.PACKAGE;
    record Review(Uri uri,String filename,String mime,long bytes,String sha256,String partnerIdentity,ComponentName component){}
    private RounderDocumentHandoff(){}
    static boolean supported(String filename,String mime){
        if(filename==null||mime==null)return false;
        String suffix=filename.toLowerCase(Locale.ROOT);
        return switch(mime){
            case "application/vnd.openxmlformats-officedocument.wordprocessingml.document"->suffix.endsWith(".docx");
            case "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"->suffix.endsWith(".xlsx");
            case "application/vnd.openxmlformats-officedocument.presentationml.presentation"->suffix.endsWith(".pptx");
            case "application/pdf"->suffix.endsWith(".pdf");
            case "application/epub+zip"->suffix.endsWith(".epub");
            case "text/markdown"->suffix.endsWith(".md")||suffix.endsWith(".markdown");
            case "text/csv"->suffix.endsWith(".csv");
            case "text/tab-separated-values"->suffix.endsWith(".tsv");
            case "text/plain"->suffix.endsWith(".txt");
            default->false;
        };
    }
    private static boolean canRead(Context app,Uri uri){
        return uri!=null&&ControlPrivateLabSkill.portableLocalDestination(uri.getScheme(),uri.getAuthority())&&
            android.provider.DocumentsContract.isDocumentUri(app,uri)&&app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),
                Intent.FLAG_GRANT_READ_URI_PERMISSION)==PackageManager.PERMISSION_GRANTED;
    }
    private static String authority(Context app)throws Exception{
        if(!ControlSecurityPolicy.canTool(app,"control_phone_app_invoke")||!ControlSecurityPolicy.canTool(app,"control_phone_app_launch"))
            throw new SecurityException("The current application policy does not permit this document handoff");
        return AppBridge.approvedExternalIdentity(app,PACKAGE);
    }
    private static Intent base(Uri uri,String mime){
        return new Intent(Intent.ACTION_VIEW).setPackage(PACKAGE).setDataAndType(uri,mime);
    }
    static Review inspect(Context app,Uri uri,String filename,String mime,long bytes,String sha256)throws Exception{
        if(!supported(filename,mime)||bytes<0||sha256==null||!sha256.matches("[0-9a-f]{64}")||!canRead(app,uri))
            throw new SecurityException("Exact local verified document required");
        String peer=authority(app);
        ResolveInfo result=app.getPackageManager().resolveActivity(base(uri,mime),PackageManager.MATCH_DEFAULT_ONLY);
        if(result==null||result.activityInfo==null||!PACKAGE.equals(result.activityInfo.packageName)||!result.activityInfo.exported||
            !result.activityInfo.enabled||result.activityInfo.name==null||result.activityInfo.name.isBlank())
            throw new SecurityException("Approved Rounder does not advertise an accessible viewer for this format");
        ComponentName target=new ComponentName(PACKAGE,result.activityInfo.name);
        if(!peer.equals(authority(app)))throw new SecurityException("Rounder installed approval changed");
        return new Review(uri,filename,mime,bytes,sha256,peer,target);
    }
    private static void current(Context app,Review review,BooleanSupplier active)throws Exception{
        if(!active.getAsBoolean()||!review.equals(inspect(app,review.uri,review.filename,review.mime,review.bytes,review.sha256)))
            throw new SecurityException("Selected document or approved Rounder scope changed");
    }
    static void verify(Context app,Review review,BooleanSupplier active)throws Exception{
        current(app,review,active);
        try(InputStream input=app.getContentResolver().openInputStream(review.uri)){
            ControlWorkExportVerification.verify(input,review.bytes,review.sha256,()->{
                if(!active.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("Document handoff cancelled");
            });
        }
        current(app,review,active);
    }
    /** Called only after explicit owner review and reopened-byte verification.
     * The receiving app owns its future read and edit behavior. */
    static Intent launchIntent(Context app,Review review,BooleanSupplier active)throws Exception{
        current(app,review,active);
        Intent view=base(review.uri,review.mime).setComponent(review.component);
        view.setClipData(ClipData.newRawUri("Owner reviewed local document",review.uri));
        view.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        return view;
    }
}
