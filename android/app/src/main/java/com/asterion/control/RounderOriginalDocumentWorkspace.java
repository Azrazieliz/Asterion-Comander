package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** Reach Rounder's actual reader from an original local document, not only
 * from a generated export. All selection/review state is volatile and one-use.
 * Never grant write or persistent access, copy bytes, or call a provider RPC. */
final class RounderOriginalDocumentWorkspace {
    static final int REQUEST=132;
    private static final String[] FORMATS={
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "application/pdf","application/epub+zip","text/markdown","text/csv","text/tab-separated-values","text/plain"
    };
    private final Activity host;
    private final Executor io;
    private final BooleanSupplier foreground;
    private boolean picking;
    private Uri pending;
    private AlertDialog dialog;
    private volatile long generation;
    private volatile boolean resumed,closed;
    RounderOriginalDocumentWorkspace(Activity host,Executor io,BooleanSupplier foreground){this.host=host;this.io=io;this.foreground=foreground;}
    private boolean current(long token){return !closed&&resumed&&generation==token;}
    private void retire(){generation++;if(dialog!=null){dialog.dismiss();dialog=null;}}
    void begin(){
        if(closed||!resumed||!foreground.getAsBoolean()||picking)return;
        retire();pending=null;picking=true;
        Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType("*/*").putExtra(Intent.EXTRA_MIME_TYPES,FORMATS.clone())
            .putExtra(Intent.EXTRA_LOCAL_ONLY,true).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try{host.startActivityForResult(picker,REQUEST);}
        catch(Exception unavailable){picking=false;error("Android local document selection is unavailable.");}
    }
    void result(int code,Intent data){
        if(!picking||closed)return;picking=false;
        if(code!=Activity.RESULT_OK||data==null||data.getData()==null||
            (data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)==0)return;
        if(data.getClipData()!=null&&(data.getClipData().getItemCount()!=1||!data.getData().equals(data.getClipData().getItemAt(0).getUri())))return;
        pending=data.getData();consume();
    }
    void resume(){if(!closed){resumed=true;consume();}}
    void pause(){resumed=false;retire();}
    void close(){closed=true;resumed=false;picking=false;pending=null;retire();}
    private void error(String text){if(resumed&&!closed&&foreground.getAsBoolean())new AlertDialog.Builder(host)
        .setTitle("Open original document").setMessage(text).setPositiveButton("Close",null).show();}
    private void busy(long token,String message){
        AlertDialog loading=new AlertDialog.Builder(host).setTitle("Open original document").setMessage(message)
            .setNegativeButton("Cancel",(d,w)->{if(current(token))retire();}).create();
        loading.setOnCancelListener(d->{if(current(token))retire();});dialog=loading;loading.show();
    }
    private void consume(){
        if(closed||!resumed||!foreground.getAsBoolean()||pending==null)return;
        Uri uri=pending;pending=null;retire();long token=generation;
        busy(token,"Reading the selected original locally to establish its exact bytes…");
        try{io.execute(()->{
            try{RounderDocumentHandoff.Review review=RounderDocumentHandoff.inspectOriginal(host.getApplicationContext(),uri,()->current(token));
                host.runOnUiThread(()->offer(token,review));}
            catch(Exception unavailable){host.runOnUiThread(()->failed(token,"The selected local file or approved Rounder reader could not be verified. Select the original again."));}
        });}catch(java.util.concurrent.RejectedExecutionException stopped){failed(token,"The local document worker is unavailable. Try again.");}
    }
    private void failed(long token,String text){
        if(!current(token)||!foreground.getAsBoolean())return;retire();error(text);
    }
    private void offer(long token,RounderDocumentHandoff.Review review){
        if(!current(token)||!foreground.getAsBoolean())return;if(dialog!=null)dialog.dismiss();dialog=null;
        AlertDialog owner=new AlertDialog.Builder(host).setTitle("Open in approved Rounder?")
            .setMessage(review.filename()+"\n"+review.mime()+" · "+review.bytes()+" bytes\nSHA-256: "+review.sha256()+
                "\n\nRounder receives read access to this one original file only. Control does not copy, edit or grant persistent access. Use Rounder's own document reader and editor for further actions.")
            .setNegativeButton("Cancel",(d,w)->{if(current(token))retire();})
            .setPositiveButton("Open in Rounder",(d,w)->verifyAndOpen(token,review)).create();
        owner.setOnCancelListener(d->{if(current(token))retire();});dialog=owner;owner.show();
    }
    private void verifyAndOpen(long token,RounderDocumentHandoff.Review review){
        if(!current(token)||!foreground.getAsBoolean())return;retire();long execution=generation;busy(execution,"Checking that the selected original and approved reader have not changed…");
        try{io.execute(()->{
            try{RounderDocumentHandoff.verifyOriginal(host.getApplicationContext(),review,()->current(execution));
                host.runOnUiThread(()->{
                    if(!current(execution)||!foreground.getAsBoolean())return;
                    try{Intent intent=RounderDocumentHandoff.launchIntent(host,review,()->current(execution));retire();host.startActivity(intent);}
                    catch(Exception changed){retire();error("Rounder did not open. Select the original again; Control has not edited the file.");}
                });}
            catch(Exception changed){host.runOnUiThread(()->failed(execution,"The original bytes, access or approved reader changed. Nothing was handed off."));}
        });}catch(java.util.concurrent.RejectedExecutionException stopped){failed(execution,"The local document worker is unavailable. Try again.");}
    }
}
