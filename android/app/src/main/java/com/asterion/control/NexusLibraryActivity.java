package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.os.Handler;
import android.os.Looper;
import android.content.Intent;
import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.view.View;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONObject;
import java.io.File;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Owner-only entry to the actual Nexus consent UI. The result carries one
 * verified, transient source, never Library browsing or general asset authority. */
public final class NexusLibraryActivity extends Activity {
    static final int REQUEST_PICK=7401;
    private static final int CONSENT=7402;
    private State state;
    private LinearLayout body;
    private final Handler previewHandler=new Handler(Looper.getMainLooper());
    private boolean foreground;
    private AlertDialog preview;
    private TextView previewText;
    private android.widget.ImageView previewImage;
    private android.graphics.Bitmap previewBitmap;
    private CancellationSignal previewStop;
    private Runnable previewCheck;
    @Override protected void onResume(){super.onResume();foreground=true;}
    @Override protected void onPause(){foreground=false;dismissOriginal();super.onPause();}
    private void dismissOriginal(){
        if(previewStop!=null)previewStop.cancel();previewStop=null;
        if(previewCheck!=null)previewHandler.removeCallbacks(previewCheck);previewCheck=null;
        if(previewText!=null)previewText.setText("");previewText=null;
        if(previewImage!=null)previewImage.setImageDrawable(null);previewImage=null;
        if(previewBitmap!=null)previewBitmap.recycle();previewBitmap=null;
        AlertDialog old=preview;preview=null;if(old!=null)old.dismiss();
    }
    private static final class State {
        final ExecutorService worker=Executors.newSingleThreadExecutor();
        volatile NexusLibraryActivity screen;
        NexusLibraryClient.Pending pending;
        NexusLibraryClient.Session session;
        Map<String,NexusLibraryProtocol.Item> items=Map.of();
        CancellationSignal stop=new CancellationSignal();
        boolean busy,transferred,writeStarted;
        volatile boolean terminal;
        volatile long lastProgress;
        String notice="Choose the Character and any related original in Nexus.";
        File artifact;
        JSONObject writeRequest,receipt;
        void show(){NexusLibraryActivity current=screen;if(current!=null)current.runOnUiThread(()->{
            if(screen==current&&!current.isFinishing())current.render();});}
        void fail(Exception failure){
            notice=failure instanceof NexusLibraryClient.LibraryFailure?
                "Nexus could not complete this request. Reopen its access screen or check the pending receipt.":
                failure instanceof SecurityException?"Nexus access ended or the selected source changed. Choose it again.":
                "The Nexus operation did not finish. You can try reading again.";
            if(writeStarted&&receipt==null)notice="Creation may have reached Nexus. Check its receipt before starting another creation.";
        }
    }
    /** Called only by an authorized Control artifact producer after obtaining
     * a real signed native file. This activity still requires Nexus owner consent. */
    static Intent createIntent(Activity owner,File artifact,JSONObject request)throws Exception{
        return new Intent(owner,NexusLibraryActivity.class).putExtra("artifact_file",artifact.getAbsolutePath())
            .putExtra("artifact_request",NexusLibraryProtocol.writeRequest(request).toString());
    }
    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);setResult(RESULT_CANCELED);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        getWindow().getDecorView().setFilterTouchesWhenObscured(true);
        state=(State)getLastNonConfigurationInstance();
        if(state==null){
            state=new State();
            if(getIntent().hasExtra("artifact_request"))try{
                state.writeRequest=NexusLibraryProtocol.writeRequest(new JSONObject(getIntent().getStringExtra("artifact_request")));
                state.artifact=new File(getIntent().getStringExtra("artifact_file"));
                state.notice="Choose a Control project and approve creation of this signed file in Nexus.";
                JSONObject retained=NexusLibraryClient.retainedWrite(this,state.writeRequest);
                if(retained!=null){
                    state.writeStarted=true;
                    if(retained.optBoolean("historicalReceipt",false)){
                        state.receipt=retained.getJSONObject("receipt");
                        state.notice="A verified committed receipt was retained. This is historical evidence; current file existence has not been rechecked.";
                    }else state.notice="A previous creation attempt is retained. Its original access scope is no longer in this process. Check the Control project in Nexus before authorizing any new creation.";
                }
            }catch(Exception invalid){state.notice="The signed artifact request is unavailable.";state.writeStarted=true;}
        }
        state.screen=this;render();
    }
    @Override public Object onRetainNonConfigurationInstance(){return state;}
    private TextView text(String value,int size){
        TextView view=new TextView(this);view.setText(value);view.setTextColor(Color.rgb(226,233,242));
        view.setTextSize(size);view.setPadding(0,12,0,12);body.addView(view);return view;
    }
    private void button(String label,boolean enabled,View.OnClickListener action){
        Button button=new Button(this);button.setText(label);button.setEnabled(enabled);
        button.setOnClickListener(action);button.setFilterTouchesWhenObscured(true);
        body.addView(button,new LinearLayout.LayoutParams(-1,-2));
    }
    private void render(){
        ScrollView scroll=new ScrollView(this);scroll.setFillViewport(true);scroll.setBackgroundColor(Color.rgb(14,19,29));
        body=new LinearLayout(this);body.setOrientation(LinearLayout.VERTICAL);
        int pad=(int)(20*getResources().getDisplayMetrics().density);body.setPadding(pad,pad,pad,pad);
        scroll.addView(body);setContentView(scroll);
        text("Nexus Library",26);text(state.notice,16);
        text("Access lasts up to 15 minutes. Nexus keeps control of the selected files and can withdraw access.",14);
        if(state.writeRequest==null){
            button("Choose in Nexus",!state.busy,v->choose(NexusLibraryProtocol.READ));
            for(NexusLibraryProtocol.Item item:state.items.values()){
                String label=("K01".equals(item.type)?"Character":"Related original")+" · "+item.revision.substring(0,12);
                if("K01".equals(item.type))button(label,!state.busy,v->verify(item));
                else{
                    text(label+" · "+item.bytes+" bytes · "+item.mime,14);
                    boolean supported=NexusOriginalText.supports(item.mime,item.bytes),image=NexusOriginalImage.supports(item.mime,item.bytes);
                    button(supported?"Read verified original":image?"Preview verified PNG":"Verify original bytes",!state.busy,v->readOriginal(item,supported,image));
                }
            }
        }else{
            text(state.artifact==null?"Signed artifact":state.artifact.getName(),18);
            text("The file is accepted only if its native signature, revision and content match the approved request.",14);
            button("Choose destination in Nexus",!state.busy&&!state.writeStarted,v->choose(NexusLibraryProtocol.WRITE));
            if(state.writeStarted&&state.session!=null&&state.receipt==null)
                button("Check creation receipt",!state.busy,v->recover());
            if(state.receipt!=null)button("Done",true,v->{setResult(RESULT_OK,new Intent().putExtra("nexus_receipt",state.receipt.toString()));finish();});
            if(state.writeStarted&&state.session==null)button("Open Nexus",true,v->{
                Intent launch=getPackageManager().getLaunchIntentForPackage(NexusLibraryProtocol.PACKAGE);
                if(launch!=null)startActivity(launch);
            });
        }
        if(state.busy)button("Stop",true,v->{state.stop.cancel();state.notice=state.writeStarted?
            "Stopped waiting. A dispatched creation still needs its Nexus receipt.":"Stopping the read…";render();});
        button("Close access",!state.busy,v->{closeAccess();finish();});
    }
    private void choose(String mode){
        if(state.busy)return;
        try{
            state.pending=NexusLibraryClient.prepare(this,mode);
            startActivityForResult(state.pending.intent(),CONSENT);
        }catch(Exception unavailable){
            state.pending=null;state.notice="Approve Nexus in Asterion app integrations, then return here. Nexus must provide its scoped Library service.";
            render();
        }
    }
    @Override public void onActivityResult(int requestCode,int resultCode,Intent data){
        super.onActivityResult(requestCode,resultCode,data);if(requestCode!=CONSENT)return;
        NexusLibraryClient.Pending pending=state.pending;state.pending=null;
        if(resultCode!=RESULT_OK){state.notice="Nexus access was not approved.";render();return;}
        state.busy=true;state.stop=new CancellationSignal();final State current=state;
        state.worker.execute(()->{
            try{
                NexusLibraryClient.Session accepted=NexusLibraryClient.accept(getApplicationContext(),pending,resultCode,data);
                NexusLibraryClient.Session old=null;boolean adopted;
                synchronized(current){
                    adopted=!current.terminal&&!current.stop.isCanceled();
                    if(adopted){old=current.session;current.session=accepted;}
                }
                if(!adopted){accepted.close(null);return;}
                if(old!=null)try{old.close(null);}catch(Exception ignored){}
                if(current.writeRequest!=null){
                    current.writeStarted=true;current.receipt=accepted.create(current.artifact,current.writeRequest,current.stop);
                    current.notice="Nexus verified and committed the signed file.";
                }else{
                    current.items=accepted.list(current.stop);current.notice="Select the Character to verify and open in Elysium.";
                }
            }catch(Exception failure){current.fail(failure);}
            finally{current.busy=false;current.show();}
        });render();
    }
    private void verify(NexusLibraryProtocol.Item item){
        if(state.busy||state.session==null)return;state.busy=true;state.stop=new CancellationSignal();
        final State current=state;current.notice="Verifying the selected Character…";render();
        current.worker.execute(()->{
            try{
                current.session.verify(item,current.stop,(done,total)->{
                    long now=android.os.SystemClock.elapsedRealtime();
                    if(done==total||now-current.lastProgress>=250){
                        current.lastProgress=now;current.notice="Verifying Character · "+done+"/"+total+" bytes";current.show();
                    }
                });
                Uri uri=current.session.address(item);current.stop.throwIfCanceled();
                NexusLibraryActivity live=current.screen;if(live==null)throw new java.io.IOException("Screen closed");
                live.runOnUiThread(()->{
                    if(current.terminal||current.screen!=live||live.isFinishing()||current.stop.isCanceled())return;
                    if(!NexusLibraryClient.hasLiveRead(live,uri)){current.notice="Nexus access ended.";current.show();return;}
                    current.transferred=true;
                    live.setResult(RESULT_OK,new Intent().setData(uri)
                        .putExtra("nexus_scope_verified",true).putExtra("nexus_revision",item.revision)
                        .putExtra("nexus_sha256",item.sha256).putExtra("nexus_bytes",item.bytes));
                    live.finish();
                });
            }catch(Exception failure){current.fail(failure);}
            finally{current.busy=false;current.show();}
        });
    }
    private void readOriginal(NexusLibraryProtocol.Item item,boolean showText,boolean showImage){
        if(state.busy||state.session==null||!foreground||!"original".equals(item.type))return;
        dismissOriginal();
        final State current=state;final NexusLibraryClient.Session source=current.session;
        final CancellationSignal stop=new CancellationSignal();
        current.stop=stop;current.busy=true;previewStop=stop;
        current.notice="Verifying the complete related original…";render();
        current.worker.execute(()->{
            try{
                NexusLibraryClient.Progress progress=(done,total)->{
                    long now=android.os.SystemClock.elapsedRealtime();
                    if(done==total||now-current.lastProgress>=250){
                        current.lastProgress=now;current.notice="Verifying original · "+done+"/"+total+" bytes";current.show();
                    }
                };
                String decoded=null;
                android.graphics.Bitmap bitmap=null;
                try{
                    if(showText)decoded=source.previewOriginal(item,stop,progress);
                    else if(showImage){
                        try(NativeArtifactRaster raster=source.previewOriginalImage(item,stop,progress)){
                            int[] argb=raster.copyArgb();
                            try{bitmap=android.graphics.Bitmap.createBitmap(argb,raster.width(),raster.height(),android.graphics.Bitmap.Config.ARGB_8888);}
                            finally{java.util.Arrays.fill(argb,0);}
                        }
                    }else source.verify(item,stop,progress);
                    stop.throwIfCanceled();
                    current.notice="Original extent and SHA-256 verified. "+(showText?"Transient text preview only.":
                        showImage?"Native PNG sample values verified. Transient preview only.":"This format or size has no supported preview.");
                    final String text=decoded;final android.graphics.Bitmap image=bitmap;
                    if(!previewHandler.post(()->{
                        if(!foreground||current.screen!=this||current.terminal||current.session!=source||
                            previewStop!=stop||stop.isCanceled()){
                            if(image!=null)image.recycle();return;
                        }
                        if(text!=null)showOriginal(source,item,stop,text);
                        else if(image!=null)showOriginalImage(source,item,stop,image);
                        else previewStop=null;
                    }))throw new IllegalStateException("Original preview delivery unavailable");
                    bitmap=null;
                }finally{if(bitmap!=null)bitmap.recycle();}
            }catch(Exception failure){current.fail(failure);}
            finally{current.busy=false;current.show();}
        });
    }
    private void showOriginal(NexusLibraryClient.Session source,NexusLibraryProtocol.Item item,
                              CancellationSignal stop,String decoded){
        if(!foreground||stop.isCanceled()||previewStop!=stop)return;
        // Plain TextView only; no links, script, markdown execution, clipboard
        // or model-context ingestion. A dialog never outlives the read scope.
        TextView value=new TextView(this);value.setTextIsSelectable(false);
        value.setSaveEnabled(false);value.setFreezesText(false);value.setText(decoded);value.setPadding(24,16,24,16);
        value.setFilterTouchesWhenObscured(true);
        ScrollView scroll=new ScrollView(this);scroll.setSaveEnabled(false);scroll.addView(value);
        previewText=value;
        showPreview(source,item,stop,scroll,"Verified related original");
    }
    private void showOriginalImage(NexusLibraryClient.Session source,NexusLibraryProtocol.Item item,
            CancellationSignal stop,android.graphics.Bitmap bitmap){
        if(!foreground||stop.isCanceled()||previewStop!=stop){bitmap.recycle();return;}
        LinearLayout layout=DesignSystem.vertical(this);
        TextView info=DesignSystem.text(this,bitmap.getWidth()+" × "+bitmap.getHeight()+
            " pixels · native PNG sample values. Display may apply device color handling. No edit, export or retention authority.",13,DesignSystem.MUTED,false);
        layout.addView(info);
        android.widget.ImageView value=new android.widget.ImageView(this);
        value.setSaveEnabled(false);value.setFilterTouchesWhenObscured(true);value.setAdjustViewBounds(true);
        value.setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);value.setImageBitmap(bitmap);
        value.setContentDescription("Verified related PNG original");
        layout.addView(value,new LinearLayout.LayoutParams(-1,-2));previewBitmap=bitmap;previewImage=value;
        ScrollView scroll=new ScrollView(this);scroll.setSaveEnabled(false);scroll.addView(layout);
        showPreview(source,item,stop,scroll,"Verified PNG original");
    }
    private void showPreview(NexusLibraryClient.Session source,NexusLibraryProtocol.Item item,
            CancellationSignal stop,View content,String title){
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title)
            .setView(content).setPositiveButton("Close",null).create();
        preview=dialog;
        dialog.setOnDismissListener(d->{if(preview==dialog)dismissOriginal();});
        dialog.show();
        dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        // Keep checking the exact source pin and parent, not just local expiry.
        // If a remote check is delayed, erase the preview on a local deadline.
        previewCheck=new Runnable(){
            @Override public void run(){
                if(preview!=dialog||stop.isCanceled()||!foreground)return;
                Runnable deadline=()->{if(preview==dialog)dismissOriginal();};
                previewHandler.postDelayed(deadline,3000);
                try{state.worker.execute(()->{
                    boolean valid=false;
                    try{source.requireOriginalCurrent(item,stop);valid=true;}catch(Exception ignored){}
                    final boolean live=valid;
                    previewHandler.post(()->{
                        previewHandler.removeCallbacks(deadline);
                        if(preview!=dialog)return;
                        if(!live||!foreground||stop.isCanceled()||state.session!=source)dismissOriginal();
                        else previewHandler.postDelayed(this,750);
                    });
                });}catch(RuntimeException unavailable){previewHandler.removeCallbacks(deadline);dismissOriginal();}
            }
        };
        previewHandler.post(previewCheck);
    }
    private void recover(){
        if(state.busy||state.session==null||state.writeRequest==null)return;
        state.busy=true;state.stop=new CancellationSignal();final State current=state;
        current.worker.execute(()->{try{
            current.receipt=current.session.receipt(current.writeRequest,current.stop);
            current.notice="Nexus verified the committed file.";
        }catch(Exception failure){current.fail(failure);}finally{current.busy=false;current.show();}});render();
    }
    private void closeAccess(){
        dismissOriginal();
        NexusLibraryClient.Session session;
        synchronized(state){state.terminal=true;state.stop.cancel();session=state.session;state.session=null;state.items=Map.of();}
        if(session!=null){
            session.retire(); // Local use ends before a remote revocation attempt.
            if(!state.worker.isShutdown())state.worker.execute(()->{try{session.close(null);}catch(Exception unavailable){}});
        }
    }
    @Override public void onDestroy(){
        dismissOriginal();previewHandler.removeCallbacksAndMessages(null);
        if(state!=null&&state.screen==this)state.screen=null;
        if(!isChangingConfigurations()&&state!=null){
            synchronized(state){state.terminal=true;state.stop.cancel();}
            if(!state.transferred)closeAccess();state.worker.shutdown();
        }
        super.onDestroy();
    }
}
