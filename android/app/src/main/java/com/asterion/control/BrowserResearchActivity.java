package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** R05 native source board. Uses the existing encrypted project source store
 * in the main process; no alternate browser, crawler or inference engine. */
public final class BrowserResearchActivity extends Activity {
    private final ExecutorService io=Executors.newSingleThreadExecutor();
    private LinearLayout body;
    private TextView status,searchButton,workButton;
    private final java.util.concurrent.atomic.AtomicLong boardGeneration=new java.util.concurrent.atomic.AtomicLong();
    private volatile boolean alive=true;
    private JSONArray sources=new JSONArray();
    private final java.util.concurrent.atomic.AtomicLong searchGeneration=new java.util.concurrent.atomic.AtomicLong();
    private final java.util.concurrent.atomic.AtomicLong revisionGeneration=new java.util.concurrent.atomic.AtomicLong();
    private static final int REVISION_PAGE=8;
    private static final int SEARCH_PAGE=10;
    private static final int EXPORT_CAPTURE_REQUEST=510;
    private record CaptureExport(java.util.List<BrowserResearchExport.Ref> refs){}
    private volatile CaptureExport pendingCaptureExport;
    private record SearchResult(String query,java.util.List<BrowserResearchSearch.Hit> hits,int scanned,int unavailable){}
    private int dp(int x){return DesignSystem.dp(this,x);}
    private TextView label(String t,int size,int color,boolean bold){return DesignSystem.text(this,t,size,color,bold);}
    private TextView action(String title,Runnable run){
        TextView v=label(title,14,DesignSystem.TEXT,true);v.setGravity(Gravity.CENTER);
        v.setMinHeight(dp(48));v.setPadding(dp(12),dp(10),dp(12),dp(10));
        DesignSystem.clickable(v,this,DesignSystem.SURFACE2,DesignSystem.EDGE,12);
        v.setContentDescription(title);v.setFocusable(true);v.setOnClickListener(w->run.run());return v;
    }
    @Override public void onCreate(Bundle state){
        super.onCreate(state);DesignSystem.configure(this);
        BrowserResearchExport.cleanOldStages(getCacheDir());
        LinearLayout root=DesignSystem.vertical(this);root.setBackgroundColor(DesignSystem.BG);
        root.setPadding(dp(16),dp(12),dp(16),dp(12));
        if(android.os.Build.VERSION.SDK_INT>=30){
            getWindow().setDecorFitsSystemWindows(false);
            root.setOnApplyWindowInsetsListener((v,insets)->{
                android.graphics.Insets bars=insets.getInsets(android.view.WindowInsets.Type.systemBars()|android.view.WindowInsets.Type.displayCutout());
                root.setPadding(bars.left+dp(16),bars.top+dp(12),bars.right+dp(16),bars.bottom+dp(12));return insets;
            });
        }
        LinearLayout header=DesignSystem.horizontal(this);header.setGravity(Gravity.CENTER_VERTICAL);
        TextView heading=label("Research board",24,DesignSystem.TEXT,true);heading.setAccessibilityHeading(true);
        header.addView(heading,new LinearLayout.LayoutParams(0,-2,1));
        header.addView(action("Back",this::finish),new LinearLayout.LayoutParams(-2,-2));
        root.addView(header);
        searchButton=action("Search captured evidence",this::searchEvidence);
        searchButton.setEnabled(false);root.addView(searchButton);
        LinearLayout commands=DesignSystem.horizontal(this);commands.setGravity(Gravity.CENTER_VERTICAL);
        status=label("Reading saved captures…",13,DesignSystem.MUTED,false);
        status.setAccessibilityLiveRegion(android.view.View.ACCESSIBILITY_LIVE_REGION_POLITE);
        commands.addView(status,new LinearLayout.LayoutParams(0,-2,1));
        workButton=action("Use captures",this::showCaptureActions);workButton.setEnabled(false);
        workButton.setContentDescription("Work with saved captures");
        commands.addView(workButton,new LinearLayout.LayoutParams(-2,-2));
        root.addView(commands);
        ScrollView scroll=new ScrollView(this);body=DesignSystem.vertical(this);scroll.addView(body);
        root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));setContentView(root);root.requestApplyInsets();
        Intent incoming=getIntent();String capture=incoming.getStringExtra("capture"),name=incoming.getStringExtra("source_name");
        incoming.removeExtra("capture");incoming.removeExtra("source_name");
        if(state==null&&capture!=null&&capture.length()<=34000&&name!=null){
            status.setText("Pinning encrypted source…");
            io.execute(()->{
                try{
                    ControlAssistantMemory.importProjectSource(this,BrowserResearchText.PROJECT,
                        new ProjectSourceText(name,capture.getBytes(StandardCharsets.UTF_8)));
                    refresh("Source pinned.");
                }catch(Exception failure){refresh("Source could not be pinned. Check local storage.");}
            });
        }else refresh("");
    }
    /** Comparisons and Chat handoff concern combinations of reviewed
     * captures. Keep them out of the primary source-reading surface. */
    private void showCaptureActions(){
        if(!alive||isFinishing()||sources.length()==0)return;
        ArrayList<String> labels=new ArrayList<>();ArrayList<Runnable> operations=new ArrayList<>();
        labels.add("Use captures in Chat");operations.add(this::attachToChat);
        labels.add("Save selected captures…");operations.add(this::chooseCaptureExport);
        if(sources.length()>=2){
            labels.add("Compare a term across captures");operations.add(this::compare);
            labels.add("Compare earlier and later versions");operations.add(this::chooseRevisionPair);
        }
        long generation=boardGeneration.get();
        new AlertDialog.Builder(this).setTitle("Work with saved captures")
            .setItems(labels.toArray(new String[0]),(d,i)->{
                if(!alive||isFinishing()||generation!=boardGeneration.get()||i<0||i>=operations.size()){
                    status.setText("Saved captures changed. Choose an action again.");return;
                }
                operations.get(i).run();
            }).setNegativeButton("Cancel",null).show();
    }
    private void updateBoardActions(boolean available){
        searchButton.setEnabled(available);workButton.setEnabled(available);
    }
    private android.view.View sourceRow(JSONObject row,String citation){
        String name=row.optString("name"),digest=row.optString("sha256");
        String shortDigest=digest.length()>=12?digest.substring(0,12):"Digest unavailable";
        String detail=row.optLong("chars")+" characters · "+shortDigest;
        LinearLayout item=DesignSystem.horizontal(this);item.setGravity(Gravity.CENTER_VERTICAL);
        item.setMinimumHeight(dp(64));item.setPadding(dp(12),dp(10),dp(10),dp(10));
        DesignSystem.clickable(item,this,DesignSystem.SURFACE,DesignSystem.EDGE,12);
        LinearLayout content=DesignSystem.vertical(this);content.setPadding(0,0,dp(8),0);
        content.addView(label(citation+" · "+name,16,DesignSystem.TEXT,true));
        content.addView(label(detail,12,DesignSystem.MUTED,false));
        content.setImportantForAccessibility(android.view.View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
        item.addView(content,new LinearLayout.LayoutParams(0,-2,1));
        item.addView(new DesignSystem.Icon(this,"arrow",DesignSystem.MUTED),new LinearLayout.LayoutParams(dp(19),dp(19)));
        item.setContentDescription("Open captured source "+citation+", "+name+", "+detail);
        item.setFocusable(true);item.setOnClickListener(v->show(row,citation));
        return item;
    }
    private void refresh(String message){
        if(!alive||io.isShutdown())return;
        long generation=boardGeneration.incrementAndGet();
        runOnUiThread(()->{
            if(!alive||isFinishing()||generation!=boardGeneration.get())return;
            sources=new JSONArray();body.removeAllViews();updateBoardActions(false);
            status.setText((message.isEmpty()?"":message+" ")+"Reading saved captures…");
        });
        io.execute(()->{
            try{
                JSONArray rows=ControlAssistantMemory.projectSources(this,BrowserResearchText.PROJECT);
                runOnUiThread(()->{
                    if(!alive||isFinishing()||generation!=boardGeneration.get())return;
                    sources=rows;body.removeAllViews();updateBoardActions(rows.length()>0);
                    status.setText(message.isEmpty()?rows.length()+" saved sources":message+" "+rows.length()+" saved sources.");
                    if(rows.length()==0)body.addView(label("No saved sources yet. Return to Browser, open a regular page, and choose Research → Pin research source.",15,DesignSystem.MUTED,false));
                    for(int i=0;i<rows.length();i++){
                        JSONObject r=rows.optJSONObject(i);String citation="S"+(i+1);
                        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=dp(6);
                        body.addView(sourceRow(r,citation),lp);
                    }
                });
            }catch(Exception failure){runOnUiThread(()->{
                if(!alive||isFinishing()||generation!=boardGeneration.get())return;
                // The preceding pin or deletion may already have completed.
                // Discard the old list and retry only the listing on request.
                sources=new JSONArray();body.removeAllViews();updateBoardActions(false);
                status.setText((message.isEmpty()?"":message+" ")+"Encrypted research sources unavailable.");
                body.addView(action("Reload sources",()->{
                    if(!alive||isFinishing())return;
                    refresh(message);
                }));
            });}
        });
    }
    private void show(JSONObject row,String citation){
        io.execute(()->{
            try{
                String id=row.getString("id"),digest=row.getString("sha256");
                String content=ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,id);
                if(!digest.equals(BrowserResearchText.sha(content))||
                    !ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,id,digest))
                    throw new SecurityException("Selected capture changed");
                runOnUiThread(()->{
                    if(!alive)return;
                    String visible=content.length()>40000?content.substring(0,40000)+"\n\n[Preview limited; the complete encrypted source is retained.]":content;
                    TextView text=label(visible,14,DesignSystem.TEXT,false);text.setTextIsSelectable(true);
                    text.setPadding(dp(16),dp(8),dp(16),dp(8));
                    ScrollView scroll=new ScrollView(this);scroll.addView(text);
                    new AlertDialog.Builder(this).setTitle(citation+" · "+row.optString("name")).setView(scroll)
                        .setPositiveButton("Close",null).setNeutralButton("Delete pin",(d,w)->{
                            new AlertDialog.Builder(this).setTitle("Delete encrypted captured copy?")
                                .setPositiveButton("Delete",(x,y)->io.execute(()->{
                                    try{boolean deleted=ControlAssistantMemory.deleteProjectSource(this,BrowserResearchText.PROJECT,row.optString("id"));
                                        refresh(deleted?"Source deleted.":"Source not found.");}
                                    catch(Exception failure){refresh("Source deletion unconfirmed.");}
                                })).setNegativeButton("Keep",null).show();
                        }).show();
                });
            }catch(Exception failure){runOnUiThread(()->{if(alive)status.setText("Source integrity or read check failed.");});}
        });
    }
    private void attachToChat(){
        AssistantSession session=AssistantSession.INSTANCE;AssistantConversation owner=session.conversation;
        if(session.busy()||sources.length()==0){status.setText("Chat is unavailable or no capture is saved.");return;}
        AssistantConversation.Review review=owner.review();JSONArray rows=sources;
        String[] names=new String[rows.length()];boolean[] checked=new boolean[rows.length()];
        for(int i=0;i<names.length;i++)names[i]=rows.optJSONObject(i).optString("name");
        AlertDialog picker=new AlertDialog.Builder(this).setTitle("Choose captures for "+owner.title)
            .setMultiChoiceItems(names,checked,(d,i,on)->checked[i]=on).setPositiveButton("Continue",null).setNegativeButton("Cancel",null).show();
        picker.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!alive||session.busy()||!review.matches(session.conversation)){picker.dismiss();status.setText("The original conversation changed. Select again.");return;}
            ArrayList<JSONObject> selected=new ArrayList<>();for(int i=0;i<checked.length;i++)if(checked[i])selected.add(rows.optJSONObject(i));
            if(selected.isEmpty()){picker.setTitle("Select at least one captured source");return;}picker.dismiss();
            AssistantConversation.Message last=owner.messages.isEmpty()?null:owner.messages.get(owner.messages.size()-1);
            AssistantSession.ReviewedResearchLease lease=last==null?null:session.reviewedResearchLease(owner,last);
            boolean emptyDraft=owner.draft().isBlank();String replyId=last==null?"":last.id;
            boolean direct=last!=null&&AssistantSession.directResearchReply(owner,last);
            boolean originalAvailable=(lease!=null||direct)&&owner.researchOriginalQuestion(replyId,lease==null?"":lease.questionSha256())!=null;
            status.setText("Verifying selected encrypted captures…");
            io.execute(()->{
                try{
                    ArrayList<AssistantProjectSelection.Ref> refs=new ArrayList<>();
                    for(JSONObject row:selected){String id=row.getString("id"),digest=row.getString("sha256");String text=ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,id);
                        BrowserResearchText.validateCapture(text);if(!digest.equals(ControlReviewedEvidence.sha(text))||!ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,id,digest))throw new SecurityException("captured_source_changed");
                        refs.add(new AssistantProjectSelection.Ref(id,row.getString("name"),digest,text.getBytes(StandardCharsets.UTF_8).length));}
                    boolean resume=emptyDraft&&originalAvailable&&(direct||lease!=null&&lease.current(getApplicationContext()));
                    runOnUiThread(()->{
                        if(!alive||session.busy()||!review.matches(session.conversation)){status.setText("The original conversation changed. Nothing attached.");return;}
                        AlertDialog.Builder confirm=new AlertDialog.Builder(this).setTitle("Use captured evidence in Chat").setMessage("Attach "+refs.size()+" exact Browser Research capture(s) to “"+owner.title+"” in "+owner.project+"? The original captures remain in Browser Research. No query is sent automatically.")
                            .setPositiveButton("Attach",(d,w)->finishAttach(session,review,refs,""))
                            .setNegativeButton("Cancel",null);
                        if(resume)confirm.setNeutralButton("Attach and prepare question",(d,w)->finishAttach(session,review,refs,replyId));confirm.show();
                    });
                }catch(Exception invalid){runOnUiThread(()->{if(alive)status.setText("One or more captured revisions could not be verified. Nothing attached.");});}
            });
        });
    }
    private void finishAttach(AssistantSession session,AssistantConversation.Review review,java.util.List<AssistantProjectSelection.Ref> refs,String reply){
        if(!alive||!session.attachBrowserCaptures(this,review,refs,reply)){status.setText("The conversation or its reviewed sources changed. Nothing attached.");return;}
        startActivity(new Intent(this,AssistantActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT));
    }
    private void chooseCaptureExport(){
        if(!alive||isFinishing()||pendingCaptureExport!=null||sources.length()==0)return;
        long generation=boardGeneration.get();JSONArray rows=sources;
        String[] names=new String[rows.length()];boolean[] checked=new boolean[rows.length()];
        for(int i=0;i<names.length;i++){JSONObject row=rows.optJSONObject(i);String digest=row.optString("sha256");
            names[i]=row.optString("name")+" · "+(digest.length()>=12?digest.substring(0,12):"Digest unavailable");}
        AlertDialog picker=new AlertDialog.Builder(this).setTitle("Choose saved originals to export")
            .setMultiChoiceItems(names,checked,(d,i,on)->checked[i]=on)
            .setNegativeButton("Cancel",null).setPositiveButton("Review export",null).show();
        picker.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!alive||isFinishing()||generation!=boardGeneration.get()||pendingCaptureExport!=null){picker.dismiss();return;}
            try{
                ArrayList<BrowserResearchExport.Ref> chosen=new ArrayList<>();StringBuilder review=new StringBuilder();
                for(int i=0;i<checked.length;i++)if(checked[i]){JSONObject row=rows.getJSONObject(i);
                    BrowserResearchExport.Ref ref=new BrowserResearchExport.Ref(row.getString("id"),row.getString("sha256"),row.getString("name"));
                    chosen.add(ref);review.append("\n• ").append(ref.name()).append(" · ").append(ref.digest().substring(0,12));}
                if(chosen.isEmpty()){picker.setTitle("Select at least one captured original");return;}
                picker.dismiss();CaptureExport request=new CaptureExport(java.util.List.copyOf(chosen));
                new AlertDialog.Builder(this).setTitle("Review portable source evidence")
                    .setMessage("Save "+chosen.size()+" exact retained captures, their recorded provenance and SHA-256 manifest as a ZIP?"+review+
                        "\n\nThe export contains the selected full retained text (which may be sensitive), not the encrypted vault format. Choose a trusted document location; any provider sync is outside Control. No page is fetched and nothing is automatically sent to a partner.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Choose destination",(d,w)->{
                        if(!alive||isFinishing()||generation!=boardGeneration.get()||pendingCaptureExport!=null)return;
                        pendingCaptureExport=request;
                        Intent save=new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                            .setType("application/zip").putExtra(Intent.EXTRA_TITLE,"Asterion-research-sources.zip")
                            .putExtra(Intent.EXTRA_LOCAL_ONLY,true).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
                        try{startActivityForResult(save,EXPORT_CAPTURE_REQUEST);}
                        catch(Exception unavailable){pendingCaptureExport=null;status.setText("Document destination unavailable. Nothing exported.");}
                    }).show();
            }catch(Exception changed){picker.dismiss();status.setText("One or more selected captures changed. Nothing exported.");}
        });
    }
    @Override protected void onActivityResult(int requestCode,int resultCode,Intent data){
        super.onActivityResult(requestCode,resultCode,data);
        if(requestCode!=EXPORT_CAPTURE_REQUEST)return;
        CaptureExport request=pendingCaptureExport;
        if(request==null||resultCode!=RESULT_OK||data==null||data.getData()==null){pendingCaptureExport=null;return;}
        android.net.Uri destination=data.getData();
        if(!"content".equals(destination.getScheme())||destination.getAuthority()==null||
            checkUriPermission(destination,android.os.Process.myPid(),android.os.Process.myUid(),
                Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED){
            pendingCaptureExport=null;status.setText("Selected document permissions unavailable. Nothing written.");return;
        }
        status.setText("Preparing exact portable source evidence…");
        io.execute(()->{
            java.io.File stage=null;String report;boolean writeStarted=false;
            java.util.function.BooleanSupplier cancelled=()->!alive||pendingCaptureExport!=request;
            BrowserResearchExport.Sources original=new BrowserResearchExport.Sources(){
                public String read(BrowserResearchExport.Ref ref)throws Exception{return ControlAssistantMemory.readProjectSource(BrowserResearchActivity.this,BrowserResearchText.PROJECT,ref.id());}
                public boolean current(BrowserResearchExport.Ref ref)throws Exception{return ControlAssistantMemory.projectSourceRevisionCurrent(BrowserResearchActivity.this,BrowserResearchText.PROJECT,ref.id(),ref.digest());}
            };
            try{
                BrowserResearchExport.requireCurrent(request.refs(),original,cancelled);
                stage=BrowserResearchExport.stage(getCacheDir());
                try(java.io.OutputStream out=new java.io.FileOutputStream(stage)){BrowserResearchExport.writeBundle(out,request.refs(),original,cancelled);}
                BrowserDownloadContract.DestinationEvidence expected;
                try(java.io.InputStream in=new java.io.FileInputStream(stage)){
                    expected=BrowserDownloadContract.readDestination(in,stage.length(),cancelled);
                }
                // Owner can delete/revise a retained capture while the
                // destination picker is open or private staging runs.
                BrowserResearchExport.requireCurrent(request.refs(),original,cancelled);
                if(cancelled.getAsBoolean())throw new java.util.concurrent.CancellationException();
                writeStarted=true;
                BrowserDownloadContract.DestinationEvidence written;
                try(java.io.InputStream in=new java.io.FileInputStream(stage);
                    java.io.OutputStream out=getContentResolver().openOutputStream(destination,"wt")){
                    if(out==null)throw new java.io.IOException("Selected document unavailable");
                    written=BrowserDownloadContract.copyTo(in,out,expected.bytes,cancelled);out.flush();
                }
                if(!expected.sha256.equals(written.sha256))throw new java.io.IOException("Staged archive changed");
                BrowserDownloadContract.DestinationEvidence verified;
                try(java.io.InputStream reopened=getContentResolver().openInputStream(destination)){
                    verified=BrowserDownloadContract.verifyCopy(reopened,written,cancelled);
                }
                if(!expected.sha256.equals(verified.sha256))throw new java.io.IOException("Destination changed");
                BrowserResearchExport.requireCurrent(request.refs(),original,cancelled);
                report="Saved "+request.refs().size()+" original captures. Reopened and verified "+verified.bytes+" ZIP bytes. SHA-256: "+verified.sha256;
            }catch(Exception invalid){
                report=writeStarted?"Export not verified. The selected location may contain an incomplete or previously reviewed copy; check before using it.":"Selected source export could not be prepared. No source bytes were written.";
            }finally{BrowserResearchExport.discard(stage);}
            String finalReport=report;
            runOnUiThread(()->{
                if(pendingCaptureExport==request)pendingCaptureExport=null;
                if(!alive||isFinishing())return;
                status.setText(finalReport);
                new AlertDialog.Builder(this).setTitle("Source evidence export").setMessage(finalReport)
                    .setPositiveButton("Close",null).show();
            });
        });
    }
    private boolean searchCurrent(long generation){
        return alive&&!isFinishing()&&searchGeneration.get()==generation;
    }
    private void searchEvidence(){
        if(!alive||isFinishing())return;
        EditText query=new EditText(this);
        query.setHint("Words or exact phrase in saved page text");
        query.setSingleLine(true);query.setSaveEnabled(false);
        AlertDialog editor=new AlertDialog.Builder(this).setTitle("Search captured evidence")
            .setMessage("Search the encrypted Browser Research captures locally. This does not browse the web.")
            .setView(query).setPositiveButton("Search",null).setNegativeButton("Cancel",null).show();
        editor.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{
                String term=BrowserResearchSearch.query(query.getText().toString());
                query.setText("");editor.dismiss();scanEvidence(term);
            }catch(IllegalArgumentException invalid){query.setError("Enter 1–120 characters without control characters.");}
        });
    }
    private void scanEvidence(String term){
        long generation=searchGeneration.incrementAndGet();
        AlertDialog progress=new AlertDialog.Builder(this).setTitle("Searching saved captures")
            .setMessage("Reading exact encrypted source revisions…")
            .setNegativeButton("Cancel",(d,w)->searchGeneration.compareAndSet(generation,generation+1)).create();
        progress.setOnCancelListener(d->searchGeneration.compareAndSet(generation,generation+1));
        progress.show();
        io.execute(()->{
            ArrayList<BrowserResearchSearch.Hit> hits=new ArrayList<>();
            int scanned=0,unavailable=0;
            try{
                JSONArray rows=ControlAssistantMemory.projectSources(this,BrowserResearchText.PROJECT);
                for(int i=0;i<rows.length();i++){
                    if(!searchCurrent(generation))return;
                    try{
                        JSONObject row=rows.getJSONObject(i);
                        String id=row.getString("id"),digest=row.getString("sha256");
                        String capture=ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,id);
                        BrowserResearchSearch.Hit hit=BrowserResearchSearch.find(id,digest,capture,term);
                        if(!ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,id,digest))
                            throw new SecurityException("Capture changed");
                        scanned++;
                        if(hit!=null)hits.add(hit);
                    }catch(Exception invalid){unavailable++;}
                }
                SearchResult result=new SearchResult(term,BrowserResearchSearch.ranked(hits),scanned,unavailable);
                runOnUiThread(()->{
                    if(!searchCurrent(generation))return;
                    progress.dismiss();showSearchResults(generation,result);
                });
            }catch(Exception unavailableStore){
                runOnUiThread(()->{
                    if(!searchCurrent(generation))return;
                    progress.dismiss();status.setText("Encrypted research sources could not be searched.");
                });
            }
        });
    }
    private void showSearchResults(long generation,SearchResult result){
        if(!searchCurrent(generation))return;
        LinearLayout pane=DesignSystem.vertical(this);
        pane.setPadding(dp(16),dp(10),dp(16),dp(10));
        TextView summary=label("",13,DesignSystem.MUTED,false);pane.addView(summary);
        ScrollView scroll=new ScrollView(this);
        LinearLayout results=DesignSystem.vertical(this);scroll.addView(results);
        pane.addView(scroll,new LinearLayout.LayoutParams(-1,dp(360)));
        LinearLayout navigation=DesignSystem.horizontal(this);
        int[] page={0};
        Runnable[] render={null};
        TextView earlier=action("Previous",()->{if(page[0]>0){page[0]--;render[0].run();}});
        TextView later=action("Next",()->{if((page[0]+1)*SEARCH_PAGE<result.hits().size()){page[0]++;render[0].run();}});
        navigation.addView(earlier,new LinearLayout.LayoutParams(0,-2,1));navigation.addView(later,new LinearLayout.LayoutParams(0,-2,1));
        pane.addView(navigation);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Captured evidence results")
            .setView(pane).setPositiveButton("Close",null).create();
        dialog.setOnDismissListener(d->searchGeneration.compareAndSet(generation,generation+1));
        render[0]=()->{
            if(!searchCurrent(generation))return;
            int first=page[0]*SEARCH_PAGE,last=Math.min(result.hits().size(),first+SEARCH_PAGE);
            String coverage=result.hits().size()+" matching capture(s) · "+result.scanned()+" verified";
            if(result.unavailable()>0)coverage+=" · "+result.unavailable()+" unavailable or changed; results are incomplete";
            else coverage+=" · retained text only";
            if(last>first)coverage+="\nShowing "+(first+1)+"–"+last;
            summary.setText(coverage);
            results.removeAllViews();scroll.scrollTo(0,0);
            earlier.setEnabled(first>0);later.setEnabled(last<result.hits().size());
            if(last==first)results.addView(label("No match in the retained body text. Uncaptured or unavailable page content was not searched.",14,DesignSystem.MUTED,false));
            for(int i=first;i<last;i++){
                BrowserResearchSearch.Hit hit=result.hits().get(i);
                LinearLayout card=DesignSystem.vertical(this);card.setPadding(dp(12),dp(8),dp(12),dp(8));
                card.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,DesignSystem.EDGE,12));
                card.addView(label(hit.title().isBlank()?"Untitled capture":hit.title(),16,DesignSystem.TEXT,true));
                card.addView(label(hit.count()+" literal match(es) · "+hit.captured()+" · "+hit.stableLabel(),12,DesignSystem.MUTED,false));
                card.addView(label(hit.excerpt(),14,DesignSystem.TEXT,false));
                card.addView(action("Review evidence and citation",()->reviewSearchHit(generation,result.query(),hit)));
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=dp(8);results.addView(card,lp);
            }
        };
        dialog.show();render[0].run();
    }
    private BrowserResearchSearch.Hit verifySearchHit(String term,BrowserResearchSearch.Hit reviewed)throws Exception{
        String capture=ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,reviewed.id());
        BrowserResearchSearch.Hit actual=BrowserResearchSearch.find(reviewed.id(),reviewed.digest(),capture,term);
        if(!reviewed.equals(actual)||!ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,reviewed.id(),reviewed.digest()))
            throw new SecurityException("Captured evidence changed");
        return actual;
    }
    private void reviewSearchHit(long generation,String term,BrowserResearchSearch.Hit hit){
        if(!searchCurrent(generation))return;
        io.execute(()->{
            try{
                BrowserResearchSearch.Hit actual=verifySearchHit(term,hit);
                runOnUiThread(()->{
                    if(!searchCurrent(generation))return;
                    TextView text=label(actual.citation()+"\n\n"+actual.excerpt(),14,DesignSystem.TEXT,false);
                    text.setPadding(dp(16),dp(8),dp(16),dp(8));
                    // Clipboard handoff is an explicit separate owner choice,
                    // not an incidental result of searching private evidence.
                    ScrollView scroll=new ScrollView(this);scroll.addView(text);
                    new AlertDialog.Builder(this).setTitle("Verified capture citation").setView(scroll)
                        .setMessage("This identifies the saved observation, not a live page or independent verification of its claims.")
                        .setNeutralButton("Copy citation and excerpt",(d,w)->copySearchCitation(generation,term,actual))
                        .setPositiveButton("Close",null).show();
                });
            }catch(Exception changed){runOnUiThread(()->{
                if(searchCurrent(generation))new AlertDialog.Builder(this).setTitle("Capture unavailable")
                    .setMessage("The saved revision changed or was removed. Run the search again.")
                    .setPositiveButton("Close",null).show();
            });}
        });
    }
    private void copySearchCitation(long generation,String term,BrowserResearchSearch.Hit reviewed){
        if(!searchCurrent(generation))return;
        io.execute(()->{
            try{
                BrowserResearchSearch.Hit actual=verifySearchHit(term,reviewed);
                runOnUiThread(()->{
                    if(!searchCurrent(generation))return;
                    android.content.ClipboardManager clipboard=getSystemService(android.content.ClipboardManager.class);
                    if(clipboard==null){status.setText("Clipboard unavailable.");return;}
                    android.content.ClipData clip=android.content.ClipData.newPlainText("Browser capture citation",actual.citation()+"\n\n"+actual.excerpt());
                    if(android.os.Build.VERSION.SDK_INT>=24){
                        android.os.PersistableBundle extras=new android.os.PersistableBundle();
                        extras.putBoolean("android.content.extra.IS_SENSITIVE",true);
                        clip.getDescription().setExtras(extras);
                    }
                    try{
                        clipboard.setPrimaryClip(clip);
                        android.widget.Toast.makeText(this,"Verified citation and excerpt copied.",android.widget.Toast.LENGTH_SHORT).show();
                    }catch(RuntimeException unavailable){
                        android.widget.Toast.makeText(this,"Clipboard unavailable.",android.widget.Toast.LENGTH_SHORT).show();
                    }
                });
            }catch(Exception changed){runOnUiThread(()->{
                if(searchCurrent(generation))new AlertDialog.Builder(this).setTitle("Citation not copied")
                    .setMessage("The captured revision could not be verified.").setPositiveButton("Close",null).show();
            });}
        });
    }
    private boolean revisionCurrent(long generation){
        return alive&&!isFinishing()&&revisionGeneration.get()==generation;
    }
    private void chooseRevisionPair(){
        JSONArray rows=sources;
        if(rows.length()<2){status.setText("Pin at least two captures to compare revisions.");return;}
        String[] names=new String[rows.length()];
        for(int i=0;i<names.length;i++){
            JSONObject row=rows.optJSONObject(i);String sha=row.optString("sha256");
            names[i]=row.optString("name")+" · "+sha.substring(0,Math.min(12,sha.length()));
        }
        new AlertDialog.Builder(this).setTitle("Choose earlier capture")
            .setItems(names,(d,first)->{
                if(!alive||isFinishing()||first<0||first>=rows.length())return;
                ArrayList<JSONObject> later=new ArrayList<>();ArrayList<String> labels=new ArrayList<>();
                for(int i=0;i<rows.length();i++)if(i!=first){later.add(rows.optJSONObject(i));labels.add(names[i]);}
                new AlertDialog.Builder(this).setTitle("Choose later capture")
                    .setItems(labels.toArray(new String[0]),(x,which)->{
                        if(which>=0&&which<later.size())reviewRevisionPair(rows.optJSONObject(first),later.get(which));
                    }).setNegativeButton("Cancel",null).show();
            }).setNegativeButton("Cancel",null).show();
    }
    private BrowserResearchRevision.Capture readRevision(JSONObject row)throws Exception{
        String id=row.getString("id"),digest=row.getString("sha256");
        String raw=ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,id);
        var capture=BrowserResearchRevision.capture(id,digest,raw);
        if(!ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,id,digest))
            throw new SecurityException("Capture no longer current");
        return capture;
    }
    private void reviewRevisionPair(JSONObject first,JSONObject second){
        long generation=revisionGeneration.incrementAndGet();
        status.setText("Reading exact capture revisions…");
        io.execute(()->{
            try{
                var a=readRevision(first);var b=readRevision(second);
                runOnUiThread(()->{
                    if(!revisionCurrent(generation))return;
                    if(a.time().isAfter(b.time())){
                        status.setText("The selected earlier capture is newer. Choose the chronological order again.");
                        chooseRevisionPair();return;
                    }
                    String address=a.address().equals(b.address())?
                        "Same recorded URL path. Query and fragment were removed, so this does not prove identical underlying page state.":
                        "Recorded addresses differ. This is a comparison of two saved texts, not a confirmed revision history of one page.";
                    String chronology=a.time().equals(b.time())?"\nBoth capture timestamps are equal; chronology is not established.":"";
                    new AlertDialog.Builder(this).setTitle("Review captured versions")
                        .setMessage("Earlier capture\n"+a.provenance()+"\n\nLater capture\n"+b.provenance()+
                            "\n\n"+address+chronology+"\nOnly retained rendered text will be compared. No live website is consulted.")
                        .setPositiveButton("Compare retained text",(d,w)->compareRevisions(generation,first,second,a,b))
                        .setNegativeButton("Cancel",null).show();
                });
            }catch(Exception unavailable){runOnUiThread(()->{
                if(revisionCurrent(generation))status.setText("One or both exact captured revisions are unavailable.");
            });}
        });
    }
    private void compareRevisions(long generation,JSONObject first,JSONObject second,
            BrowserResearchRevision.Capture reviewedEarlier,BrowserResearchRevision.Capture reviewedLater){
        if(!revisionCurrent(generation))return;
        AlertDialog progress=new AlertDialog.Builder(this).setTitle("Comparing captured text")
            .setMessage("Aligning exact saved text without opening a website…")
            .setNegativeButton("Cancel",(d,w)->revisionGeneration.compareAndSet(generation,generation+1)).create();
        progress.setOnCancelListener(d->revisionGeneration.compareAndSet(generation,generation+1));progress.show();
        io.execute(()->{
            try{
                var a=readRevision(first);var b=readRevision(second);
                if(!a.equals(reviewedEarlier)||!b.equals(reviewedLater))throw new SecurityException("Reviewed capture changed");
                var comparison=BrowserResearchRevision.compare(a,b,()->!revisionCurrent(generation));
                if(!ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,a.id(),a.digest())||
                    !ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,b.id(),b.digest()))
                    throw new SecurityException("Capture no longer current");
                runOnUiThread(()->{
                    if(!revisionCurrent(generation))return;
                    progress.dismiss();status.setText("Compared two exact saved captures.");
                    showRevisionChanges(generation,comparison);
                });
            }catch(Exception unavailable){runOnUiThread(()->{
                if(!revisionCurrent(generation))return;
                progress.dismiss();status.setText("Captured revisions changed or comparison could not complete.");
            });}
        });
    }
    private void showRevisionChanges(long generation,BrowserResearchRevision.Comparison comparison){
        if(!revisionCurrent(generation))return;
        LinearLayout pane=DesignSystem.vertical(this);pane.setPadding(dp(16),dp(10),dp(16),dp(10));
        TextView summary=label("",13,DesignSystem.MUTED,false);pane.addView(summary);
        ScrollView scroll=new ScrollView(this);LinearLayout rows=DesignSystem.vertical(this);scroll.addView(rows);
        pane.addView(scroll,new LinearLayout.LayoutParams(-1,dp(360)));
        LinearLayout nav=DesignSystem.horizontal(this);int[] page={0};Runnable[] render={null};
        TextView back=action("Previous",()->{if(page[0]>0){page[0]--;render[0].run();}});
        TextView next=action("Next",()->{if((page[0]+1)*REVISION_PAGE<comparison.changes().size()){page[0]++;render[0].run();}});
        nav.addView(back,new LinearLayout.LayoutParams(0,-2,1));nav.addView(next,new LinearLayout.LayoutParams(0,-2,1));pane.addView(nav);
        AlertDialog result=new AlertDialog.Builder(this).setTitle("Captured revision differences").setView(pane)
            .setNeutralButton("Source provenance",null)
            .setPositiveButton("Close",null).create();
        // Keep the result open when showing its provenance.
        result.setOnDismissListener(d->revisionGeneration.compareAndSet(generation,generation+1));
        render[0]=()->{
            if(!revisionCurrent(generation))return;
            int first=page[0]*REVISION_PAGE,last=Math.min(comparison.changes().size(),first+REVISION_PAGE);
            summary.setText(comparison.changes().size()+" changed region(s) in retained text"+
                (comparison.groupedAmbiguity()?" · Large ambiguous regions grouped without guessing a minimal edit sequence.":"")+
                (last>first?"\nShowing "+(first+1)+"–"+last:"")+
                "\nNot a live website comparison or verification of source claims.");
            rows.removeAllViews();scroll.scrollTo(0,0);
            back.setEnabled(first>0);next.setEnabled(last<comparison.changes().size());
            if(first==last)rows.addView(label("The two retained text bodies are identical. Uncaptured or changed live content was not evaluated.",14,DesignSystem.MUTED,false));
            for(int i=first;i<last;i++){
                BrowserResearchRevision.Change change=comparison.changes().get(i);
                LinearLayout card=DesignSystem.vertical(this);card.setPadding(dp(12),dp(10),dp(12),dp(10));
                card.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,DesignSystem.EDGE,12));
                card.addView(label(change.type()+" · region "+(i+1),16,DesignSystem.TEXT,true));
                card.addView(label("Earlier ["+change.beforeStart()+","+change.beforeEnd()+") · Later ["+
                    change.afterStart()+","+change.afterEnd()+")",12,DesignSystem.MUTED,false));
                card.addView(label("Before: "+revisionPreview(change.before())+"\nAfter: "+revisionPreview(change.after()),14,DesignSystem.TEXT,false));
                card.addView(action("Read exact changed region",()->showRevisionRegion(generation,comparison,change)));
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=dp(8);rows.addView(card,lp);
            }
        };
        result.show();
        result.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(v->{
            if(revisionCurrent(generation))new AlertDialog.Builder(this).setTitle("Exact compared sources")
                .setMessage("Earlier\n"+comparison.earlier().provenance()+"\n\nLater\n"+comparison.later().provenance())
                .setPositiveButton("Close",null).show();
        });
        render[0].run();
    }
    private static String revisionPreview(String value){
        if(value.isEmpty())return "[No text]";
        return value.length()<=300?value:BrowserResearchText.completePrefix(value,300)+" […]";
    }
    private void showRevisionRegion(long generation,BrowserResearchRevision.Comparison result,BrowserResearchRevision.Change change){
        if(!revisionCurrent(generation))return;
        io.execute(()->{
            try{
                var a=result.earlier();var b=result.later();
                if(!a.equals(BrowserResearchRevision.capture(a.id(),a.digest(),
                        ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,a.id())))||
                    !b.equals(BrowserResearchRevision.capture(b.id(),b.digest(),
                        ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,b.id())))||
                    !ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,a.id(),a.digest())||
                    !ControlAssistantMemory.projectSourceRevisionCurrent(this,BrowserResearchText.PROJECT,b.id(),b.digest()))
                    throw new SecurityException("Captured revision changed");
                runOnUiThread(()->{
                    if(!revisionCurrent(generation))return;
                    TextView text=label("Earlier capture SHA-256: "+a.digest()+"\nExact record UTF-16 ["+
                        change.beforeStart()+","+change.beforeEnd()+")\n"+(change.before().isEmpty()?"[No text]":change.before())+
                        "\n\nLater capture SHA-256: "+b.digest()+"\nExact record UTF-16 ["+change.afterStart()+","+
                        change.afterEnd()+")\n"+(change.after().isEmpty()?"[No text]":change.after()),
                        14,DesignSystem.TEXT,false);
                    text.setPadding(dp(16),dp(10),dp(16),dp(10));text.setTextIsSelectable(true);
                    ScrollView scroll=new ScrollView(this);scroll.addView(text);
                    new AlertDialog.Builder(this).setTitle("Exact changed region").setView(scroll).setPositiveButton("Close",null).show();
                });
            }catch(Exception unavailable){runOnUiThread(()->{
                if(revisionCurrent(generation))status.setText("One of the captured revisions is no longer available.");
            });}
        });
    }
    private void compare(){
        JSONArray rows=sources;
        if(rows.length()<2){status.setText("Pin at least two sources first.");return;}
        String[] names=new String[rows.length()];boolean[] checked=new boolean[rows.length()];
        for(int i=0;i<names.length;i++)names[i]="S"+(i+1)+" · "+rows.optJSONObject(i).optString("name");
        // Builder button callbacks dismiss even when validation returns early.
        // Keep both corrections in their own dialog, before any source read.
        AlertDialog picker=new AlertDialog.Builder(this).setTitle("Select 2–4 sources")
            .setMultiChoiceItems(names,checked,(d,i,on)->checked[i]=on)
            .setPositiveButton("Continue",null).setNegativeButton("Cancel",null).show();
        picker.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!alive||isFinishing()||!picker.isShowing())return;
            ArrayList<JSONObject> selected=new ArrayList<>();ArrayList<String> citations=new ArrayList<>();
            for(int i=0;i<checked.length;i++)if(checked[i]){selected.add(rows.optJSONObject(i));citations.add("S"+(i+1));}
            if(selected.size()<2||selected.size()>4){
                picker.setTitle("Choose 2–4 sources to continue");return;
            }
            picker.dismiss();
            EditText term=new EditText(this);term.setHint("Literal comparison term");term.setSingleLine(true);term.setSaveEnabled(false);
            AlertDialog editor=new AlertDialog.Builder(this).setTitle("Compare captured evidence").setView(term)
                .setPositiveButton("Compare",null).setNegativeButton("Cancel",null).show();
            editor.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(button->{
                if(!alive||isFinishing()||!editor.isShowing())return;
                String value=term.getText().toString().strip();
                if(value.isBlank()||value.length()>120||value.codePoints().anyMatch(Character::isISOControl)){
                    term.setError("Enter 1–120 characters without control characters.");term.requestFocus();return;
                }
                editor.dismiss();compareSelected(selected,citations,value);
            });
        });
    }
    private void compareSelected(ArrayList<JSONObject> selected,ArrayList<String> citations,String term){
        status.setText("Reading exact captured evidence…");
        io.execute(()->{
            try{
                ArrayList<String> ids=new ArrayList<>(),digests=new ArrayList<>();
                for(JSONObject row:selected){ids.add(row.getString("id"));digests.add(row.getString("sha256"));}
                AssistantResearchSelection selection=new AssistantResearchSelection(term,ids,digests);
                AssistantResearchSelection.Evidence evidence=selection.resolve(
                    id->ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,id),null);
                runOnUiThread(()->{
                    if(!alive)return;status.setText("Comparison sources verified against saved digests.");
                    new AlertDialog.Builder(this).setTitle("Source comparison").setMessage(comparisonPreview(citations,evidence.preview))
                        .setPositiveButton("Close",null).setNeutralButton("Review in assistant",(d,w)->
                            startActivity(new Intent(this,AssistantActivity.class)
                                .putExtra("research_term",selection.term)
                                .putStringArrayListExtra("research_ids",ids)
                                .putStringArrayListExtra("research_digests",digests)))
                        .show();
                });
            }catch(Exception failure){
                runOnUiThread(()->{if(alive)status.setText("Selected sources could not be verified. No comparison draft was sent.");});
            }
        });
    }
    private static String comparisonPreview(java.util.List<String> board,String verified){
        // Evidence and Assistant number only the selected records, from S1.
        // Map those labels to the original picker without changing the evidence.
        StringBuilder key=new StringBuilder("Comparison labels → board labels at selection\n");
        boolean shifted=false;
        for(int i=0;i<board.size();i++){
            String label="S"+(i+1);
            if(!label.equals(board.get(i)))shifted=true;
            key.append(label).append(" → board ").append(board.get(i)).append('\n');
        }
        return shifted?key.append('\n').append(verified).toString():verified;
    }
    @Override public void onDestroy(){alive=false;boardGeneration.incrementAndGet();searchGeneration.incrementAndGet();revisionGeneration.incrementAndGet();io.shutdown();super.onDestroy();}
}
