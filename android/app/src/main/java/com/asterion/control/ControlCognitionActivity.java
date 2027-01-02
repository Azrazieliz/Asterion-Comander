package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.widget.EditText;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.ImageView;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/** Phone-native view of real persistent cognitive work. Computation and authority remain in the shared runtime. */
public final class ControlCognitionActivity extends Activity {
    private NativeVoiceTurnPanel voiceTurn;
    private static final int IMPORT_SOURCE=0x2000,EXPORT_RESULT=7132;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService reads=Executors.newSingleThreadExecutor();
    private final AtomicBoolean refreshing=new AtomicBoolean();
    private final ElysiumOverlayService.Observation observation=new ElysiumOverlayService.Observation();
    private final java.util.concurrent.atomic.AtomicLong refreshEpoch=new java.util.concurrent.atomic.AtomicLong();
    private final Runnable observer=this::refresh;
    private NativeVisualDocumentPreview visualDocumentPreview;
    private final java.util.LinkedHashMap<AlertDialog,WorkEvidence> evidenceDialogs=new java.util.LinkedHashMap<>();
    private ControlCognitionRuntime runtime;
    private LinearLayout root,body,tabs,memoryResults;
    private TextView nativeBadge,subtitle,notice;
    private ElysiumPresenceView presence;
    private ElysiumRoomPanel roomPanel;
    private final ElysiumCharacterPicker characters=new ElysiumCharacterPicker(this,this::characterChanged,this::showNotice,
        ()->NexusLibraryClient.prepare(this));
    private ImageView characterHero;
    private LinearLayout characterPanel;
    private AlertDialog characterTransform;
    private ElysiumPresenceView.Frame presenceFrame=ElysiumPresenceView.project(null);
    private WorkRows workRows;
    static final String OPEN_WORK_OVERVIEW="com.asterion.control.OPEN_WORK_OVERVIEW";
    /** Neutral navigation only. A receipt, camera, research or worker handoff
     * retains its own original Intent and review path. */
    static Intent overviewIntent(android.content.Context owner){
        return new Intent(owner,ControlCognitionActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT|Intent.FLAG_ACTIVITY_SINGLE_TOP).putExtra(OPEN_WORK_OVERVIEW,true);
    }
    private void acceptWorkOverview(Intent incoming){
        if(incoming==null||!incoming.getBooleanExtra(OPEN_WORK_OVERVIEW,false))return;
        incoming.removeExtra(OPEN_WORK_OVERVIEW);
        // Clear only presentation focus; do not cancel, replay or alter any task.
        retireInitiativeHandoff();retireReflectionHandoff();closeWorkerDiscussion();focusedWorker=null;focusedBundle=null;select("Work");
    }
    private ElysiumWorkerManifestation.Pin focusedWorker;
    private ControlParallelBundleView.Scope focusedBundle;
    private ElysiumWorkerDiscussionPanel workerDiscussion;
    private void closeWorkerDiscussion(){ElysiumWorkerDiscussionPanel old=workerDiscussion;workerDiscussion=null;if(old!=null)old.close();}
    private long workerMinimumEpoch;
    private void acceptWorkerReview(Intent incoming){
        String token=incoming.getStringExtra(ElysiumWorkerManifestation.EXTRA);if(token==null)return;incoming.removeExtra(ElysiumWorkerManifestation.EXTRA);
        closeWorkerDiscussion();focusedWorker=ElysiumWorkerManifestation.claim(token);
        if(focusedWorker==null){showNotice("The selected Work manifestation review expired.");return;}
        focusedBundle=null;
        workerMinimumEpoch=refreshEpoch.incrementAndGet();select("Work");
    }
    private boolean workerReviewScope(ElysiumWorkerManifestation.Pin pin){
        AssistantConversation owner=AssistantSession.INSTANCE.conversation;
        return owner!=null&&pin.project().equals(owner.project)&&(pin.conversation().isEmpty()||pin.conversation().equals(owner.id));
    }

    private ElysiumReflectionHandoff.Pending reflectionHandoff;
    private AlertDialog reflectionReviewDialog;
    private long reflectionMinimumEpoch;
    private final Runnable reflectionReviewGrantCheck=new Runnable(){public void run(){
        if(reflectionReviewDialog==null)return;var pending=reflectionHandoff;
        if(!alive||!started||pending==null||!ControlAssistantPreferences.reuseHistory(ControlCognitionActivity.this)||!pending.current()){retireReflectionHandoff();return;}
        ui.postDelayed(this,250);
    }};
    private void retireReflectionHandoff(){
        ui.removeCallbacks(reflectionReviewGrantCheck);var pending=reflectionHandoff;reflectionHandoff=null;if(pending!=null)pending.cancel();
        AlertDialog old=reflectionReviewDialog;reflectionReviewDialog=null;if(old!=null)old.dismiss();
    }
    private void acceptReflectionHandoffIntent(Intent incoming){
        String id=incoming.getStringExtra(ElysiumReflectionHandoff.EXTRA);if(id==null)return;incoming.removeExtra(ElysiumReflectionHandoff.EXTRA);
        retireReflectionHandoff();reflectionHandoff=ElysiumReflectionHandoff.claim(id);
        if(reflectionHandoff==null){showNotice("The original contextual reflection expired.");return;}
        reflectionMinimumEpoch=refreshEpoch.incrementAndGet();select("Presence");
    }
    private void deliverReflectionHandoff(JSONObject fresh,long readEpoch,boolean searchOnly){
        var pending=reflectionHandoff;if(pending==null||searchOnly||readEpoch<reflectionMinimumEpoch||!alive||!started||!"Presence".equals(tab))return;
        ElysiumContextReflection.Proposal exact=pending.exact(fresh);
        if(exact==null||!ControlAssistantPreferences.reuseHistory(this)){retireReflectionHandoff();showNotice("The original contextual observation changed or is no longer available.");return;}
        if(reflectionReviewDialog!=null||!hasWindowFocus())return;
        try{
            JSONObject proof=exact.evidence(fresh);LinearLayout content=form();
            content.addView(text(proof.getString("question"),17,DesignSystem.TEXT,true));
            content.addView(text("Source-grounded reflection for review, not an established contradiction, factual correction or permission to act.",13,DesignSystem.MUTED,false));
            JSONArray observations=proof.getJSONArray("records");
            for(int i=0;i<observations.length();i++){
                JSONObject row=observations.getJSONObject(i);gap(content,12);
                String heading=row.optString("subject")+" · "+row.optString("predicate");
                content.addView(text(heading,15,DesignSystem.TEXT,true));
                String value=String.valueOf(row.opt("observedValue"));
                if(value.length()>4096){int end=4096;if(Character.isHighSurrogate(value.charAt(end-1)))end--;value=value.substring(0,end)+"… (source excerpt)";}
                TextView observed=text(value,14,DesignSystem.TEXT,false);observed.setTextIsSelectable(true);observed.setSaveEnabled(false);content.addView(observed);
                content.addView(text("Recorded as "+row.optString("epistemic","unknown")+"; original source identity revalidated.",12,DesignSystem.MUTED,false));
            }
            ScrollView scroll=new ScrollView(this);scroll.setSaveEnabled(false);scroll.addView(content);
            AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Elysium · contextual reflection").setView(scroll).setPositiveButton("Reviewed",null).setNeutralButton("Dismiss suggestion",null).setNegativeButton("Later",null).create();
            reflectionReviewDialog=dialog;
            dialog.setOnDismissListener(d->{if(reflectionReviewDialog==dialog){reflectionReviewDialog=null;retireReflectionHandoff();}});
            dialog.setOnShowListener(d->{
                if(reflectionHandoff!=pending||pending.exact(state)!=exact){retireReflectionHandoff();return;}
                dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->settleReflectionReview(pending,exact,dialog));
                dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(v->settleReflectionReview(pending,exact,dialog));
            });
            dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);dialog.show();ui.post(reflectionReviewGrantCheck);
        }catch(Exception unavailable){retireReflectionHandoff();showNotice("The exact reflection evidence is unavailable.");}
    }
    private void settleReflectionReview(ElysiumReflectionHandoff.Pending pending,ElysiumContextReflection.Proposal exact,AlertDialog dialog){
        if(!alive||!started||reflectionHandoff!=pending||reflectionReviewDialog!=dialog||!dialog.isShowing()||
            !ControlAssistantPreferences.reuseHistory(this)||pending.exact(state)!=exact){retireReflectionHandoff();return;}
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(false);dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setEnabled(false);
        try{reads.execute(()->{
            JSONObject current=null;try{current=runtime.snapshot();}catch(Exception unavailable){}
            JSONObject fresh=current;ui.post(()->{
                if(!alive||!started||reflectionHandoff!=pending||reflectionReviewDialog!=dialog||!dialog.isShowing())return;
                if(!ControlAssistantPreferences.reuseHistory(this)||!pending.reviewed(exact,fresh)){retireReflectionHandoff();showNotice("The original observations changed before review. No dismissal was saved.");return;}
                SharedPreferences prefs=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);
                try{JSONArray old=reflectionReviewed(prefs),next=new JSONArray();
                    for(int i=Math.max(0,old.length()-4094);i<old.length();i++)next.put(old.getString(i));
                    next.put(exact.pairPin());prefs.edit().putString("reflection_reviewed",next.toString()).apply();
                }catch(Exception unavailable){showNotice("The reflection review could not be saved.");}
                retireReflectionHandoff();refresh();
            });
        });}catch(RuntimeException unavailable){retireReflectionHandoff();}
    }
    private ElysiumInitiative.Proposal initiative;
    private ElysiumInitiativeHandoff.Pending initiativeHandoff;
    private long initiativeHandoffMinimumEpoch;private boolean initiativeHandoffPresenting;
    private void retireInitiativeHandoff(){var pending=initiativeHandoff;initiativeHandoff=null;initiativeHandoffPresenting=false;if(pending!=null)pending.cancel();}
    private void acceptInitiativeHandoffIntent(Intent incoming){
        String id=incoming.getStringExtra(ElysiumInitiativeHandoff.EXTRA);if(id==null)return;incoming.removeExtra(ElysiumInitiativeHandoff.EXTRA);
        retireInitiativeHandoff();initiativeHandoff=ElysiumInitiativeHandoff.claim(id);
        if(initiativeHandoff==null){showNotice("The original Elysium Work review expired. Select its current suggestion again.");return;}
        focusedBundle=null;
        initiativeHandoffMinimumEpoch=refreshEpoch.incrementAndGet();select("Work");
    }
    private void deliverInitiativeHandoff(JSONObject fresh,long readEpoch,boolean searchOnly){
        var pending=initiativeHandoff;if(pending==null||initiativeHandoffPresenting||searchOnly||readEpoch<initiativeHandoffMinimumEpoch||!alive||!started||!hasWindowFocus()||!"Work".equals(tab))return;
        ElysiumInitiative.Proposal exact=pending.rebind(fresh);
        if(exact==null){retireInitiativeHandoff();showNotice("The original Elysium Work result changed or is no longer available. Nothing was reopened.");return;}
        try{
            JSONObject task=fresh.getJSONArray("tasks").getJSONObject(exact.index());initiativeHandoffPresenting=true;
            showResult(exact.title(),task.getJSONObject("result"),new WorkEvidence(exact.index()).withInitiative(exact),workResultPreview(task.optString("operation"),task,50000),dialog->{
                if(!alive||!started||initiativeHandoff!=pending||!dialog.isShowing()||!pending.presented(exact,state)){
                    if(initiativeHandoff==pending)retireInitiativeHandoff();dialog.dismiss();return;
                }
                initiativeHandoffPresenting=false;initiativeHandoff=null;recordPresentedInitiative(exact,true);
            });
        }catch(Exception unavailable){retireInitiativeHandoff();showNotice("The exact Work result could not be displayed. No review was recorded.");}
    }
    /** Local cue suppression and native preference are based on the actual
     * shown original result (or explicit dismissal), never intent launch. */
    private void recordPresentedInitiative(ElysiumInitiative.Proposal exact,boolean opened){
        if(!alive||!started||!exact.current(state))return;
        SharedPreferences prefs=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);
        try{prefs.edit().putString("initiative_reviewed",exact.reviewed(initiativeReviewed(prefs)).toString()).apply();}
        catch(Exception unavailable){return;}
        ControlCognitionRuntime current=runtime;
        try{reads.execute(()->{try{if(current!=null){ElysiumInitiative.Proposal live=exact.rebind(current.snapshot());if(live!=null)current.recordInitiativeFeedback(live,opened);}}catch(Exception unavailable){/* No fabricated native preference. */}});}
        catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }

    private volatile NexusPreferenceClient.Offer nexusPreferenceOffer;
    private volatile long nextNexusPreferenceCheck;
    private volatile long nextNexusKnowledgeReceiptCheck;
    private volatile String nexusKnowledgeReceiptStatus="";
    private volatile String nexusAnswerStatus="";
    private volatile String nexusImprovementStatus="";
    private volatile long nextNexusImprovementCheck;
    private ElysiumContextReflection.Proposal contextReflection;
    private SeekBar presenceSize;
    // The Activity is recreated on rotation. Late slider callbacks belong
    // to the layout in which that control was created.
    private ElysiumPlacement.Layout presenceLayout;
    private ElysiumPlacement.SizeEdit sizeEdit;
    private boolean deferredPresence;
    private JSONObject state=new JSONObject();
    private JSONArray memoryMatches;
    // Keep an explicit (even blank) lookup across coalesced observer refreshes.
    private boolean memorySearchPending;
    private long memoryPageEpoch;
    private EditText memoryQuery;
    // Only Search submits editor text. Redraws, navigation and lifecycle save the draft separately.
    private volatile MemoryInput memoryInput=new MemoryInput("",null);
    private volatile String memoryProject="*";
    private volatile String tab="Work";
    private int memoryVisible=MemoryPage.VISIBLE,tasksVisible=40,memoryLimit=MemoryPage.BATCH;
    private WorkRows.Filter workFilter=WorkRows.Filter.ALL;
    // Presentation only; null means all published projects, not a Work authority.
    private String workProjectScope;
    private volatile boolean alive;
    private boolean observing,started;
    private PendingExport pendingExport;
    private final SharedPreferences.OnSharedPreferenceChangeListener semanticReviewPreference=(prefs,key)->{
        if(ControlAssistantPreferences.reuseHistory(this))return;
        ui.post(()->{if(!alive)return;for(AlertDialog dialog:new ArrayList<>(evidenceDialogs.keySet())){WorkEvidence work=evidenceDialogs.get(dialog);if(work!=null&&work.semanticReview!=null){evidenceDialogs.remove(dialog);dialog.dismiss();}}});
    };
    private final SharedPreferences.OnSharedPreferenceChangeListener presencePreference=(prefs,key)->ui.post(()->{
        if(!alive||!started)return;
        if(presenceLayout.scale.equals(key))syncPresenceSize(prefs);
        if("quiet".equals(key)||"visible".equals(key)||"passive".equals(key)){bindPresence();if("Presence".equals(tab))renderBody();if("quiet".equals(key))refresh();}
    });
    private interface RequestWork {JSONObject run() throws Exception;}
    private interface Response {void accept(JSONObject result);}

    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);alive=true;
        presenceLayout=ElysiumOverlayService.layoutFor(getResources().getConfiguration());
        if(saved!=null){
            // Preserve only the high-water mark, never ownership of a retired selection.
            restoredImportFloor=nextImportRequest=Math.max(IMPORT_SOURCE,saved.getInt("nextSourcePicker",IMPORT_SOURCE));
            tab=saved.getString("tab","Work");memoryProject=saved.getString("memoryProject","*");
            try{workFilter=WorkRows.Filter.valueOf(saved.getString("workFilter","ALL"));}catch(IllegalArgumentException obsolete){workFilter=WorkRows.Filter.ALL;}
            String savedWorkProject=saved.getString("workProjectScope");if(WorkRows.validProject(savedWorkProject))workProjectScope=savedWorkProject;
            memoryInput=new MemoryInput(saved.getString("query",""),saved.getString("memoryDraft",null));
            if("Work".equals(tab))focusedBundle=ControlParallelBundleView.Scope.of(saved.getString("workBundleProject"),saved.getString("workBundleDigest"));
        }
        DesignSystem.configure(this);getWindow().setStatusBarColor(DesignSystem.BG);getWindow().setNavigationBarColor(DesignSystem.BG);
        getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        root=DesignSystem.vertical(this);root.setBackgroundColor(DesignSystem.BG);
        root.setOnApplyWindowInsetsListener((v,insets)->{
            if(android.os.Build.VERSION.SDK_INT>=30){
                android.graphics.Insets bars=insets.getInsets(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout()),keyboard=insets.getInsets(WindowInsets.Type.ime());
                root.setPadding(bars.left,bars.top,bars.right,Math.max(bars.bottom,keyboard.bottom));
            }else root.setPadding(insets.getSystemWindowInsetLeft(),insets.getSystemWindowInsetTop(),insets.getSystemWindowInsetRight(),insets.getSystemWindowInsetBottom());return insets;
        });
        LinearLayout header=DesignSystem.horizontal(this);header.setPadding(dp(12),dp(8),dp(16),dp(8));
        TextView back=button("‹",this::finish);back.setTextSize(30);back.setContentDescription("Return to conversation");header.addView(back,lp(48,48));
        LinearLayout headings=DesignSystem.vertical(this);headings.addView(text("Control",24,DesignSystem.TEXT,true));
        subtitle=text("Workspace",12,DesignSystem.MUTED,false);headings.addView(subtitle);header.addView(headings,new LinearLayout.LayoutParams(0,-2,1));
        nativeBadge=DesignSystem.pill(this,"Connecting",DesignSystem.MUTED);header.addView(nativeBadge);root.addView(header);
        LinearLayout hero=DesignSystem.horizontal(this);hero.setPadding(dp(22),dp(4),dp(22),dp(8));
        presence=new ElysiumPresenceView(this,ElysiumPresenceView.Surface.WORKSPACE);presence.setOnClickListener(v->select("Presence"));hero.addView(presence,lp(74,108));
        characterHero=new ImageView(this);characterHero.setVisibility(View.GONE);
        characterHero.setSaveEnabled(false);characterHero.setScaleType(ImageView.ScaleType.FIT_CENTER);
        characterHero.setOnClickListener(v->select("Presence"));characterHero.setFocusable(true);
        hero.addView(characterHero,lp(74,108));
        LinearLayout identity=DesignSystem.vertical(this);identity.setPadding(dp(14),0,0,0);identity.addView(text("Elysium",20,DesignSystem.TEXT,true));
        identity.addView(text("One presence across conversations and ongoing work",13,DesignSystem.MUTED,false));hero.addView(identity,new LinearLayout.LayoutParams(0,-2,1));root.addView(hero);
        HorizontalScrollView nav=new HorizontalScrollView(this);nav.setHorizontalScrollBarEnabled(false);tabs=DesignSystem.horizontal(this);tabs.setPadding(dp(18),0,dp(18),dp(10));nav.addView(tabs);root.addView(nav);
        notice=text("",13,DesignSystem.WARNING,false);notice.setPadding(dp(22),dp(6),dp(22),dp(12));notice.setVisibility(View.GONE);root.addView(notice);
        ScrollView scroll=new ScrollView(this);scroll.setFillViewport(true);scroll.setClipToPadding(false);body=DesignSystem.vertical(this);body.setPadding(dp(18),dp(4),dp(18),dp(24));scroll.addView(body);
        root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));setContentView(root);
        getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).registerOnSharedPreferenceChangeListener(presencePreference);
        ControlAssistantPreferences.watchOwnerSettings(this,semanticReviewPreference);
        characters.resumeLocalPickerAfterRecreation(getLastNonConfigurationInstance());
        renderTabs();
    }
    private static final String RUNTIME_OPEN_ERROR="Cognitive state could not be opened. Existing Control operations remain available.";
    @Override protected void onStart(){
        super.onStart();started=true;characters.start();acceptWorkOverview(getIntent());
        // The floating overlay can reopen this same Activity rather than
        // recreate it. Recover private runtime access on foreground entry.
        if(runtime==null)try{
            runtime=ControlCognitionRuntime.get(this);
            if(RUNTIME_OPEN_ERROR.contentEquals(notice.getText()))showNotice("");
        }catch(RuntimeException unavailable){showNotice(RUNTIME_OPEN_ERROR);}
        // A stopped workspace discards its children. Restore the shell even
        // when the runtime is unavailable or its reader has not returned.
        if(body.getChildCount()==0)renderBody();
        bindPresence();
        if(runtime==null){bindNativeStatus();return;}
        long ticket=refreshEpoch.incrementAndGet();
        pendingForeground=ticket;
        if(!observing){runtime.attach();runtime.addObserver(observer);observing=true;}
        // Attach posts availability notifications. Read the latest state once
        // after that turn; every change during an actual read still invalidates it.
        ui.post(()->{
            if(!alive||!started||pendingForeground!=ticket)return;
            pendingForeground=-1;acceptInitiativeHandoffIntent(getIntent());acceptWorkerReview(getIntent());acceptReflectionHandoffIntent(getIntent());refresh();
            String receipt=getIntent().getStringExtra(FolderLocalOperation.REPOSITORY_RECEIPT_EXTRA);
            if(receipt!=null){
                getIntent().removeExtra(FolderLocalOperation.REPOSITORY_RECEIPT_EXTRA);
                try{
                    var restored=FolderLocalOperation.liveRestoredRoot(this,receipt);
                    if(restored==null){showNotice("The original folder grant ended. Select the repository again.");return;}
                    reviewRepositoryInventory(restored.grantedParent(),restored.summary());
                }catch(Exception unavailable){showNotice("The original restored folder is unavailable.");}
            }
        });
    }
    @Override protected void onNewIntent(Intent incoming){
        super.onNewIntent(incoming);setIntent(incoming);
        if(alive&&started){acceptWorkOverview(incoming);if(pendingForeground<0){acceptInitiativeHandoffIntent(incoming);acceptWorkerReview(incoming);acceptReflectionHandoffIntent(incoming);refresh();}}
    }
    @Override public void onWindowFocusChanged(boolean focused){super.onWindowFocusChanged(focused);
        if(focused&&alive&&started&&reflectionHandoff!=null&&reflectionReviewDialog==null){reflectionMinimumEpoch=refreshEpoch.incrementAndGet();refresh();}
        if(focused&&alive&&started&&focusedWorker!=null){workerMinimumEpoch=refreshEpoch.incrementAndGet();refresh();}
        if(focused&&alive&&started&&initiativeHandoff!=null){initiativeHandoffMinimumEpoch=refreshEpoch.incrementAndGet();refresh();}
    }
    @Override protected void onResume(){super.onResume();
        if(!ElysiumOverlayService.isRunning()){
            SharedPreferences p=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);
            if(p.getBoolean("visible",false)||p.getBoolean("passive",false))p.edit().putBoolean("visible",false).putBoolean("passive",false).apply();
        }
        observation.start();bindPresence();if(workRows!=null)refresh();}
    @Override protected void onPause(){closeElysiumRoom();closePresenceVoiceTurn();observation.stop();super.onPause();}
    private void closePresenceVoiceTurn(){NativeVoiceTurnPanel old=voiceTurn;voiceTurn=null;try{if(old!=null)old.close();}catch(RuntimeException|LinkageError unavailable){/* foreground teardown must continue */}}
    @Override protected void onStop(){
        closeElysiumRoom();closePresenceVoiceTurn();
        retireInitiativeHandoff();retireReflectionHandoff();closeWorkerDiscussion();focusedWorker=null;
        if(visualDocumentPreview!=null){visualDocumentPreview.close();visualDocumentPreview=null;}
        if(nexusOperationalPanel!=null)nexusOperationalPanel.suspendActive();
        if(officeRevisionPanel!=null)officeRevisionPanel.suspendActive();
        if(binaryInspectionPanel!=null)binaryInspectionPanel.suspendActive();
        if(artifactLabPanel!=null)artifactLabPanel.suspendActive();
        started=false;repositoryImporting=false;
        if(repositoryProgress!=null){repositoryProgress.dismiss();repositoryProgress=null;}
        pendingForeground=-1;observation.stop();characters.stop();syncCharacterHero();memorySearchPending=false;refreshEpoch.incrementAndGet();rememberMemoryDraft();
        if(runtime!=null&&observing){runtime.removeObserver(observer);runtime.detach();observing=false;}
        closeDependencies();workRows=null;initiative=null;contextReflection=null;presenceFrame=ElysiumPresenceView.project(null);subtitle.setText(presenceFrame.headline());
        state=new JSONObject();bindNativeStatus();memoryMatches=null;memoryUnavailable=false;for(AlertDialog dialog:new ArrayList<>(evidenceDialogs.keySet()))dialog.dismiss();evidenceDialogs.clear();
        releasePresenceSize();
        if(body!=null)body.removeAllViews();memoryQuery=null;memoryResults=null;super.onStop();
    }
    @Override public Object onRetainNonConfigurationInstance(){
        return characters.detachLocalPickerForRecreation();
    }
    @Override protected void onSaveInstanceState(Bundle out){
        rememberMemoryDraft();
        out.putInt("nextSourcePicker",nextImportRequest);
        out.putString("tab",tab);out.putString("query",memoryInput.submitted());out.putString("memoryProject",memoryProject);
        out.putString("workFilter",workFilter.name());
        if(workProjectScope!=null)out.putString("workProjectScope",workProjectScope);
        if(focusedBundle!=null){out.putString("workBundleProject",focusedBundle.project());out.putString("workBundleDigest",focusedBundle.digest());}
        if(!memoryInput.draft().equals(memoryInput.submitted()))out.putString("memoryDraft",memoryInput.draft());
        super.onSaveInstanceState(out);
    }
    @Override protected void onDestroy(){
        closeElysiumRoom();closePresenceVoiceTurn();
        retireInitiativeHandoff();retireReflectionHandoff();closeWorkerDiscussion();
        if(visualDocumentPreview!=null){visualDocumentPreview.close();visualDocumentPreview=null;}
        if(nexusOperationalPanel!=null){nexusOperationalPanel.close();nexusOperationalPanel=null;}
        if(officeRevisionPanel!=null){officeRevisionPanel.close();officeRevisionPanel=null;}
        if(binaryInspectionPanel!=null){binaryInspectionPanel.close();binaryInspectionPanel=null;}
        if(artifactLabPanel!=null){artifactLabPanel.close();artifactLabPanel=null;}
        readingImport=false;repositoryImporting=false;
        if(repositoryProgress!=null){repositoryProgress.dismiss();repositoryProgress=null;}
        alive=false;observation.stop();characters.destroy();if(runtime!=null&&observing){runtime.removeObserver(observer);runtime.detach();}
        getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).unregisterOnSharedPreferenceChangeListener(presencePreference);
        ControlAssistantPreferences.unwatchOwnerSettings(this,semanticReviewPreference);
        reads.shutdownNow();ui.removeCallbacksAndMessages(null);if(pendingExport!=null)pendingExport.wipePrivateCapsule();pendingExport=null;super.onDestroy();
    }
    private int dp(float value){return DesignSystem.dp(this,value);}
    private LinearLayout.LayoutParams lp(int width,int height){return new LinearLayout.LayoutParams(width<0?width:dp(width),height<0?height:dp(height));}
    private TextView text(String value,int sp,int color,boolean bold){return DesignSystem.text(this,value,sp,color,bold);}
    private TextView button(String title,Runnable run){return actionButton(title,view->run.run());}
    private TextView actionButton(String title,View.OnClickListener action){
        TextView v=text(title,14,DesignSystem.PURPLE,true);v.setGravity(Gravity.CENTER);v.setMinHeight(dp(48));v.setMinWidth(dp(48));v.setPadding(dp(12),dp(9),dp(12),dp(9));
        v.setFocusable(true);v.setContentDescription(title);DesignSystem.clickable(v,this,DesignSystem.SURFACE2,0,14);v.setOnClickListener(action);return v;
    }
    private void gap(LinearLayout target,int height){target.addView(new View(this),lp(1,height));}
    private void card(LinearLayout item){card(body,item);}
    private void card(LinearLayout parent,LinearLayout item){LinearLayout.LayoutParams params=lp(-1,-2);params.bottomMargin=dp(12);parent.addView(item,params);}
    private LinearLayout card(String title,String description){LinearLayout c=DesignSystem.card(this);c.addView(text(title,18,DesignSystem.TEXT,true));if(description!=null&&!description.isBlank()){gap(c,8);c.addView(text(description,14,DesignSystem.MUTED,false));}return c;}
    private void showNotice(String message){if(!alive)return;notice.setText(message);notice.setVisibility(message==null||message.isBlank()?View.GONE:View.VISIBLE);}
    private void toast(String message){if(alive)Toast.makeText(this,message,Toast.LENGTH_SHORT).show();}
    record MemoryInput(String submitted,String draft) {
        // Older saved states and unchanged inputs have only a submitted query.
        MemoryInput {if(draft==null)draft=submitted;}
        MemoryInput edit(CharSequence text){return new MemoryInput(submitted,text.toString());}
        MemoryInput submit(){return new MemoryInput(draft,draft);}
    }
    private void rememberMemoryDraft(){if(memoryQuery!=null)memoryInput=memoryInput.edit(memoryQuery.getText());}
    private void select(String selection){
        if(!"Presence".equals(selection)){closeElysiumRoom();closePresenceVoiceTurn();}
        if(!"Presence".equals(selection))retireReflectionHandoff();
        if(!"Work".equals(selection)){retireInitiativeHandoff();closeWorkerDiscussion();focusedWorker=null;focusedBundle=null;}
        // A delayed Work submission can navigate during a Character edit.
        // Retire that unconfirmed action synchronously, not the selected view.
        if(characterTransform!=null&&!"Presence".equals(selection)){
            AlertDialog old=characterTransform;
            characterTransform=null;
            old.dismiss();
        }
        if("Work".equals(selection)){workFilter=WorkRows.Filter.ALL;workProjectScope=null;tasksVisible=40;}
        tab=selection;renderTabs();renderBody();
    }
    private void renderTabs(){
        tabs.removeAllViews();for(String name:new String[]{"Work","Memory","Presence","More"}){
            TextView item=button(name,()->{if("More".equals(name))showWorkspaceMore();else select(name);});boolean selected=name.equals(tab)||"More".equals(name)&&"Capabilities".equals(tab);item.setSelected(selected);item.setTextColor(selected?DesignSystem.TEXT:DesignSystem.MUTED);
            item.setBackground(DesignSystem.shape(this,selected?DesignSystem.SURFACE2:Color.TRANSPARENT,selected?DesignSystem.EDGE:0,18));LinearLayout.LayoutParams p=lp(-2,48);p.rightMargin=dp(6);tabs.addView(item,p);
        }
    }
    private void showWorkspaceMore(){
        String[] tools={"Asterion Files","Specialized tools","Technical status"};
        new AlertDialog.Builder(this).setTitle("More").setItems(tools,(d,i)->{
            if(i==0)openFilesWorkspace();else if(i==1)newWork();else select("Capabilities");
        }).setNegativeButton("Close",null).show();
    }
    /** Freeze every input to a read before queuing it. Lifecycle and observer
     * invalidations advance the epoch even when a read is already in flight. */
    record MemoryRead(long epoch,String query,String project,int limit,boolean manual) {
        enum Binding { HIDDEN, RETRY, WORKSPACE, ROWS, UNCHANGED }

        boolean lookup(){return manual||!query.isBlank();}

        enum Rows { LOADING, SEARCHING, UNAVAILABLE, EMPTY, OUT_OF_SCOPE, NO_MATCH, READY }

        Rows rows(boolean connected,boolean failed,JSONArray snapshot,JSONArray matches){
            if(!connected)return Rows.UNAVAILABLE;
            if(manual&&matches==null)return Rows.SEARCHING;
            if(failed)return Rows.UNAVAILABLE;
            // A filtered query may only bind its own receipt, never the unfiltered snapshot.
            if(!query.isBlank()&&matches==null)return Rows.SEARCHING;
            JSONArray visible=matches==null?snapshot:matches;
            if(visible==null)return Rows.LOADING;
            if(visible.length()!=0)return Rows.READY;
            if(!query.isBlank())return Rows.NO_MATCH;
            return "*".equals(project)?Rows.EMPTY:Rows.OUT_OF_SCOPE;
        }

        Binding binding(MemoryRead current,boolean visible,boolean editing,boolean invalidate){
            if(!visible)return Binding.HIDDEN;
            if(!equals(current))return Binding.RETRY;
            if(!editing)return Binding.WORKSPACE;
            return manual||invalidate?Binding.ROWS:Binding.UNCHANGED;
        }

        JSONObject request() throws org.json.JSONException {
            return new JSONObject().put("operation","memory.recall").put("query",query)
                .put("project",project).put("limit",limit);
        }
        private static boolean missing(JSONObject oldKeys,JSONObject newKeys) {
            if(oldKeys==null||oldKeys.length()==0)return false;
            if(newKeys==null||oldKeys.length()>newKeys.length())return true;
            for(java.util.Iterator<String> it=oldKeys.keys();it.hasNext();)if(!newKeys.has(it.next()))return true;
            return false;
        }
        static boolean evidenceRemoved(JSONObject before,JSONObject after) {
            if(before==after)return false;
            return missing(before.optJSONObject("sources"),after.optJSONObject("sources"))
                ||missing(before.optJSONObject("records"),after.optJSONObject("records"))
                ||missing(after.optJSONObject("tombstones"),before.optJSONObject("tombstones"));
        }
    }

    private MemoryRead memoryRead(){return new MemoryRead(refreshEpoch.get(),memoryInput.submitted(),memoryProject,memoryLimit,memorySearchPending);}
    // Keep read health independent of the shared notice, which other actions can replace.
    private boolean memoryUnavailable;
    private static long memoryRevision(JSONObject snapshot){
        Object revision=snapshot.opt("revision");
        return revision instanceof Long||revision instanceof Integer?((Number)revision).longValue():-1;
    }
    enum NativeStatus {
        AVAILABLE("Native available"),UNAVAILABLE("Native unavailable"),UNKNOWN("Native unknown");
        final String label;
        NativeStatus(String label){this.label=label;}
        static NativeStatus from(JSONObject snapshot){
            JSONObject nativeState=snapshot==null||snapshot.has("error")?null:snapshot.optJSONObject("native");
            Object receipt=nativeState==null?null:nativeState.opt("available");
            return Boolean.TRUE.equals(receipt)?AVAILABLE:Boolean.FALSE.equals(receipt)?UNAVAILABLE:UNKNOWN;
        }
    }
    private void bindNativeStatus(){
        NativeStatus status=NativeStatus.from(state);
        nativeBadge.setText(status.label);
        nativeBadge.setTextColor(status==NativeStatus.AVAILABLE?DesignSystem.TEAL:
            status==NativeStatus.UNAVAILABLE?DesignSystem.WARNING:DesignSystem.MUTED);
    }
    private long pendingForeground=-1;
    private static final String STATE_ERROR="Current cognitive state could not be read.";
    private static final String SEARCH_ERROR="The memory search could not be completed.";
    private void refresh(){refresh(false);}

    private void refresh(boolean searchOnly){
        if(!alive||!started||runtime==null||pendingForeground>=0)return;
        refreshEpoch.incrementAndGet();
        if(!refreshing.compareAndSet(false,true))return;
        final MemoryRead read=memoryRead();
        final JSONObject previous=state;
        try{reads.execute(()->{
            JSONObject next=null;JSONArray matches=null;String error="";
            try{
                // A manual lookup need not load the encrypted working set twice.
                next=searchOnly?previous:runtime.snapshot();
                if(!searchOnly&&(next==null||next.has("error"))){
                    next=null;
                    error=STATE_ERROR;
                    matches=new JSONArray();
                }else if(read.lookup()){
                    JSONObject result=runtime.execute(read.request());
                    if(result==null||result.has("error")||(result.has("ok")&&!result.optBoolean("ok"))){
                        matches=new JSONArray();
                        error=SEARCH_ERROR;
                    }else{
                        matches=memoryRows(result);
                        if(matches==null)error=SEARCH_ERROR;
                    }
                }
            }catch(Exception failure){
                error=searchOnly||next!=null?SEARCH_ERROR:STATE_ERROR;
                matches=new JSONArray();
            }
            final JSONObject captured=next==null?new JSONObject():next;
            JSONArray tasks=captured.optJSONArray("tasks");
            final WorkRows rows=new WorkRows(tasks==null?0:tasks.length());
            rows.links.collect(tasks);
            final ElysiumPresenceView.Frame frame=ElysiumPresenceView.projectWorkspace(captured,(index,status)->{
                rows.visit(index,status,tasks.optJSONObject(index));
            });
            SharedPreferences presence=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);
            final ElysiumInitiative.Proposal suggestion=ElysiumInitiative.selectAdaptive(captured,initiativeReviewed(presence),presence.getBoolean("quiet",false),runtime::selectPresenceInitiative);
            final ElysiumContextReflection.Proposal reflection=ElysiumContextReflection.select(captured,reflectionReviewed(presence),presence.getBoolean("quiet",false),runtime::selectPresenceReflection);
            if(android.os.SystemClock.elapsedRealtime()>=nextNexusImprovementCheck){
                nextNexusImprovementCheck=android.os.SystemClock.elapsedRealtime()+60_000;
                try{String result=NexusImprovementInvestigation.recover(this,runtime);if(!result.isBlank())nexusImprovementStatus=result;}catch(Exception unavailable){/* independent Work retained for later receipt delivery */}
            }
            if(android.os.SystemClock.elapsedRealtime()>=nextNexusKnowledgeReceiptCheck){
                nextNexusKnowledgeReceiptCheck=android.os.SystemClock.elapsedRealtime()+60_000;
                String retainedKnowledgeReceipt=NexusOperationalLibraryClient.latestRecoveryStatus(this);
                if(!retainedKnowledgeReceipt.isBlank())nexusKnowledgeReceiptStatus=retainedKnowledgeReceipt;
                NexusOperationalLibraryClient.recoverPendingAsync(this,result->nexusKnowledgeReceiptStatus=result);
            }
            if("Presence".equals(tab)&&!presence.getBoolean("quiet",false)&&nexusPreferenceOffer==null&&
                android.os.SystemClock.elapsedRealtime()>=nextNexusPreferenceCheck){
                nextNexusPreferenceCheck=android.os.SystemClock.elapsedRealtime()+60_000;
                try{String recovered=NexusPreferenceClient.recoverAnswer(this);if(!recovered.isBlank())nexusAnswerStatus=recovered;}catch(Exception unavailable){}
                try{nexusPreferenceOffer=NexusPreferenceClient.nextOffer(this,new android.os.CancellationSignal());}
                catch(Exception unavailable){/* independent Control Presence remains available */}
            }
            final JSONArray capturedMatches=matches;
            final String issue=error;
            final boolean memoryFailed=!issue.isEmpty()||(matches==null&&captured.optJSONArray("memory")==null);
            final boolean removed=next==null||MemoryRead.evidenceRemoved(previous,captured);
            final boolean memoryChanged=memoryRevision(previous)!=memoryRevision(captured);
            ui.post(()->{
                refreshing.set(false);
                boolean invalidate=removed||memoryChanged||memoryFailed||memoryUnavailable||workRows==null;
                MemoryRead.Binding binding=read.binding(memoryRead(),alive&&started,
                    memoryQuery!=null&&memoryQuery.hasFocus(),invalidate);
                if(binding==MemoryRead.Binding.HIDDEN)return;
                // A failed obsolete read must also release a coalesced refresh.
                if(binding==MemoryRead.Binding.RETRY){refresh();return;}
                boolean samePage="Memory".equals(tab)&&memoryQuery!=null&&!invalidate&&!read.lookup()&&memoryMatches==null&&memoryRevision(captured)>=0;
                memorySearchPending=false;
                // Retire the bytes but reserve this picker until its callback is consumed.
                if(pendingExport!=null&&pendingExport.owner()!=null&&!pendingExport.owner().exportCurrent(captured)){pendingExport.wipePrivateCapsule();pendingExport=PendingExport.WITHDRAWN;}
                if(!evidenceDialogs.isEmpty())for(AlertDialog dialog:new ArrayList<>(evidenceDialogs.keySet())){
                    WorkEvidence work=evidenceDialogs.get(dialog);
                    if(removed||(work!=null&&work.semanticReview!=null&&!ControlAssistantPreferences.reuseHistory(this))||(work!=null&&previous!=captured&&!work.current(previous,captured))){
                        // Do not wait for Android's deferred onDismiss before retiring callbacks.
                        evidenceDialogs.remove(dialog);dialog.dismiss();
                    }
                }
                state=captured;memoryMatches=capturedMatches;memoryUnavailable=memoryFailed;
                if(workerDiscussion!=null&&!workerDiscussion.current(captured))closeWorkerDiscussion();
                if(focusedWorker!=null&&!searchOnly&&read.epoch()>=workerMinimumEpoch)workerMinimumEpoch=0;
                CharSequence message=notice.getText();
                if(read.manual()||!issue.isEmpty()||STATE_ERROR.contentEquals(message)||SEARCH_ERROR.contentEquals(message))
                    showNotice(issue);
                bindNativeStatus();
                workRows=rows;initiative=suggestion;contextReflection=reflection;presenceFrame=frame;subtitle.setText(frame.headline());syncDependencies();
                bindPresence();
                if(samePage)refreshMemoryPage(previous,binding==MemoryRead.Binding.UNCHANGED);
                else if(binding==MemoryRead.Binding.WORKSPACE)renderBody();
                else if(binding==MemoryRead.Binding.ROWS)renderMemoryRows();
                deliverInitiativeHandoff(captured,read.epoch(),searchOnly);deliverReflectionHandoff(captured,read.epoch(),searchOnly);
                if(read.epoch()!=refreshEpoch.get())refresh();
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){refreshing.set(false);}
    }
    /** Three newest-first ordering chains hold only row indices. The linked
     * endpoint index is bounded separately. Only the snapshot owns task data. */
    static final class WorkRows {
        final WorkLinks links=new WorkLinks();
        enum Filter {
            ALL("All work",0), ACTIVE("In progress",1), ATTENTION("Needs attention",2), HISTORY("History",4);
            final String label;final int mask;
            Filter(String label,int mask){this.label=label;this.mask=mask;}
        }
        private final int[] older;
        private final byte[] filterMask;
        // Index only original row positions by published project. No additional
        // copy of request/result or private task data.
        private final int[] projectOlder;
        private record ProjectTally(int[] byFilter,int[] running,int[] newest){}
        private final java.util.TreeMap<String,ProjectTally> projectTallies=new java.util.TreeMap<>();
        private final int[] newest={-1,-1,-1};
        private final int[] filterCount=new int[Filter.values().length];
        private int size,running;
        WorkRows(int length){older=new int[length];filterMask=new byte[length];projectOlder=new int[length];}
        static boolean validProject(String name){return name!=null&&!name.isBlank()&&!"*".equals(name)&&name.codePoints().noneMatch(Character::isISOControl);}
        static String projectOf(JSONObject task){
            // Same original request project as the existing Work evidence
            // admission. Legacy requests lacking a project use General;
            // malformed explicit values are not relabelled as another project.
            if(task==null||!WorkLinks.published(task))return null;
            JSONObject request=task.optJSONObject("request");if(request==null)return null;
            if(!request.has("project"))return "General";
            Object raw=request.opt("project");return raw instanceof String name&&validProject(name)?name:null;
        }
        java.util.List<String> projects(){return java.util.List.copyOf(projectTallies.keySet());}
        private int running(String project){ProjectTally tally=project==null?null:projectTallies.get(project);return project==null?running:tally==null?0:tally.running()[0];}
        void visit(int row,String status,JSONObject task){
            // Observe duplicate IDs even on withheld rows. A retired row
            // cannot be shown again as a card or through a dependency link.
            links.locate(row,task);
            if(WorkLinks.published(task))index(row,status,ControlSemanticTaskImpact.requiresReview(task),projectOf(task));
        }
        void index(int row,String status){index(row,status,false);}
        void index(int row,String status,boolean reassessment){index(row,status,reassessment,null);}
        private void index(int row,String status,boolean reassessment,String project){
            int group="running".equals(status)?0:terminal(status)?2:1;
            older[row]=newest[group];newest[group]=row;
            if(group==0)running++;
            int membership=switch(status==null?"":status){
                case "running","queued","paused" -> Filter.ACTIVE.mask;
                case "blocked" -> Filter.ATTENTION.mask;
                case "failed" -> Filter.ATTENTION.mask|Filter.HISTORY.mask;
                case "completed","succeeded","cancelled","canceled" -> Filter.HISTORY.mask;
                default -> Filter.ATTENTION.mask;
            };
            if(reassessment)membership|=Filter.ATTENTION.mask;
            filterMask[row]=(byte)membership;
            filterCount[Filter.ALL.ordinal()]++;
            if((membership&Filter.ACTIVE.mask)!=0)filterCount[Filter.ACTIVE.ordinal()]++;
            if((membership&Filter.ATTENTION.mask)!=0)filterCount[Filter.ATTENTION.ordinal()]++;
            if((membership&Filter.HISTORY.mask)!=0)filterCount[Filter.HISTORY.ordinal()]++;
            if(project!=null){
                ProjectTally tally=projectTallies.computeIfAbsent(project,id->new ProjectTally(new int[Filter.values().length],new int[1],new int[]{-1,-1,-1}));
                int[] count=tally.byFilter();count[Filter.ALL.ordinal()]++;
                for(Filter filter:Filter.values())if(filter!=Filter.ALL&&(membership&filter.mask)!=0)count[filter.ordinal()]++;
                if(group==0)tally.running()[0]++;
                projectOlder[row]=tally.newest()[group];tally.newest()[group]=row;
            }
            size++;
        }
        int size(){return size;}
        int nextLimit(int shown){return shown+Math.min(40,size-shown);}
        int display(int limit,java.util.function.IntConsumer render){return display(Filter.ALL,limit,render);}
        int count(Filter filter){return count(filter,null);}
        int count(Filter filter,String project){ProjectTally tally=project==null?null:projectTallies.get(project);return project==null?filterCount[filter.ordinal()]:tally==null?0:tally.byFilter()[filter.ordinal()];}
        int nextLimit(Filter filter,int shown){return nextLimit(filter,null,shown);}
        int nextLimit(Filter filter,String project,int shown){return shown+Math.min(40,Math.max(0,count(filter,project)-shown));}
        int display(Filter filter,int limit,java.util.function.IntConsumer render){return display(filter,null,limit,render);}
        int display(Filter filter,String project,int limit,java.util.function.IntConsumer render){
            if(count(filter,project)==0)return 0;
            int shown=0;
            if(filter==Filter.ALL||filter==Filter.ACTIVE)limit=Math.max(running(project),limit);
            int[] chain=project==null?newest:projectTallies.get(project).newest();int[] previous=project==null?older:projectOlder;
            for(int first:chain){
                for(int row=first;row>=0&&shown<limit;row=previous[row]){
                    if(filter!=Filter.ALL&&(filterMask[row]&filter.mask)==0)continue;
                    render.accept(row);shown++;
                }
            }
            return shown;
        }
    }
    /** Snapshot-local adjacency, never a request, result, objective or evidence cache.
     * Collect newest declared edges on the reader. Resolve endpoints in the existing
     * status pass, including duplicates outside the budget. No recursive traversal. */
    static final class WorkLinks {
        static final int LIMIT=4096,PAGE=8;
        private static final java.util.regex.Pattern ID=java.util.regex.Pattern.compile("[A-Za-z0-9._:-]{1,200}");
        static final class Node {
            int row=-1;
            final ArrayList<Node> inputs=new ArrayList<>(),outputs=new ArrayList<>();
            int size(){return inputs.size()+outputs.size();}
            Node at(int i){return i<inputs.size()?inputs.get(i):outputs.get(i-inputs.size());}
        }
        private final java.util.HashMap<String,Node> nodes=new java.util.HashMap<>();
        boolean limited;
        private static boolean published(JSONObject task){return ElysiumInitiative.visible(task);}
        private static String key(Object id){
            return id instanceof String value&&value.length()<=200&&ID.matcher(value).matches()?value:null;
        }
        void collect(JSONArray tasks){
            int remaining=LIMIT;
            for(int i=tasks==null?-1:tasks.length()-1;i>=0;i--){
                JSONObject task=tasks.optJSONObject(i);
                if(!published(task))continue;
                JSONArray dependencies=task.optJSONArray("dependencies");
                if(dependencies==null||dependencies.length()==0)continue;
                String id=key(task.opt("id"));if(id==null)continue;
                java.util.HashSet<String> seen=new java.util.HashSet<>();
                for(int j=0;j<dependencies.length();j++){
                    if(remaining--==0){limited=true;return;}
                    String prerequisite=key(dependencies.opt(j));
                    Node from=nodes.computeIfAbsent(id,k->new Node());
                    if(prerequisite==null||prerequisite.equals(id)){
                        from.inputs.add(new Node());continue;
                    }
                    if(!seen.add(prerequisite))continue;
                    Node to=nodes.computeIfAbsent(prerequisite,k->new Node());
                    from.inputs.add(to);to.outputs.add(from);
                }
            }
        }
        void locate(int row,JSONObject task){
            if(nodes.isEmpty()||task==null||!(task.opt("id") instanceof String id)||id.length()>200)return;
            Node node=nodes.get(id);
            if(node!=null)node.row=node.row==-1&&published(task)?row:-2;
        }
        Node resolved(String id){
            Node node=id==null||id.length()>200?null:nodes.get(id);
            return node!=null&&node.row>=0?node:null;
        }
    }
    /** The scheduler withdraws work before memory cleanup can finish. Anchor
     * only an open dialog's row, not a second copy of the task or its results. */
    static final class WorkEvidence {
        private final int index;
        private final boolean preview;
        private final ElysiumInitiative.Proposal initiative;
        private final String semanticMarker,semanticReview,exactPreviewResult;
        WorkEvidence(int index){this(index,false,null,null,null,null);}
        private WorkEvidence(int index,boolean preview,ElysiumInitiative.Proposal initiative,String semanticMarker,String semanticReview,String exactPreviewResult){this.index=index;this.preview=preview;this.initiative=initiative;this.semanticMarker=semanticMarker;this.semanticReview=semanticReview;this.exactPreviewResult=exactPreviewResult;}
        WorkEvidence withInitiative(ElysiumInitiative.Proposal proposal){return new WorkEvidence(index,preview,proposal,semanticMarker,semanticReview,exactPreviewResult);}
        WorkEvidence resultPreview(){return new WorkEvidence(index,true,initiative,semanticMarker,semanticReview,exactPreviewResult);}
        WorkEvidence withSemanticReview(String marker,String review){return new WorkEvidence(index,true,initiative,marker,review,exactPreviewResult);}
        WorkEvidence withExactPreview(String result){return new WorkEvidence(index,true,initiative,semanticMarker,semanticReview,result);}
        private JSONObject row(JSONObject state){
            JSONArray tasks=state.optJSONArray("tasks");
            return tasks==null?null:tasks.optJSONObject(index);
        }
        WorkOwner exportOwner(JSONObject state){
            if(!current(state,state))return null;
            JSONObject task=row(state);
            if(task.has("result")&&task.isNull("result"))return null;
            return new WorkOwner(this,receipt(state.optJSONObject("work"),"revision"),task.optString("id"),
                receipt(task,"createdAt"),task.optString("operation"),task.has("result"),null,null);
        }
        boolean current(JSONObject before,JSONObject after){
            if(index<0||before==null||after==null||after.has("error")||initiative!=null&&!initiative.current(after))return false;
            long loaded=receipt(before.optJSONObject("work"),"revision");
            if(loaded<0||receipt(after.optJSONObject("work"),"revision")<loaded)return false;
            JSONObject a=row(before),b=row(after);
            if(!WorkLinks.published(a)||!WorkLinks.published(b))return false;
            if(semanticReview!=null)try{if(!semanticReview.equals(ControlSemanticTaskImpact.review(after,b.getString("id"),semanticMarker).opt("reviewDigest")))return false;}catch(Exception stale){return false;}
            if(exactPreviewResult!=null)try{if(!exactPreviewResult.equals(ControlCognitiveTasks.requestSha256(b.getJSONObject("result"))))return false;}catch(Exception stale){return false;}
            // A result sheet describes the current outcome. A separate exact
            // evidence view is a snapshot, still subject to the same withdrawal
            // rules. Reconciliation can change the reason while staying blocked.
            if(preview&&(!(a.opt("status") instanceof String prior)||!prior.equals(b.opt("status"))
                ||!java.util.Objects.equals(a.opt("reason"),b.opt("reason"))
                ||!java.util.Objects.equals(a.opt("objectiveComplete"),b.opt("objectiveComplete"))))return false;
            String id=WorkLinks.key(a.opt("id"));
            long created=receipt(a,"createdAt");
            return id!=null&&id.equals(b.opt("id"))&&created>0&&created==receipt(b,"createdAt")
                &&a.opt("operation") instanceof String op&&!op.isBlank()&&op.equals(b.opt("operation"))
                &&(!a.has("result")||b.has("result"));
        }
    }
    // The picker can stop the Activity. Retain the selected task identity, never
    // the workspace, a dialog, or a second copy of its private task material.
    record WorkOwner(WorkEvidence work,long revision,String id,long created,String operation,boolean needsResult,String exactResultDigest,String exactRowDigest){
        WorkOwner exactResult(String digest){return new WorkOwner(work,revision,id,created,operation,needsResult,digest,exactRowDigest);}
        WorkOwner exactRow(String digest){return new WorkOwner(work,revision,id,created,operation,needsResult,exactResultDigest,digest);}
        /** A returned picker refers to a durable task, not its former list
         * position. Require one unique exact owner and live source evidence. */
        boolean exportCurrent(JSONObject snapshot){
            if(snapshot==null||snapshot.has("error")||receipt(snapshot.optJSONObject("work"),"revision")<revision||
                work.initiative!=null&&work.initiative.rebind(snapshot)==null)return false;
            JSONArray rows=snapshot.optJSONArray("tasks");JSONObject row=null;
            for(int i=0;rows!=null&&i<rows.length();i++){
                JSONObject found=rows.optJSONObject(i);
                if(found==null||!id.equals(found.opt("id")))continue;
                if(row!=null)return false;
                row=found;
            }
            return matchesRow(row);
        }
        private boolean matchesRow(JSONObject row){
            if(!(WorkLinks.published(row)&&id.equals(row.opt("id"))&&created==receipt(row,"createdAt")&&
                operation.equals(row.opt("operation"))&&(!needsResult||!row.isNull("result"))))return false;
            try{return (exactResultDigest==null||exactResultDigest.equals(ControlCognitiveTasks.requestSha256(row.getJSONObject("result"))))&&
                (exactRowDigest==null||exactRowDigest.equals(ControlCognitiveTasks.requestSha256(row)));}
            catch(Exception unavailable){return false;}
        }
        boolean current(JSONObject snapshot){
            if(snapshot==null||snapshot.has("error")||receipt(snapshot.optJSONObject("work"),"revision")<revision)return false;
            return matchesRow(work.row(snapshot));
        }
    }
    record PendingExport(byte[] bytes,WorkOwner owner,boolean privateWorkbook,String privateCapsuleSha256,String localPreviewSha256){
        PendingExport(byte[] bytes,WorkOwner owner){this(bytes,owner,false,null,null);}
        PendingExport(byte[] bytes,WorkOwner owner,boolean privateWorkbook){this(bytes,owner,privateWorkbook,null,null);}
        PendingExport(byte[] bytes,WorkOwner owner,boolean privateWorkbook,String privateCapsuleSha256){this(bytes,owner,privateWorkbook,privateCapsuleSha256,null);}
        static final PendingExport WITHDRAWN=new PendingExport(null,null);
        void wipePrivateCapsule(){if((privateCapsuleSha256!=null||localPreviewSha256!=null)&&bytes!=null)java.util.Arrays.fill(bytes,(byte)0);}
        boolean write(java.util.function.Supplier<JSONObject> latest,java.util.function.BooleanSupplier active,
                      java.util.concurrent.Callable<OutputStream> open)throws Exception{
            // Opening "wt" alone can truncate a document. Validate before opening it.
            if(bytes==null||owner!=null&&(!active.getAsBoolean()||!owner.exportCurrent(latest.get())||!active.getAsBoolean()))return false;
            try(OutputStream output=open.call()){
                if(output==null)throw new IllegalStateException("The selected destination is unavailable.");
                if(owner!=null&&!active.getAsBoolean())return false;
                output.write(bytes);output.flush();
            }
            return true;
        }
    }
    private static long receipt(JSONObject source,String field){
        Object value=source==null?null:source.opt(field);
        return value instanceof Integer||value instanceof Long?((Number)value).longValue():-1;
    }
    private static boolean terminal(String status){return "completed".equals(status)||"succeeded".equals(status)||"failed".equals(status)||"cancelled".equals(status)||"canceled".equals(status);}
    private void bindPresence(){
        if(presence!=null)presence.bindFrame(presenceFrame,
            getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).getBoolean("quiet",false));
        syncCharacterHero();
        if(roomPanel!=null)roomPanel.refresh();
    }
    private void releasePresenceSize(){
        characterPanel=null;
        if(presenceSize!=null){
            presenceSize.setOnSeekBarChangeListener(null);
            presenceSize.setOnFocusChangeListener(null);
        }
        presenceSize=null;sizeEdit=null;deferredPresence=false;
    }

    private void renderBody(){
        if(body==null)return;
        // An observer refresh must not detach the active touch or keyboard target.
        if("Presence".equals(tab)&&presenceSize!=null&&sizeControlActive(presenceSize)){
            deferredPresence=true;
            return;
        }
        rememberMemoryDraft();
        releasePresenceSize();
        body.removeAllViews();memoryQuery=null;memoryResults=null;
        switch(tab){case "Memory":renderMemory();break;case "Presence":renderPresence();break;case "Capabilities":renderCapabilities();break;default:renderWork();}
    }
    private void openFilesWorkspace(){
        Intent files=new Intent().setClassName(getPackageName(),"com.asterion.control.ControlFilesActivity");
        if(!NativeControlKernel.available()||files.resolveActivity(getPackageManager())==null){
            showNotice("Asterion Files needs the packaged native workspace.");
            return;
        }
        try{startActivity(files);}catch(android.content.ActivityNotFoundException unavailable){
            showNotice("Asterion Files workspace is unavailable.");
        }
    }
    private void renderWork(){
        LinearLayout top=DesignSystem.horizontal(this);top.setPadding(dp(3),dp(8),dp(3),dp(10));top.addView(text("Ongoing work",20,DesignSystem.TEXT,true),new LinearLayout.LayoutParams(0,-2,1));body.addView(top);
        LinearLayout create=DesignSystem.horizontal(this);
        create.addView(button("Ask Asterion",()->startActivity(AssistantActivity.conversationIntent(this))),new LinearLayout.LayoutParams(0,-2,1));
        LinearLayout.LayoutParams newWorkParams=new LinearLayout.LayoutParams(0,-2,1);newWorkParams.setMarginStart(dp(8));
        create.addView(button("+ New work",this::newWork),newWorkParams);body.addView(create);gap(body,14);
        WorkRows rows=workRows;
        if(rows==null){card(card(runtime==null?"Work status unavailable":"Loading work",null));return;}
        JSONArray tasks=state.optJSONArray("tasks");
        if(tasks==null||(tasks.length()>0&&rows.size()==0)){
            LinearLayout unavailable=card("Work status unavailable","The current task list could not be loaded.");
            if(runtime!=null){
                gap(unavailable,12);unavailable.addView(button("Refresh work",()->{
                    if(alive&&started&&rows==workRows&&"Work".equals(tab))refresh();
                }));
            }
            card(unavailable);return;
        }
        if(focusedWorker!=null){
            if(workerMinimumEpoch!=0||!hasWindowFocus()){card(card("Opening the selected Work invocation…",null));return;}
            int selectedIndex=workerReviewScope(focusedWorker)?focusedWorker.index(state,false):-1;
            if(selectedIndex<0){card(card("The selected invocation is no longer available.",null));body.addView(button("Back to all Work",()->{closeWorkerDiscussion();focusedWorker=null;renderBody();}));return;}
            else{body.addView(button("Back to all Work",()->{closeWorkerDiscussion();focusedWorker=null;renderBody();}));renderFocusedWorker(selectedIndex,tasks.optJSONObject(selectedIndex));return;}
        }
        if(focusedBundle!=null){renderReviewedBundle(tasks,focusedBundle);return;}
        if(tasks.length()==0){LinearLayout empty=card("No ongoing work","Start a task in Chat. Its progress and results will appear here.");card(empty);return;}
        if(rows.links.limited)body.addView(text("Partial dependency map. Open Evidence for each task’s recorded inputs.",13,DesignSystem.WARNING,false));
        WorkRows.Filter filter=workFilter;String scope=workProjectScope;
        int total=rows.count(WorkRows.Filter.ALL,scope),matching=rows.count(filter,scope);
        body.addView(button((scope==null?"All projects":scope)+" · "+filter.label+" · "+matching+" of "+total+" — Change view",this::chooseWorkView));
        gap(body,10);
        int shown=rows.display(filter,scope,tasksVisible,index->renderTask(index,tasks.optJSONObject(index)));
        if(shown==0)card(card("No matching work",scope==null?"Choose another status to see your other tasks.":"No matching tasks in this exact project. Change view to see other projects or statuses."));
        if(matching>shown)body.addView(button("Show more work ("+(matching-shown)+")",()->{
            if(!alive||!started||rows!=workRows||!"Work".equals(tab)||filter!=workFilter||!java.util.Objects.equals(scope,workProjectScope))return;
            tasksVisible=rows.nextLimit(filter,scope,shown);
            renderBody();
        }));
    }
    private void chooseWorkView(){
        if(!alive||!started||!"Work".equals(tab)||focusedWorker!=null||focusedBundle!=null)return;
        WorkRows observed=workRows;if(observed==null)return;
        java.util.ArrayList<String> projects=new java.util.ArrayList<>(observed.projects());
        if(workProjectScope!=null&&!projects.contains(workProjectScope))projects.add(workProjectScope);
        String current=currentConversationProject();if(projects.remove(current))projects.add(0,current);
        java.util.ArrayList<String> labels=new java.util.ArrayList<>();labels.add("All projects");
        for(String name:projects)labels.add("Project · "+name+(name.equals(current)?" (current conversation)":""));
        LinearLayout form=form();form.addView(text("Project",14,DesignSystem.TEXT,true));
        android.widget.Spinner project=new android.widget.Spinner(this);project.setContentDescription("Original Work project");
        project.setAdapter(new android.widget.ArrayAdapter<>(this,android.R.layout.simple_spinner_dropdown_item,labels));
        project.setSelection(workProjectScope==null?0:projects.indexOf(workProjectScope)+1);form.addView(project,new LinearLayout.LayoutParams(-1,-2));
        gap(form,12);form.addView(text("Status",14,DesignSystem.TEXT,true));
        android.widget.Spinner status=new android.widget.Spinner(this);status.setContentDescription("Work status");form.addView(status,new LinearLayout.LayoutParams(-1,-2));
        WorkRows.Filter[] choices=WorkRows.Filter.values();
        java.util.function.IntFunction<String> selectedProject=index->index==0?null:projects.get(index-1);
        java.util.function.IntConsumer refreshStatuses=index->{
            if(index<0||index>projects.size())return;String name=selectedProject.apply(index);
            int previous=status.getSelectedItemPosition();if(previous<0)previous=workFilter.ordinal();
            WorkRows latest=workRows==null?observed:workRows;String[] statuses=new String[choices.length];
            for(int i=0;i<choices.length;i++)statuses[i]=choices[i].label+" · "+latest.count(choices[i],name);
            status.setAdapter(new android.widget.ArrayAdapter<>(this,android.R.layout.simple_spinner_dropdown_item,statuses));status.setSelection(previous);
        };
        refreshStatuses.accept(project.getSelectedItemPosition());
        project.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener(){
            public void onItemSelected(android.widget.AdapterView<?> a,View v,int which,long id){refreshStatuses.accept(which);}
            public void onNothingSelected(android.widget.AdapterView<?> a){}
        });
        new AlertDialog.Builder(this).setTitle("Show work").setView(form).setNegativeButton("Cancel",null).setPositiveButton("Apply",(d,w)->{
            if(!alive||!started||!"Work".equals(tab)||focusedWorker!=null||focusedBundle!=null)return;
            int p=project.getSelectedItemPosition(),f=status.getSelectedItemPosition();if(p<0||p>projects.size()||f<0||f>=choices.length)return;
            workProjectScope=selectedProject.apply(p);workFilter=choices[f];tasksVisible=40;renderBody();
        }).show();
    }
    private void openReviewedBundle(String project,String digest){
        ControlParallelBundleView.Scope selected=ControlParallelBundleView.Scope.of(project,digest);
        if(!alive||!started||selected==null)return;
        retireInitiativeHandoff();closeWorkerDiscussion();focusedWorker=null;focusedBundle=selected;
        select("Work");refresh();
    }
    private void renderReviewedBundle(JSONArray tasks,ControlParallelBundleView.Scope selected){
        body.addView(button("Back to all Work",()->{if(focusedBundle==selected){focusedBundle=null;renderBody();}}));gap(body,8);
        ControlParallelBundleView.View observed=ControlParallelBundleView.project(tasks,selected);
        if(observed==null){card(card("Reviewed bundle unavailable","No unique current retained lane group matches this original project and bundle. No task controls were opened."));return;}
        LinearLayout summary=card(observed.objective(),"Original project · "+selected.project());
        summary.addView(text(observed.rows().size()+" retained lanes · "+observed.active()+" actual active workers · "+observed.settled()+" currently settled or blocked",14,DesignSystem.TEXT,true));
        if(observed.actualOverlap())summary.addView(text("Actual simultaneous workers with distinct source scopes are currently observed.",12,DesignSystem.MUTED,false));
        else if(observed.retainedOverlap())summary.addView(text("Earlier overlapping worker invocation evidence is retained; not a claim about current activity.",12,DesignSystem.MUTED,false));
        summary.addView(text("Only admitted, retained lanes are listed. Completion of a lane is not completion of the original objective. Open each original result or use its individual controls.",12,DesignSystem.MUTED,false));card(summary);
        for(int index:observed.rows())renderTask(index,tasks.optJSONObject(index));
    }
    private void renderFocusedWorker(int index,JSONObject task){
        ElysiumWorkerManifestation.Pin pin=focusedWorker;WorkRows observed=workRows;
        String objective=task.optString("objective","Reviewed Work lane");
        LinearLayout exact=card(objective,"Original reviewed invocation · "+human(task.optString("status","unknown")));
        exact.addView(text(task.optBoolean("workerActive",false)?"The scheduler reports an active invocation.":"This invocation is no longer active.",14,DesignSystem.MUTED,false));
        if(pin.index(state,true)==index){
            gap(exact,10);exact.addView(button("Discuss this Work invocation",()->{
                if(!alive||!started||focusedWorker!=pin||observed!=workRows||!workerReviewScope(pin)||pin.index(state,true)!=index)return;
                closeWorkerDiscussion();AssistantConversation owner=AssistantSession.INSTANCE.conversation;
                if(owner==null)return;
                workerDiscussion=new ElysiumWorkerDiscussionPanel(this,runtime,pin,owner,
                    ()->alive&&started&&focusedWorker==pin&&workerReviewScope(pin)&&pin.index(state,true)>=0,
                    closed->{if(workerDiscussion==closed)workerDiscussion=null;});
                workerDiscussion.show();
            }));
        }
        JSONObject result=task.optJSONObject("result");
        if(result!=null){
            gap(exact,10);exact.addView(text(workResultPreview(task.optString("operation"),task,1200),14,DesignSystem.TEXT,false));
            exact.addView(button("Open original result",()->{
                if(!alive||!started||!"Work".equals(tab)||focusedWorker!=pin||observed!=workRows||!workerReviewScope(pin)||pin.index(state,false)!=index)return;
                showResult(objective,result,new WorkEvidence(index),workResultPreview(task.optString("operation"),task,50000));
            }));
        }
        // No scheduler control is admitted by this display handoff. The
        // normal Work screen retains its existing independent owner controls.
        card(exact);
    }
    /** A blocked result is evidence, not necessarily resumable work. Review
     * remains available even when a control would be ignored or lose an
     * uncertain outcome that still needs reconciliation. */
    record TaskControls(String primary,String requested,boolean cancel){
        private static boolean nativePending(JSONObject task){
            // This is the scheduler's committed, replay-safe continuation
            // marker, not a result field or evidence of a verified proof.
            return Boolean.TRUE.equals(task.opt("cognitiveContinuationPending"))
                &&Boolean.FALSE.equals(task.opt("objectiveComplete"))
                &&Boolean.TRUE.equals(task.opt("replaySafe"))
                &&task.optString("operation").startsWith("cognition.");
        }
        static TaskControls from(JSONObject task){
            ControlCognitiveTasks.OwnerTaskControls controls=ControlCognitiveTasks.ownerTaskControls(task,task!=null&&Boolean.TRUE.equals(task.opt("workerActive")));
            return new TaskControls(controls.primary(),controls.requested(),controls.cancel());
        }
        static String savedProofSteps(JSONObject task){
            String status=task.optString("status");
            if(!("queued".equals(status)||"running".equals(status)||"paused".equals(status)||"blocked".equals(status))
                    ||!"reasoning.deduce".equals(task.opt("operation"))
                    ||!Boolean.FALSE.equals(task.opt("objectiveComplete")))return "";
            JSONObject checkpoint=task.optJSONObject("checkpoint");
            JSONObject saved=checkpoint==null?null:checkpoint.optJSONObject("continuation");
            if(saved==null||!(task.opt("id") instanceof String id)||id.isBlank()||!id.equals(saved.opt("taskId"))
                    ||!"asterion.control.reasoning-continuation/1".equals(saved.opt("schema"))
                    ||!"reasoning.deduce".equals(saved.opt("operation")))return "";
            Object count=saved.opt("completedWork");
            if(!(count instanceof Integer||count instanceof Long))return "";
            long steps=((Number)count).longValue();
            JSONObject proof=saved.optJSONObject("kernelCheckpoint");
            JSONArray derivations=proof==null?null:proof.optJSONArray("derivations");
            // This sealed receipt is written only after native verification.
            // Count its saved derivations, not time worked or percent complete.
            if(steps<=0||derivations==null||steps!=derivations.length())return "";
            return steps+(steps==1?" verified proof step saved.":" verified proof steps saved.");
        }
        String note(JSONObject task){
            String status=task.optString("status"),reason=task.optString("reason");
            if("reconciliation_required".equals(reason))
                return "The outcome needs independent verification. Review the evidence before taking another action.";
            if("durability_uncertain".equals(reason))
                return "The final state could not be saved. Review the evidence before taking another action.";
            if("blocked".equals(status)&&"dependency_unsatisfied".equals(reason))
                return "A required task didn’t complete, so this task can’t proceed.";
            if("blocked".equals(status)&&"dependency_input_deleted".equals(reason))
                return "A required input was deleted. Start new work if you have a replacement you can use.";
            if("blocked".equals(status)&&"objective_completion_invalid".equals(reason))
                return "The task is blocked because its completion report was invalid.";
            if("blocked".equals(status)&&"reconciled_objective_incomplete".equals(reason))
                return "The operation is confirmed, but the objective is still incomplete.";
            if(nativePending(task)&&!task.optBoolean("deletionPending",false)){
                if("paused".equals(status)&&("owner_pause".equals(reason)||"checkpoint_paused".equals(reason)))
                    return "Work is saved. Resume to continue from this point.";
                if("queued".equals(status)&&"cognitive_checkpointed".equals(reason))
                    return "Work is saved. It will continue when resources are available.";
            }
            if(Boolean.TRUE.equals(task.opt("continuationPending"))){
                if("paused".equals(status)&&"checkpoint_paused".equals(reason))
                    return "Verified progress is saved. Resume to continue from it.";
                if("queued".equals(status)&&"reasoning_checkpointed".equals(reason))
                    return "Verified progress is saved. Work will continue when resources are available.";
            }

            // A returned computation can still leave the objective blocked. Its control receipt
            // is neither a pending request nor evidence that a pause or cancellation succeeded.
            String late="";
            if(("completed".equals(status)||"blocked".equals(status))&&task.optString("requestedControl").isBlank()){
                late=switch(task.optString("controlTooLate")){
                    case "pause" -> "The calculation returned before the pause request could take effect.";
                    case "cancel" -> "The calculation returned before cancellation could take effect.";
                    case "suspend" -> "The calculation returned before suspension could take effect.";
                    default -> "";
                };
            }
            String problem=task.optString("error");
            if(problem.isBlank()||"null".equals(problem))problem=task.optString("blocker");
            if(problem.isBlank()||"null".equals(problem)){
                // The status pill and a pending-control label already report these states.
                if(("queued".equals(status)&&"ready".equals(reason))
                        ||("completed".equals(status)&&"computation_returned".equals(reason)))return late;
                if("running".equals(status)){
                    if("running".equals(reason)||("pause".equals(requested)&&"pause_requested".equals(reason))
                            ||("cancel".equals(requested)&&"cancel_requested".equals(reason))
                            ||("suspend".equals(requested)&&"host_suspension_requested".equals(reason)))return "";
                    if("suspend".equals(requested)&&"device_suspension_requested".equals(reason))
                        reason=task.optString("suspensionReason",reason);
                }
                problem=reason;
            }
            if(problem.isBlank()||"null".equals(problem))return late;
            return late.isEmpty()?problem:late+"\n"+problem;
        }
    }
    private void renderTask(int index,JSONObject task){
        String id=task.optString("id"),status=task.optString("status","unknown"),objective=task.optString("objective",task.optString("title","Native task"));LinearLayout c=card(objective,"");LinearLayout row=DesignSystem.horizontal(this);
        int color=terminal(status)?("completed".equals(status)||"succeeded".equals(status)?DesignSystem.TEAL:DesignSystem.WARNING):"running".equals(status)?DesignSystem.PURPLE:DesignSystem.MUTED;row.addView(DesignSystem.pill(this,human(status),color));
        JSONObject request=task.optJSONObject("request");String operation=task.optString("operation",request==null?"":request.optString("operation",request.optString("op")));
        String language=ControlLanguageWorkPreview.label(operation);
        TextView type=text(language==null?operationLabel(operation):language,12,DesignSystem.MUTED,false);type.setPadding(dp(10),0,0,0);row.addView(type,new LinearLayout.LayoutParams(0,-2,1));gap(c,10);c.addView(row);
        String origin=WorkRows.projectOf(task);if(origin!=null){gap(c,5);c.addView(text("Project · "+origin,12,DesignSystem.MUTED,false));}
        if(focusedBundle!=null&&focusedBundle.equals(ControlParallelBundleView.scope(task))){
            String lane=request.optString("parallelLaneId"),capability=request.optString("parallelCapability");
            gap(c,6);c.addView(text(lane+" · "+capability+" · "+task.optLong("attempts")+" actual attempts",12,DesignSystem.MUTED,false));
        }
        TaskControls controls=TaskControls.from(task);
        String problem=controls.note(task);
        if(!problem.isBlank()){gap(c,10);c.addView(text(problem,14,DesignSystem.WARNING,false));}
        JSONObject semanticImpact=task.optJSONObject("semanticReassessment");
        if(ControlSemanticTaskImpact.requiresReview(task)){
            gap(c,8);c.addView(text("A later source-backed correction affects this Work or its inputs. Its original objective and result are preserved; reassessment is needed.",13,DesignSystem.WARNING,false));
        }

        String steps=TaskControls.savedProofSteps(task);
        if(!steps.isEmpty()){gap(c,10);c.addView(text(steps,14,DesignSystem.MUTED,false));}
        JSONObject checkpoint=task.optJSONObject("checkpoint");if(checkpoint!=null){String detail=checkpoint.optString("message",checkpoint.optString("stage",""));if(!detail.isBlank()){gap(c,10);c.addView(text(detail,14,DesignSystem.MUTED,false));}}
        Object result=task.opt("result");if(result!=null&&result!=JSONObject.NULL){gap(c,12);TextView summary=text(workResultPreview(operation,task,1200),14,DesignSystem.TEXT,false);summary.setMaxLines(5);summary.setEllipsize(android.text.TextUtils.TruncateAt.END);summary.setTextIsSelectable(true);c.addView(summary);}
        if(request!=null&&Boolean.TRUE.equals(request.opt("reviewedDraftContinuationAuthorized"))){
            String progress=task.has("reviewedDraftContinuationChild")?
                (ControlRepositoryAcquisition.MAINTENANCE_OPERATION.equals(operation)?"Assessed candidate assembly recorded in Work.":"Isolated candidate indexing recorded in Work."):
                task.has("reviewedDraftContinuationStopped")?"No compatible candidate was established. Original source retained.":
                "Approved isolated candidate preparation. No publication.";
            gap(c,8);c.addView(text(progress,13,DesignSystem.MUTED,false));
        }
        gap(c,12);WorkRows snapshot=workRows;WorkActions actions=new WorkActions(()->alive&&started&&"Work".equals(tab)&&snapshot==workRows);
        long reviewedCreated=receipt(task,"createdAt");String reviewedOperation=operation;
        if(ControlSemanticTaskImpact.requiresReview(task)&&ControlAssistantPreferences.reuseHistory(this)){
            actions.primary("Review changed premises",()->{
                if(!alive||!started||snapshot!=workRows||!ControlAssistantPreferences.reuseHistory(this))return;
                try{reviewSemanticWorkImpact(new WorkEvidence(index),id,ControlCognitiveTasks.requestSha256(semanticImpact));}
                catch(Exception unavailable){showNotice("The exact source correction is no longer available.");}
            });
        }
        if(!controls.primary().isBlank())actions.primary("pause".equals(controls.requested())&&"resume".equals(controls.primary())?"Withdraw pause":human(controls.primary()),
            ()->taskAction(id,reviewedCreated,reviewedOperation,controls.primary()));
        if(!controls.requested().isBlank()){
            TextView pending=text(human(controls.requested())+" requested",13,DesignSystem.MUTED,false);
            pending.setPadding(dp(8),0,dp(8),0);c.addView(pending);
        }
        if(controls.cancel())actions.primary("Cancel",()->new AlertDialog.Builder(this).setTitle("Cancel this task?").setMessage("Completed evidence is retained. The task receives a cancellation request and releases its working resources when it reaches a safe checkpoint.")
            .setNegativeButton("Keep working",null).setPositiveButton("Cancel task",(d,w)->taskAction(id,reviewedCreated,reviewedOperation,"cancel")).show());
        dependencyAction(actions,task);
        ControlParallelBundleView.Scope bundle=ControlParallelBundleView.scope(task);
        if(bundle!=null&&!bundle.equals(focusedBundle))addAction(actions,"Open all lanes of this objective",()->openReviewedBundle(bundle.project(),bundle.digest()));
        if(request!=null&&request.optString("conversation_id","").matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")){
            String resultPin="";
            try{
                JSONObject choice=ControlWorkEvidence.selection(task,request.optString("project",""),request.getString("conversation_id"));
                if(choice!=null)resultPin=choice.getString("resultDigest");
            }catch(Exception unavailable){/* Unreviewable Work can still reopen its original conversation. */}
            String exactPin=resultPin;
            actions.primary(exactPin.isEmpty()?"Open shared conversation":"Discuss result in Chat",()->{
                if(!alive||!started||snapshot!=workRows)return;
                perform(()->{if(exactPin.isEmpty())runtime.workConversationScope(id);else runtime.reviewedSharedWorkResult(id,exactPin);return new JSONObject();},r->{
                    if(alive&&started&&"Work".equals(tab)&&(snapshot==workRows||!exactPin.isEmpty())){Intent handoff=new Intent(this,AssistantActivity.class).putExtra("shared_work_task",id);
                        if(!exactPin.isEmpty())handoff.putExtra(AssistantActivity.SHARED_WORK_RESULT,exactPin);
                        startActivity(handoff);
                    }
                });
            });
        }
        if(result instanceof JSONObject goalResult&&!task.optBoolean("workerActive",false)&&!task.has("reviewedGoalContinuationChild")&&
            ("completed".equals(status)||"blocked".equals(status))&&ControlReviewedGoalOutcome.classify(goalResult)==ControlReviewedGoalOutcome.State.UNESTABLISHED)
            addAction(actions,"Try another repository",()->{
                if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)continueReviewedRepositoryGoal(id,goalResult);
            });
        if(result!=null&&result!=JSONObject.NULL)actions.primary("Open result",()->{
            if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)showResult(objective,result,new WorkEvidence(index),workResultPreview(operation,task,50000));
        });
        if(ControlCorpusAcquisition.READING_OPERATION.equals(operation)&&WorkLinks.published(task)&&result instanceof JSONObject report){
            JSONObject model=report.optJSONObject("readingModel");
            if(model!=null&&"asterion.control.japanese-lexeme-readings/1".equals(model.opt("schema"))&&
                model.optString("revision","").matches("[a-f0-9]{64}")){
                String revision=model.optString("revision");
                ControlCognitionRuntime.ReadingPin pin=new ControlCognitionRuntime.ReadingPin(id,revision);
                boolean selected=pin.equals(ControlCognitionRuntime.selectedReadingPin(this));
                addAction(actions,selected?"Clear reading selection":"Select for explicit readback",()->{
                    if(!alive||!started||snapshot!=workRows)return;
                    if(selected)perform(()->{runtime.clearReadbackReadingCandidate(pin);return new JSONObject();},r->{toast("Reading selection cleared");refresh();});
                    else new AlertDialog.Builder(this).setTitle("Select unaccepted reading evidence?")
                        .setMessage("This selects the exact retained source-bound candidate for a separate, optional Japanese readback consent. It does not install or activate a voice, start audio, or establish intelligibility. Revoked sources disable its use.")
                        .setNegativeButton("Cancel",null).setPositiveButton("Select",(d,w)->
                            perform(()->{runtime.selectReadbackReadingCandidate(id,revision);return new JSONObject();},r->{toast("Reading candidate selected for explicit readback");refresh();})).show();
                });
            }
        }
        if(operation.startsWith("cognition.language.")&&WorkLinks.published(task)&&result instanceof JSONObject report&&
                ("completed".equals(status)||"blocked".equals(status))&&!task.optBoolean("workerActive",false)&&!"suspended".equals(report.opt("state"))){
            JSONObject model=report.optJSONObject("model");
            if(model!=null&&"asterion.control.language/1".equals(model.opt("schema"))&&model.optString("revision","").matches("[a-f0-9]{64}")){
                String revision=model.optString("revision","");
                addAction(actions,"Evaluate native model",()->{
                    if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)trialLanguageModel(id,revision);
                });
                if(ControlLanguageTrial.supportedModelResult(report)){
                    addAction(actions,"Extend language",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)integrateLanguageModel(id,revision,report);});
                    addAction(actions,"Learn phrasing",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)learnParaphraseModel(id,revision,report);});
                    addAction(actions,"Refresh project Knowledge",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)
                        new AlertDialog.Builder(this).setTitle("Interpret retained project documents with this model")
                            .setMessage("Re-read original project documents under this exact retained native model. New claims remain source-attributed hypotheses; other model revisions and original sources are unchanged.")
                            .setNegativeButton("Cancel",null).setPositiveButton("Refresh",(d,w)->perform(()->runtime.submitProjectModelAcquisition(id,revision),r->{
                                toast(r.optJSONArray("queued").length()+" document objectives queued; "+r.optInt("alreadyCurrent")+" already current.");refresh();
                            })).show();});
                }
            }
        }
        if("cognition.plan.learn".equals(operation)&&("completed".equals(status)||"blocked".equals(status))&&WorkLinks.published(task)&&result instanceof JSONObject transition&&
            "generalized-and-validated-on-supplied-evidence".equals(transition.opt("state"))&&Boolean.TRUE.equals(transition.opt("allMatchingBindingsChecked"))&&
            !task.optBoolean("workerActive",false)&&transition.optJSONObject("operator")!=null){
            addAction(actions,"Try a goal",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows){try{trialTransition(id,ControlCognitiveTasks.requestSha256(transition.getJSONObject("operator")));}catch(Exception invalid){showNotice("The exact source transition could not be selected.");}}});
        }
        if(ControlRepositoryAcquisition.OPERATION.equals(operation)&&WorkLinks.published(task)&&result instanceof JSONObject report&&
            "indexed".equals(report.opt("state"))&&Boolean.TRUE.equals(report.opt("complete"))&&report.optString("snapshotDigest","").matches("[0-9a-f]{64}")&&!task.optBoolean("workerActive",false)){
            addAction(actions,"Propose repair",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryRepairTask(id,report);});
            addAction(actions,"Run function locally",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryExecutionTask(id,report);});
            addAction(actions,"Recover test contracts",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryContractsTask(id,report);});
            addAction(actions,"Explore behavior without tests",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryProbeTask(id,report);});
            addAction(actions,"Invent a mechanism from source",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryMechanismTask(id,report);});
            addAction(actions,"Maintain from original tests",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryMaintenanceTask(id,report);});
            addAction(actions,"Maintain selected entry",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryMaintenanceEntryTask(id,report);});
            if(!repositoryEntries(report,true).isEmpty())addAction(actions,"Learn repository mechanisms",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryConceptTask(id,task,report);});
        }
        if(ControlRepositoryAcquisition.OPERATION.equals(operation)&&WorkLinks.published(task)&&result instanceof JSONObject partial
            &&"suspended".equals(partial.opt("state"))&&"resource-admission".equals(partial.opt("blockKind"))&&Boolean.FALSE.equals(partial.opt("complete"))
            &&Boolean.TRUE.equals(partial.opt("continuationInTaskCheckpoint"))&&partial.optString("snapshotDigest","").matches("[0-9a-f]{64}")&&!task.optBoolean("workerActive",false)&&"blocked".equals(status)){
            addAction(actions,"Investigate original objective",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryProbeTask(id,partial);});
        }
        if(ControlRepositoryAcquisition.PRODUCT_DESIGN_OPERATION.equals(operation)&&WorkLinks.published(task)&&result instanceof JSONObject product&&
            "workshop-design-proposed".equals(product.opt("state"))&&Boolean.TRUE.equals(product.opt("complete"))&&
            Boolean.FALSE.equals(product.opt("publicationAuthorized"))){
            addAction(actions,"Build isolated product",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)productConstructionTask(id,product);});
        }
        if(ControlRepositoryAcquisition.MAINTENANCE_OPERATION.equals(operation)&&WorkLinks.published(task)&&result instanceof JSONObject maintenance&&
            "maintenance-assessment-completed".equals(maintenance.opt("state"))&&Boolean.TRUE.equals(maintenance.opt("complete"))&&maintenance.optInt("assessedRevisionProposals")>0&&
            !task.has("reviewedDraftContinuationChild")&&!task.has("reviewedDraftContinuationStopped")){
            addAction(actions,request!=null&&Boolean.TRUE.equals(request.opt("reviewedDraftContinuationAuthorized"))?"Continue approved candidate":"Assemble source draft",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryAssemblyTask(id,maintenance);});
        }
        if(ControlRepositoryAcquisition.CONTRACT_OPERATION.equals(operation)&&WorkLinks.published(task)&&result instanceof JSONObject contracts&&
            "contracts-discovered".equals(contracts.opt("state"))&&Boolean.TRUE.equals(contracts.opt("complete"))&&contracts.optJSONArray("contracts")!=null&&contracts.optJSONArray("contracts").length()>1){
            addAction(actions,"Repair from test contracts",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repairFromContracts(id,contracts);});
            addAction(actions,"Learn source mechanism",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)
                    chooseContractFit(contracts,"Choose fitting source for mechanism",root->repositoryMechanismGrounding(task,contracts,root));});
        }
        if(ControlRepositoryAcquisition.EXECUTE_OPERATION.equals(operation)&&WorkLinks.published(task)&&result instanceof JSONObject computation&&
            "completed".equals(status)&&"repository-computed".equals(computation.opt("state"))&&Boolean.TRUE.equals(computation.opt("sourceExecutionObserved"))&&
            Boolean.FALSE.equals(computation.opt("ambientCodeExecuted"))&&request!=null){
            addAction(actions,"Correct this behavior",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryExecutionCorrection(task,computation);});
            addAction(actions,"Learn reusable mechanism",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)repositoryExecutionGrounding(task,computation);});
        }
        JSONObject localRequest=task.optJSONObject("request"),localObjective=localRequest==null?null:localRequest.optJSONObject("reviewedLocalWorkObjective");
        if(localObjective!=null&&WorkLinks.published(task)&&result instanceof JSONObject localResult&&Boolean.FALSE.equals(localResult.opt("externalEffectsAuthorized"))&&
            ControlReviewedLocalWork.capability(localObjective.optJSONObject("plan"))!=null&&!task.optBoolean("workerActive",false))
            addAction(actions,"Learn across Work",()->{if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)learnAcrossWork(task);});
        Runnable taskEvidence=()->{
            if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)showEvidence(objective,task,new WorkEvidence(index));
        };
        // Full task/request evidence differs from the result's own exact evidence.
        // Keep it one tap away for unfinished work; on a delivered result it
        // belongs with secondary actions, not ahead of reading that result.
        if(result!=null&&result!=JSONObject.NULL)actions.more("Task & request evidence",taskEvidence);
        else actions.primary("Evidence",taskEvidence);
        c.addView(actions.view());card(c);
    }
    /** Review the exact latest source correction only when explicitly
     * selected. The native appraisal is distinct from this task's original
     * result and scheduler status; no rerun, write or new authority follows. */
    private void reviewSemanticWorkImpact(WorkEvidence evidence,String taskId,String marker){
        if(!alive||!started||!ControlAssistantPreferences.reuseHistory(this))return;
        perform(()->{if(!ControlAssistantPreferences.reuseHistory(this))throw new SecurityException("History reuse is disabled.");JSONObject review=ControlSemanticTaskImpact.review(runtime.snapshot(),taskId,marker);if(!ControlAssistantPreferences.reuseHistory(this))throw new SecurityException("History reuse is disabled.");return review;},review->{
            try{
                if(!ControlAssistantPreferences.reuseHistory(this)||!"Work".equals(tab)||!taskId.equals(evidence.row(state)==null?null:evidence.row(state).opt("id")))return;
                WorkEvidence exact=evidence.withSemanticReview(marker,review.getString("reviewDigest"));if(!exact.current(state,state)){showNotice("The original source correction changed. Reopen Work to review it.");return;}
                LinearLayout content=form();content.addView(text(review.getString("originalWorkObjective"),16,DesignSystem.TEXT,true));
                content.addView(text("Original Work status: "+human(review.getString("originalRecordedStatus"))+". "+(review.optBoolean("originalResultRecorded")?"Its original result is preserved.":"No result was recorded yet.")+" No task has been re-run by this review.",13,DesignSystem.MUTED,false));
                gap(content,12);content.addView(text("Original owner statement",16,DesignSystem.TEXT,true));TextView original=text(review.getJSONObject("originalStatement").getString("text"),14,DesignSystem.TEXT,false);original.setTextIsSelectable(true);content.addView(original);
                gap(content,12);content.addView(text("Later owner statement",16,DesignSystem.TEXT,true));TextView correction=text(review.getJSONObject("correctiveStatement").getString("text"),14,DesignSystem.TEXT,false);correction.setTextIsSelectable(true);content.addView(correction);
                gap(content,12);content.addView(text("What the native assessment changed",16,DesignSystem.TEXT,true));JSONObject update=review.getJSONObject("nativeReassessment");
                JSONArray direct=update.optJSONArray("directConditionChanges"),scope=update.optJSONArray("actualComposedConditionChanges");int listed=0;
                for(int i=0;direct!=null&&i<direct.length();i++){
                    JSONObject change=direct.getJSONObject(i);String kind=human(change.optString("conditionKind","condition")),before=human(change.optString("previousActualStatus","unassessed")),after=human(change.optString("currentActualStatus","unknown"));
                    String label=kind+": "+before+" → "+after+(change.optBoolean("actualComplexScopedConstituentOnly")?" (part of a larger condition)":"")+(change.optBoolean("earlierStatementExplicitlyRevised")?" · earlier statement revised":"");
                    gap(content,6);String excerpt=ControlSemanticTaskImpact.exactConditionExcerpt(change,review.getJSONObject("originalStatement"));
                    if(!excerpt.isEmpty()){TextView quote=text(excerpt,14,DesignSystem.TEXT,false);quote.setTextIsSelectable(true);content.addView(quote);}
                    content.addView(text(label,14,DesignSystem.TEXT,false));listed++;
                }
                for(int i=0;scope!=null&&i<scope.length();i++){
                    JSONObject change=scope.getJSONObject(i),before=change.optJSONObject("previous"),after=change.optJSONObject("current"),details=after==null?null:after.optJSONObject("details");
                    if(before==null||after==null)continue;String summary=human(change.optString("kind","combined condition"))+": "+human(before.optString("status","unknown"))+" → "+human(after.optString("status","unknown"));
                    if(details!=null&&!details.optString("actualCurrentApplicability").isBlank())summary+=" · "+human(details.optString("actualCurrentApplicability"));
                    if(!after.optBoolean("actualCompleteEvidenceAssessment"))summary+=" · evidence still incomplete";
                    gap(content,6);content.addView(text(summary,14,DesignSystem.TEXT,false));listed++;
                }
                if(listed==0)content.addView(text("The native result linked this Work to changed source dependencies. It did not enumerate a direct condition change in this retained receipt.",13,DesignSystem.MUTED,false));
                int pending=update.optInt("actualPendingConditionCount",-1);if(pending>=0)content.addView(text(pending+" condition assessments still pending in the native receipt.",13,DesignSystem.MUTED,false));
                gap(content,8);content.addView(text("These are the native source-based assessments, not independently established facts or proof of a corrected outcome.",13,DesignSystem.WARNING,false));
                LinearLayout detailsView=DesignSystem.vertical(this);detailsView.setVisibility(View.GONE);
                content.addView(button("Exact native evidence",()->{if(!ControlAssistantPreferences.reuseHistory(this)||!exact.current(state,state))return;
                    if(detailsView.getChildCount()==0)try{TextView data=text(update.toString(2),12,DesignSystem.TEXT,false);data.setTextIsSelectable(true);detailsView.addView(data);}catch(Exception unavailable){showNotice("Exact native evidence is unavailable.");return;}
                    detailsView.setVisibility(detailsView.getVisibility()==View.VISIBLE?View.GONE:View.VISIBLE);
                }));content.addView(detailsView);
                ScrollView scroll=new ScrollView(this);scroll.addView(content);AlertDialog.Builder builder=new AlertDialog.Builder(this).setTitle("Review changed premises").setView(scroll).setPositiveButton("Close",null);
                if(review.optString("workConversation").matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"))builder.setNeutralButton("Discuss in Chat",(d,w)->openSemanticWorkDiscussion(exact,taskId));
                AlertDialog dialog=builder.create();
                track(dialog,exact);
            }catch(Exception unavailable){showNotice("The exact source correction is no longer available.");}
        });
    }
    private void openSemanticWorkDiscussion(WorkEvidence exact,String taskId){
        if(!alive||!started||!ControlAssistantPreferences.reuseHistory(this)||!exact.current(state,state))return;
        JSONObject task=exact.row(state),request=task.optJSONObject("request");if(request==null)return;String resultPin="";
        try{JSONObject choice=ControlWorkEvidence.selection(task,request.optString("project",""),request.getString("conversation_id"));if(choice!=null)resultPin=choice.getString("resultDigest");}catch(Exception unavailable){/* Reopen the original conversation only. */}
        final String selectedResult=resultPin;
        perform(()->{if(!ControlAssistantPreferences.reuseHistory(this))throw new SecurityException("History reuse is disabled.");
            JSONObject current=ControlSemanticTaskImpact.review(runtime.snapshot(),taskId,exact.semanticMarker);if(!exact.semanticReview.equals(current.opt("reviewDigest")))throw new SecurityException("The original source correction changed.");
            if(selectedResult.isEmpty())runtime.workConversationScope(taskId);else runtime.reviewedSharedWorkResult(taskId,selectedResult);return new JSONObject();},ignored->{
                if(!alive||!started||!"Work".equals(tab)||!ControlAssistantPreferences.reuseHistory(this)||!exact.current(state,state))return;
                Intent handoff=new Intent(this,AssistantActivity.class).putExtra("shared_work_task",taskId);if(!selectedResult.isEmpty())handoff.putExtra(AssistantActivity.SHARED_WORK_RESULT,selectedResult);startActivity(handoff);
            });
    }
    private record WorkChoice(String label,Runnable action){}
    /** Keep owner controls and deliverables visible. Every additional
     * source-specific action remains in an explicit, full-width list. */
    private final class WorkActions {
        private final java.util.List<WorkChoice> primary=new java.util.ArrayList<>(),more=new java.util.ArrayList<>(),evidence=new java.util.ArrayList<>();
        private final java.util.function.BooleanSupplier current;
        WorkActions(java.util.function.BooleanSupplier current){this.current=current;}
        void primary(String label,Runnable action){primary.add(new WorkChoice(label,action));}
        void more(String label,Runnable action){more.add(new WorkChoice(label,action));}
        void evidence(String label,Runnable action){evidence.add(new WorkChoice(label,action));}
        private boolean resultCurrent(AlertDialog parent){
            return alive&&started&&parent.isShowing()&&evidenceDialogs.containsKey(parent)&&current.getAsBoolean();
        }
        private void invokeResult(WorkChoice item,AlertDialog parent){
            if(!resultCurrent(parent)){showNotice("Work changed. Reopen its current result to continue.");return;}
            item.action().run();
        }
        private void resultChoices(String title,java.util.List<WorkChoice> items,AlertDialog parent,WorkEvidence sheet){
            if(!resultCurrent(parent)){showNotice("Work changed. Reopen its current result to continue.");return;}
            // The original result remains open and owns the scope. A menu
            // cannot grant an action after that result has gone away.
            java.util.List<WorkChoice> choices=java.util.List.copyOf(items);
            String[] labels=choices.stream().map(WorkChoice::label).toArray(String[]::new);
            track(new AlertDialog.Builder(ControlCognitionActivity.this).setTitle(title).setItems(labels,(d,i)->{
                if(i>=0&&i<choices.size())invokeResult(choices.get(i),parent);
            }).setNegativeButton("Cancel",null).create(),sheet);
        }
        void bindResultOutput(LinearLayout container,AlertDialog parent,WorkEvidence sheet){
            if(primary.isEmpty())return;
            // Deliverables are ordinary user actions, not evidence commands.
            // A single real output operation is directly reachable; multiple
            // deliverables share one chooser instead of a wall of buttons.
            if(primary.size()==1){
                WorkChoice item=primary.get(0);
                container.addView(button(item.label(),()->invokeResult(item,parent)));
            }else{
                container.addView(button("Open or export output ("+primary.size()+")",
                    ()->resultChoices("Use this output",primary,parent,sheet)));
            }
            gap(container,12);
        }
        void showResultDetails(AlertDialog parent,WorkEvidence sheet){
            java.util.ArrayList<WorkChoice> choices=new java.util.ArrayList<>(evidence);
            choices.addAll(more);
            resultChoices("Result actions and evidence",choices,parent,sheet);
        }
        private void add(LinearLayout parent,WorkChoice item){
            LinearLayout.LayoutParams params=lp(-1,-2);params.topMargin=dp(parent.getChildCount()==0?0:6);
            parent.addView(button(item.label(),()->{
                if(!current.getAsBoolean()){showNotice("Work changed. Reopen its current result to continue.");return;}
                item.action().run();
            }),params);
        }
        LinearLayout view(){
            LinearLayout container=DesignSystem.vertical(ControlCognitionActivity.this);
            for(WorkChoice item:primary)add(container,item);
            if(!more.isEmpty()){
                LinearLayout list=DesignSystem.vertical(ControlCognitionActivity.this);
                list.setVisibility(View.GONE);
                TextView toggle=button("More actions ("+more.size()+")",()->{});
                toggle.setOnClickListener(v->{
                    boolean opening=list.getVisibility()!=View.VISIBLE;
                    if(opening&&list.getChildCount()==0)for(WorkChoice item:more)add(list,item);
                    list.setVisibility(opening?View.VISIBLE:View.GONE);
                    toggle.setText(opening?"Hide additional actions":"More actions ("+more.size()+")");
                    toggle.setContentDescription(toggle.getText());
                });
                LinearLayout.LayoutParams params=lp(-1,-2);params.topMargin=dp(6);
                container.addView(toggle,params);
                container.addView(list,lp(-1,-2));
            }
            return container;
        }
    }
    private void addAction(WorkActions row,String title,Runnable action){row.more(title,action);}
    private void addAction(LinearLayout row,String title,Runnable action){LinearLayout.LayoutParams p=lp(-2,48);p.rightMargin=dp(8);row.addView(button(title,action),p);}
    private void taskAction(String id,long createdAt,String operation,String action){
        perform(()->runtime.reviewedTaskAction(id,action,createdAt,operation),r->{
            String status=r.optString("status"),requested=r.optString("requestedControl");
            String message=action.equals(requested)?human(action)+" requested":switch(action){
                case "pause" -> "paused".equals(status)?"Work paused. Saved progress remains.":"Work state changed; review its current result.";
                case "resume" -> java.util.Set.of("queued","running","blocked").contains(status)?"Work resumed from its retained state or is waiting for resources.":"Work state changed; review its current result.";
                case "cancel" -> "cancelled".equals(status)?"Work cancelled. Completed evidence retained.":"Work state changed; review its current result.";
                default -> "Review the current work state.";
            };
            toast(message);refresh();
        });
    }
    private void dependencyAction(WorkActions actions,JSONObject task){
        WorkRows snapshot=workRows;
        if(snapshot==null||!(task.opt("id") instanceof String id)||snapshot.links.resolved(id)==null)return;
        addAction(actions,"Dependencies",()->{
            if(!alive||!started||!"Work".equals(tab)||snapshot!=workRows||dependencyPanel!=null)return;
            DependencyPanel panel=new DependencyPanel(id);
            dependencyPanel=panel;panel.bind(false);
            if(dependencyPanel==panel)panel.dialog.show();
        });
    }
    private DependencyPanel dependencyPanel;
    private void syncDependencies(){if(dependencyPanel!=null)dependencyPanel.bind(true);}
    private void closeDependencies(){if(dependencyPanel!=null)dependencyPanel.close();}
    static String linkedTaskLabel(JSONObject task,int row){
        String status=switch(task.optString("status")){
            case "blocked" -> switch(task.optString("reason")){
                case "dependency_unsatisfied" -> "Blocked · Required task incomplete";
                case "dependency_input_deleted" -> "Blocked · Required input deleted";
                case "reconciliation_required" -> "Blocked · Independent review needed";
                case "durability_uncertain" -> "Blocked · Save unconfirmed · Review needed";
                default -> "Blocked";
            };
            case "queued","running","paused","completed","cancelled","failed","succeeded","canceled" -> human(task.optString("status"));
            default -> "Status unknown";
        };
        String title=task.opt("objective") instanceof String s&&!s.isBlank()?s:"Objective unavailable";
        if(title.length()>96)title=title.substring(0,Character.isHighSurrogate(title.charAt(95))?95:96)+"…";
        return status+" · Task "+(row+1)+" · "+title;
    }
    /** One read-only neighbourhood. Re-root in place; never stack dialogs,
     * follow retained inputs, or expose an unresolved identifier. */
    private final class DependencyPanel {
        final LinearLayout content=form();
        final ScrollView scroll=new ScrollView(ControlCognitionActivity.this);
        final AlertDialog dialog;
        String selected;
        int offset,generation;
        long createdAt,revision=-1;
        DependencyPanel(String id){
            selected=id;scroll.addView(content);
            dialog=new AlertDialog.Builder(ControlCognitionActivity.this).setTitle("Work dependencies")
                .setView(scroll).setPositiveButton("Close",null).create();
            dialog.setOnDismissListener(d->{if(dependencyPanel==this)dependencyPanel=null;});
        }
        void close(){
            if(dependencyPanel==this)dependencyPanel=null;
            content.removeAllViews();dialog.dismiss();
        }
        void follow(String id,int start,int ticket){
            if(dependencyPanel!=this||generation!=ticket||!dialog.isShowing())return;
            selected=id;offset=start;bind(false);scroll.scrollTo(0,0);
        }
        void bind(boolean refreshed){
            WorkRows snapshot=workRows;
            WorkLinks.Node node=snapshot==null?null:snapshot.links.resolved(selected);
            JSONArray tasks=state.optJSONArray("tasks");
            JSONObject task=tasks==null||node==null?null:tasks.optJSONObject(node.row);
            if(!alive||!started||!"Work".equals(tab)||task==null||!selected.equals(task.opt("id"))){close();return;}
            // An ID can be reused after deletion. Do not silently switch to a different
            // task, or assume continuity when the new snapshot lacks its creation receipt.
            long stamp=receipt(task,"createdAt"),loaded=receipt(state.optJSONObject("work"),"revision");
            if(refreshed&&(stamp<=0||stamp!=createdAt||loaded<revision)){close();return;}
            createdAt=stamp;revision=loaded;
            int ticket=++generation;
            content.removeAllViews();
            content.addView(text(revision<0?"Read-only · Loaded snapshot":"Read-only · Work snapshot "+revision,12,DesignSystem.MUTED,false));
            gap(content,8);content.addView(text(linkedTaskLabel(task,node.row),16,DesignSystem.TEXT,true));
            if(snapshot.links.limited){
                gap(content,8);content.addView(text("Partial view. Showing the newest declared connections.",13,DesignSystem.WARNING,false));
            }
            if(offset>=node.size())offset=0;
            int end=Math.min(node.size(),offset+WorkLinks.PAGE);
            gap(content,8);content.addView(text("Direct connections "+(offset+1)+"–"+end+" of "+node.size(),13,DesignSystem.MUTED,false));
            for(int i=offset;i<end;i++){
                boolean input=i<node.inputs.size();
                WorkLinks.Node other=node.at(i);
                JSONObject linked=other.row<0?null:tasks.optJSONObject(other.row);
                String role=input?"Depends on":"Required by";
                gap(content,8);
                if(linked==null||!(linked.opt("id") instanceof String id)){
                    content.addView(text(role+" · Task unavailable",14,DesignSystem.MUTED,false));continue;
                }
                if(input&&"blocked".equals(task.optString("status"))&&"dependency_unsatisfied".equals(task.optString("reason"))
                        &&id.equals(task.opt("blockedBy")))role="Blocked by";
                content.addView(button(role+" · "+linkedTaskLabel(linked,other.row),()->follow(id,0,ticket)));
            }
            if(offset>0){gap(content,8);content.addView(button("Previous connections",()->follow(selected,offset-WorkLinks.PAGE,ticket)));}
            if(end<node.size()){gap(content,8);content.addView(button("More connections",()->follow(selected,end,ticket)));}
        }
    }
    private void renderMemory(){
        body.addView(text("Memory with its sources",20,DesignSystem.TEXT,true));gap(body,8);body.addView(text("Useful knowledge, observations and decisions retain their provenance. Conversation deletion removes memory that depends exclusively on that conversation.",14,DesignSystem.MUTED,false));gap(body,14);
        body.addView(button(MemoryPage.label(memoryProject),this::chooseMemoryProject));gap(body,12);
        LinearLayout search=DesignSystem.horizontal(this);memoryQuery=editor("Search remembered knowledge",false);memoryQuery.setText(memoryInput.draft());search.addView(memoryQuery,new LinearLayout.LayoutParams(0,-2,1));search.addView(button("Search",()->searchMemory(true)));body.addView(search);gap(body,14);
        body.addView(button("Search original project files & documents",this::workspaceSourceSearch));gap(body,14);
        memoryResults=DesignSystem.vertical(this);
        body.addView(memoryResults);
        renderMemoryRows();
    }

    private boolean workspaceSearchActive(){return alive&&started&&"Memory".equals(tab);}
    private void workspaceSourceSearch(){
        if(!workspaceSearchActive())return;
        java.util.List<String> workProjects=workProjects(state,currentConversationProject());
        perform(()->{try{return new JSONObject().put("assistantProjects",runtime.assistantWorkspaceSourceProjects());}
            catch(Exception unavailable){return new JSONObject().put("assistantProjects",new JSONArray()).put("assistantProjectsUnavailable",true);}},inventory->{try{
            if(!workspaceSearchActive())return;
            java.util.LinkedHashSet<String> projects=new java.util.LinkedHashSet<>(workProjects);
            if(inventory.optBoolean("assistantProjectsUnavailable"))showNotice("Chat source project inventory is unavailable; existing Work project choices remain.");
            JSONArray stored=inventory.getJSONArray("assistantProjects");
            for(int i=0;i<stored.length();i++){String name=stored.getString(i);if(exactWorkProject(name))projects.add(name);}
            String[] choices=projects.toArray(String[]::new);
            track(new AlertDialog.Builder(this).setTitle("Search which project?").setItems(choices,(d,i)->workspaceSourceSearchQuery(choices[i]))
                .setNegativeButton("Cancel",null).create());
        }catch(Exception changed){showNotice("The retained project list could not be established.");}});
    }
    private void workspaceSourceSearchQuery(String project){
        if(!workspaceSearchActive())return;EditText input=editor("Literal text, phrase or code",false);
        track(new AlertDialog.Builder(this).setTitle("Search retained sources · "+project)
            .setMessage("Search this project's Work originals and Chat-retained text/document projections. Case-sensitive; includes punctuation. No other project, conversation or unimported file is opened.")
            .setView(input).setNegativeButton("Cancel",null).setPositiveButton("Search",(d,w)->{
                String literal=input.getText().toString();
                if(literal.isEmpty()||literal.length()>4096){showNotice("Enter a nonempty literal of at most 4096 UTF-16 units.");return;}
                workspaceSourceSearchPage(project,literal,null);
            }).create());
    }
    private void workspaceSourceSearchPage(String project,String literal,JSONObject cursor){
        if(!workspaceSearchActive())return;
        perform(()->runtime.searchWorkspaceSources(project,literal,cursor),result->{
            if(!workspaceSearchActive())return;
            try{
                if(!"asterion.control.workspace-original-search/1".equals(result.opt("schema"))||!project.equals(result.opt("project"))||
                    !ControlReviewedEvidence.sha(literal).equals(result.opt("querySha256"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
                    throw new SecurityException("Exact search source scope changed");
                JSONArray hits=result.getJSONArray("hits");
                String sourceStore=result.getString("sourceStore");
                if(!"work".equals(sourceStore)&&!"assistant".equals(sourceStore))throw new SecurityException("Selected source store changed");
                String storeLabel="work".equals(sourceStore)?"Work originals":"Chat-retained text & document projections";
                LinearLayout content=form();
                boolean complete=result.getBoolean("complete");
                content.addView(text(storeLabel+" · "+result.getInt("sourceCount")+" sources · "+hits.length()+" matches on this page"+(complete?" · search exhausted":" · more source text or storage remains"),13,DesignSystem.MUTED,false));
                if(hits.length()==0)content.addView(text(complete?"No further exact matches.":"No exact match in this scan page. Continue searching the remaining sources.",14,DesignSystem.TEXT,false));
                for(int i=0;i<hits.length();i++){
                    JSONObject h=hits.getJSONObject(i);
                    int left=h.getInt("excerptStartUtf16"),right=h.getInt("excerptEndUtf16"),start=h.getInt("matchStartUtf16"),end=h.getInt("matchEndUtf16");
                    String excerpt=h.getString("exactExcerpt");
                    if(!sourceStore.equals(h.opt("sourceStore"))||left<0||right>h.getInt("sourceLengthUtf16")||start<left||end>right||right-left!=excerpt.length()||
                        !literal.equals(excerpt.substring(start-left,end-left))||!h.getString("sourceSha256").matches("[0-9a-f]{64}"))
                        throw new SecurityException("Exact source occurrence could not be established");
                    gap(content,12);
                    LinearLayout hitCard=DesignSystem.card(this);
                    hitCard.addView(text(h.getString("name"),16,DesignSystem.TEXT,true));
                    gap(hitCard,4);hitCard.addView(text("Exact text offset "+start+" · "+storeLabel,12,DesignSystem.MUTED,false));
                    gap(hitCard,8);TextView copy=text(excerpt,14,DesignSystem.TEXT,false);copy.setTextIsSelectable(true);hitCard.addView(copy);
                    gap(hitCard,8);hitCard.addView(button("Ask about retained source",()->askWorkspaceSearchSource(project,literal,h)));
                    hitCard.addView(button("Source details",()->workspaceSearchSourceDetails(h)));
                    content.addView(hitCard);
                }
                ScrollView scroll=new ScrollView(this);scroll.addView(content);
                AlertDialog.Builder dialog=new AlertDialog.Builder(this).setTitle("Retained source matches · "+project).setView(scroll).setNegativeButton("Close",null);
                if(!complete){JSONObject next=result.getJSONObject("cursor");dialog.setPositiveButton("Continue search",(d,w)->workspaceSourceSearchPage(project,literal,next));}
                AlertDialog shown=dialog.create();track(shown);if(shown.getWindow()!=null)shown.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
            }catch(Exception changed){showNotice("Exact retained source search evidence changed. Start a new search.");}
        });
    }
    private void workspaceSearchSourceDetails(JSONObject hit){
        if(!workspaceSearchActive())return;
        TextView value=text("Source store: "+hit.optString("sourceStore")+"\nOriginal retained ID: "+hit.optString("sourceRoot")+
            "\nRevision: "+hit.optString("sourceRevision")+"\nSHA-256 of retained text: "+hit.optString("sourceSha256")+
            "\nMatch UTF-16 ["+hit.optInt("matchStartUtf16")+", "+hit.optInt("matchEndUtf16")+") · excerpt ["+
            hit.optInt("excerptStartUtf16")+", "+hit.optInt("excerptEndUtf16")+") of "+hit.optInt("sourceLengthUtf16"),13,DesignSystem.TEXT,false);
        value.setTextIsSelectable(true);value.setPadding(dp(16),dp(12),dp(16),dp(12));
        AlertDialog shown=new AlertDialog.Builder(this).setTitle("Exact retained source identity").setView(value).setPositiveButton("Done",null).create();
        track(shown);if(shown.getWindow()!=null)shown.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
    }
    private void askWorkspaceSearchSource(String project,String literal,JSONObject hit){
        if(!workspaceSearchActive())return;EditText input=editor("What do you want to understand?",true);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Ask about retained source")
            .setMessage(hit.optString("name")+"\nControl will reopen the full exact retained text, not the original PDF/Office binary if only a projection was imported. This local question is transient and does not create history or authorize actions.").setView(input)
            .setNegativeButton("Cancel",null).setPositiveButton("Ask locally",null).create();
        track(dialog);if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String question=input.getText().toString().strip();if(question.isEmpty()){input.setError("Enter a question.");return;}
            if(!workspaceSearchActive()){dialog.dismiss();return;}dialog.dismiss();runWorkspaceSearchQuestion(project,literal,hit,question);
        });
    }
    private void runWorkspaceSearchQuestion(String project,String literal,JSONObject hit,String question){
        if(!workspaceSearchActive())return;
        java.util.concurrent.atomic.AtomicBoolean retired=new java.util.concurrent.atomic.AtomicBoolean();
        AlertDialog progress=new AlertDialog.Builder(this).setTitle("Reading exact retained source")
            .setMessage("Using the same native intelligence locally.").setNegativeButton("Cancel",(d,w)->retired.set(true)).create();
        progress.setOnCancelListener(d->retired.set(true));track(progress);
        progress.setOnDismissListener(d->{retired.set(true);evidenceDialogs.remove(progress);});
        java.util.function.BooleanSupplier cancelled=()->retired.get()||!workspaceSearchActive()||Thread.currentThread().isInterrupted();
        try{reads.execute(()->{try{
            JSONObject response=runtime.askWorkspaceSearchSource(project,literal,hit,question,cancelled);
            ui.post(()->{boolean show=progress.isShowing()&&!retired.get()&&workspaceSearchActive();if(progress.isShowing())progress.dismiss();if(!show)return;try{
                if(!"asterion.control.workspace-search-source-answer/1".equals(response.opt("schema"))||!hit.optString("sourceRoot").equals(response.opt("sourceRoot"))||
                    !hit.optString("sourceStore").equals(response.opt("sourceStore"))||!hit.optString("sourceRevision").equals(response.opt("sourceRevision"))||
                    !hit.optString("sourceSha256").equals(response.opt("sourceSha256"))||!Boolean.FALSE.equals(response.opt("newRetentionAuthorized"))||
                    !Boolean.FALSE.equals(response.opt("externalEffectsAuthorized")))throw new SecurityException("Selected source answer changed");
                String actual=ControlCognitivePresentation.interaction(response.getJSONObject("nativeResult")).text();
                AlertDialog answer=new AlertDialog.Builder(this).setTitle(hit.optString("name"))
                    .setMessage(actual+"\n\nExact retained text SHA-256: "+hit.optString("sourceSha256")+"\nNo new history or external action.").setPositiveButton("Done",null).create();
                track(answer);if(answer.getWindow()!=null)answer.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
            }catch(Exception changed){showNotice("Exact source answer was not established.");}});
        }catch(Exception unavailable){ui.post(()->{boolean show=progress.isShowing()&&!retired.get()&&workspaceSearchActive();if(progress.isShowing())progress.dismiss();if(show)showNotice("The exact retained source or native answer is unavailable. Reopen this match to try again.");});}});}
        catch(java.util.concurrent.RejectedExecutionException unavailable){progress.dismiss();showNotice("The selected source question could not start.");}
    }

    // Invalidate all deleted row views and callbacks while keeping the live
    // search field, composing text, cursor and focus intact.
    private void renderMemoryRows(){renderMemoryRows(null,null);}
    private void refreshMemoryPage(JSONObject previous,boolean editing){
        // A work-only notification must not close a visible source page. Detach
        // old rows and resolve the selection against the new snapshot.
        if(memoryResults!=null&&memoryResults.getTag() instanceof MemoryLinks.Position selected)
            renderMemoryRows(previous,selected);
        else if(!editing)renderBody();
    }
    private void renderMemoryRows(JSONObject previous,MemoryLinks.Position selected){
        if(memoryResults==null)return;
        memoryPageEpoch++;
        memoryResults.setTag(null);
        memoryResults.removeAllViews();
        JSONArray snapshot=state.optJSONArray("memory"),observations=MemoryPage.observations(state);
        MemoryRead.Rows rows=memoryRead().rows(runtime!=null,memoryUnavailable,
            snapshot!=null&&snapshot.length()==0&&observations!=null?observations:snapshot,memoryMatches);
        LinearLayout placeholder=switch(rows){
            case LOADING -> card("Loading memory",null);
            case SEARCHING -> card("Searching memory",null);
            case UNAVAILABLE -> card("Memory unavailable","The current records could not be read.");
            case EMPTY -> card("No retained knowledge yet","Imported sources and independently useful learned knowledge appear here when the runtime retains them.");
            case OUT_OF_SCOPE -> card("No knowledge in this scope","Select another project or import a source for this project.");
            case NO_MATCH -> card("No matching knowledge","Try an exact project name, decision or source phrase.");
            case READY -> null;
        };
        if(placeholder!=null){card(memoryResults,placeholder);return;}
        MemoryPage page=new MemoryPage(snapshot,observations,memoryMatches,memoryProject,memoryVisible);
        JSONArray scoped=page.rows;
        int[] positions=page.positions;
        if(scoped.length()==0)card(memoryResults,card("No knowledge in this scope","Select another project or import a source for this project."));
        RelatedEntries related=new RelatedEntries(scoped,positions);
        for(int i=0;i<Math.min(scoped.length(),memoryVisible);i++){
            JSONObject memory=scoped.optJSONObject(i);if(memory==null)continue;
            MemoryHeading heading=MemoryHeading.from(memory);String title=heading.title(),entry=heading.entry(i);
            LinearLayout c=card(title,memoryPreview(memory));
            gap(c,8);c.addView(text(heading.project(),12,DesignSystem.MUTED,false));
            String status=memory.optString("epistemic",memory.optString("status",memory.optString("kind","")));if(!status.isBlank()){gap(c,10);c.addView(DesignSystem.pill(this,(memory.optBoolean("active",true)?"":"Historical · ")+human(status),DesignSystem.MUTED));}
            JSONArray conflicts=memory.optJSONArray("conflicts");if(conflicts!=null&&conflicts.length()>0){gap(c,10);c.addView(text("Conflicting evidence is retained for review",13,DesignSystem.WARNING,false));}
            gap(c,10);HorizontalScrollView scroll=new HorizontalScrollView(this);LinearLayout actions=DesignSystem.horizontal(this);addAction(actions,"Sources & details",()->memoryDetails(title,memory));
            related.attach(i,c,actions,entry);
            JSONObject invocation=ControlNativeCognition.qualifiedRetainedInvocation(memory);
            if(invocation!=null)addAction(actions,"Use mechanism",()->useMechanism(invocation));
            if(!memory.optString("id").isBlank())addAction(actions,"Forget",()->new AlertDialog.Builder(this).setTitle("Forget this knowledge?").setMessage(heading.forgetMessage())
                .setNegativeButton("Keep",null).setPositiveButton("Forget",(d,w)->perform(()->runtime.execute(new JSONObject().put("operation","memory.forget").put("id",memory.optString("id"))),result->{memoryMatches=null;toast("Knowledge forgotten");refresh();})).show());
            // TalkBack can traverse actions independently of their cards. Name
            // the current row without repeating its body or reading its sources.
            String target=entry+", "+MemoryHeading.brief(heading.project());
            for(int n=0;n<actions.getChildCount();n++){
                View action=actions.getChildAt(n);
                CharSequence label=action.getContentDescription();
                if(label!=null)action.setContentDescription(label+", "+target);
            }
            scroll.addView(actions);c.addView(scroll);card(memoryResults,c);
        }
        if(selected!=null&&selected.matches(previous,state,positions,related.links))
            related.open(selected.row(),selected.offset(),selected.reveal());
        bindMemoryPager(page);
    }
    /** Project only current, displayed memory rows. Exact source membership is a
     * relationship, not agreement, provenance expansion, or retention authority. */
    static final class MemoryLinks {
        static final int LIMIT=160,PATHS=16,REFERENCES=16,PAGE=8;
        private record Group(String project,String scope,String source){}
        // Only row numbers and a pending user reveal survive a passive redraw.
        // Never carry a source, ID, or label into the next snapshot.
        enum Reveal { NONE, SECTION, CARD }
        record Position(int row,int raw,int offset,Reveal reveal) {
            Position(int row,int raw,int offset){this(row,raw,offset,Reveal.NONE);}
            boolean matches(JSONObject before,JSONObject after,int[] positions,MemoryLinks fresh){
                if(row<0||row>=positions.length||raw<0||positions[row]!=raw||offset<0
                        ||offset%PAGE!=0||offset>=fresh.count(row)||before==null||after==null
                        ||memoryRevision(before)<0||memoryRevision(before)!=memoryRevision(after))return false;
                JSONArray old=before.optJSONArray("memory"),now=after.optJSONArray("memory");
                if(old==null||now==null)return false;
                JSONObject a=old.optJSONObject(raw),b=now.optJSONObject(raw);
                if(!current(a)||!current(b))return false;
                for(String field:new String[]{"id","fingerprint","project","scope"}){
                    String value=key(a.opt(field));
                    if(value==null||!value.equals(b.opt(field)))return false;
                }
                return true;
            }
        }
        private final java.util.BitSet[] peers;
        boolean limited;
        private static String key(Object value){
            return value instanceof String text&&text.length()<=256&&!text.isBlank()?text:null;
        }
        private static boolean disclosed(JSONObject value){
            return value!=null&&(!value.has("active")||Boolean.TRUE.equals(value.opt("active")))
                &&(!value.has("deletionPending")||Boolean.FALSE.equals(value.opt("deletionPending")))
                &&(!value.has("withheld")||Boolean.FALSE.equals(value.opt("withheld")))
                &&(!value.has("hidden")||Boolean.FALSE.equals(value.opt("hidden")))
                &&(!value.has("revoked")||Boolean.FALSE.equals(value.opt("revoked")))
                &&(!value.has("redacted")||Boolean.FALSE.equals(value.opt("redacted")))
                &&(!value.has("deleted")||Boolean.FALSE.equals(value.opt("deleted")));
        }
        private static boolean current(JSONObject row){
            return disclosed(row)&&Boolean.TRUE.equals(row.opt("active"))&&"memory".equals(row.opt("category"))
                &&!row.has("superseded_by")&&!row.has("inactive_reason");
        }
        private static boolean eligible(JSONObject source,String id,String project,String scope){
            if(!disclosed(source)||!id.equals(source.opt("id"))||!project.equals(source.opt("project"))
                    ||key(source.opt("content_identity"))==null)return false;
            if("knowledge".equals(source.opt("kind")))
                return Boolean.TRUE.equals(source.opt("independently_retained"))&&key(source.opt("retention_authority"))!=null;
            if(source.has("independently_retained")&&!Boolean.FALSE.equals(source.opt("independently_retained")))return false;
            if("conversation".equals(source.opt("kind"))){
                String conversation=key(source.opt("conversation_id"));
                return conversation!=null&&scope.equals("conversation:"+conversation);
            }
            if(source.has("conversation_id")&&!"".equals(source.opt("conversation_id")))return false;
            return "project".equals(source.opt("kind"))||"owner_decision".equals(source.opt("kind"))
                ||"task".equals(source.opt("kind"))||"device".equals(source.opt("kind"));
        }
        private java.util.Set<String> direct(JSONObject row){
            java.util.Set<String> result=new java.util.HashSet<>();
            JSONArray paths=row.optJSONArray("supports");
            if(paths==null)return result;
            if(paths.length()>PATHS)limited=true;
            int remaining=REFERENCES;
            for(int i=0;i<Math.min(paths.length(),PATHS);i++){
                JSONObject path=paths.optJSONObject(i);if(!disclosed(path))continue;
                JSONArray records=path.optJSONArray("record_ids"),sources=path.optJSONArray("source_ids");
                if(records==null||records.length()!=0||sources==null)continue; // No transitive proof inference.
                for(int j=0;j<sources.length();j++){
                    if(remaining--==0){limited=true;return result;}
                    String id=key(sources.opt(j));if(id!=null)result.add(id);
                }
            }
            return result;
        }
        MemoryLinks(JSONObject snapshot,JSONArray scoped,int visible,String project,boolean recall){
            int count=Math.max(0,Math.min(scoped.length(),visible));
            peers=new java.util.BitSet[Math.min(count,LIMIT)];
            JSONObject records=snapshot.optJSONObject("records"),sources=snapshot.optJSONObject("sources");
            if(count<2||records==null||sources==null||snapshot.has("error")||memoryRevision(snapshot)<0)return;
            limited=count>LIMIT;
            java.util.Map<Group,java.util.BitSet> groups=new java.util.HashMap<>();
            java.util.Map<String,Integer> seen=new java.util.HashMap<>();
            java.util.BitSet ambiguous=new java.util.BitSet();
            for(int i=0;i<peers.length;i++){
                JSONObject row=scoped.optJSONObject(i);if(!current(row))continue;
                String id=key(row.opt("id")),owner=key(row.opt("project")),scope=key(row.opt("scope"));
                if(id==null||owner==null||scope==null||!("*".equals(project)||project.equals(owner)||"General".equals(owner)))continue;
                Integer previous=seen.putIfAbsent(id,i);
                if(previous!=null){ambiguous.set(previous);continue;}
                JSONObject canonical=records.optJSONObject(id);
                String fingerprint=key(row.opt("fingerprint"));
                if(!current(canonical)||!id.equals(canonical.opt("id"))||!owner.equals(canonical.opt("project"))
                        ||!scope.equals(canonical.opt("scope"))||fingerprint==null||!fingerprint.equals(canonical.opt("fingerprint")))continue;
                java.util.Set<String> direct=direct(row);direct.retainAll(direct(canonical));
                for(String sid:direct){
                    JSONObject source=sources.optJSONObject(sid);if(!eligible(source,sid,owner,scope))continue;
                    if(recall){
                        JSONObject attached=row.optJSONObject("evidence");
                        JSONObject receipt=attached==null?null:attached.optJSONObject(sid);
                        if(!eligible(receipt,sid,owner,scope)||!source.opt("content_identity").equals(receipt.opt("content_identity"))
                                ||!java.util.Objects.equals(source.opt("kind"),receipt.opt("kind"))
                                ||!java.util.Objects.equals(source.opt("conversation_id"),receipt.opt("conversation_id"))
                                ||!java.util.Objects.equals(source.opt("independently_retained"),receipt.opt("independently_retained"))
                                ||!java.util.Objects.equals(source.opt("retention_authority"),receipt.opt("retention_authority")))continue;
                    }
                    groups.computeIfAbsent(new Group(owner,scope,sid),g->new java.util.BitSet()).set(i);
                }
            }
            // Discard all identifiers here. The view retains only bounded row positions.
            for(java.util.BitSet group:groups.values()){
                group.andNot(ambiguous);if(group.cardinality()<2)continue;
                for(int i=group.nextSetBit(0);i>=0;i=group.nextSetBit(i+1)){
                    if(peers[i]==null)peers[i]=new java.util.BitSet();
                    peers[i].or(group);peers[i].clear(i);
                }
            }
        }
        int size(){return peers.length;}
        int count(int row){return row<0||row>=peers.length||peers[row]==null?0:peers[row].cardinality();}
        int[] related(int row){return count(row)==0?new int[0]:peers[row].stream().toArray();}
    }
    private final class RelatedEntries {
        final MemoryLinks links;
        final LinearLayout owner=memoryResults;
        final long revision=memoryRevision(state);
        final String project=memoryProject,query=memoryInput.submitted();
        final LinearLayout[] cards;
        final String[] titles;
        int expanded=-1;
        LinearLayout panel;
        final int[] positions;
        RelatedEntries(JSONArray scoped,int[] positions){
            this.positions=positions;
            links=new MemoryLinks(state,scoped,memoryVisible,project,memoryMatches!=null);
            cards=new LinearLayout[links.size()];titles=new String[links.size()];
        }
        void attach(int index,LinearLayout card,LinearLayout actions,String entry){
            int count=links.count(index);if(count==0)return;
            cards[index]=card;
            titles[index]=entry;
            addAction(actions,"Shared source · "+count+(count==1?" entry":" entries"),()->open(index,-1));
        }
        boolean current(int index){
            return alive&&started&&"Memory".equals(tab)&&!memoryUnavailable&&!memorySearchPending
                &&memoryResults==owner&&cards[index]!=null&&cards[index].getParent()==owner
                &&project.equals(memoryProject)&&query.equals(memoryInput.submitted())&&revision==memoryRevision(state);
        }
        void open(int index,int offset){open(index,offset,offset==0?MemoryLinks.Reveal.CARD:MemoryLinks.Reveal.SECTION);}
        void open(int index,int offset,MemoryLinks.Reveal reveal){
            if(!current(index))return;
            owner.setTag(null);
            if(panel!=null){
                cards[expanded].removeView(panel);panel=null;
                if(expanded==index&&offset<0){expanded=-1;return;}
            }
            int[] neighbors=links.related(index);
            int start=Math.max(offset,0),end=Math.min(start+MemoryLinks.PAGE,neighbors.length);
            final LinearLayout section=DesignSystem.vertical(ControlCognitionActivity.this);
            if(memoryMatches==null&&query.isBlank())owner.setTag(new MemoryLinks.Position(index,positions[index],start,reveal));
            expanded=index;panel=section;gap(section,12);
            section.addView(text(titles[index],15,DesignSystem.TEXT,true));
            gap(section,6);section.addView(text("Displayed entries sharing a direct source in this project and scope. This does not imply agreement.",13,DesignSystem.MUTED,false));
            if(links.limited){gap(section,6);section.addView(text("Partial view. Some entries or evidence paths were not indexed.",13,DesignSystem.WARNING,false));}
            for(int i=start;i<end;i++){
                int next=neighbors[i];gap(section,8);
                section.addView(button(titles[next],()->{if(panel==section&&current(index))open(next,0);}));
            }
            if(start>0){gap(section,8);section.addView(button("Previous entries",()->{if(panel==section)open(index,start-MemoryLinks.PAGE);}));}
            if(end<neighbors.length){gap(section,8);section.addView(button("More entries",()->{if(panel==section)open(index,end);}));}
            // A plain post can run before a newly inserted section has a layout.
            if(reveal!=MemoryLinks.Reveal.NONE)section.addOnLayoutChangeListener(new View.OnLayoutChangeListener(){
                @Override public void onLayoutChange(View view,int l,int t,int r,int b,int oldL,int oldT,int oldR,int oldB){
                    if(r<=l||b<=t)return;
                    view.removeOnLayoutChangeListener(this);
                    section.post(()->{
                        if(panel!=section||!current(index))return;
                        if(owner.getTag() instanceof MemoryLinks.Position)
                            owner.setTag(new MemoryLinks.Position(index,positions[index],start));
                        LinearLayout target=reveal==MemoryLinks.Reveal.CARD?cards[index]:section;
                        target.requestRectangleOnScreen(new android.graphics.Rect(0,0,target.getWidth(),Math.min(target.getHeight(),dp(160))),false);
                        target.announceForAccessibility(titles[index]+", "+neighbors.length+(neighbors.length==1?" related entry":" related entries"));
                    });
                }
            });
            cards[index].addView(section);
        }
    }
    static String memoryPreview(JSONObject memory){return memoryPreview(memory,1000);}
    private static String memoryPreview(JSONObject memory,int limit){
        String content=memory.optString("text",memory.optString("content",""));
        // Cards and ordinary detail views must qualify the same typed result.
        // Do not infer generation from text that merely resembles JSON.
        boolean generated=Boolean.TRUE.equals(memory.opt("textGeneratedFromValue"));
        return memory.has("value")&&(generated||content.isBlank())?summary(memory.opt("value"),limit):memoryText(content,limit);
    }
    private static String memoryText(String content,int limit){
        if(content.length()>limit&&Character.isSurrogatePair(content.charAt(limit-1),content.charAt(limit)))limit--;
        return trim(content,limit);
    }
    // Recall covers both retained notes and observations. Browse precisely
    // those live categories too, without appending unrelated rows to a search.
    static final class MemoryPage {
        static final int VISIBLE=40,BATCH=100;
        final JSONArray rows=new JSONArray();
        final int[] positions;
        int total;
        static JSONArray observations(JSONObject snapshot){
            JSONObject world=snapshot.optJSONObject("world");
            return world==null?null:world.optJSONArray("records");
        }
        private static String owner(JSONObject row,String category){
            if(!MemoryLinks.disclosed(row)||!Boolean.TRUE.equals(row.opt("active"))||
                    row.has("superseded_by")||row.has("inactive_reason"))return null;
            Object kind=row.opt("category");
            if(category==null?!("memory".equals(kind)||"world".equals(kind)):!category.equals(kind))return null;
            return row.opt("project") instanceof String id&&!id.isBlank()&&!"*".equals(id)?id:null;
        }
        static String label(String id){return "*".equals(id)?"All projects":"Project · "+id;}
        static ArrayList<String> projects(JSONObject snapshot){
            java.util.TreeSet<String> names=new java.util.TreeSet<>();names.add("General");
            collect(names,snapshot.optJSONArray("memory"),"memory");
            collect(names,observations(snapshot),"world");
            ArrayList<String> choices=new ArrayList<>();choices.add("*");choices.addAll(names);return choices;
        }
        private static void collect(java.util.Set<String> names,JSONArray from,String category){
            if(from!=null)for(int i=0;i<from.length();i++){
                String name=owner(from.optJSONObject(i),category);if(name!=null)names.add(name);
            }
        }
        MemoryPage(JSONArray notes,JSONArray observed,JSONArray matches,String project,int visible){
            positions=new int[Math.max(0,Math.min(visible,MemoryLinks.LIMIT))];
            if(matches!=null)add(matches,null,project,visible);
            else{add(notes,"memory",project,visible);add(observed,"world",project,visible);}
        }
        private void add(JSONArray from,String category,String project,int visible){
            if(from==null)return;
            for(int i=0;i<from.length();i++){
                JSONObject row=from.optJSONObject(i);String id=owner(row,category);
                if(id==null||!("*".equals(project)||id.equals(project)||"General".equals(id)))continue;
                if(total++>=visible)continue; // Count the rest, but keep only the displayed rows.
                // Only note indices can be restored against the snapshot's memory array.
                if(rows.length()<positions.length)positions[rows.length()]="memory".equals(category)?i:-1;
                rows.put(row);
            }
        }
        int next(){return rows.length()+Math.min(VISIBLE,total-rows.length());}
    }
    private void resetMemoryPage(){
        memoryPageEpoch++;memoryVisible=MemoryPage.VISIBLE;memoryLimit=MemoryPage.BATCH;memoryMatches=null;
    }
    private void bindMemoryPager(MemoryPage page){
        // Keep only a ticket and sizes in the click listener, not old result rows.
        long ticket=memoryPageEpoch;
        if(page.total>memoryVisible){
            int next=page.next();
            memoryResults.addView(button("Show more knowledge ("+(page.total-memoryVisible)+")",()->advanceMemory(ticket,next,false)));
        }else if(memoryMatches!=null&&memoryMatches.length()==memoryLimit){
            int next=page.rows.length()+MemoryPage.VISIBLE;
            memoryResults.addView(button("Retrieve more matches",()->advanceMemory(ticket,next,true)));
        }
    }
    private void advanceMemory(long ticket,int next,boolean retrieve){
        if(ticket!=memoryPageEpoch||!alive||!started||!"Memory".equals(tab)||memoryResults==null
                ||memoryUnavailable||memorySearchPending||runtime==null)return;
        if(retrieve&&(memoryMatches==null||memoryMatches.length()!=memoryLimit))return;
        // The current results stay on screen during retrieval. Consume this
        // page exactly once, even if another tap was already queued.
        memoryPageEpoch++;memoryVisible=next;
        if(retrieve){memoryLimit+=MemoryPage.BATCH;searchMemory(false);}
        else renderBody();
    }
    private void chooseMemoryProject(){
        ArrayList<String> choices=MemoryPage.projects(state);
        String[] labels=new String[choices.size()];
        for(int i=0;i<labels.length;i++)labels[i]=MemoryPage.label(choices.get(i));
        track(new AlertDialog.Builder(this).setTitle("Memory scope").setItems(labels,(d,index)->{
            if(!alive||!started||!"Memory".equals(tab)||index<0||index>=choices.size())return;
            memoryProject=choices.get(index);resetMemoryPage();
            if(!memoryInput.submitted().isBlank())searchMemory(false);
            else{memorySearchPending=false;renderBody();}
        }).setNegativeButton("Cancel",null).create());
    }
    private void memoryDetails(String title,JSONObject memory){
        LinearLayout content=form();TextView value=text(memoryPreview(memory,12000),14,DesignSystem.TEXT,false);
        value.setTextIsSelectable(true);content.addView(value);
        gap(content,8);content.addView(text(MemoryHeading.from(memory).project(),12,DesignSystem.MUTED,false));
        gap(content,8);content.addView(text(human(memory.optString("epistemic","unknown"))+(memory.optBoolean("active",true)?"":" · historical"),12,DesignSystem.MUTED,false));
        JSONObject evidence=new JSONObject(),attached=memory.optJSONObject("evidence"),sources=state.optJSONObject("sources");
        try{
            if(attached!=null)for(java.util.Iterator<String> it=attached.keys();it.hasNext();){String key=it.next();evidence.put(key,attached.opt(key));}
            JSONArray supports=memory.optJSONArray("supports");if(supports!=null&&sources!=null)for(int i=0;i<supports.length();i++){
                JSONObject support=supports.optJSONObject(i);JSONArray ids=support==null?null:support.optJSONArray("source_ids");if(ids==null)continue;for(int j=0;j<ids.length();j++){String id=ids.optString(j);if(sources.has(id))evidence.put(id,sources.opt(id));}
            }
        }catch(org.json.JSONException impossible){throw new IllegalStateException(impossible);}
        if(evidence.length()>0){
            gap(content,12);content.addView(text("Original evidence",16,DesignSystem.TEXT,true));java.util.Iterator<String> keys=evidence.keys();
            while(keys.hasNext()){
                String key=keys.next();JSONObject source=evidence.optJSONObject(key);if(source==null)continue;gap(content,12);content.addView(text(source.optString("title",key),14,DesignSystem.TEXT,true));
                String uri=source.optString("uri"),revision=source.optString("revision",source.optString("sha256"));if(!uri.isBlank())content.addView(text(uri,12,DesignSystem.MUTED,false));if(!revision.isBlank())content.addView(text("Revision: "+revision,12,DesignSystem.MUTED,false));
                String retention=source.optString("retention_authority",source.optString("kind"));if(!retention.isBlank())content.addView(text("Retention: "+human(retention),12,DesignSystem.MUTED,false));
                String sourceText=memoryEvidenceText(key,memory,source,attached==null?null:attached.optJSONObject(key),
                    sources==null?null:sources.optJSONObject(key));
                if(!sourceText.isBlank()){TextView excerpt=text(sourceText,14,DesignSystem.TEXT,false);excerpt.setTextIsSelectable(true);content.addView(excerpt);}
                if(sources!=null&&sources.has(key)){
                    gap(content,8);content.addView(button("Delete source & dependent knowledge",()->new AlertDialog.Builder(this).setTitle("Delete this source?").setMessage("The original private source and representations supported exclusively by it will be removed. Independently supported knowledge remains.")
                        .setNegativeButton("Keep",null).setPositiveButton("Delete source",(d,w)->perform(
                            ()->runtime.execute(new JSONObject().put("operation","source.delete").put("id",key)),receipt->{
                                String result=ControlCognitivePresentation.sourceDeletionMessage(key,receipt);
                                if(result!=null){
                                    for(AlertDialog dialog:new ArrayList<>(evidenceDialogs.keySet()))dialog.dismiss();
                                    memoryMatches=null;
                                }
                                toast(result==null?"Source deletion wasn’t confirmed.":result);
                                refresh();
                            })).show()));
                }
            }
        }
        gap(content,12);content.addView(button("Exact provenance evidence",()->showEvidence(title,memory)));ScrollView scroll=new ScrollView(this);scroll.addView(content);track(new AlertDialog.Builder(this).setTitle(title).setView(scroll).setPositiveButton("Close",null).create());
    }
    // Store-generated subjects are identity keys, not names. Keep the actual
    // subject and coordinates intact in the explicit provenance receipt.
    record MemoryHeading(String title,String project){
        private static final java.util.regex.Pattern NOTE=java.util.regex.Pattern.compile("note:[a-f0-9]{64}");
        // Use the already qualified title, even when an authored label
        // happens to begin with "note:" or "source:".
        private static String brief(String label){
            if(label.length()<=80)return label;
            return label.substring(0,Character.isHighSurrogate(label.charAt(79))?79:80)+"…";
        }
        String entry(int index){return "Entry "+(index+1)+" · "+brief(title);}
        String forgetMessage(){
            return project+"\n\nThis record and representations that depend exclusively on it will be removed. Separately governed original sources remain available.";
        }
        private static String field(JSONObject row,String key){return row.opt(key) instanceof String value?value:"";}
        static MemoryHeading from(JSONObject row){
            String project=field(row,"project");
            String label=project.isBlank()||"*".equals(project)?"Project unavailable":"Project · "+project;
            String title=field(row,"title");
            if(!title.isBlank())return new MemoryHeading(title,label);
            String subject=field(row,"subject"),predicate=field(row,"predicate");
            JSONObject span=row.optJSONObject("sourceSpan");
            boolean passage=span!=null&&subject.equals("source:"+span.opt("source_id")+":"+span.opt("start")+":"+span.opt("end"));
            if(passage)title="Cited passage";
            else if(!subject.isBlank()&&!NOTE.matcher(subject).matches())title=subject;
            else if(subject.isBlank()&&!field(row,"key").isBlank())title=field(row,"key");
            else title="world".equals(row.opt("category"))?"World knowledge":"Retained note";
            if(!predicate.isBlank()&&!"content".equals(predicate))title+=" · "+human(predicate);
            return new MemoryHeading(title,label);
        }
    }
    // The full snapshot supplies current metadata and source controls, not a
    // replacement for the narrower passage(s) selected through a support path.
    private static String memoryEvidenceText(String key,JSONObject memory,JSONObject source,JSONObject receipt,JSONObject current){
        JSONObject direct=memory.optJSONObject("sourceSpan");
        boolean cited=receipt!=null&&(receipt.has("text_is_passage")||
            (receipt.has("original_length")&&receipt.has("content_identity")&&receipt.has("sourceSpan")));
        if(!cited&&(direct==null||!key.equals(direct.opt("source_id")))){
            // A linked record may carry generated display text. A source
            // document, including owner-authored JSON, is never such a result.
            if(current==null&&source.has("category")&&Boolean.TRUE.equals(source.opt("textGeneratedFromValue")))
                return memoryPreview(source,8000);
            return memoryText(source.optString("text"),8000);
        }
        final String unavailable="Cited passage unavailable in this snapshot.";
        if(!MemoryLinks.disclosed(current)||!key.equals(current.opt("id"))
                ||!(current.opt("sha256") instanceof String digest)||digest.isBlank()
                ||!(current.opt("text") instanceof String original))return unavailable;
        if(cited&&(!MemoryLinks.disclosed(receipt)||!Boolean.TRUE.equals(receipt.opt("text_is_passage"))
                ||!key.equals(receipt.opt("id"))||!digest.equals(receipt.opt("sha256"))
                ||!(current.opt("content_identity") instanceof String identity)||identity.isBlank()
                ||!identity.equals(receipt.opt("content_identity"))
                ||evidenceOffset(receipt.opt("original_length"))!=original.length()))return unavailable;
        JSONArray parts=cited?receipt.optJSONArray("passages"):null;
        if(cited&&receipt.has("passages")&&(parts==null||parts.length()<2))return unavailable;
        StringBuilder out=new StringBuilder();
        int count=parts==null?1:parts.length();
        for(int i=0;i<count;i++){
            JSONObject part=parts==null?(cited?receipt:memory):parts.optJSONObject(i);
            JSONObject span=part==null?null:part.optJSONObject("sourceSpan");
            if(span==null||!key.equals(span.opt("source_id"))||!"UTF-16".equals(span.opt("offset_unit"))
                    ||!digest.equals(span.opt("source_sha256"))||!(part.opt("text") instanceof String text))return unavailable;
            int start=evidenceOffset(span.opt("start")),end=evidenceOffset(span.opt("end"));
            if(start<0||end<=start||end>original.length()||end-start!=text.length()
                    ||Character.isLowSurrogate(original.charAt(start))||Character.isHighSurrogate(original.charAt(end-1)))return unavailable;
            String heading=count==1?"Cited passage\n":(i==0?"":"\n\n")+"Passage "+(i+1)+" of "+count+"\n";
            int shown=Math.min(text.length(),8000-out.length()-heading.length());
            if(shown>0&&Character.isHighSurrogate(original.charAt(start+shown-1)))shown--;
            if(shown>0){
                if(!original.regionMatches(start,text,0,shown))return unavailable;
                out.append(heading).append(original,start,start+shown);
            }
            if(shown<text.length())return out+"\n… See exact provenance evidence for the remaining passages.";
        }
        return out.toString();
    }
    private static int evidenceOffset(Object raw){
        if(raw instanceof Integer n)return n;
        return raw instanceof Long n&&n>=0&&n<=Integer.MAX_VALUE?n.intValue():-1;
    }
    private void searchMemory(boolean submitDraft){
        if(!alive||runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        if(submitDraft){
            if(memoryQuery==null)return;
            rememberMemoryDraft();
            memoryInput=memoryInput.submit();
            resetMemoryPage();
        }
        memorySearchPending=true;
        if(memoryQuery!=null)memoryQuery.clearFocus();
        if(memoryMatches==null)renderMemoryRows();
        refresh(true);
    }
    private static JSONArray memoryRows(JSONObject response){
        JSONObject result=response.optJSONObject("result");JSONArray rows=response.optJSONArray("memories");if(rows==null)rows=response.optJSONArray("records");if(rows==null)rows=response.optJSONArray("matches");
        if(rows==null&&result!=null){rows=result.optJSONArray("memories");if(rows==null)rows=result.optJSONArray("records");if(rows==null)rows=result.optJSONArray("matches");}if(rows==null&&response.opt("result") instanceof JSONArray)rows=response.optJSONArray("result");return rows;
    }
    private void syncPresenceSize(SharedPreferences prefs){
        if(presenceSize==null||sizeEdit.tracking())return;
        int progress=ElysiumPlacement.percent(presenceLayout.size(prefs::getFloat));
        if(presenceSize.getProgress()!=progress)presenceSize.setProgress(progress);
        describeSize(presenceSize,progress);
    }

    private static void describeSize(SeekBar bar,int percent){
        if(android.os.Build.VERSION.SDK_INT>=30)bar.setStateDescription(percent+"%");
        else bar.setContentDescription("Elysium presence size, "+percent+"%");
    }

    private boolean sizeControlActive(SeekBar bar){
        return sizeEdit.tracking()||bar.hasFocus()||bar.isAccessibilityFocused();
    }

    private void finishSizeEdit(SeekBar bar){
        if(!deferredPresence)return;
        ui.post(()->{
            if(alive&&started&&deferredPresence&&presenceSize==bar&&!sizeControlActive(bar))renderBody();
        });
    }

    private SeekBar presenceSizeControl(SharedPreferences prefs){
        SeekBar scale=new SeekBar(this){
            @Override public void sendAccessibilityEvent(int type){
                super.sendAccessibilityEvent(type);
                if(type==android.view.accessibility.AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED)
                    finishSizeEdit(this);
            }
        };
        presenceSize=scale;sizeEdit=new ElysiumPlacement.SizeEdit();
        scale.setMin(ElysiumPlacement.MIN_PERCENT);scale.setMax(ElysiumPlacement.MAX_PERCENT);
        scale.setKeyProgressIncrement(1);
        scale.setContentDescription("Elysium presence size");
        syncPresenceSize(prefs);
        scale.setOnFocusChangeListener((bar,focused)->{if(!focused)finishSizeEdit(scale);});
        scale.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            @Override public void onStartTrackingTouch(SeekBar bar){
                if(bar==presenceSize)sizeEdit.start(presenceLayout.size(prefs::getFloat));
            }
            @Override public void onProgressChanged(SeekBar bar,int progress,boolean user){
                if(bar!=presenceSize)return;
                describeSize(bar,progress);
                if(!user)return;
                float requested=ElysiumPlacement.scaleAt(progress);
                if(requested==presenceLayout.size(prefs::getFloat))return;
                prefs.edit().putFloat(presenceLayout.scale,requested).apply();
                if(sizeEdit.written(requested))reportPresence("scale");
            }
            @Override public void onStopTrackingTouch(SeekBar bar){
                if(bar!=presenceSize)return;
                if(sizeEdit.stop(presenceLayout.size(prefs::getFloat)))reportPresence("scale");
                syncPresenceSize(prefs);
                finishSizeEdit(bar);
            }
        });
        return scale;
    }

    private void syncCharacterHero(){
        if(characterHero==null)return;
        ElysiumCharacter.Selected selected=characters.selected();
        boolean visible=selected!=null&&characters.image()!=null;
        characterHero.setImageBitmap(visible?characters.image():null);
        String focus=characters.companion()==null?"":characters.editingB()?"View B, ":"View A, ";
        characterHero.setContentDescription(visible?presence.getContentDescription()+" Character: "+focus
            +selected.displayName()+", "+characterViewLabel(selected)+".":null);
        characterHero.setVisibility(visible?View.VISIBLE:View.GONE);
        presence.setVisibility(visible?View.GONE:View.VISIBLE);
    }
    private void characterChanged(){
        if(!alive||!started)return;
        if(characters.selected()==null&&characterTransform!=null){
            AlertDialog retired=characterTransform;characterTransform=null;retired.dismiss();
        }
        syncCharacterHero();
        if(roomPanel!=null)roomPanel.refresh();
        bindCharacterPanel();
    }
    private boolean canChooseCharacterTransform(ElysiumCharacter.Selected expected){
        return alive&&started&&"Presence".equals(tab)&&!characters.busy()&&expected!=null
            &&expected==characters.selected()&&expected.mode()==ElysiumCharacter.MODEL
            &&(characterTransform==null||!characterTransform.isShowing());
    }
    private AlertDialog showCharacterTransform(String title,ScrollView content,String action,Runnable render){
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setView(content)
            .setNegativeButton("Cancel",null).setPositiveButton(action,(d,w)->{
                // A re-opened dialog can target the same selection. Only its
                // own visible confirmation may submit a new projection.
                if(!alive||!started||!"Presence".equals(tab)||characterTransform==null
                        ||characterTransform!=d||!characterTransform.isShowing())return;
                characterTransform=null;
                render.run();
            }).create();
        characterTransform=dialog;
        track(dialog);
        return dialog;
    }
    private void chooseCharacterSample(ElysiumCharacter.Selected expected){
        chooseCharacterSample(expected,false);
    }
    private void chooseCharacterSample(ElysiumCharacter.Selected expected,boolean exact){
        if(!canChooseCharacterTransform(expected))return;
        ElysiumCharacter.Timeline timeline=expected.timeline();
        java.util.ArrayList<ElysiumCharacter.Clip> choices=new java.util.ArrayList<>();
        for(ElysiumCharacter.Clip source:timeline.clips())if(!exact||source.keys()>0)choices.add(source);
        if(choices.isEmpty())return;
        LinearLayout form=form();
        TextView position=text("",16,DesignSystem.TEXT,true);
        TextView range=text("",14,DesignSystem.MUTED,false);
        SeekBar clip=new SeekBar(this),phase=new SeekBar(this);
        clip.setSaveEnabled(false);phase.setSaveEnabled(false);
        clip.setMax(choices.size()-1);clip.setKeyProgressIncrement(1);
        ElysiumCharacter.Clip current=timeline.selected();
        clip.setProgress(current==null?0:Math.max(0,choices.indexOf(current)));
        phase.setMax(exact?choices.get(clip.getProgress()).keys()-1:1000);
        if(exact)phase.setKeyProgressIncrement(1);
        phase.setProgress(exact?Math.max(0,timeline.key()):timeline.nearestPhase());
        if(choices.size()>1){
            form.addView(text("Source clip",14,DesignSystem.TEXT,true));
            form.addView(clip,lp(-1,48));
        }
        form.addView(position);form.addView(range);form.addView(phase,lp(-1,48));
        if(exact){
            // A touch slider has fewer physical positions than a dense source clock.
            form.addView(button("Previous key",()->phase.setProgress(Math.max(0,phase.getProgress()-1))));
            form.addView(button("Next key",()->phase.setProgress(Math.min(phase.getMax(),phase.getProgress()+1))));
        }
        form.addView(text(exact?"Choose a key by number. Its original timestamp is shown after rendering.":
                "This renders one frame from the file’s own timeline. It does not start playback.",13,DesignSystem.MUTED,false));
        Runnable describe=()->{
            ElysiumCharacter.Clip source=choices.get(clip.getProgress());
            String label=exact?source.keyLabel(phase.getProgress()):source.label(phase.getProgress());
            position.setText(label);range.setText(source.range());
            clip.setContentDescription("Source clip "+(source.index()+1)+", "+source.range());
            phase.setContentDescription((exact?"Source key: ":"Sample position: ")+label);
        };
        SeekBar.OnSeekBarChangeListener changed=new SeekBar.OnSeekBarChangeListener(){
            @Override public void onProgressChanged(SeekBar bar,int progress,boolean user){
                if(exact&&bar==clip){
                    phase.setProgress(0);
                    phase.setMax(choices.get(progress).keys()-1);
                    phase.setKeyProgressIncrement(1);
                }
                describe.run();
            }
            @Override public void onStartTrackingTouch(SeekBar bar){}
            @Override public void onStopTrackingTouch(SeekBar bar){}
        };
        clip.setOnSeekBarChangeListener(changed);phase.setOnSeekBarChangeListener(changed);describe.run();
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        showCharacterTransform(exact?"Select source key":"Sample authored motion",scroll,"Render frame",()->{
            int index=choices.get(clip.getProgress()).index();
            if(exact)characters.selectKey(expected,index,phase.getProgress());
            else characters.sample(expected,index,phase.getProgress());
        });
    }
    private void chooseCharacterAngle(ElysiumCharacter.Selected expected){
        chooseCharacterAngle(expected,false);
    }
    private void chooseCharacterAngle(ElysiumCharacter.Selected expected,boolean compare){
        if(!canChooseCharacterTransform(expected)||compare&&characters.companion()!=null)return;
        LinearLayout form=form();
        TextView position=text("",16,DesignSystem.TEXT,true);
        SeekBar angle=new SeekBar(this);
        angle.setSaveEnabled(false);angle.setMax(23);angle.setKeyProgressIncrement(1);
        int present=Math.floorMod(expected.turn(),24);
        int reset=compare&&present==0?3:0;
        angle.setProgress(compare?reset:present);
        form.addView(position);form.addView(angle,lp(-1,48));
        form.addView(button("Reset to "+reset*15+"°",()->angle.setProgress(reset)));
        form.addView(text(compare?"Keep the current pose at "+present*15+"° in A. Choose a second angle for B, then adjust either view independently.":
                "Go directly to another angle without changing the model’s pose.",13,DesignSystem.MUTED,false));
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        AlertDialog dialog=showCharacterTransform(compare?"Compare another angle":"Choose view angle",scroll,
            compare?"Add view B":"Render view",()->{
                if(compare)characters.compare(expected,angle.getProgress());
                else characters.viewAt(expected,angle.getProgress());
            });
        Runnable describe=()->{
            boolean same=compare&&angle.getProgress()==present;
            String label=(compare?"View B angle: ":"View angle: ")+angle.getProgress()*15+"°"
                +(same?". Same as A. Choose a different angle.":"");
            position.setText(label);angle.setContentDescription(label);
            if(compare)dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(!same);
        };
        angle.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            @Override public void onProgressChanged(SeekBar bar,int progress,boolean user){describe.run();}
            @Override public void onStartTrackingTouch(SeekBar bar){}
            @Override public void onStopTrackingTouch(SeekBar bar){}
        });
        describe.run();
    }
    private void bindCharacterAlternatives(LinearLayout panel,ElysiumCharacter.Selected selected){
        if(characters.busy()||selected==null||characters.selected()!=selected)return;
        boolean model=selected.mode()==ElysiumCharacter.MODEL;
        int other=model?ElysiumCharacter.PLATE:ElysiumCharacter.MODEL;
        if(!selected.has(other))return;
        if(!model&&characters.canResumePose()){
            gap(panel,8);panel.addView(button("Resume model pose",()->characters.resumePose(selected)));
        }
        gap(panel,8);panel.addView(button(model?"View canonical drawing":"View 3D model",()->characters.display(selected,other,0)));
    }
    private String characterViewLabel(ElysiumCharacter.Selected view){
        if(view.mode()==ElysiumCharacter.PLATE)return view.has(ElysiumCharacter.MODEL)
            ?"Canonical 2D drawing":"Canonical 2D view · 3D unavailable here";
        String kind="3D model · "+Math.floorMod(view.turn()*15,360)+"°";
        return view.timeline().selected()==null?kind:kind+" · "+view.timeline().label();
    }
    private void keepCharacterView(View action,ElysiumCharacter.Selected expected){
        if(!alive||!started||!"Presence".equals(tab)||!action.isShown()||characters.selected()!=expected
                ||characters.companion()==null||characters.busy())return;
        // The synchronous panel rebuild removes Keep. Hand off only the focus
        // that button held to the stable header showing the retained pose.
        boolean keyboard=action.hasFocus()&&!action.isInTouchMode();
        boolean reader=action.isAccessibilityFocused();
        characters.changeFocus(expected,true);
        if((!keyboard&&!reader)||characterHero==null||!characterHero.isShown()
                ||characters.companion()!=null||!expected.equals(characters.selected()))return;
        if(keyboard)characterHero.requestFocus();
        if(reader)characterHero.performAccessibilityAction(
            android.view.accessibility.AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS,null);
    }
    private void bindCharacterViews(LinearLayout panel,ElysiumCharacter.Selected selected){
        ElysiumCharacter.Selected other=characters.companion();
        boolean pair=other!=null;
        // Separate rows keep both cameras aligned even when a clock label or
        // an accessibility-sized action needs several lines on one side.
        LinearLayout headings=DesignSystem.horizontal(this);
        LinearLayout images=DesignSystem.horizontal(this);
        LinearLayout labels=DesignSystem.horizontal(this);
        for(int i=0;i<(pair?2:1);i++){
            boolean editing=!pair||characters.editingB()==(i==1);
            ElysiumCharacter.Selected view=editing?selected:other;
            String name=i==0?"A":"B";
            String label=characterViewLabel(view);
            if(pair){
                TextView heading=editing||characters.busy()?text((editing?"Editing ":"View ")+name,15,DesignSystem.TEXT,true)
                    :button("Edit "+name,()->characters.changeFocus(selected,false));
                headings.addView(heading,new LinearLayout.LayoutParams(0,-2,1));
            }
            ImageView image=new ImageView(this);
            image.setImageBitmap(editing?characters.image():characters.companionImage());
            image.setScaleType(ImageView.ScaleType.FIT_CENTER);
            image.setContentDescription((pair?"View "+name+", ":"")+view.displayName()+", "+label);
            image.setSaveEnabled(false);
            images.addView(image,new LinearLayout.LayoutParams(0,dp(pair?186:248),1));
            labels.addView(text(label,13,DesignSystem.MUTED,false),new LinearLayout.LayoutParams(0,-2,1));
        }
        gap(panel,8);
        if(pair)panel.addView(headings);
        panel.addView(images);panel.addView(labels);
        if(!characters.busy()){
            if(pair){
                gap(panel,8);
                panel.addView(actionButton("Keep "+(characters.editingB()?"B":"A")+" only",view->keepCharacterView(view,selected)));
            }else if(selected.mode()==ElysiumCharacter.MODEL){
                gap(panel,8);panel.addView(button("Compare another angle",()->chooseCharacterAngle(selected,true)));
            }
        }
    }
    private void bindCharacterPanel(){
        LinearLayout panel=characterPanel;
        if(panel==null)return;
        panel.removeAllViews();
        panel.addView(text("Character Knowledge",18,DesignSystem.TEXT,true));
        ElysiumCharacter.Selected selected=characters.selected();
        if(selected!=null){
            boolean model=selected.mode()==ElysiumCharacter.MODEL;
            gap(panel,8);panel.addView(text(selected.displayName(),16,DesignSystem.TEXT,true));
            ElysiumCharacter.Clip sampled=selected.timeline().selected();
            panel.addView(text("Revision "+selected.revision().substring(0,12),13,DesignSystem.MUTED,false));
            bindCharacterViews(panel,selected);
            if(!characters.busy()&&model){
                LinearLayout turns=DesignSystem.horizontal(this);
                turns.addView(button("Turn left",()->characters.display(selected,ElysiumCharacter.MODEL,-1)),new LinearLayout.LayoutParams(0,-2,1));
                turns.addView(button("Turn right",()->characters.display(selected,ElysiumCharacter.MODEL,1)),new LinearLayout.LayoutParams(0,-2,1));
                panel.addView(turns);
                gap(panel,8);panel.addView(button("Choose view angle",()->chooseCharacterAngle(selected)));
                gap(panel,8);
                if(selected.timeline().clips().isEmpty()){
                    panel.addView(text("No supported motion timeline in this model.",13,DesignSystem.MUTED,false));
                }else{
                    panel.addView(button("Sample authored motion",()->chooseCharacterSample(selected)));
                    if(selected.timeline().clips().stream().anyMatch(c->c.keys()>0)){
                        gap(panel,8);panel.addView(button("Select source key",()->chooseCharacterSample(selected,true)));
                    }
                    if(sampled!=null){
                        gap(panel,8);panel.addView(button("Return to base view",()->characters.sample(selected,-1,0)));
                    }
                }
            }
            bindCharacterAlternatives(panel,selected);
            if(characters.canFloat(selected)){
                gap(panel,8);panel.addView(button("Use this view over other apps",()->floatCharacter(selected,false)));
                gap(panel,8);panel.addView(button("Represent an active reviewed Work lane",()->chooseWorkerCharacter(selected)));
                if(selected.mode()==ElysiumCharacter.MODEL&&selected.timeline().selected()!=null){
                    gap(panel,8);panel.addView(button("Play this clip over other apps",()->floatCharacter(selected,true)));
                    gap(panel,8);panel.addView(button("Use this clip for contextual movement",()->chooseContextualClip(selected)));
                }
            }
        }
        gap(panel,10);
        if(characters.busy()){
            panel.addView(text("Rendering the selected document…",14,DesignSystem.MUTED,false));
            gap(panel,8);panel.addView(button("Cancel and clear",characters::clear));
        }else{
            panel.addView(text(selected==null?
                "Choose one local K01 .asterion document to display here. It clears when this workspace closes or moves into the background. Nexus selections can also be shown in the floating presence.":
                "Preview only unless you explicitly move a Nexus selection to the floating presence. No file code runs and no voice or sensor access is granted.",
                14,DesignSystem.MUTED,false));
            gap(panel,10);panel.addView(button(selected==null?"Choose Character file":"Choose another Character",characters::choose));
            if(characters.canChooseLibrary()){gap(panel,8);panel.addView(button("Choose Character in Nexus",characters::chooseLibrary));}
            if(selected!=null){gap(panel,8);panel.addView(button("Clear Character",characters::clear));}
        }
    }

    private void closeElysiumRoom(){ElysiumRoomPanel old=roomPanel;roomPanel=null;try{if(old!=null)old.close();}catch(RuntimeException|LinkageError unavailable){/* remaining foreground lifecycle must still retire */}}
    private boolean roomScope(){return alive&&started&&"Presence".equals(tab);}
    private void openElysiumRoom(){
        if(!roomScope())return;
        if(roomPanel==null)roomPanel=new ElysiumRoomPanel(this,this::roomScope,
            ()->getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).getBoolean("quiet",false),
            characters::roomResident,()->presenceFrame,station->{
                if(!roomScope())return;
                switch(station){case WORK->select("Work");case LAB->artifactLab();case KNOWLEDGE->select("Memory");}
            },resident->{
                if(!roomScope())return null;
                if(voiceTurn!=null)voiceTurn.close();
                // The resident is the room's existing shared presence view,
                // not an additional intelligence or Character voice grant.
                voiceTurn=new NativeVoiceTurnPanel(this,resident,characters::roomResident);
                return voiceTurn;
            },this::showNotice);
        roomPanel.open();
    }
    private void renderPresence(){
        characterPanel=DesignSystem.card(this);bindCharacterPanel();card(characterPanel);
        LinearLayout environments=card("Virtual environments","Create and arrange interactive spaces for the same Elysium identity. Laboratory, Work and Knowledge stations open their real native workspaces.");
        gap(environments,12);environments.addView(button("Open environments",this::openElysiumRoom));card(environments);
        SharedPreferences prefs=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);LinearLayout presenceCard=card("Elysium's presence","Quiet mode and placement apply to Elysium’s floating presence. The workspace shares the same cognitive state.");
        gap(presenceCard,14);presenceCard.addView(button(prefs.getBoolean("quiet",false)?"Leave quiet mode":"Quiet mode",()->{prefs.edit().putBoolean("quiet",!prefs.getBoolean("quiet",false)).apply();reportPresence("quiet");bindPresence();renderBody();}));
        boolean active=ElysiumOverlayService.isRunning();
        gap(presenceCard,8);presenceCard.addView(button(active?"Hide from screen":"Show over other apps",()->{if(ElysiumOverlayService.isRunning()){prefs.edit().putBoolean("visible",false).apply();reportPresence("hide");stopService(new Intent(this,ElysiumOverlayService.class));renderBody();}else showOverlay();}));
        if(active){
            if(ElysiumOverlayService.hasWorkerCharacter()){gap(presenceCard,8);presenceCard.addView(button("Dismiss Work manifestation",()->{ElysiumOverlayService.dismissWorkerCharacter();renderBody();}));}
            boolean passive=prefs.getBoolean("passive",false);
            gap(presenceCard,8);presenceCard.addView(button(passive?"Enable Elysium touch":"Make Elysium viewing only",()->{
                if(!ElysiumOverlayService.setPassive(!passive))
                    showNotice("Viewing-only mode requires Elysium’s visible notification and Android touch support.");
            }));
            if(passive){gap(presenceCard,8);presenceCard.addView(text("Elysium doesn't take taps. Use Enable touch in its notification or here to move it. Android and other apps may hide the overlay or reject obscured touches.",13,DesignSystem.MUTED,false));}
            String cue=ElysiumOverlayService.contextualMotionLabel();
            if(cue!=null){
                gap(presenceCard,8);presenceCard.addView(text("Contextual cue: "+cue,13,DesignSystem.TEAL,true));
                presenceCard.addView(button("Stop contextual movement",()->{ElysiumOverlayService.stopContextualMotion();renderBody();}));
            }
        }
        gap(presenceCard,10);presenceCard.addView(text("With Elysium touch enabled, drag to reposition. Pinch to change size. Long-press for quiet mode. Tap Elysium to continue the existing conversation; the notification and conversation’s Workspace control open Work. Dismissing Elysium leaves cognitive work intact.",13,DesignSystem.MUTED,false));
        gap(presenceCard,14);presenceCard.addView(text("Presence size",14,DesignSystem.TEXT,true));
        presenceCard.addView(presenceSizeControl(prefs),lp(-1,48));card(presenceCard);
        LinearLayout sensors=card("Sensors & voice","Elysium uses only access you have granted. Native conversation requires an independently accepted local speech model. Opening the panel does not start recording.");
        gap(sensors,12);sensors.addView(button("Native conversation",()->{
            if(voiceTurn!=null)voiceTurn.close();
            voiceTurn=new NativeVoiceTurnPanel(this,presence);
        }));
        gap(sensors,12);sensors.addView(button("Observe current screen",()->new AlertDialog.Builder(this).setTitle("Observe the current screen?").setMessage("This reads one sample from an already authorized sharing session and available accessibility controls. It does not start sharing or infer hidden text. For another app, use Observe in Elysium's visible notification while that app is open.")
            .setNegativeButton("Cancel",null).setPositiveButton("Observe",(d,w)->observeScreen()).show()));
        gap(sensors,12);sensors.addView(button("Observe a photo",()->{
            if(!alive||!started||!"Presence".equals(tab))return;
            try{startActivity(new Intent(this,AssistantActivity.class).putExtra(AssistantActivity.FROM_ELYSIUM_CAMERA,true));}
            catch(RuntimeException unavailable){showNotice("Open Control Chat to take a reviewed photo.");}
        }));
        gap(sensors,12);sensors.addView(button("Review Android sensor permissions",()->startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,Uri.parse("package:"+getPackageName())))));card(sensors);
        ElysiumInitiative.Proposal suggestion=initiative;
        if(suggestion!=null&&!prefs.getBoolean("quiet",false)&&!suggestion.digest().equals(initiativeReviewed(prefs).opt(suggestion.id()))){
            LinearLayout initiativeCard=card(suggestion.title(),suggestion.detail());
            gap(initiativeCard,12);initiativeCard.addView(button("Review",()->reviewInitiative(suggestion,prefs,true)));
            gap(initiativeCard,8);initiativeCard.addView(button("Dismiss",()->reviewInitiative(suggestion,prefs,false)));card(initiativeCard);
        }
        ElysiumContextReflection.Proposal reflection=contextReflection;
        if(reflection!=null&&suggestion==null&&!prefs.getBoolean("quiet",false)&&reflection.current(state)){
            boolean relevant="review-goal-connected-source-observations".equals(reflection.result().optString("kind"));
            LinearLayout shared=card(relevant?"A connection to your current objective":"Something worth checking",relevant?"Connected source observations may help with your current goal. Their original references are worth examining; no new conclusion is assumed.":"Two independently sourced observations in the same context differ. They may describe a change rather than a contradiction.");
            gap(shared,12);shared.addView(button("Review observations",()->reviewReflection(reflection,prefs,true)));
            gap(shared,8);shared.addView(button("Dismiss",()->reviewReflection(reflection,prefs,false)));card(shared);
        }
        NexusPreferenceClient.Offer nexusOffer=nexusPreferenceOffer;
        if(nexusOffer!=null&&!prefs.getBoolean("quiet",false)){
            boolean report="improvement".equals(nexusOffer.kind());
            LinearLayout optional=card(report?"Nexus improvement report":"An optional question from Nexus",report?"Nexus identified a repeated limitation. Inspect the actual source-bound findings without initiating a software change.":"Nexus has prepared a specific uncertainty based on existing evidence. You can inspect or skip it.");
            gap(optional,12);optional.addView(button(report?"Inspect report":"Review question",()->reviewNexusPreference(nexusOffer,true)));
            gap(optional,8);optional.addView(button(report?"Dismiss":"Skip",()->reviewNexusPreference(nexusOffer,false)));card(optional);
        }
        if(!nexusAnswerStatus.isBlank())card(card("Nexus answer receipt",nexusAnswerStatus));
        if(!nexusKnowledgeReceiptStatus.isBlank())card(card("Nexus Knowledge publication",nexusKnowledgeReceiptStatus));
        if(!nexusImprovementStatus.isBlank())card(card("Nexus investigation",nexusImprovementStatus));
        JSONObject affect=state.optJSONObject("affect");
        JSONObject personality=affect==null?null:affect.optJSONObject("personality");
        LinearLayout continuity=card("Continuity","Computational affect shapes expression. Task verification, permissions and factual evidence retain their separate authority.");
        if(affect!=null){gap(continuity,12);continuity.addView(button("View current state",()->showEvidence("Shared computational state",affect)));}if(personality!=null&&personality.length()>0){gap(continuity,8);continuity.addView(button("View developing personality",()->showResult("Developing personality",personality)));}card(continuity);
    }
    private void clearNexusOffer(NexusPreferenceClient.Offer offer){
        if(nexusPreferenceOffer==offer)nexusPreferenceOffer=null;
        nextNexusPreferenceCheck=0;
        if(alive&&started&&"Presence".equals(tab))renderBody();
    }
    private void dispositionNexus(NexusPreferenceClient.Offer offer,String disposition,boolean clear){
        try{reads.execute(()->{try{
            NexusPreferenceClient.acknowledge(this,offer,disposition,new android.os.CancellationSignal());
            if(clear)ui.post(()->clearNexusOffer(offer));
        }catch(Exception unavailable){ui.post(()->{if(alive&&started)showNotice("Nexus has not acknowledged the disposition yet.");});}});}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    private void reviewNexusPreference(NexusPreferenceClient.Offer offer,boolean review){
        if(!alive||!started||!"Presence".equals(tab)||nexusPreferenceOffer!=offer)return;
        try{reads.execute(()->{
            try{
                android.os.CancellationSignal stop=new android.os.CancellationSignal();
                if(!NexusPreferenceClient.currentOffer(this,offer,stop))throw new IllegalStateException("Offer changed");
                if(!review){NexusPreferenceClient.acknowledge(this,offer,"improvement".equals(offer.kind())?"dismissed":"skipped",stop);ui.post(()->clearNexusOffer(offer));return;}
                ui.post(()->{if(alive&&started&&"Presence".equals(tab)&&nexusPreferenceOffer==offer)showNexusQuestion(offer);});
            }catch(Exception stale){ui.post(()->{clearNexusOffer(offer);if(alive&&started)showNotice("The Nexus question is unavailable or has changed.");});}
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    private void showNexusQuestion(NexusPreferenceClient.Offer offer){
        if("improvement".equals(offer.kind())){
            AlertDialog report=new AlertDialog.Builder(this).setTitle("Nexus improvement report")
                .setMessage(offer.prompt())
                .setNegativeButton("Close",(d,w)->clearNexusOffer(offer))
                .setNeutralButton("Investigate source",(d,w)->chooseNexusImprovementSource(offer))
                .setPositiveButton("Inspect exact evidence",(d,w)->{showEvidence("Actual Nexus improvement report",offer.detail());clearNexusOffer(offer);}).create();
            report.setOnCancelListener(d->clearNexusOffer(offer));report.show();dispositionNexus(offer,"presented",false);return;
        }
        if("usage".equals(offer.kind())){
            String[] labels={"Personal enjoyment","Inspection","Translation","Reference","Work task","Other"};
            String[] purposes={"personal-appreciation","inspection","translation","reference","work-task","other"};
            AlertDialog usage=new AlertDialog.Builder(this).setTitle(offer.prompt())
                .setItems(labels,(d,i)->prepareNexusAnswer(offer,null,"return",purposes[i]))
                .setNegativeButton("Skip",(d,w)->dispositionNexus(offer,"skipped",true)).create();
            usage.setOnCancelListener(d->clearNexusOffer(offer));usage.show();dispositionNexus(offer,"presented",false);return;
        }
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(20),dp(10),dp(20),dp(10));
        form.addView(text(offer.prompt(),15,DesignSystem.TEXT,false));
        form.addView(text("Optional personal rating of this feature in the stated context, not a rating of the whole work. −100 dislike, 0 neutral, +100 appreciation.",13,DesignSystem.MUTED,false));
        if(offer.context().length()>0)form.addView(text("Context: "+offer.context(),13,DesignSystem.MUTED,false));
        EditText score=editor("Enter a signed score",false);score.setInputType(android.text.InputType.TYPE_CLASS_NUMBER|android.text.InputType.TYPE_NUMBER_FLAG_SIGNED);form.addView(score);
        AlertDialog answer=new AlertDialog.Builder(this).setTitle("Nexus: clarify a preference").setView(form)
            .setNegativeButton("Skip",(d,w)->dispositionNexus(offer,"skipped",true)).setPositiveButton("Review answer",null).create();
        answer.setOnShowListener(d->answer.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{int rating=Integer.parseInt(score.getText().toString().strip());if(rating< -100||rating>100)throw new NumberFormatException();answer.dismiss();prepareNexusAnswer(offer,rating,null,null);}
            catch(NumberFormatException invalid){score.setError("Enter an explicit score from −100 to +100");}
        }));
        answer.setOnCancelListener(d->clearNexusOffer(offer));answer.show();dispositionNexus(offer,"presented",false);
    }
    private void chooseNexusImprovementSource(NexusPreferenceClient.Offer report){
        perform(()->new JSONObject().put("choices",NexusImprovementInvestigation.choices(runtime)),response->{
            if(!alive||!started||nexusPreferenceOffer!=report)return;
            JSONArray rows=response.optJSONArray("choices");
            if(rows==null||rows.length()==0){showNotice("No retained owner-reviewed source project is available. The Nexus report grants no repository access.");clearNexusOffer(report);return;}
            String[] labels=new String[rows.length()];for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);labels[i]=row.optString("project")+" / "+row.optString("name")+" · "+row.optString("snapshotDigest").substring(0,12);}
            new AlertDialog.Builder(this).setTitle("Choose the actual Nexus source snapshot")
                .setItems(labels,(d,i)->{
                    JSONObject choice=rows.optJSONObject(i);if(choice==null)return;
                    new AlertDialog.Builder(this).setTitle("Authorize isolated investigation")
                        .setMessage(report.prompt()+"\n\nRetained project: "+choice.optString("project")+"\n"+choice.optString("name")+"\nExact snapshot: "+choice.optString("snapshotDigest")+"\n\nConfirm this source is relevant to the Nexus issue. Control may investigate and propose a separate candidate. If its independent test rejects the correction, Control may prepare a materially different isolated candidate against this same reviewed source. Repeated failures stop; each host test and source activation still requires separate review. The original, live app and publication rights remain unchanged.")
                        .setNegativeButton("Cancel",(dd,w)->clearNexusOffer(report)).setPositiveButton("Authorize investigation",(dd,w)->{
                            if(nexusPreferenceOffer!=report||!alive||!started)return;
                            perform(()->new JSONObject().put("job",NexusImprovementInvestigation.submit(this,runtime,report,choice,true)),accepted->{
                                nexusImprovementStatus="Actual Native Work queued. No improvement is claimed until a verified result is retained.";
                                clearNexusOffer(report);select("Work");refresh();
                            });
                        }).show();
                }).setNegativeButton("Cancel",(d,w)->clearNexusOffer(report)).show();
        });
    }
    private void prepareNexusAnswer(NexusPreferenceClient.Offer offer,Integer score,String action,String purpose){
        try{reads.execute(()->{try{
            NexusPreferenceClient.ReviewedAnswer answer=NexusPreferenceClient.prepareAnswer(this,offer,score,action,purpose);
            ui.post(()->{
                if(!alive||!started||!"Presence".equals(tab)||nexusPreferenceOffer!=offer)return;
                new AlertDialog.Builder(this).setTitle("Authorize Nexus answer once")
                    .setMessage(answer.label()+"\n\nThis writes only your explicit answer to the current Nexus Knowledge revision. No other action is authorized.")
                    .setNegativeButton("Cancel",(d,w)->clearNexusOffer(offer)).setPositiveButton("Authorize once",(d,w)->submitNexusAnswer(answer)).show();
            });
        }catch(Exception unavailable){ui.post(()->{clearNexusOffer(offer);if(alive&&started)showNotice("The exact preference question or signed capability changed. Nothing was submitted.");});}});}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    private void submitNexusAnswer(NexusPreferenceClient.ReviewedAnswer answer){
        if(!alive||!started||!"Presence".equals(tab)||nexusPreferenceOffer!=answer.offer())return;
        nexusPreferenceOffer=null;
        try{reads.execute(()->{try{
            JSONObject receipt=NexusPreferenceClient.submitReviewedAnswer(this,answer);
            nexusAnswerStatus=NexusPreferenceClient.completedAnswer(receipt,answer.requestId())?"Nexus confirmed your answer.":"The submitted answer has not been confirmed. Its exact receipt will be checked; it will not be replayed.";
        }catch(Exception unavailable){nexusAnswerStatus="Nexus did not confirm the answer. Its receipt will be checked if submission started.";}
            ui.post(()->clearNexusOffer(answer.offer()));});}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    private static JSONArray reflectionReviewed(SharedPreferences prefs){
        try{return new JSONArray(prefs.getString("reflection_reviewed","[]"));}catch(Exception malformed){return new JSONArray();}
    }
    private void reviewReflection(ElysiumContextReflection.Proposal p,SharedPreferences prefs,boolean open){
        if(!alive||!started||!"Presence".equals(tab)||p!=contextReflection||prefs.getBoolean("quiet",false))return;
        if(!p.current(state)){contextReflection=null;renderBody();refresh();return;}
        try{
            JSONArray old=reflectionReviewed(prefs),next=new JSONArray();
            for(int i=Math.max(0,old.length()-4094);i<old.length();i++)next.put(old.getString(i));
            next.put(p.pairPin());
            prefs.edit().putString("reflection_reviewed",next.toString()).apply();
            JSONObject proof=open?p.evidence(state):null;
            contextReflection=null;renderBody();
            if(proof!=null)showEvidence("Current source-grounded reflection",proof);
            refresh();
        }catch(Exception stale){showNotice("The retained observations are no longer available.");refresh();}
    }
    private static JSONObject initiativeReviewed(SharedPreferences prefs){
        try{return new JSONObject(prefs.getString("initiative_reviewed","{}"));}
        catch(Exception malformed){return new JSONObject();}
    }
    private void reviewInitiative(ElysiumInitiative.Proposal proposal,SharedPreferences prefs,boolean open){
        if(!alive||!started||!"Presence".equals(tab)||proposal!=initiative||prefs.getBoolean("quiet",false))return;
        if(!proposal.current(state)){initiative=null;renderBody();refresh();return;}
        try{
            JSONObject task=state.getJSONArray("tasks").getJSONObject(proposal.index());
            initiative=null;renderBody();
            if(open)showResult(proposal.title(),task.getJSONObject("result"),new WorkEvidence(proposal.index()).withInitiative(proposal),workResultPreview(task.optString("operation"),task,50000),dialog->{
                if(dialog.isShowing()&&proposal.current(state))recordPresentedInitiative(proposal,true);else dialog.dismiss();
            });
            else recordPresentedInitiative(proposal,false);
            refresh();
        }catch(Exception withdrawn){showNotice("The retained result is no longer available.");refresh();}
    }
    private void chooseWorkerCharacter(ElysiumCharacter.Selected selected){
        if(!alive||!started||!"Presence".equals(tab)||!characters.canFloat(selected))return;
        if(!ElysiumOverlayService.canReceiveCharacter()){showNotice("Show Elysium over other apps first.");return;}
        AssistantConversation owner=AssistantSession.INSTANCE.conversation;
        if(owner==null)return;
        List<ElysiumWorkerManifestation.Choice> choices=ElysiumWorkerManifestation.choices(state,owner.project,owner.id);
        if(choices.isEmpty()){showNotice("No currently active owner-reviewed parallel Work lane in this conversation or project.");refresh();return;}
        String[] names=choices.stream().map(ElysiumWorkerManifestation.Choice::title).toArray(String[]::new);
        new AlertDialog.Builder(this).setTitle("Select the active Work lane").setItems(names,(dialog,index)->{
            ElysiumWorkerManifestation.Pin pin=choices.get(index).pin();
            if(!alive||!started||!"Presence".equals(tab)||characters.selected()!=selected||!workerReviewScope(pin)||pin.index(state,true)<0){showNotice("The selected invocation is no longer active.");return;}
            new AlertDialog.Builder(this).setTitle("Show this exact Work manifestation?")
                .setMessage("Display "+selected.displayName()+" separately from Elysium's main presence, for this exact active invocation only. Tap to review its original Work status and results; long press to dismiss. It will close when the invocation settles, changes, or permission ends. This is the same Control intelligence, not a separate conversational agent. No voice, capture or new action permission is granted.")
                .setNegativeButton("Cancel",null).setPositiveButton("Show Work manifestation",(d,w)->{
                    if(!alive||!started||!"Presence".equals(tab)||characters.selected()!=selected||!workerReviewScope(pin)||pin.index(state,true)<0)return;
                    if(!ElysiumOverlayService.moveWorkerCharacter(characters,selected,pin))showNotice("The Work invocation or Character display is unavailable.");
                    else showNotice("Checking this exact Work invocation and signed Character access.");
                }).show();
        }).setNegativeButton("Cancel",null).show();
    }
    private void chooseContextualClip(ElysiumCharacter.Selected selected){
        if(!alive||!started||!"Presence".equals(tab)||!characters.canFloat(selected))return;
        ElysiumFloatingCharacter.Cue[] cues=ElysiumFloatingCharacter.Cue.values();
        String[] labels=java.util.Arrays.stream(cues).map(value->value.label).toArray(String[]::new);
        new AlertDialog.Builder(this).setTitle("Play the authored clip when…")
            .setItems(labels,(d,which)->floatCharacter(selected,false,cues[which])).setNegativeButton("Cancel",null).show();
    }
    private void floatCharacter(ElysiumCharacter.Selected selected,boolean play){floatCharacter(selected,play,null);}
    private void floatCharacter(ElysiumCharacter.Selected selected,boolean play,ElysiumFloatingCharacter.Cue cue){
        if(!alive||!started||!"Presence".equals(tab)||!characters.canFloat(selected))return;
        if((play||cue!=null)&&getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).getBoolean("quiet",false)){
            showNotice("Leave quiet mode before playing a Character clip.");return;
        }
        if(!ElysiumOverlayService.canReceiveCharacter()){
            showNotice("Turn on Show over other apps first, then choose the Nexus Character.");
            return;
        }
        new AlertDialog.Builder(this).setTitle("Move this Character view to Elysium?")
            .setMessage((cue!=null?"Play this exact authored clip once on each new transition: "+cue.label+". No playback on the initial observation, no looping, and no interruption of speech. Quiet or viewing-only mode ends contextual motion. ":play?"Play the selected authored clip once, from its start. ":"")+"Show this exact Nexus view over other apps while its read permission is valid. Locking the phone, hiding Elysium or ending access clears it. No microphone or screen recording starts.")
            .setNegativeButton("Cancel",null).setPositiveButton("Use over other apps",(d,w)->{
                if(!alive||!started||!"Presence".equals(tab)||characters.selected()!=selected)return;
                if(!ElysiumOverlayService.moveCharacter(characters,selected,play,cue))
                    showNotice("The floating presence or Character permission is no longer available.");
                else{showNotice("Elysium is checking the selected view with Nexus.");if(cue!=null)renderBody();}
            }).show();
    }
    private void observeScreen(){
        if(!alive||!started)return;
        if(runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        observation.request(reads,ui::post,
            ()->runtime.execute(new JSONObject().put("operation","perception.screen.sample")),result->{
                if(!alive||!started)return;
                if(result==null){showNotice(ElysiumOverlayService.observationMessage(null));return;}
                showNotice("");showResult("Current screen observation",result);refresh();
            });
    }
    private void showOverlay(){
        if(!Settings.canDrawOverlays(this)){
            new AlertDialog.Builder(this).setTitle("Show Elysium over other apps?").setMessage("Android must grant display-over-other-apps access. Elysium uses only its own touch area and a visible notification. Return here after granting access and choose Show again.")
                .setNegativeButton("Cancel",null).setPositiveButton("Open Android setting",(d,w)->{try{startActivity(new Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION,Uri.parse("package:"+getPackageName())));}catch(RuntimeException unavailable){showNotice("Android's overlay setting is unavailable on this device.");}}).show();return;
        }
        try{startForegroundService(new Intent(this,ElysiumOverlayService.class).setAction(ElysiumOverlayService.SHOW));toast("Opening Elysium presence");}catch(RuntimeException rejected){showNotice("Android could not start Elysium's presence. Keep Control open and review overlay access.");}
    }
    private void reportPresence(String gesture){
        SharedPreferences prefs=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);
        // Freeze the actual change, not whatever settings happen to exist when
        // earlier background work finishes.
        ElysiumPlacement saved=presenceLayout.load(prefs::getFloat);
        boolean quiet=prefs.getBoolean("quiet",false),visible=prefs.getBoolean("visible",false);
        perform(()->runtime.execute(new JSONObject().put("operation","presence.interaction").put("gesture",gesture)
            .put("horizontal",saved.horizontal).put("vertical",saved.vertical).put("scale",saved.scale)
            .put("quiet",quiet).put("visible",visible)),receipt->refresh());
    }
    private void renderCapabilities(){
        body.addView(text("Actual capabilities",20,DesignSystem.TEXT,true));gap(body,8);body.addView(text("Availability, execution and verification are separate measurements. A source implementation alone does not establish competence.",14,DesignSystem.MUTED,false));gap(body,14);JSONArray capabilities=state.optJSONArray("capabilities");
        if(capabilities==null||capabilities.length()==0)card(card("Capability discovery pending","No capability observations are currently available."));
        else for(int i=0;i<capabilities.length();i++){
            JSONObject capability=capabilities.optJSONObject(i);if(capability==null)continue;String title=capability.optString("title",operationLabel(capability.optString("id",capability.optString("operation"))));LinearLayout c=card(title,capability.optString("description",capability.optString("reason","")));
            String status=capability.optString("status","unknown");gap(c,10);c.addView(DesignSystem.pill(this,human(status),"verified".equals(status)?DesignSystem.TEAL:DesignSystem.MUTED));gap(c,8);c.addView(button("Evidence & limitations",()->showEvidence(title,capability)));card(c);
        }
        JSONObject world=state.optJSONObject("world");if(world!=null&&world.length()>0){LinearLayout c=card("Observed environment","Facts, observations and inferences remain distinguishable in the persistent world representation.");gap(c,10);c.addView(button("Inspect observations",()->showResult("Observed environment",world)));card(c);}
        JSONArray evolution=state.optJSONArray("evolution");if(evolution!=null&&evolution.length()>0){LinearLayout c=card("Evolution history",evolution.length()+" recorded candidate events");gap(c,10);c.addView(button("Review candidate evidence",()->showResult("Evolution history",evolution)));card(c);}
    }
    /** Work selects an exact project, never the Memory list's wildcard or
     * unrelated browsing filter. Only original project names enter here;
     * document, repository and action authority stays with each owner panel. */
    static boolean exactWorkProject(String name){
        return name!=null&&!name.isBlank()&&!"*".equals(name)&&name.codePoints().noneMatch(Character::isISOControl);
    }
    static void addWorkProject(java.util.Set<String> projects,String name){
        if(exactWorkProject(name))projects.add(name);
    }
    static java.util.List<String> workProjects(JSONObject snapshot,String conversationProject){
        java.util.TreeSet<String> projects=new java.util.TreeSet<>();projects.add("General");
        if(snapshot!=null){
            for(String project:MemoryPage.projects(snapshot))addWorkProject(projects,project);
            JSONObject sources=snapshot.optJSONObject("sources");
            if(sources!=null)for(var it=sources.keys();it.hasNext();){
                JSONObject source=sources.optJSONObject(it.next());
                if(source!=null&&("project".equals(source.opt("kind"))||"conversation".equals(source.opt("kind")))&&source.opt("project") instanceof String name)
                    addWorkProject(projects,name);
            }
            JSONArray tasks=snapshot.optJSONArray("tasks");
            for(int i=0;tasks!=null&&i<tasks.length();i++){
                JSONObject task=tasks.optJSONObject(i);
                if(task==null||!WorkLinks.published(task))continue;
                JSONObject request=task.optJSONObject("request");
                if(task.opt("project") instanceof String name)addWorkProject(projects,name);
                if(request!=null&&request.opt("project") instanceof String name)addWorkProject(projects,name);
            }
        }
        addWorkProject(projects,conversationProject);
        java.util.ArrayList<String> ordered=new java.util.ArrayList<>(projects);
        if(exactWorkProject(conversationProject)){ordered.remove(conversationProject);ordered.add(0,conversationProject);}
        return java.util.List.copyOf(ordered);
    }
    private String currentConversationProject(){
        AssistantConversation conversation=AssistantSession.INSTANCE.conversation;
        return conversation!=null&&exactWorkProject(conversation.project)?conversation.project:"General";
    }
    private void chooseWorkProject(String purpose,java.util.function.Consumer<String> open){
        if(!alive||!started||runtime==null)return;
        String conversationProject=currentConversationProject();
        java.util.List<String> projects=workProjects(state,conversationProject);
        String[] labels=projects.stream().map(p->p.equals(conversationProject)?p+" · current conversation":p).toArray(String[]::new);
        new AlertDialog.Builder(this).setTitle("Choose project · "+purpose).setItems(labels,(d,i)->{
            if(alive&&started&&runtime!=null&&i>=0&&i<projects.size())open.accept(projects.get(i));
        }).setNegativeButton("Cancel",null).show();
    }
    private ControlParallelObjectivePanel parallelObjectivePanel;
    private void parallelObjective(){
        chooseWorkProject("Parallel scoped objectives",project->{
            if(parallelObjectivePanel==null)parallelObjectivePanel=new ControlParallelObjectivePanel(this,reads,()->alive&&started,this::showNotice,runtime,this::openReviewedBundle);
            parallelObjectivePanel.open(project);
        });
    }
    private ControlArtifactLabPanel artifactLabPanel;
    private void artifactLab(){
        chooseWorkProject("Laboratory",project->{
            if(artifactLabPanel==null)artifactLabPanel=new ControlArtifactLabPanel(this,reads,()->{if(nextImportRequest>0xffff)throw new IllegalStateException("Reopen the workspace to select another portable capsule.");return nextImportRequest++;},()->alive&&started,this::showNotice,runtime);
            artifactLabPanel.open(project);
        });
    }
    private ControlPublicResearchPanel publicResearchPanel;
    private void publicResearch(){
        chooseWorkProject("Public research",project->{
            if(publicResearchPanel==null)publicResearchPanel=new ControlPublicResearchPanel(this,reads,()->alive&&started,this::showNotice,runtime);
            publicResearchPanel.open(project);
        });
    }
    private record SpecialistTool(String label,Runnable open){}
    private void specialistGroup(String title,SpecialistTool... tools){
        if(!alive||!started||runtime==null)return;
        String[] labels=java.util.Arrays.stream(tools).map(SpecialistTool::label).toArray(String[]::new);
        new AlertDialog.Builder(this).setTitle(title).setItems(labels,(d,i)->{
            if(alive&&started&&runtime!=null&&i>=0&&i<tools.length)tools[i].open().run();
        }).setNegativeButton("Specialized new work".equals(title)?"Cancel":"Back",(d,w)->{
            if(!"Specialized new work".equals(title))newWork();
        }).show();
    }
    private void newWork(){
        if(!alive||!started)return;
        if(runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        specialistGroup("Specialized new work",
            new SpecialistTool("Import a text source",this::importSource),
            new SpecialistTool("Engineering & creation",()->specialistGroup("Engineering & creation",
                new SpecialistTool("Import and index repository folder",this::pickRepositoryFolder),
                new SpecialistTool("Index retained repository sources",this::repositoryTask),
                new SpecialistTool("Understand source structure",this::sourceTask),
                new SpecialistTool("Construct a reusable mechanism",this::constructMechanism),
                new SpecialistTool("Invent a mechanism from an objective",this::inventMechanismTask),
                new SpecialistTool("Invent an interactive interface",this::inventInterfaceTask))),
            new SpecialistTool("Research & language learning",()->specialistGroup("Research & language learning",
                new SpecialistTool("Discover and compare public sources",this::publicResearch),
                new SpecialistTool("Use a retained service definition",this::retainedContractSource),
                new SpecialistTool("Learn from annotated language corpora",()->corpusTask(false)),
                new SpecialistTool("Acquire Japanese lexeme readings",()->corpusTask(true)),
                new SpecialistTool("Train native communication on selected local sources",this::sequenceWork))),
            new SpecialistTool("Laboratory, skills & parallel work",()->specialistGroup("Laboratory, skills & parallel work",
                new SpecialistTool("Laboratory & Skill Studio",this::artifactLab),
                new SpecialistTool("Parallel scoped objectives",this::parallelObjective))),
            new SpecialistTool("Mathematics & formal reasoning",()->specialistGroup("Mathematics & formal reasoning",
                new SpecialistTool("Reason from facts and rules",this::deductionTask),
                new SpecialistTool("Solve a system of equations",this::linearTask))),
            new SpecialistTool("Control development & advanced tasks",()->specialistGroup("Control development & advanced tasks",
                new SpecialistTool("Inspect Control's implementation",this::selfSourceWorkspace),
                new SpecialistTool("Advanced typed task",this::advancedTask))));
    }
    private record RepositoryChoice(String id,String project,String name,String sha,String revision){}
    private void trialLanguageModel(String taskId,String revision){
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(20),dp(10),dp(20),dp(10));
        form.addView(text("Test this exact retained native model on a new objective. The trial uses the ordinary reasoning engine in isolated Native Work. It will not install or activate this model, learn from selection answers, or execute external actions.",14,DesignSystem.MUTED,false));
        EditText objective=editor("New objective or question",true),language=editor("Language code (auto, en, fr, ja…)",false);language.setText("auto");
        form.addView(objective);form.addView(language);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Evaluate exact native candidate").setView(form)
            .setNegativeButton("Cancel",null).setPositiveButton("Run isolated trial",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String text=objective.getText().toString().strip(),locale=language.getText().toString().strip().toLowerCase(Locale.ROOT);
            if(text.isBlank()||!locale.matches("auto|[a-z]{2,3}")){showNotice("Enter a new objective and a valid language code.");return;}
            dialog.dismiss();perform(()->new JSONObject().put("id",runtime.submitLanguageTrial(taskId,revision,text,locale)),
                r->{select("Work");toast("Isolated native model trial queued");refresh();});
        }));
        dialog.show();
    }
    private record ParaphraseEditor(EditText inner,EditText outer,android.widget.Spinner purpose){}
    private void learnParaphraseModel(String taskId,String revision,JSONObject report){
        LinearLayout form=form();form.addView(text("Give Control equivalent ways of saying a request. Separate examples check whether the new phrasing transfers. An additional unfamiliar combination checks meaning without requiring an annotated syntax tree. Earlier independently assessed language must still work; no model is activated automatically.",14,DesignSystem.MUTED,false));
        EditText language=editor("Language",false);language.setText("en");form.addView(language);
        LinearLayout rows=DesignSystem.vertical(this);form.addView(rows);ArrayList<ParaphraseEditor> examples=new ArrayList<>();
        java.util.function.Consumer<Boolean> append=assessment->{
            LinearLayout row=DesignSystem.vertical(this);row.addView(text("Equivalent wording",14,DesignSystem.TEXT,true));
            EditText inner=editor("Previously understood request",true),outer=editor("New way to say the same thing",true);
            row.addView(inner);row.addView(outer);android.widget.Spinner purpose=new android.widget.Spinner(this);
            android.widget.ArrayAdapter<String> purposes=new android.widget.ArrayAdapter<>(this,android.R.layout.simple_spinner_dropdown_item,new String[]{"Learning example","Separate assessment","Additional unfamiliar combination"});
            purpose.setAdapter(purposes);purpose.setSelection(assessment?1:0);row.addView(purpose);
            ParaphraseEditor pair=new ParaphraseEditor(inner,outer,purpose);examples.add(pair);row.addView(button("Remove example",()->{examples.remove(pair);rows.removeView(row);}));rows.addView(row);gap(rows,10);
        };
        append.accept(false);append.accept(false);append.accept(true);
        form.addView(button("Add example",()->append.accept(false)));ScrollView scroll=new ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Learn equivalent request phrasing").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Confirm meanings and learn",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{
                JSONArray entered=new JSONArray();String locale=language.getText().toString().strip();
                for(ParaphraseEditor pair:examples)entered.put(new JSONObject().put("innerText",pair.inner().getText().toString()).put("outerText",pair.outer().getText().toString()).put("language",locale)
                    .put("partition",switch(pair.purpose().getSelectedItemPosition()){case 1->"selection";case 2->"evaluation";default->"fit";}).put("confirmedEquivalent",true));
                String digest=ControlCognitiveTasks.requestSha256(report);dialog.dismiss();
                perform(()->new JSONObject().put("id",runtime.submitParaphraseIntegration(taskId,revision,digest,entered)),r->{select("Work");toast("Native phrasing acquisition queued");refresh();});
            }catch(Exception invalid){showNotice("Provide independently confirmed equivalent wording and separate assessment examples.");}
        }));dialog.show();
    }
    private void integrateLanguageModel(String taskId,String revision,JSONObject report){
        LinearLayout form=form();
        form.addView(text("Preserve the exact acquired model while adding independently evidenced language. The new structure must pass both new instructions and separate retention cases for previous competence.",14,DesignSystem.MUTED,false));
        EditText observations=editor("Original annotated fit and selection observations (JSON array)",true);
        EditText retention=editor("Independent retention: id, sourceRoot, text, language, meaning",true);
        form.addView(observations);gap(form,12);form.addView(retention);
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Extend retained native language").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Integrate",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{
                JSONArray rows=new JSONArray(observations.getText().toString()),held=new JSONArray(retention.getText().toString());
                if(rows.length()==0||held.length()==0){showNotice("Provide original fit and selection evidence plus independent retention cases.");return;}
                long nodes=0,maxNodes=1,maxText=1;
                for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);long count=row.getJSONObject("tree").getJSONArray("nodes").length();nodes=Math.addExact(nodes,count);maxNodes=Math.max(maxNodes,count);
                    maxText=Math.max(maxText,row.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8).length);}
                JSONObject profile=new JSONObject(report.getJSONObject("model").getJSONObject("grammar").getJSONObject("limits").toString());
                profile.put("maximumNodes",Math.max(profile.optLong("maximumNodes",1),maxNodes)).put("maximumTextBytes",Math.max(profile.optLong("maximumTextBytes",1),maxText));
                JSONObject policy=new JSONObject().put("maximumObservations",rows.length()).put("minimumFitWorks",2).put("minimumSelectionWorks",1)
                    .put("maximumRules",Math.max(1,nodes)).put("maximumLexemes",Math.max(1,nodes)).put("costScale",1000).put("minimumSelectionExactFraction",1.0)
                    .put("grammarLimits",profile);
                String digest=ControlCognitiveTasks.requestSha256(report);
                dialog.dismiss();perform(()->new JSONObject().put("id",runtime.submitLanguageIntegration(taskId,revision,digest,rows,held,policy)),
                    r->{select("Work");toast("Native language integration queued");refresh();});
            }catch(Exception invalid){showNotice("Enter valid original aligned observations and exact independent retention cases.");}
        }));dialog.show();
    }
    private void trialTransition(String taskId,String digest){
        LinearLayout form=form();form.addView(text("Try the exact learned transition on a new ordinary-language goal. Initial conditions are assumptions, not established world observations. It will only draft a plan; no application, device or repository action is executed.",14,DesignSystem.MUTED,false));
        EditText objective=editor("New objective",true),language=editor("Language (auto, en, fr, ja…)",false),premises=editor("Initial assumptions as JSON atoms: predicate, arguments, negative",true);
        language.setText("auto");premises.setText("[]");form.addView(objective);form.addView(language);form.addView(premises);
        android.widget.ScrollView scroll=new android.widget.ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Plan with learned transition").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Explore goal",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{String goal=objective.getText().toString().strip(),locale=language.getText().toString().strip().toLowerCase(Locale.ROOT);
                JSONArray initial=new JSONArray(premises.getText().toString());if(goal.isBlank()||!locale.matches("auto|[a-z]{2,3}")){showNotice("Enter a goal and valid language code.");return;}
                dialog.dismiss();perform(()->new JSONObject().put("id",runtime.submitTransitionTrial(taskId,digest,goal,locale,initial)),r->{select("Work");toast("Isolated planning objective queued");refresh();});
            }catch(Exception invalid){showNotice("Provide valid initial assumptions as a JSON array.");}
        }));dialog.show();
    }
    private record RepositoryEntry(String label,JSONObject entry){}
    private java.util.List<RepositoryEntry> repositoryEntries(JSONObject index){return repositoryEntries(index,false);}
    private java.util.List<RepositoryEntry> repositoryEntries(JSONObject index,boolean allowJava){
        ArrayList<RepositoryEntry> entries=new ArrayList<>();java.util.HashSet<String> seen=new java.util.HashSet<>();
        JSONArray units=index.optJSONArray("units");
        if(units!=null)for(int i=0;i<units.length();i++){
            JSONObject unit=units.optJSONObject(i);if(unit==null)continue;
            try{
                JSONArray mapped=ControlRepositoryAcquisition.mappedEntriesForUnit(unit,allowJava);
                for(int j=0;j<mapped.length();j++){
                    JSONObject entry=mapped.getJSONObject(j);String symbol=entry.getString("symbol");
                    String label="java".equals(entry.opt("language"))?entry.getString("path")+" · "+entry.getString("type")+"."+symbol+entry.getJSONArray("parameterTypes"):
                        "kotlin".equals(entry.opt("language"))?entry.getString("path")+" · "+symbol+entry.getJSONArray("parameterTypes"):entry.optString("path",entry.optString("module"))+" · "+symbol;
                    if(seen.add(ControlCognitiveTasks.requestSha256(entry)))entries.add(new RepositoryEntry(label,entry));
                }
            }catch(Exception invalid){/* malformed index row cannot be selected */}
        }
        return java.util.List.copyOf(entries);
    }
    private interface SourceValueReader{Object value()throws Exception;}
    private record SourceValueEditor(android.view.View view,SourceValueReader read){}
    private SourceValueEditor sourceValueEditor(String name,String kind,int depth){
        if(depth>=256)throw new IllegalArgumentException("source_argument_form_depth");
        LinearLayout outer=DesignSystem.vertical(this),content=DesignSystem.vertical(this);
        boolean nullable=kind.endsWith("?");String base=nullable?kind.substring(0,kind.length()-1):kind;
        SourceValueReader reader;
        if(base.startsWith("List<")&&base.endsWith(">")){
            String itemType=base.substring(5,base.length()-1);content.addView(text(name+" · List",13,DesignSystem.MUTED,true));
            LinearLayout rows=DesignSystem.vertical(this);ArrayList<SourceValueEditor> items=new ArrayList<>();content.addView(rows);
            content.addView(button("Add item",()->{
                SourceValueEditor item=sourceValueEditor("Item",itemType,depth+1);
                LinearLayout row=DesignSystem.vertical(this);row.addView(item.view());row.addView(button("Remove item",()->{items.remove(item);rows.removeView(row);}));
                items.add(item);rows.addView(row);
            }));
            reader=()->{JSONArray array=new JSONArray();for(SourceValueEditor item:items)array.put(item.read().value());return array;};
        }else if("Boolean".equals(base)||"boolean".equals(base)){
            android.widget.CheckBox value=new android.widget.CheckBox(this);value.setText(name);value.setTextColor(DesignSystem.TEXT);content.addView(value);reader=value::isChecked;
        }else{
            content.addView(text(name+" · "+base,13,DesignSystem.MUTED,false));EditText field=editor(name,false);
            if("Int".equals(base))field.setInputType(android.text.InputType.TYPE_CLASS_NUMBER|android.text.InputType.TYPE_NUMBER_FLAG_SIGNED);
            content.addView(field);
            reader=()->"Int".equals(base)?Integer.parseInt(field.getText().toString().strip()):field.getText().toString();
        }
        android.widget.CheckBox none=null;if(nullable){none=new android.widget.CheckBox(this);none.setText("No value ("+name+")");none.setTextColor(DesignSystem.TEXT);none.setOnCheckedChangeListener((button,checked)->content.setVisibility(checked?android.view.View.GONE:android.view.View.VISIBLE));outer.addView(none);}
        outer.addView(content);final android.widget.CheckBox nullableChoice=none;
        return new SourceValueEditor(outer,()->nullableChoice!=null&&nullableChoice.isChecked()?JSONObject.NULL:reader.value());
    }
    /** Native source projection describes original recursive value fields. It
     * is not a request for the owner to author an internal JSON representation. */
    private SourceValueEditor sourceShapeEditor(String name,JSONObject shape,int depth)throws Exception{
        if(depth>=256)throw new IllegalArgumentException("source_argument_form_depth");
        String kind=shape.getString("kind");
        if("string".equals(kind))return sourceValueEditor(name,"String",depth);
        if("boolean".equals(kind))return sourceValueEditor(name,"Boolean",depth);
        if("integer".equals(kind))return sourceValueEditor(name,"Int",depth);
        LinearLayout outer=DesignSystem.vertical(this);
        if("record".equals(kind)){
            outer.addView(text(name,14,DesignSystem.TEXT,true));
            JSONObject fields=shape.getJSONObject("fields");java.util.List<String> keys=new ArrayList<>();java.util.Iterator<String> fieldNames=fields.keys();while(fieldNames.hasNext())keys.add(fieldNames.next());java.util.Collections.sort(keys);
            ArrayList<SourceValueEditor> editors=new ArrayList<>();
            for(String field:keys){SourceValueEditor child=sourceShapeEditor(field,fields.getJSONObject(field),depth+1);editors.add(child);outer.addView(child.view());}
            return new SourceValueEditor(outer,()->{JSONObject record=new JSONObject();for(int i=0;i<keys.size();i++)record.put(keys.get(i),editors.get(i).read().value());return record;});
        }
        if("array".equals(kind)){
            outer.addView(text(name+" · List",13,DesignSystem.MUTED,true));JSONObject child=shape.getJSONObject("items");LinearLayout rows=DesignSystem.vertical(this);outer.addView(rows);ArrayList<SourceValueEditor> items=new ArrayList<>();
            outer.addView(button("Add item",()->{try{
                SourceValueEditor item=sourceShapeEditor("Item",child,depth+1);LinearLayout row=DesignSystem.vertical(this);row.addView(item.view());row.addView(button("Remove item",()->{items.remove(item);rows.removeView(row);}));items.add(item);rows.addView(row);
            }catch(Exception invalid){showNotice("Original item shape is unavailable.");}}));
            return new SourceValueEditor(outer,()->{JSONArray result=new JSONArray();for(SourceValueEditor item:items)result.put(item.read().value());return result;});
        }
        if("union".equals(kind)){
            JSONArray options=shape.getJSONArray("options");if(options.length()!=2||!"null".equals(options.getJSONObject(0).getString("kind")))throw new IllegalArgumentException("source_argument_union");
            SourceValueEditor child=sourceShapeEditor(name,options.getJSONObject(1),depth+1);android.widget.CheckBox none=new android.widget.CheckBox(this);none.setText("No value ("+name+")");none.setTextColor(DesignSystem.TEXT);none.setOnCheckedChangeListener((btn,checked)->child.view().setVisibility(checked?android.view.View.GONE:android.view.View.VISIBLE));outer.addView(none);outer.addView(child.view());
            return new SourceValueEditor(outer,()->none.isChecked()?JSONObject.NULL:child.read().value());
        }
        if("null".equals(kind)){outer.addView(text(name+" · No value",13,DesignSystem.MUTED,false));return new SourceValueEditor(outer,()->JSONObject.NULL);}
        throw new IllegalArgumentException("Unsupported native source value shape");
    }
    private void repositoryExecutionTask(String indexTaskId,JSONObject index){
        java.util.List<RepositoryEntry> entries=repositoryEntries(index,true);
        if(entries.isEmpty()){showNotice("No mapped source function is available for native execution.");return;}
        String[] names=entries.stream().map(RepositoryEntry::label).toArray(String[]::new);
        LinearLayout form=form();form.addView(text("Run a source-linked pure function on the phone. Original files, Windows and repository publication are unaffected. Unsupported source behavior remains unqualified.",14,DesignSystem.MUTED,false));
        final int[] selected={0};TextView label=text(names[0],14,DesignSystem.TEXT,true);form.addView(label);
        LinearLayout arguments=DesignSystem.vertical(this);ArrayList<SourceValueEditor> controls=new ArrayList<>();final EditText[] rawInput={null};final JSONArray[] parameters={null};
        Runnable bind=()->{arguments.removeAllViews();controls.clear();rawInput[0]=null;parameters[0]=null;
            try{parameters[0]=ControlRepositoryAcquisition.typedEntryParameters(index,entries.get(selected[0]).entry());}catch(Exception invalid){showNotice("Original function arguments could not be verified.");}
            if(parameters[0]==null){EditText input=editor("JSON input, including named arguments",true);input.setText("{}");arguments.addView(input);rawInput[0]=input;return;}
            for(int i=0;i<parameters[0].length();i++)try{JSONObject parameter=parameters[0].getJSONObject(i);
                JSONObject shape=parameter.optJSONObject("valueShape");SourceValueEditor field=shape==null?sourceValueEditor(parameter.getString("name"),parameter.getString("type"),0):sourceShapeEditor(parameter.getString("name"),shape,0);arguments.addView(field.view());controls.add(field);
            }catch(Exception invalid){arguments.removeAllViews();controls.clear();break;}
        };
        form.addView(button("Choose function",()->new AlertDialog.Builder(this).setTitle("Original function").setSingleChoiceItems(names,selected[0],(d,i)->{selected[0]=i;label.setText(names[i]);bind.run();d.dismiss();}).setNegativeButton("Cancel",null).show()));
        form.addView(arguments);bind.run();
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Run original source function").setView(form).setNegativeButton("Cancel",null).setPositiveButton("Run locally",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{Object value;
                if(parameters[0]==null){org.json.JSONTokener tokener=new org.json.JSONTokener(rawInput[0].getText().toString());value=tokener.nextValue();if(tokener.nextClean()!=0){showNotice("Enter one complete JSON input value.");return;}}
                else{JSONObject typed=new JSONObject();if(controls.size()!=parameters[0].length())throw new IllegalStateException("source parameter form unavailable");
                    for(int i=0;i<controls.size();i++){JSONObject parameter=parameters[0].getJSONObject(i);typed.put(parameter.getString("name"),controls.get(i).read().value());}
                    value=typed;}
                JSONObject entry=entries.get(selected[0]).entry();String digest=index.getString("snapshotDigest");
                dialog.dismiss();perform(()->new JSONObject().put("id",runtime.submitRepositoryExecution(indexTaskId,digest,entry,value)),r->{select("Work");toast("Native source computation queued");refresh();});
            }catch(Exception invalid){showNotice("Provide valid values for the original function arguments.");}
        }));dialog.show();
    }
    private void repositoryExecutionCorrection(JSONObject task,JSONObject actual){
        JSONObject request=task.optJSONObject("request"),entry=request==null?null:request.optJSONObject("entry");
        if(entry==null||!request.has("input")){showNotice("The original source computation is unavailable.");return;}
        LinearLayout form=form();
        form.addView(text("Observed original result",14,DesignSystem.TEXT,true));
        TextView observed=text(summary(actual.opt("result"),4000),14,DesignSystem.TEXT,false);observed.setTextIsSelectable(true);form.addView(observed);
        gap(form,12);form.addView(text("What should the same input produce?",14,DesignSystem.TEXT,true));
        EditText expected=editor("Correct JSON result",true);form.addView(expected);
        gap(form,12);form.addView(text("Independent target and downstream checks",14,DesignSystem.TEXT,true));
        form.addView(text("Optional selection cases compare fitting repairs before final evaluation. Use distinct source roots for fit, selection and final evaluation.",13,DesignSystem.MUTED,false));
        EditText independent=editor("JSON checks: entry and independent cases with inputs, outputs, sourceRoot, partition",true);form.addView(independent);
        try{independent.setText(new JSONArray().put(new JSONObject().put("entry",entry).put("cases",new JSONArray())).toString(2));}catch(Exception ignored){}
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Correct original source behavior").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Find repair",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{
                org.json.JSONTokener tokener=new org.json.JSONTokener(expected.getText().toString());Object wanted=tokener.nextValue();
                if(tokener.nextClean()!=0){showNotice("Enter one complete expected JSON result.");return;}
                if(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",wanted)).equals(
                    ControlCognitiveTasks.requestSha256(new JSONObject().put("value",actual.opt("result"))))){
                    showNotice("The expected result is already the observed result.");return;
                }
                JSONArray checks=new JSONArray(independent.getText().toString());
                String executionId=task.getString("id"),digest=ControlCognitiveTasks.requestSha256(actual);
                dialog.dismiss();perform(()->new JSONObject().put("id",runtime.submitRepositoryCorrection(executionId,digest,wanted,checks)),
                    result->{select("Work");toast("Native correction objective queued");refresh();});
            }catch(Exception invalid){showNotice("Provide an expected JSON result and independent target/caller checks.");}
        }));dialog.show();
    }
    private void repositoryConceptTask(String indexId,JSONObject task,JSONObject index){
        JSONObject request=task.optJSONObject("request");if(request==null)return;
        LinearLayout form=form();
        form.addView(text("Acquire reusable original source functions from their own test expectations. Each original test file is assigned one role before candidate execution. No external model or automatic activation.",14,DesignSystem.MUTED,false));
        EditText language=editor("Identifier language (und = unspecified)",false);language.setText("und");form.addView(language);
        String[] baseId={""},baseRevision={""};TextView baseLabel=text("Base: new native model candidate",14,DesignSystem.TEXT,true);form.addView(baseLabel);
        form.addView(button("Choose acquired model to extend",()->perform(()->new JSONObject().put("choices",runtime.repositoryGroundingBases(request.optString("project","General"))),r->{
            if(!form.isAttachedToWindow())return;
            JSONArray choices=r.optJSONArray("choices");int count=choices==null?0:choices.length();
            String[] labels=new String[count+1],ids=new String[count+1],revisions=new String[count+1];
            labels[0]="New native model candidate";ids[0]="";revisions[0]="";
            for(int i=0;i<count;i++){JSONObject choice=choices.optJSONObject(i);labels[i+1]=choice.optString("name","Acquired native model");
                ids[i+1]=choice.optString("taskId","");revisions[i+1]=choice.optString("revision","");}
            new AlertDialog.Builder(this).setTitle("Retained model candidate").setItems(labels,(d,i)->{baseId[0]=ids[i];baseRevision[0]=revisions[i];baseLabel.setText("Base: "+labels[i]);}).setNegativeButton("Cancel",null).show();
        })));
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Learn from the indexed repository").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Acquire",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{String lang=language.getText().toString().trim().toLowerCase(Locale.ROOT);
                if(!lang.matches("[a-z]{2,3}")){showNotice("Enter a language code, or und.");return;}
                String digest=index.getString("snapshotDigest"),prior=baseId[0],revision=baseRevision[0];dialog.dismiss();
                perform(()->new JSONObject().put("id",runtime.submitRepositoryConceptAcquisition(indexId,digest,lang,prior,revision)),
                    r->{select("Work");toast("Native repository mechanism acquisition queued");refresh();});
            }catch(Exception invalid){showNotice("The original repository index is no longer available.");}
        }));dialog.show();
    }
    private static String productDesignPreview(JSONObject result){
        JSONObject architecture=result.optJSONObject("architecture"),design=architecture==null?null:architecture.optJSONObject("design");
        if(architecture!=null&&Boolean.TRUE.equals(architecture.opt("systemContract"))){
            StringBuilder description=new StringBuilder("Proposed interconnected system architecture\n");
            JSONArray components=architecture.optJSONArray("components");
            if(components!=null)for(int i=0;i<components.length();i++){JSONObject c=components.optJSONObject(i);if(c!=null)description.append("\n• ").append(c.optString("id")).append(": ").append(c.optString("responsibility"));}
            JSONArray assumptions=architecture.optJSONArray("engineeringAssumptions");
            if(assumptions!=null)for(int i=0;i<assumptions.length();i++){JSONObject a=assumptions.optJSONObject(i);if(a!=null)description.append("\nProposed engineering default for ").append(a.optString("entity","the system")).append(": ").append(a.optString("proposal"));}
            return description.append("\n\n").append(architecture.optInt("scenarios")).append(" prospective workflow scenarios derived from original requirements. These are not independently authored original observations. Source construction will be isolated; build and device validation remain separate.").toString();
        }
        if(design==null)return "Product architecture not yet established.";
        StringBuilder text=new StringBuilder("Proposed product architecture\n");
        JSONArray components=design.optJSONArray("components");
        if(components!=null)for(int i=0;i<components.length();i++){
            JSONObject row=components.optJSONObject(i),declaration=row==null?null:row.optJSONObject("declaration");if(declaration==null)continue;
            text.append("\n• ").append(declaration.optString("name")).append(" — ").append(declaration.optString("returnType"))
                .append("\n  ").append(declaration.optString("path")).append("\n  Original mechanisms: ").append(row.optJSONArray("originalReferences")==null?0:row.optJSONArray("originalReferences").length())
                .append("; independent verification cases: ").append(row.optInt("finalSourceCount"));
        }
        return text.append("\n\nOriginal files will remain unchanged. Review this design before building its isolated source.").toString();
    }
    private void productConstructionTask(String taskId,JSONObject product){
        new AlertDialog.Builder(this).setTitle("Review the proposed product architecture")
            .setMessage(productDesignPreview(product)).setNegativeButton("Cancel",null).setPositiveButton("Build isolated source",(d,w)->{
                try{String digest=ControlCognitiveTasks.requestSha256(product);perform(()->new JSONObject().put("id",runtime.submitProductConstruction(taskId,digest)),
                    r->{select("Work");toast("Product construction queued");refresh();});}
                catch(Exception invalid){showNotice("The original product architecture is no longer available.");}
            }).show();
    }
    private void repositoryAssemblyTask(String taskId,JSONObject maintenance){
        new AlertDialog.Builder(this).setTitle("Assemble assessed source changes")
            .setMessage("Combine nonoverlapping repairs into an isolated source draft and re-execute the original available contracts against its actual combined source. Original files and the remote repository remain unchanged.")
            .setNegativeButton("Cancel",null).setPositiveButton("Prepare draft",(d,w)->{
                try{String digest=ControlCognitiveTasks.requestSha256(maintenance);perform(()->new JSONObject().put("id",runtime.submitRepositoryAssembly(taskId,digest)),
                    r->{select("Work");toast("Combined source assessment queued");refresh();});}
                catch(Exception invalid){showNotice("The original assessed repair is no longer available.");}
            }).show();
    }
    private void continueReviewedRepositoryGoal(String taskId,JSONObject result){
        try{
            String digest=ControlCognitiveTasks.requestSha256(result);
            perform(()->new JSONObject().put("choices",runtime.reviewedGoalContinuationChoices(taskId,digest)),response->{
                JSONArray choices=response.optJSONArray("choices");
                if(choices==null||choices.length()==0){showNotice("No additional current indexed repository in this project. Index another original source revision first.");return;}
                String[] labels=new String[choices.length()];for(int i=0;i<labels.length;i++)labels[i]=choices.optJSONObject(i).optString("name");
                new AlertDialog.Builder(this).setTitle("Continue the original goal in another repository").setItems(labels,(d,i)->{
                    JSONObject selected=choices.optJSONObject(i);if(selected==null)return;
                    new AlertDialog.Builder(this).setTitle("Continue isolated native acquisition?")
                        .setMessage(selected.optString("name")+"\n\nKeep the identical original typed objective, exact prior result and last independently supported model. Search new source contracts and replay the goal locally. No files are modified or models automatically activated.")
                        .setNegativeButton("Cancel",null).setPositiveButton("Continue",(confirm,which)->{
                            perform(()->new JSONObject().put("id",runtime.submitReviewedGoalContinuation(taskId,digest,selected.getString("taskId"),selected.getString("snapshotDigest"))),
                                r->{select("Work");toast("Original goal continuation queued");refresh();});
                        }).show();
                }).setNegativeButton("Cancel",null).show();
            });
        }catch(Exception invalid){showNotice("The original reviewed goal result is no longer available.");}
    }
    private void repositoryMechanismTask(String indexId,JSONObject index){
        LinearLayout form=form();form.addView(text("Describe the computational objective. Control will derive and link a relevant pure source predicate from this exact repository and evaluate newly composed source. No original files change.",14,DesignSystem.MUTED,false));
        EditText objective=editor("What should be constructed?",true);form.addView(objective);
        new AlertDialog.Builder(this).setTitle("Invent a mechanism from source").setView(form).setNegativeButton("Cancel",null).setPositiveButton("Construct",(d,w)->{
            String goal=objective.getText().toString().strip();if(goal.isEmpty()){showNotice("Describe the original computational objective.");return;}
            perform(()->new JSONObject().put("id",runtime.submitSourceInventedMechanism(indexId,index.getString("snapshotDigest"),goal)),r->{select("Work");toast("Source-derived mechanism construction queued");refresh();});
        }).show();
    }
    private void repositoryProbeTask(String indexId,JSONObject index){
        LinearLayout form=form();form.addView(text("Describe expected behavior to discover the relevant original Java or Kotlin source without supplying a function name. Control derives typed cases from exact source; independent validation remains separate. No original files change.",14,DesignSystem.MUTED,false));
        EditText objective=editor("Focus objective (optional)",true);form.addView(objective);
        AlertDialog.Builder dialog=new AlertDialog.Builder(this).setTitle("Explore original source behavior").setView(form).setNegativeButton("Cancel",null);
        if(index.optBoolean("complete"))dialog.setNeutralButton("Explore",(d,w)->{
            perform(()->new JSONObject().put("id",runtime.submitRepositoryProbe(indexId,index.getString("snapshotDigest"),objective.getText().toString().strip())),r->{select("Work");toast("Original source exploration queued");refresh();});
        });
        dialog.setPositiveButton("Prepare correction",(d,w)->{
            String goal=objective.getText().toString().strip();if(goal.isEmpty()){showNotice("Describe the expected behavior to construct a source correction.");return;}
            perform(()->new JSONObject().put("id",runtime.submitRepositoryObjectiveRepair(indexId,index.getString("snapshotDigest"),goal)),r->{select("Work");toast("Objective-derived isolated correction queued");refresh();});
        }).show();
    }
    private void repositoryMaintenanceTask(String indexId,JSONObject index){
        LinearLayout form=form();form.addView(text("Describe what needs fixing, or leave this blank to assess every mapped source function. Control will follow candidate source callers and recover original contracts. The original repository stays unchanged.",14,DesignSystem.MUTED,false));
        EditText objective=editor("What should be investigated?",true);form.addView(objective);
        java.util.function.Consumer<Boolean> start=prepareCandidate->{
            try{String digest=index.getString("snapshotDigest"),goal=objective.getText().toString().strip();
                perform(()->new JSONObject().put("id",goal.isEmpty()?runtime.submitRepositoryMaintenance(indexId,digest,prepareCandidate):runtime.submitRepositoryFocusedMaintenance(indexId,digest,goal,prepareCandidate)),
                    r->{select("Work");toast(prepareCandidate?"Isolated candidate objective queued":"Repository investigation queued");refresh();});}
            catch(Exception invalid){showNotice("The original repository index is no longer available.");}
        };
        new AlertDialog.Builder(this).setTitle("Investigate and improve source").setView(form)
            .setNegativeButton("Cancel",null).setNeutralButton("Assess only",(d,w)->start.accept(false))
            .setPositiveButton("Prepare draft",(d,w)->start.accept(true)).show();
    }
    private void learnAcrossWork(JSONObject anchor){
        try{
            JSONObject request=anchor.getJSONObject("request"),goal=request.getJSONObject("reviewedLocalWorkObjective");
            String project=request.getString("project"),conversation=request.getString("conversation_id"),
                capability=goal.getJSONObject("plan").getString("capability");
            perform(()->new JSONObject().put("choices",runtime.reviewedCrossGoalWorkflowChoices(project,conversation,capability)),response->{
                JSONArray choices=response.optJSONArray("choices");
                if(choices==null||choices.length()<3){showNotice("Three actual source-disjoint results using the same capability are required.");return;}
                String[] labels=new String[choices.length()];boolean[] checked=new boolean[choices.length()];
                for(int i=0;i<choices.length();i++){
                    JSONObject row=choices.optJSONObject(i);String goalSource=row.optString("originalGoalSource");
                    labels[i]=row.optString("name")+" · "+row.optString("state")+" · source "+row.optString("snapshotDigest").substring(0,8)+
                        " · goal "+(goalSource.length()>=8?goalSource.substring(goalSource.length()-8):goalSource);
                    checked[i]=anchor.optString("id").equals(row.optString("taskId"));
                }
                new AlertDialog.Builder(this).setTitle("Learn from independent engineering Work")
                    .setMultiChoiceItems(labels,checked,(d,i,on)->checked[i]=on)
                    .setNegativeButton("Cancel",null).setPositiveButton("Review selected",(d,w)->{
                        JSONArray selected=new JSONArray();for(int i=0;i<checked.length;i++)if(checked[i])selected.put(choices.optJSONObject(i));
                        if(selected.length()<3){showNotice("Select at least three independent results.");return;}
                        new AlertDialog.Builder(this).setTitle("Acquire a local workflow hypothesis?")
                            .setMessage("Use the exact selected receipts from separate original objectives and source-disjoint repositories; hold an independent result apart from learning. No source files, deployed models, or application permissions are changed.")
                            .setNegativeButton("Cancel",null).setPositiveButton("Learn locally",(confirm,which)->{
                                perform(()->new JSONObject().put("id",runtime.submitReviewedWorkflowLearningAcrossGoals(project,conversation,selected)),
                                    r->{select("Work");toast("Independent native workflow learning queued");refresh();});
                            }).show();
                    }).show();
            });
        }catch(Exception invalid){showNotice("The original Work is no longer available.");}
    }
    private void repositoryMaintenanceEntryTask(String indexId,JSONObject index){
        java.util.List<RepositoryEntry> entries=repositoryEntries(index,true);
        if(entries.isEmpty()){showNotice("No mapped source function in the current repository index.");return;}
        String[] names=new String[entries.size()];for(int i=0;i<names.length;i++)names[i]=entries.get(i).label();
        new AlertDialog.Builder(this).setTitle("Assess and repair one original source entry").setItems(names,(d,i)->{
            JSONObject entry=entries.get(i).entry();
            perform(()->new JSONObject().put("id",runtime.submitRepositoryMaintenanceEntry(indexId,index.getString("snapshotDigest"),entry)),
                r->{select("Work");toast("Targeted original-contract maintenance queued");refresh();});
        }).setNegativeButton("Cancel",null).show();
    }
    private void repositoryContractsTask(String indexId,JSONObject index){
        java.util.List<RepositoryEntry> entries=repositoryEntries(index,true);
        ArrayList<RepositoryEntry> supported=new ArrayList<>(entries);
        if(supported.isEmpty()){showNotice("No mapped source function in the currently admitted static assertion profile.");return;}
        String[] names=new String[supported.size()];for(int i=0;i<names.length;i++)names[i]=supported.get(i).label();
        new AlertDialog.Builder(this).setTitle("Recover source-authored expected behavior").setItems(names,(d,i)->{
            JSONObject entry=supported.get(i).entry();perform(()->new JSONObject().put("id",runtime.submitRepositoryContracts(indexId,index.getString("snapshotDigest"),entry)),
                r->{select("Work");toast("Original test contract recovery queued");refresh();});
        }).setNegativeButton("Cancel",null).show();
    }
    private void repairFromContracts(String taskId,JSONObject result){
        chooseContractFit(result,"Choose the fitting contract source",fitRoot->{
            try{String digest=ControlCognitiveTasks.requestSha256(result);
                perform(()->new JSONObject().put("id",runtime.submitContractRepair(taskId,digest,fitRoot)),
                    r->{select("Work");toast("Native repair queued; all other test sources held for evaluation");refresh();});
            }catch(Exception invalid){showNotice("The original test contracts are no longer available.");}
        });
    }
    private void chooseContractFit(JSONObject result,String title,java.util.function.Consumer<String> selected){
        JSONArray rows=result.optJSONArray("contracts");if(rows==null)return;
        java.util.LinkedHashMap<String,String> sources=new java.util.LinkedHashMap<>();java.util.HashMap<String,Integer> counts=new java.util.HashMap<>();
        for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row==null)continue;String root=row.optString("sourceRoot","");
            sources.putIfAbsent(root,row.optString("sourcePath","Original test"));counts.merge(root,1,Integer::sum);}
        if(sources.size()<2){showNotice("Separate original test files are required for fitting and held evaluation.");return;}
        String[] roots=sources.keySet().toArray(String[]::new),labels=new String[roots.length];
        for(int i=0;i<roots.length;i++)labels[i]=sources.get(roots[i])+" · "+counts.get(roots[i])+" expected behaviors";
        new AlertDialog.Builder(this).setTitle(title).setItems(labels,(d,i)->selected.accept(roots[i])).setNegativeButton("Cancel",null).show();
    }
    private void repositoryExecutionGrounding(JSONObject task,JSONObject actual){repositoryMechanismGrounding(task,actual,null);}
    private void repositoryMechanismGrounding(JSONObject task,JSONObject actual,String fitRoot){
        JSONObject request=task.optJSONObject("request"),entry=request==null?null:request.optJSONObject("entry");
        if(entry==null){showNotice("The original source computation is unavailable.");return;}
        LinearLayout form=form();
        form.addView(text(fitRoot==null?"Acquire this exact source-linked computation as a reusable native mechanism. The observed original execution supplies fit evidence. Separate independent observations are required; no model is activated automatically.":
            "Acquire the actual original source function as a reusable native mechanism. Original test expectations from the chosen source fit the mechanism; the other source files remain separate for evaluation. Nothing is activated automatically.",14,DesignSystem.MUTED,false));
        EditText name=editor("Mechanism name",false),language=editor("Language code",false),evaluation=editor("Independent cases: id, sourceRoot, input, output, partition (evaluation)",true);
        name.setText(entry.optString("symbol",""));language.setText("en");form.addView(name);form.addView(language);
        String[] baseId={""},baseRevision={""};TextView baseLabel=text("Base: new native model candidate",14,DesignSystem.TEXT,true);form.addView(baseLabel);
        form.addView(button("Choose acquired model to extend",()->perform(()->new JSONObject().put("choices",runtime.repositoryGroundingBases(request.optString("project","General"))),r->{
            if(!form.isAttachedToWindow())return;
            JSONArray choices=r.optJSONArray("choices");int count=choices==null?0:choices.length();
            String[] labels=new String[count+1],ids=new String[count+1],revisions=new String[count+1];
            labels[0]="New native model candidate";ids[0]="";revisions[0]="";
            for(int i=0;i<count;i++){JSONObject choice=choices.optJSONObject(i);labels[i+1]=choice.optString("name","Acquired native model");ids[i+1]=choice.optString("taskId","");revisions[i+1]=choice.optString("revision","");}
            new AlertDialog.Builder(this).setTitle("Retained model candidate").setItems(labels,(d,i)->{baseId[0]=ids[i];baseRevision[0]=revisions[i];baseLabel.setText("Base: "+labels[i]);}).setNegativeButton("Cancel",null).show();
        })));
        if(fitRoot==null){
            gap(form,12);form.addView(text("Observed original result",14,DesignSystem.TEXT,true));form.addView(text(summary(actual.opt("result"),2500),14,DesignSystem.TEXT,false));
            gap(form,12);form.addView(text("Independent observations",14,DesignSystem.TEXT,true));form.addView(evaluation);
        }else{gap(form,12);form.addView(text("The original source must pass both designated sets of actual native execution checks.",14,DesignSystem.MUTED,false));}
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Acquire reusable source mechanism").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Acquire",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{
                String label=name.getText().toString().trim(),locale=language.getText().toString().trim().toLowerCase(java.util.Locale.ROOT);
                JSONArray cases=fitRoot==null?new JSONArray(evaluation.getText().toString()):null;
                if(label.isEmpty()||!locale.matches("[a-z]{2,3}")||fitRoot==null&&cases.length()==0){showNotice("Provide a name and separate independent observations.");return;}
                String id=task.getString("id"),digest=ControlCognitiveTasks.requestSha256(actual);
                String prior=baseId[0],revision=baseRevision[0];
                dialog.dismiss();perform(()->new JSONObject().put("id",fitRoot==null?runtime.submitRepositoryGrounding(id,digest,label,locale,cases,prior,revision):
                    runtime.submitContractGrounding(id,digest,fitRoot,label,locale,prior,revision)),r->{select("Work");toast("Native reusable mechanism acquisition queued");refresh();});
            }catch(Exception invalid){showNotice("Enter valid independent observation cases.");}
        }));dialog.show();
    }
    private void repositoryRepairTask(String indexTaskId,JSONObject index){
        LinearLayout form=form();form.addView(text("Use the exact indexed project sources to acquire mechanisms, find a repair from observed failures, reconstruct the original source and independently assess the revised function and its callers. Nothing is written to the repository.",14,DesignSystem.MUTED,false));
        java.util.List<RepositoryEntry> entries=repositoryEntries(index,true);
        ArrayList<String> functions=new ArrayList<>();ArrayList<JSONObject> sourceEntries=new ArrayList<>();
        for(RepositoryEntry entry:entries){functions.add(entry.label());sourceEntries.add(entry.entry());}
        if(functions.isEmpty()){showNotice("This index has no mapped Python, Rust or Java value function available for native repair yet.");return;}
        String[] names=functions.toArray(String[]::new);final int[] selected={0};
        TextView target=text("Target: "+names[0],14,DesignSystem.TEXT,true);form.addView(target);
        form.addView(button("Choose target function",()->new AlertDialog.Builder(this).setTitle("Target function").setSingleChoiceItems(names,selected[0],(d,i)->{selected[0]=i;target.setText("Target: "+names[i]);d.dismiss();}).setNegativeButton("Cancel",null).show()));
        boolean[] chosen=new boolean[names.length];TextView referenceLabel=text("Manually selected references: none",13,DesignSystem.MUTED,false);form.addView(referenceLabel);
        android.widget.CheckBox discover=new android.widget.CheckBox(this);discover.setText("Discover additional reusable mechanisms from the indexed snapshot");discover.setTextColor(DesignSystem.TEXT);discover.setChecked(true);form.addView(discover);
        form.addView(button("Select reusable reference functions",()->new AlertDialog.Builder(this).setTitle("Original source references").setMultiChoiceItems(names,chosen,(d,i,on)->chosen[i]=on).setPositiveButton("Done",(d,w)->{int count=0;for(boolean value:chosen)if(value)count++;referenceLabel.setText(count==0?"Manually selected references: none":"Reference functions: "+count+" selected");}).show()));
        gap(form,12);form.addView(text("Observed failures / correct outputs",14,DesignSystem.TEXT,true));
        EditText fit=editor("JSON observations: id, sourceRoot, input, output, partition (fit)",true);form.addView(fit);
        gap(form,12);form.addView(text("Independent target and downstream checks",14,DesignSystem.TEXT,true));
        form.addView(text("Optional selection cases compare fitting repairs before final evaluation. Use distinct source roots for fit, selection and final evaluation.",13,DesignSystem.MUTED,false));
        EditText independent=editor("JSON checks: entry {module, symbol} or Rust {language, path, symbol}; cases [id, sourceRoot, input, output, partition]",true);form.addView(independent);
        android.widget.ScrollView scroll=new android.widget.ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Prepare repository repair").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Run repair",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{
                JSONObject entry=sourceEntries.get(selected[0]);JSONArray refs=new JSONArray();for(int i=0;i<names.length;i++)if(chosen[i]&&i!=selected[0])refs.put(sourceEntries.get(i));
                JSONArray observations=new JSONArray(fit.getText().toString()),checks=new JSONArray(independent.getText().toString());
                if(observations.length()==0||checks.length()==0){showNotice("Provide observed failures and independent assessment cases.");return;}
                boolean autoReferences=discover.isChecked();dialog.dismiss();perform(()->new JSONObject().put("id",runtime.submitRepositoryRepair(indexTaskId,index.getString("snapshotDigest"),entry,refs,observations,checks,autoReferences)),r->{select("Work");toast("Native repository repair queued");refresh();});
            }catch(Exception invalid){showNotice("Enter valid JSON arrays for the fit and independent evidence.");}
        }));dialog.show();
    }
    private void repositoryTask(){
        JSONObject sources=state.optJSONObject("sources");ArrayList<RepositoryChoice> choices=new ArrayList<>();
        if(sources!=null)for(java.util.Iterator<String> it=sources.keys();it.hasNext();){
            String id=it.next();JSONObject row=sources.optJSONObject(id);
            if(row==null||!"project".equals(row.opt("kind"))||!row.optString("conversation_id","").isEmpty())continue;
            String name=row.optString("uri","");
            try{String part=Uri.parse(name).getLastPathSegment();if(part!=null)name=part.substring(part.lastIndexOf('/')+1);}catch(RuntimeException invalid){}
            name=name.replaceAll("[\\p{Cntrl}]"," ").strip();
            String sha=row.optString("sha256",""),revision=row.optString("revision",""),project=row.optString("project","");
            if(name.isBlank()||project.isBlank()||revision.isBlank()||!sha.matches("[0-9a-f]{64}"))continue;
            if(SourceStructureLookup.language(name).isEmpty())continue;
            choices.add(new RepositoryChoice(id,project,name,sha,revision));
        }
        if(choices.isEmpty()){
            new AlertDialog.Builder(this).setTitle("Repository source files")
                .setMessage("Import the original code files into Native Work first. Indexing uses their exact retained bytes, and never executes repository code.")
                .setNegativeButton("Back",null).setPositiveButton("Import source",(d,w)->importSource()).show();return;
        }
        String[] labels=choices.stream().map(c->c.project()+" / "+c.name()+" · "+c.sha().substring(0,12)).toArray(String[]::new);
        boolean[] checked=new boolean[labels.length];
        AlertDialog select=new AlertDialog.Builder(this).setTitle("Select original repository files")
            .setMultiChoiceItems(labels,checked,(d,i,on)->checked[i]=on).setNegativeButton("Cancel",null).setPositiveButton("Continue",null).create();
        select.setOnShowListener(ignored->select.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            ArrayList<RepositoryChoice> chosen=new ArrayList<>();
            for(int i=0;i<checked.length;i++)if(checked[i])chosen.add(choices.get(i));
            if(chosen.isEmpty()){showNotice("Select at least one original file.");return;}
            if(chosen.stream().anyMatch(c->!c.project().equals(chosen.get(0).project()))){showNotice("Select one project snapshot at a time.");return;}
            select.dismiss();reviewRepository(chosen);
        }));
        select.show();
    }
    private void reviewRepository(ArrayList<RepositoryChoice> selected){
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(20),dp(10),dp(20),dp(10));
        EditText identity=editor("Repository identifier",false),revision=editor("Exact revision or snapshot label",false);
        form.addView(identity);form.addView(revision);
        form.addView(text("Confirm canonical repository-relative paths. Python module identity is optional but needed for source-level relative import candidates. Original source revisions and digests stay pinned; this does not authenticate a claimed Git revision.",13,DesignSystem.MUTED,false));
        ArrayList<EditText> paths=new ArrayList<>(),modules=new ArrayList<>();
        for(RepositoryChoice choice:selected){
            gap(form,12);form.addView(text(choice.name()+" · "+choice.sha().substring(0,12),14,DesignSystem.TEXT,true));
            EditText path=editor("Repository-relative path",false);path.setText(choice.name());paths.add(path);form.addView(path);
            EditText module=editor("Python module (optional)",false);modules.add(module);form.addView(module);
            if(!"python".equals(SourceStructureLookup.language(choice.name())))module.setVisibility(View.GONE);
        }
        android.widget.ScrollView scroll=new android.widget.ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Index retained repository snapshot").setView(scroll)
            .setNegativeButton("Cancel",null).setPositiveButton("Index snapshot",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String repo=identity.getText().toString().strip(),rev=revision.getText().toString().strip();
            if(repo.isBlank()||rev.isBlank()){showNotice("Enter the repository identity and revision label.");return;}
            ArrayList<ControlRepositoryAcquisition.Selection> refs=new ArrayList<>();
            for(int i=0;i<selected.size();i++){
                RepositoryChoice source=selected.get(i);
                refs.add(new ControlRepositoryAcquisition.Selection(source.id(),source.revision(),source.sha(),paths.get(i).getText().toString().strip(),modules.get(i).getText().toString().strip()));
            }
            dialog.dismiss();
            perform(()->new JSONObject().put("id",runtime.submitRetainedRepository(selected.get(0).project(),repo,rev,java.util.List.copyOf(refs))),
                r->{select("Work");toast("Repository indexing queued");refresh();});
        }));
        dialog.show();
    }
    private void sequenceWork(){
        JSONObject sources=state.optJSONObject("sources");java.util.TreeSet<String> projects=new java.util.TreeSet<>();
        if(sources!=null)for(java.util.Iterator<String> it=sources.keys();it.hasNext();){JSONObject row=sources.optJSONObject(it.next());if(row!=null&&("project".equals(row.opt("kind"))||"conversation".equals(row.opt("kind"))))addWorkProject(projects,row.optString("project","General"));}
        if(projects.isEmpty()){showNotice("Import local project documents, or save your local conversations, before selecting source evidence.");return;}
        String current=currentConversationProject();java.util.ArrayList<String> names=new java.util.ArrayList<>(projects);
        if(names.remove(current))names.add(0,current);
        String[] labels=names.stream().map(p->p.equals(current)?p+" · current conversation":p).toArray(String[]::new);
        new AlertDialog.Builder(this).setTitle("Choose local project for communication learning").setItems(labels,(d,i)->{
            if(alive&&started&&runtime!=null&&i>=0&&i<names.size())sequenceWorkProject(names.get(i));
        }).setNegativeButton("Cancel",null).show();
    }
    private void sequenceWorkProject(String project){
        JSONObject sources=state.optJSONObject("sources");ArrayList<CorpusChoice> choices=new ArrayList<>();java.util.HashSet<String> groups=new java.util.HashSet<>();
        if(sources!=null)for(java.util.Iterator<String> it=sources.keys();it.hasNext();){String id=it.next();JSONObject row=sources.optJSONObject(id);if(row==null||!project.equals(row.opt("project")))continue;String kind=row.optString("kind"),conversation=row.optString("conversation_id");if("conversation".equals(kind)&&!conversation.isBlank()){if(groups.add("conversation:"+conversation))choices.add(new CorpusChoice(id,"Entire saved local conversation · "+conversation.substring(0,Math.min(12,conversation.length()))));}else if("project".equals(kind)&&conversation.isBlank()&&groups.add("document:"+id)){String label=row.optString("uri",id);try{String name=Uri.parse(label).getLastPathSegment();if(name!=null)label=name.substring(name.lastIndexOf('/')+1);}catch(RuntimeException ignored){}choices.add(new CorpusChoice(id,"Local document · "+label));}}
        if(choices.size()<3){showNotice("Choose at least three independent local source groups: fit, untouched selection and held-out evaluation. A whole conversation counts as one group.");return;}
        choices.sort(java.util.Comparator.comparing(CorpusChoice::label));chooseCorpusPartition(choices,"Choose fitting documents or entire conversations",1,fit->{ArrayList<CorpusChoice> rest=new ArrayList<>();for(CorpusChoice c:choices)if(!fit.contains(c.id()))rest.add(c);if(rest.size()<2){showNotice("Keep two independent groups untouched for selection and held-out evaluation.");return;}chooseCorpusPartition(rest,"Choose untouched selection sources",1,selection->{ArrayList<CorpusChoice> left=new ArrayList<>();for(CorpusChoice c:rest)if(!selection.contains(c.id()))left.add(c);if(left.isEmpty()){showNotice("Keep at least one source group for independent evaluation.");return;}chooseCorpusPartition(left,"Choose separate held-out evaluation sources",1,heldout->reviewSequenceWork(project,fit,selection,heldout));});});
    }
    private void reviewSequenceWork(String project,java.util.List<String> fit,java.util.List<String> selection,java.util.List<String> heldout){
        perform(()->{try{return runtime.recommendSequenceWork(project,fit,selection,heldout);}catch(Exception unavailable){return ControlSequenceWork.recommendedConfiguration(this);}},suggested->showSequenceWorkReview(project,fit,selection,heldout,suggested));
    }
    private void showSequenceWorkReview(String project,java.util.List<String> fit,java.util.List<String> selection,java.util.List<String> heldout,JSONObject suggested){
        LinearLayout form=new LinearLayout(this);form.setOrientation(LinearLayout.VERTICAL);form.addView(editor("Selected originals remain local. The gated-memory, factorized-vocabulary candidate is not activated automatically; Work checkpoints progress and assesses untouched groups.",true));
        EditText language=editor("Default source language code (und if unknown)",false);language.setText("und");form.addView(language);
        JSONObject sourceRows=state.optJSONObject("sources");java.util.LinkedHashMap<String,EditText> originalLanguages=new java.util.LinkedHashMap<>();java.util.LinkedHashMap<String,android.widget.CheckBox> annotatedSources=new java.util.LinkedHashMap<>();
        for(java.util.List<String> partition:List.of(fit,selection,heldout))for(String sourceId:partition){JSONObject row=sourceRows==null?null:sourceRows.optJSONObject(sourceId);String label=row==null?sourceId:row.optString("uri",sourceId);try{String name=Uri.parse(label).getLastPathSegment();if(name!=null)label=name.substring(name.lastIndexOf('/')+1);}catch(RuntimeException ignored){}if(label.length()>80)label=label.substring(0,80);
            TextView title=new TextView(this);title.setText((fit.contains(sourceId)?"Fit":selection.contains(sourceId)?"Selection":"Independent assessment")+" · "+label);form.addView(title);EditText sourceLanguage=editor("Original language code (blank uses default)",false);form.addView(sourceLanguage);originalLanguages.put(sourceId,sourceLanguage);
            if(row!=null&&"project".equals(row.optString("kind"))&&row.optString("conversation_id").isEmpty()){android.widget.CheckBox annotation=new android.widget.CheckBox(this);annotation.setText("Admit this exact original human-annotated CoNLL-U source");annotation.setChecked(false);form.addView(annotation);annotatedSources.put(sourceId,annotation);}
        }
        EditText roleCapacity=editor("Maximum structural role classes if annotated fitting sources selected",false);roleCapacity.setText("256");form.addView(roleCapacity);
        JSONObject cfg=suggested.optJSONObject("configuration");if(cfg==null)cfg=new JSONObject();
        TextView capacity=new TextView(this);capacity.setText(suggested.has("parameterCountAtVocabularyLimit")?String.format(Locale.ROOT,"Current physical-memory estimate: %,d parameter slots; %.0f MiB reservation. Actual training speed and quality remain unqualified.",suggested.optLong("parameterCountAtVocabularyLimit"),suggested.optLong("estimatedReservationBytes")/(double)(1L<<20)):"Architecture capacity depends on actual physical memory.");form.addView(capacity);
        EditText width=editor("Sequence width",false);width.setText(String.valueOf(cfg.optInt("width",64)));form.addView(width);EditText depth=editor("Recurrent depth",false);depth.setText(String.valueOf(cfg.optInt("depth",2)));form.addView(depth);EditText heads=editor("Attention heads (0 disables)",false);heads.setText(String.valueOf(cfg.optInt("attention_heads",4)));form.addView(heads);EditText context=editor("Context tokens",false);context.setText(String.valueOf(cfg.optInt("context",64)));form.addView(context);EditText vocab=editor("Learned vocabulary limit",false);vocab.setText(String.valueOf(cfg.optInt("vocabulary",1024)));form.addView(vocab);
        JSONArray predecessors;try{predecessors=runtime.reviewedSequenceEvolutionChoices(project);}catch(Exception unavailable){predecessors=new JSONArray();}
        final JSONArray priorChoices=predecessors;
        android.widget.ScrollView scopeScroll=new android.widget.ScrollView(this);scopeScroll.addView(form);
        AlertDialog.Builder builder=new AlertDialog.Builder(this).setTitle("Review local native communication learning").setView(scopeScroll).setNegativeButton("Cancel",null).setPositiveButton("Queue reviewed Work",null);
        if(priorChoices.length()>0)builder.setNeutralButton("Evolve reviewed predecessor",null);
        AlertDialog dialog=builder.create();
        dialog.setOnShowListener(ignored->{
            dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{try{
                JSONObject config=new JSONObject().put("width",Integer.parseInt(width.getText().toString().strip())).put("depth",Integer.parseInt(depth.getText().toString().strip())).put("attention_heads",Integer.parseInt(heads.getText().toString().strip())).put("context",Integer.parseInt(context.getText().toString().strip())).put("vocabulary",Integer.parseInt(vocab.getText().toString().strip())).put("gated_memory",true).put("factored_output",true).put("adaptive_optimizer",true);
                String code=language.getText().toString().strip();if(code.isBlank()){showNotice("Enter the source language or und for unknown sources.");return;}JSONObject perSource=new JSONObject();JSONArray annotated=new JSONArray();boolean fitAnnotated=false;for(java.util.Map.Entry<String,EditText> entry:originalLanguages.entrySet()){String selected=entry.getValue().getText().toString().strip();if(!selected.isBlank())perSource.put(entry.getKey(),selected);android.widget.CheckBox box=annotatedSources.get(entry.getKey());if(box!=null&&box.isChecked()){annotated.put(entry.getKey());fitAnnotated|=fit.contains(entry.getKey());}}
                if(annotated.length()>0&&!fitAnnotated){showNotice("A structural role candidate requires original annotated fitting sources; independent sources cannot supply fitting labels.");return;}if(fitAnnotated)config.put("structural_role_classes",Integer.parseInt(roleCapacity.getText().toString().strip()));config.put("ownerOriginalLanguageBySource",perSource).put("ownerOriginalAnnotatedSourceIds",annotated);dialog.dismiss();perform(()->new JSONObject().put("id",runtime.submitSequenceWork(project,code,fit,selection,heldout,config)),r->{select("Work");toast("Native candidate study queued");refresh();});
            }catch(Exception invalid){showNotice("Enter valid numeric configuration dimensions.");}});
            if(priorChoices.length()>0)dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(v->{
                String code=language.getText().toString().strip();if(code.isBlank()){showNotice("Enter the source language or und for mixed sources.");return;}
                JSONObject sourceOptions=new JSONObject();
                try{JSONObject perSource=new JSONObject();JSONArray annotated=new JSONArray();boolean fitAnnotated=false;
                    for(java.util.Map.Entry<String,EditText> entry:originalLanguages.entrySet()){String selected=entry.getValue().getText().toString().strip();if(!selected.isBlank())perSource.put(entry.getKey(),selected);android.widget.CheckBox box=annotatedSources.get(entry.getKey());if(box!=null&&box.isChecked()){annotated.put(entry.getKey());fitAnnotated|=fit.contains(entry.getKey());}}
                    if(annotated.length()>0&&!fitAnnotated){showNotice("Select an original annotated fitting source as well as independent annotated assessment sources.");return;}
                    if(fitAnnotated)sourceOptions.put("structural_role_classes",Integer.parseInt(roleCapacity.getText().toString().strip()));
                    sourceOptions.put("ownerOriginalLanguageBySource",perSource).put("ownerOriginalAnnotatedSourceIds",annotated);
                }catch(Exception invalid){showNotice("Enter a valid reviewed structural role capacity.");return;}
                String[] labels=new String[priorChoices.length()];
                for(int i=0;i<labels.length;i++){JSONObject prior=priorChoices.optJSONObject(i);String pin=prior.optString("checkpointSha256","");JSONObject priorConfig=prior.optJSONObject("configuration");labels[i]="Reviewed checkpoint "+pin.substring(0,Math.min(12,pin.length()))+" · "+(priorConfig==null?"":priorConfig.optInt("width")+" × "+priorConfig.optInt("depth"));}
                new AlertDialog.Builder(this).setTitle("Keep the exact predecessor and compare a successor on these fresh source groups").setItems(labels,(choice,index)->{
                    JSONObject prior=priorChoices.optJSONObject(index);if(prior==null||!alive||!started||!dialog.isShowing())return;
                    try{
                        String task=prior.getString("taskId"),digest=prior.getString("resultDigest"),checkpoint=prior.getString("checkpointSha256");
                        perform(()->runtime.reviewSequenceModel(project,"",task,digest),reviewed->{
                            if(!alive||!started||!dialog.isShowing()||!checkpoint.equals(reviewed.opt("checkpointSha256")))return;
                            try{
                                String reviewPin=ControlCognitiveTasks.requestSha256(reviewed);LinearLayout exact=form();TextView details=text(ControlNativeModelReview.describe(reviewed),14,DesignSystem.TEXT,false);details.setTextIsSelectable(true);exact.addView(details);
                                exact.addView(text("Proposed next study: "+fit.size()+" fresh fitting, "+selection.size()+" selection and "+heldout.size()+" held-out source groups. The existing native admission rechecks disjoint originals and preserves the exact predecessor. Nothing starts until you confirm.",14,DesignSystem.MUTED,true));
                                ScrollView scroll=new ScrollView(this);scroll.addView(exact);AlertDialog confirm=new AlertDialog.Builder(this).setTitle("Review exact retained predecessor").setView(scroll).setNegativeButton("Back",null).setPositiveButton("Queue reviewed successor study",(d,k)->{
                                    if(!alive||!started||!dialog.isShowing())return;
                                    dialog.dismiss();perform(()->{JSONObject fresh=runtime.reviewSequenceModel(project,"",task,digest);if(!reviewPin.equals(ControlCognitiveTasks.requestSha256(fresh)))throw new SecurityException("Reviewed predecessor changed");return new JSONObject().put("id",runtime.submitSequenceEvolutionWork(project,code,fit,selection,heldout,task,digest,sourceOptions));},r->{select("Work");toast("Predecessor-preserving architecture study queued");refresh();});
                                }).create();confirm.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);confirm.show();
                            }catch(Exception changed){showNotice("The exact predecessor review is unavailable.");}
                        });
                    }catch(Exception changed){showNotice("The selected predecessor changed.");}
                }).setNegativeButton("Cancel",null).show();
            });
        });dialog.show();
    }
    private record CorpusChoice(String id,String label){}
    private void corpusTask(boolean readings){
        JSONObject sources=state.optJSONObject("sources");
        ArrayList<CorpusChoice> choices=new ArrayList<>();
        if(sources!=null)for(java.util.Iterator<String> it=sources.keys();it.hasNext();){
            String id=it.next();JSONObject row=sources.optJSONObject(id);
            if(row==null||!"project".equals(row.opt("kind"))||!"General".equals(row.opt("project")))continue;
            String name=row.optString("uri","");
            try{String part=Uri.parse(name).getLastPathSegment();if(part!=null)name=part.substring(part.lastIndexOf('/')+1);}catch(RuntimeException invalid){}
            if(!name.toLowerCase(Locale.ROOT).endsWith(".conllu")&&!ControlCorpusAcquisition.resemblesCorpus(row.optString("text","")))continue;
            name=name.replaceAll("[\\p{Cntrl}]"," ").strip();
            if(name.length()>85)name=name.substring(0,85);
            choices.add(new CorpusChoice(id,(name.isBlank()?"Annotated text":name)+" · "+row.optString("sha256","").substring(0,Math.min(12,row.optString("sha256","").length()))));
        }
        if(choices.size()<(readings?1:3)){
            new AlertDialog.Builder(this).setTitle("Original corpus evidence required")
                .setMessage(readings?"First import original Japanese CoNLL-U fitting files containing documented UniDic lexeme readings into General. Select only material you have permission to process; no evaluation files.":
                    "First import at least two original CoNLL-U fitting files and one separate selection file into General. Use material you have permission to process. No imported model or external AI is needed.")
                .setNegativeButton("Back",null).setPositiveButton("Import a text source",(d,w)->importSource()).show();return;
        }
        choices.sort(java.util.Comparator.comparing(CorpusChoice::label).thenComparing(CorpusChoice::id));
        if(readings){
            chooseCorpusPartition(choices,"Choose original Japanese fitting sources only",1,fit->
                new AlertDialog.Builder(this).setTitle("Acquire original Japanese lexeme readings")
                    .setMessage("Process the "+fit.size()+" selected fitting source(s) locally? Only documented UniDic base-form readings with exact original token spans are admitted. Conflicting readings remain ambiguous. Do not select any evaluation file. Results are unaccepted candidates, not an installed voice or evidence of intelligibility.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Acquire locally",(d,w)->
                        perform(()->new JSONObject().put("id",runtime.submitRetainedReadings("General",fit)),r->{select("Work");toast("Japanese reading acquisition queued");refresh();})).show());
            return;
        }
        chooseCorpusPartition(choices,"Choose fitting sources",2,fit->{
            ArrayList<CorpusChoice> selectionCandidates=new ArrayList<>();
            for(CorpusChoice candidate:choices)if(!fit.contains(candidate.id()))selectionCandidates.add(candidate);
            if(selectionCandidates.isEmpty()){showNotice("Keep at least one separate source for selection.");return;}
            chooseCorpusPartition(selectionCandidates,"Choose untouched selection sources",1,selection->reviewCorpus(fit,selection));
        });
    }
    private void chooseCorpusPartition(ArrayList<CorpusChoice> choices,String title,int minimum,java.util.function.Consumer<java.util.List<String>> next){
        String[] labels=choices.stream().map(CorpusChoice::label).toArray(String[]::new);
        boolean[] checked=new boolean[labels.length];
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setMultiChoiceItems(labels,checked,(d,i,on)->checked[i]=on)
            .setNegativeButton("Cancel",null).setPositiveButton("Continue",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            ArrayList<String> selected=new ArrayList<>();
            for(int i=0;i<checked.length;i++)if(checked[i])selected.add(choices.get(i).id());
            if(selected.size()<minimum){showNotice("Select at least "+minimum+" distinct "+(minimum==1?"source.":"sources."));return;}
            dialog.dismiss();next.accept(java.util.List.copyOf(selected));
        }));
        dialog.show();
    }
    private void reviewCorpus(java.util.List<String> fit,java.util.List<String> selection){
        LinearLayout form=form();
        form.addView(text("Native acquisition uses exact retained original CoNLL-U annotations. The "+selection.size()+" selection source(s) remain separate from the "+fit.size()+" fitting sources. Results are evaluated as evidence-bound candidates; they do not activate a model, establish world facts, or authorize actions.",14,DesignSystem.MUTED,false));
        EditText language=editor("Corpus language code (en, fr, de, ja…)",false);language.setText("en");form.addView(language);
        form.addView(text("Only proceed if you have permission to process these original texts and annotations. General language competence is not established by corpus replay.",13,DesignSystem.MUTED,false));
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Acquire original language evidence").setView(form)
            .setNegativeButton("Cancel",null).setPositiveButton("Acquire locally",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String code=language.getText().toString().strip().toLowerCase(Locale.ROOT);
            if(!code.matches("[a-z]{2,3}")){language.setError("Enter a two- or three-letter language code");return;}
            dialog.dismiss();perform(()->new JSONObject().put("id",runtime.submitRetainedCorpus("General",code,fit,selection)),r->{select("Work");toast("Native corpus learning queued");refresh();});
        }));
        dialog.show();
    }
    private void selfSourceWorkspace(){new AlertDialog.Builder(this).setTitle("Control's own intelligence").setItems(new String[]{"Investigate and improve from an objective","Inspect original source"},(d,i)->{if(i==1){inspectImplementation(0);return;}EditText objective=editor("What should Control understand, repair or improve?",true);new AlertDialog.Builder(this).setTitle("Original self-improvement objective").setView(objective).setNegativeButton("Cancel",null).setNeutralButton("Use authored source checks",(dd,k)->reviewSelfSourceObjective(objective.getText().toString(),true)).setPositiveButton("Investigate",(dd,k)->reviewSelfSourceObjective(objective.getText().toString(),false)).show();}).setNegativeButton("Close",null).show();}
    private void reviewSelfSourceObjective(String objective,boolean authored){if(objective.isBlank()){showNotice("Enter the original improvement objective.");return;}perform(()->runtime.reviewSelfSourceObjective(objective,authored),scope->{try{JSONObject archive=scope.getJSONObject("archive");new AlertDialog.Builder(this).setTitle("Investigate exact own source?").setMessage("Control will inspect "+archive.getInt("selectedPrimarySourceCount")+" exact source units from this build and independently derive relevant source and candidate changes. The current kernel and files remain unchanged.").setNegativeButton("Cancel",null).setPositiveButton("Start",(d,k)->perform(()->new JSONObject().put("id",runtime.submitSelfSourceObjective(scope)),r->{select("Work");toast("Original self-improvement Work started.");refresh();})).show();}catch(Exception unavailable){showNotice("Built source scope unavailable.");}});}
    private void inspectImplementation(int start){
        perform(()->runtime.execute(new JSONObject().put("operation","architecture.sources").put("start",start).put("limit",40)),page->{
            JSONArray sources=page.optJSONArray("sources");if(sources==null||sources.length()==0){showNotice("No further source files in this build.");return;}
            ArrayList<String> labels=new ArrayList<>();for(int i=0;i<sources.length();i++){JSONObject source=sources.optJSONObject(i);labels.add(source==null?"Unavailable":source.optString("path"));}
            int count=sources.length();boolean more=page.optInt("next")<page.optInt("total_sources");if(more)labels.add("Next source page");
            new AlertDialog.Builder(this).setTitle("Exact built source").setItems(labels.toArray(new String[0]),(dialog,index)->{
                if(index==count){inspectImplementation(page.optInt("next"));return;}
                JSONObject source=sources.optJSONObject(index);if(source==null)return;
                new AlertDialog.Builder(this).setTitle("Inspect source structure?").setMessage(source.optString("path")+"\n\nThe native analyzer checks the exact built source digest. Its call relationships remain inferred until independently resolved.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Analyze",(d,w)->perform(()->{
                        JSONObject request=new JSONObject().put("operation","architecture.analyze").put("path",source.getString("path"));
                        return new JSONObject().put("id",runtime.submit(new JSONObject().put("objective","Inspect "+source.getString("path")).put("request",request)));
                    },result->{toast("Source investigation queued");refresh();})).show();
            }).setNegativeButton("Close",null).show();
        });
    }
    private void useMechanism(JSONObject descriptor){
        JSONObject domain=descriptor.optJSONObject("domain");if(domain==null){showNotice("This retained invocation lacks its exact input domain.");return;}
        LinearLayout content=form();content.addView(text("Execute the retained native component within its qualified numerical domain.",14,DesignSystem.MUTED,false));gap(content,12);
        java.util.LinkedHashMap<String,EditText> fields=new java.util.LinkedHashMap<>();
        for(java.util.Iterator<String> it=domain.keys();it.hasNext();){String name=it.next();EditText input=editor(name+" · "+domain.opt(name),false);fields.put(name,input);content.addView(input);gap(content,10);}
        taskDialog("Use "+descriptor.optString("skill_id","native mechanism"),content,"Execute",()->{
            try{JSONObject request=new JSONObject(descriptor.toString()),inputs=new JSONObject();
                for(java.util.Map.Entry<String,EditText> entry:fields.entrySet())inputs.put(entry.getKey(),Long.parseLong(entry.getValue().getText().toString().strip()));
                request.put("inputs",inputs);perform(()->new JSONObject().put("id",runtime.submit(new JSONObject().put("objective","Use "+descriptor.optString("skill_id","native mechanism")).put("request",request))),result->{toast("Native execution queued");refresh();});
            }catch(Exception invalid){throw new IllegalArgumentException("Enter an integer for each declared input");}
        });
    }
    private EditText editor(String hint,boolean multi){
        EditText e=new EditText(this);e.setTextColor(DesignSystem.TEXT);e.setHintTextColor(DesignSystem.MUTED);e.setTextSize(15);e.setHint(hint);e.setPadding(dp(12),dp(10),dp(12),dp(10));e.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,DesignSystem.EDGE,12));e.setSingleLine(!multi);
        if(multi){e.setMinLines(3);e.setMaxLines(9);e.setGravity(Gravity.TOP|Gravity.START);e.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE|android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);}e.setContentDescription(hint);return e;
    }
    private LinearLayout form(){LinearLayout content=DesignSystem.vertical(this);content.setPadding(dp(22),dp(10),dp(22),dp(4));return content;}
    private AlertDialog taskDialog(String title,LinearLayout content,String action,Runnable run){
        ScrollView scroll=new ScrollView(this);scroll.addView(content);AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setView(scroll).setNegativeButton("Cancel",null).setPositiveButton(action,null).create();
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(button->{try{run.run();dialog.dismiss();}catch(IllegalArgumentException invalid){toast(invalid.getMessage());}}));dialog.show();return dialog;
    }
    private void linearTask(){
        LinearLayout content=form();content.addView(text("Enter one equation per line: its coefficients, then = and the right-hand value. Exact fractions are supported.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText name=editor("Task name",false);name.setText("Solve a linear system");content.addView(name);gap(content,12);EditText names=editor("Variable names, separated by spaces",false);content.addView(names);gap(content,12);EditText equations=editor("2 1 = 7\n1 -1 = 2",true);content.addView(equations);gap(content,10);
        content.addView(text("The result includes exact residual checks and identifies inconsistent or underdetermined systems.",12,DesignSystem.MUTED,false));
        taskDialog("System of equations",content,"Start task",()->{
            try{
                JSONArray matrix=new JSONArray(),rhs=new JSONArray();int columns=-1;
                for(String line:equations.getText().toString().strip().split("\\R")){
                    if(line.isBlank())continue;String[] halves=line.split("=",-1);if(halves.length!=2||halves[1].isBlank())throw new IllegalArgumentException("Each line needs coefficients = value.");
                    String[] coefficients=halves[0].trim().split("[\\s,;]+");if(columns<0)columns=coefficients.length;if(columns!=coefficients.length||columns==0)throw new IllegalArgumentException("Every equation needs the same number of coefficients.");
                    JSONArray row=new JSONArray();for(String coefficient:coefficients){if(!exactNumber(coefficient))throw new IllegalArgumentException("Use integers or fractions such as 1/3.");row.put(coefficient);}String value=halves[1].trim();if(!exactNumber(value))throw new IllegalArgumentException("Use one exact value after each = sign.");matrix.put(row);rhs.put(value);
                }
                if(matrix.length()==0)throw new IllegalArgumentException("Enter at least one equation.");JSONArray variables=new JSONArray();String variablesText=names.getText().toString().trim();
                if(variablesText.isEmpty()){for(int i=0;i<columns;i++)variables.put("x"+(i+1));}else{String[] supplied=variablesText.split("[\\s,;]+");if(supplied.length!=columns)throw new IllegalArgumentException("Supply one name for each coefficient column.");for(String variable:supplied)variables.put(variable);}
                submit(name.getText().toString().trim(),new JSONObject().put("operation","reasoning.solve_linear").put("matrix",matrix).put("rhs",rhs).put("names",variables),true);
            }catch(org.json.JSONException impossible){throw new IllegalArgumentException("The equation task could not be constructed.");}
        });
    }
    private static boolean exactNumber(String value){return value.matches("[+-]?[0-9]+(?:/[+-]?[0-9]+)?")&&!value.matches(".*/[+-]?0+");}
    private void deductionTask(){
        LinearLayout content=form();content.addView(text("Supply observed facts and explicit rules. A query may be supported, refuted, conflicted or unknown. Every conclusion retains its proof.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText objective=editor("Objective",false),origin=editor("Source identity or exact revision",false),facts=editor("Facts, one per line: depends(Control,Files)",true),rules=editor("Rules, one per line: needs(?x,?y) <- depends(?x,?y)",true),queries=editor("Queries, one per line: needs(Control,Files)",true);
        for(EditText field:new EditText[]{objective,origin,facts,rules,queries}){content.addView(field);gap(content,12);}content.addView(text("Use !predicate(value) for explicit negation and ?name for rule variables. Separate multiple premises with &. A missing fact remains unknown.",12,DesignSystem.MUTED,false));
        taskDialog("Facts, rules & proof",content,"Investigate",()->{
            try{
                String revision=origin.getText().toString().trim();if(revision.isBlank())throw new IllegalArgumentException("Give the facts a source identity.");JSONArray evidence=new JSONArray(),principles=new JSONArray(),questions=new JSONArray();int f=0,r=0;
                for(String line:facts.getText().toString().split("\\R"))if(!line.isBlank())evidence.put(new JSONObject().put("id","fact-"+(++f)).put("atom",parseAtom(line.trim(),false)).put("source",new JSONObject().put("id",revision).put("kind","observation").put("revision",revision)));
                for(String line:rules.getText().toString().split("\\R"))if(!line.isBlank()){
                    String[] halves=line.split("<-",-1);if(halves.length!=2)throw new IllegalArgumentException("Each rule needs conclusion <- premises.");JSONArray premises=new JSONArray();for(String premise:halves[1].split("&",-1))premises.put(parseAtom(premise.trim(),true));principles.put(new JSONObject().put("id","rule-"+(++r)).put("if",premises).put("then",parseAtom(halves[0].trim(),true)));
                }
                for(String line:queries.getText().toString().split("\\R"))if(!line.isBlank())questions.put(parseAtom(line.trim(),false));if(evidence.length()==0||questions.length()==0)throw new IllegalArgumentException("Supply at least one fact and one query.");
                submit(objective.getText().toString().trim().isEmpty()?"Investigate facts and rules":objective.getText().toString().trim(),new JSONObject().put("operation","reasoning.deduce").put("facts",evidence).put("rules",principles).put("queries",questions),true);
            }catch(org.json.JSONException impossible){throw new IllegalArgumentException("The reasoning task could not be constructed.");}
        });
    }
    private static JSONObject parseAtom(String source,boolean variables)throws org.json.JSONException{
        boolean negative=source.startsWith("!");if(negative)source=source.substring(1).trim();java.util.regex.Matcher m=java.util.regex.Pattern.compile("([\\p{L}_][\\p{L}\\p{N}_.-]*)\\((.*)\\)").matcher(source);
        if(!m.matches())throw new IllegalArgumentException("Use predicate(value, value) for each fact, premise or query.");JSONArray args=new JSONArray();String values=m.group(2).trim();
        if(!values.isEmpty())for(String token:values.split(",",-1)){String value=token.trim();if(value.isEmpty()||value.contains("(")||value.contains(")")||(!variables&&value.startsWith("?")))throw new IllegalArgumentException("Facts and queries require concrete values; variables belong in rules.");args.put(value);}return new JSONObject().put("predicate",m.group(1)).put("args",args).put("negative",negative);
    }
    private void sourceTask(){
        LinearLayout content=form();content.addView(text("Build a structural symbol, dependency and call graph. Candidate call edges remain distinct from compiler-established resolution.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText path=editor("Source path",false),language=editor("Language",false),revision=editor("Exact revision or source identity",false),source=editor("Source text",true);for(EditText field:new EditText[]{path,language,revision,source}){content.addView(field);gap(content,12);}
        taskDialog("Source structure",content,"Analyze",()->{
            String text=source.getText().toString();if(text.isBlank()||path.getText().toString().isBlank())throw new IllegalArgumentException("Provide a source path and its actual contents.");
            try{JSONObject file=new JSONObject().put("path",path.getText().toString().trim()).put("language",language.getText().toString().trim()).put("source",text).put("revision",revision.getText().toString().trim());submit("Understand "+path.getText().toString().trim(),new JSONObject().put("operation","reasoning.analyze_source").put("files",new JSONArray().put(file)),true);}
            catch(org.json.JSONException invalid){throw new IllegalArgumentException("The source task could not be constructed.");}
        });
    }
    private void constructMechanism(){
        LinearLayout content=form();content.addView(text("Construct a native executable relationship from integer examples. Supply separate, unfamiliar validation cases and the explicit input ranges where the mechanism should operate.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText skill=editor("Mechanism name",false),project=editor("Project",false),domain=editor("Inputs, one per line: name minimum maximum",true),examples=editor("Construction cases: input1, input2 -> output",true),validation=editor("Separate validation cases: input1, input2 -> output",true);
        for(EditText field:new EditText[]{skill,project,domain,examples,validation}){content.addView(field);gap(content,12);}content.addView(text("Inputs in each case follow the order declared above. Validation inputs must differ from construction inputs. A successful result establishes only the tested mechanism and declared domain; it does not establish general intelligence.",12,DesignSystem.MUTED,false));
        taskDialog("Construct a reusable mechanism",content,"Construct & verify",()->{
            try{
                String name=skill.getText().toString().trim();if(name.isBlank())throw new IllegalArgumentException("Give the mechanism a name.");ArrayList<String> variableNames=new ArrayList<>();JSONObject bounds=new JSONObject();JSONArray variables=new JSONArray();
                for(String line:domain.getText().toString().split("\\R"))if(!line.isBlank()){
                    String[] parts=line.trim().split("[\\s,;]+");if(parts.length!=3||!parts[0].matches("[A-Za-z_][A-Za-z0-9_]*")||variableNames.contains(parts[0]))throw new IllegalArgumentException("Declare each distinct input as name minimum maximum.");
                    long low=safeInteger(parts[1]),high=safeInteger(parts[2]);if(low>high)throw new IllegalArgumentException("Each input minimum must be no greater than its maximum.");variableNames.add(parts[0]);variables.put(parts[0]);bounds.put(parts[0],new JSONArray().put(low).put(high));
                }
                if(variableNames.isEmpty())throw new IllegalArgumentException("Declare at least one input and its range.");JSONArray construction=parseCases(examples.getText().toString(),variableNames,bounds),assessment=parseCases(validation.getText().toString(),variableNames,bounds);
                if(construction.length()==0||assessment.length()==0)throw new IllegalArgumentException("Supply construction examples and separate validation cases.");String projectName=project.getText().toString().trim();
                submit("Construct "+name,new JSONObject().put("operation","competence.construct").put("skill_id",name).put("project",projectName.isBlank()?"General":projectName).put("variables",variables).put("examples",construction).put("validation",assessment).put("domain",bounds),false);
            }catch(org.json.JSONException impossible){throw new IllegalArgumentException("The mechanism task could not be constructed.");}
        });
    }
    private static long safeInteger(String value){try{long number=Long.parseLong(value);if(number < -9007199254740991L||number>9007199254740991L)throw new NumberFormatException();return number;}catch(NumberFormatException invalid){throw new IllegalArgumentException("Use exact integers between −9007199254740991 and 9007199254740991 for this mechanism.");}}
    private static JSONArray parseCases(String source,ArrayList<String> names,JSONObject bounds)throws org.json.JSONException{
        JSONArray cases=new JSONArray();for(String line:source.split("\\R"))if(!line.isBlank()){
            String[] halves=line.split("->",-1);if(halves.length!=2)throw new IllegalArgumentException("Each case needs input values -> output.");String[] values=halves[0].trim().split("[\\s,;]+");if(values.length!=names.size())throw new IllegalArgumentException("Every case needs one value for each declared input.");JSONObject inputs=new JSONObject();
            for(int i=0;i<values.length;i++){long number=safeInteger(values[i]);JSONArray interval=bounds.getJSONArray(names.get(i));if(number<interval.getLong(0)||number>interval.getLong(1))throw new IllegalArgumentException("Every case must lie within the declared input ranges.");inputs.put(names.get(i),number);}cases.put(new JSONObject().put("inputs",inputs).put("output",safeInteger(halves[1].trim())));
        }return cases;
    }
    private void inventInterfaceTask(){
        LinearLayout content=form();content.addView(text("Describe the intended user task, its data and behavior. Control will derive and assess a native mechanism, compose an interface according to its information structure, and generate interactive local source with an asynchronous worker. Rendering and actual device qualification remain separate.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText objective=editor("Describe the application objective and interactions",true);content.addView(objective);
        taskDialog("Invent an interactive interface",content,"Derive and construct",()->{
            String goal=objective.getText().toString().strip();if(goal.isEmpty())throw new IllegalArgumentException("Describe the intended interaction.");
            perform(()->new JSONObject().put("id",runtime.submitInventedInterface(goal)),result->{select("Work");toast("Objective-derived interface construction queued");refresh();});
        });
    }
    private void inventMechanismTask(){
        LinearLayout content=form();content.addView(text("Describe a constructive computational objective and its behavior, rather than choosing an existing application operation. Control proposes a relational contract, generates an owned native program and source files, and derives prospective cases. Host and independent validation are still required.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText objective=editor("Describe the intended behavior and constraints",true);content.addView(objective);
        taskDialog("Invent a mechanism",content,"Derive and construct",()->{
            String goal=objective.getText().toString().strip();if(goal.isEmpty())throw new IllegalArgumentException("Describe the intended behavior.");
            perform(()->new JSONObject().put("id",runtime.submitInventedMechanism(goal)),result->{select("Work");toast("Objective-derived mechanism construction queued");refresh();});
        });
    }
    private void advancedTask(){
        LinearLayout content=form();content.addView(text("For development and reproducible experiments, submit an exact typed native request. No shell command or external intelligence is invoked.",14,DesignSystem.MUTED,false));gap(content,12);EditText objective=editor("Objective",false),payload=editor("Typed request JSON",true);content.addView(objective);gap(content,12);content.addView(payload);
        taskDialog("Typed native task",content,"Submit",()->{
            try{JSONObject request=new JSONObject(payload.getText().toString());String operation=request.optString("operation",request.optString("op"));if(operation.isBlank())throw new IllegalArgumentException("The request needs an operation.");submit(objective.getText().toString().trim(),request,operation.startsWith("reasoning.")||"foundation.inspect".equals(operation));}
            catch(org.json.JSONException invalid){throw new IllegalArgumentException("The request must be a JSON object.");}
        });
    }
    private void submit(String objective,JSONObject request,boolean replaySafe){
        perform(()->{JSONObject task=new JSONObject().put("objective",objective.isBlank()?operationLabel(request.optString("operation")):objective).put("request",request).put("dependencies",new JSONArray()).put("resources",new JSONArray()).put("replaySafe",replaySafe);return new JSONObject().put("id",runtime.submit(task));},result->{select("Work");toast("Task queued");refresh();});
    }
    private NexusOperationalPanel nexusOperationalPanel;
    private ControlOfficeRevisionPanel officeRevisionPanel;
    private ControlBinaryInspectionPanel binaryInspectionPanel;
    private ControlBinaryInspectionPanel binaryInspectionPanel(){
        if(binaryInspectionPanel==null)binaryInspectionPanel=new ControlBinaryInspectionPanel(this,reads,()->{if(nextImportRequest>0xffff)throw new IllegalStateException("Reopen the workspace to select another file.");return nextImportRequest++;},()->alive&&started,this::showNotice,(title,report,preview)->showResult(title,report,null,preview));
        return binaryInspectionPanel;
    }
    private ControlOfficeRevisionPanel officeRevisionPanel(){
        if(officeRevisionPanel==null)officeRevisionPanel=new ControlOfficeRevisionPanel(this,reads,()->{if(nextImportRequest>0xffff)throw new IllegalStateException("Reopen the workspace to select another Office document.");return nextImportRequest++;},()->alive&&started,this::showNotice,runtime);
        return officeRevisionPanel;
    }
    private NexusOperationalPanel nexusOperationalPanel(){
        if(nexusOperationalPanel==null)nexusOperationalPanel=new NexusOperationalPanel(this,reads,()->{if(nextImportRequest>0xffff)throw new IllegalStateException("Reopen the workspace to select another Nexus source.");return nextImportRequest++;},()->alive&&started,this::showNotice,runtime);
        return nexusOperationalPanel;
    }
    private void importSource(){
        new AlertDialog.Builder(this).setTitle("Sources and Knowledge").setItems(new String[]{"Import local text source","Ask about Nexus source","Publish signed Knowledge to Nexus","Analyze or revise an Office document","Inspect or compare software files"},(d,w)->{
            if(w==0){chooseTextImportProject();return;}
            if(!alive||!started||runtime==null||pendingImportRequest!=-1||pendingRepositoryRequest!=-1||readingImport||nexusOperationalPanel!=null&&nexusOperationalPanel.pending()||officeRevisionPanel!=null&&officeRevisionPanel.pending()||binaryInspectionPanel!=null&&binaryInspectionPanel.pending()){showNotice("Finish the current source action first.");return;}
            if(w==1)nexusOperationalPanel().startRead();else if(w==2)nexusOperationalPanel().startWrite(currentConversationProject());else if(w==3)officeRevisionPanel().start();else binaryInspectionPanel().start();
        }).setNegativeButton("Cancel",null).show();
    }
    private int nextImportRequest=IMPORT_SOURCE,pendingImportRequest=-1,restoredImportFloor=IMPORT_SOURCE;
    private String pendingImportProject="";
    private volatile boolean readingImport,repositoryImporting;
    private int pendingRepositoryRequest=-1;
    private AlertDialog repositoryProgress;
    private void chooseTextImportProject(){
        if(!alive||!started||runtime==null)return;
        EditText project=editor("Destination project",false);
        project.setText(currentConversationProject());
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Import a text source")
            .setMessage("Choose the exact destination project for a UTF-8 document up to 8 MiB. Its private source copy will be retained independently of any conversation.")
            .setView(project).setNegativeButton("Cancel",null)
            .setNeutralButton("Existing projects",(d,w)->chooseWorkProject("Import text",this::confirmTextImportProject))
            .setPositiveButton("Select document",null).create();
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(w->{
            String name=project.getText().toString().strip();
            // The same names as ordinary Chat projects, not the Memory wildcard.
            if(!exactWorkProject(name)||!name.matches("[A-Za-z0-9_. -]{1,80}")){
                project.setError("Enter a project name of up to 80 letters, numbers, spaces or . _ -");return;
            }
            dialog.dismiss();pickSource(name);
        }));
        dialog.show();
    }
    private void confirmTextImportProject(String project){
        if(!alive||!started||runtime==null||!exactWorkProject(project))return;
        new AlertDialog.Builder(this).setTitle("Import text into "+project+"?")
            .setMessage("Choose one UTF-8 text document up to 8 MiB. Its private project copy will remain even if you delete a conversation.")
            .setNegativeButton("Cancel",null).setPositiveButton("Select document",(d,w)->pickSource(project)).show();
    }
    private void pickSource(String project){
        if(!alive||!started||runtime==null||!exactWorkProject(project))return;
        if(pendingImportRequest!=-1||pendingRepositoryRequest!=-1||readingImport||nexusOperationalPanel!=null&&nexusOperationalPanel.pending()||officeRevisionPanel!=null&&officeRevisionPanel.pending()||binaryInspectionPanel!=null&&binaryInspectionPanel.pending()){showNotice("Finish the current source import first.");return;}
        // Android activity results have a 16-bit request code. Never reuse a
        // consumed code in this workspace, including after recreation.
        if(nextImportRequest>0xffff){showNotice("Reopen the workspace to select another document.");return;}
        Intent choose=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        pendingImportRequest=nextImportRequest++;pendingImportProject=project;
        try{startActivityForResult(choose,pendingImportRequest);}
        catch(RuntimeException unavailable){pendingImportRequest=-1;pendingImportProject="";showNotice("No document picker is available.");}
    }
    private void pickRepositoryFolder(){
        if(!alive||!started||runtime==null)return;
        if(pendingImportRequest!=-1||pendingRepositoryRequest!=-1||readingImport||nexusOperationalPanel!=null&&nexusOperationalPanel.pending()||officeRevisionPanel!=null&&officeRevisionPanel.pending()||binaryInspectionPanel!=null&&binaryInspectionPanel.pending()){showNotice("Finish the current source import first.");return;}
        if(nextImportRequest>0xffff){showNotice("Reopen Native Work to select another folder.");return;}
        new AlertDialog.Builder(this).setTitle("Review repository folder")
            .setMessage("Select a folder you own or have permission to process. Control first reviews its inventory. No original file will be opened until you approve the text-source snapshot. Credentials, version-control metadata and non-text files are reported as omitted.")
            .setNegativeButton("Cancel",null).setPositiveButton("Select folder",(d,w)->{
                if(!alive||!started||readingImport||pendingRepositoryRequest!=-1)return;
                Intent choose=new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                pendingRepositoryRequest=nextImportRequest++;
                try{startActivityForResult(choose,pendingRepositoryRequest);}
                catch(RuntimeException unavailable){pendingRepositoryRequest=-1;showNotice("No repository folder picker is available.");}
            }).show();
    }
    private boolean readableRepository(Uri uri){
        try{return uri!=null&&"content".equals(uri.getScheme())&&android.provider.DocumentsContract.isTreeUri(uri)&&
            checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;}
        catch(RuntimeException unavailable){return false;}
    }
    private void receiveRepositoryFolder(int code,int result,Intent data){
        if(code!=pendingRepositoryRequest)return;
        pendingRepositoryRequest=-1;
        if(!alive||!started||result!=RESULT_OK)return;
        Uri uri=data==null?null:data.getData();
        reviewRepositoryInventory(uri,null);
    }
    private void reviewRepositoryInventory(Uri uri,FolderBundle.Summary restored){
        if(!alive||!started||runtime==null||readingImport||!readableRepository(uri)){
            showNotice("The selected read-only folder grant is unavailable.");return;
        }
        readingImport=true;repositoryImporting=true;showNotice("Reviewing repository file names and metadata locally.");
        try{reads.execute(()->{
            RepositoryFolderIntake.Inventory inventory=null;FolderDocuments tree=null;
            try{
                tree=restored==null?new FolderDocuments(this,uri):new FolderDocuments(this,uri,restored);
                inventory=RepositoryFolderIntake.inventory(tree,tree.rootId,()->alive&&repositoryImporting&&readableRepository(uri));
                if(restored!=null&&!RepositoryFolderIntake.matchesRestored(inventory,restored.restored))inventory=null;
            }catch(Exception unavailable){}
            final FolderDocuments admitted=tree;final RepositoryFolderIntake.Inventory reviewed=inventory;
            ui.post(()->{
                readingImport=false;repositoryImporting=false;
                if(!alive||!started)return;
                if(reviewed==null){showNotice(restored==null?"A complete read-only inventory could not be verified. No file was imported.":
                    "The live restored folder no longer matches the original verified manifest or grant. No file was imported. Select a fresh repository folder to review its current contents.");return;}
                if(reviewed.files().isEmpty()){showNotice("No recognized textual repository sources were found. No file was imported.");return;}
                showNotice("");reviewRepositoryFolder(uri,admitted,reviewed,restored);
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){readingImport=false;repositoryImporting=false;showNotice("Could not start repository review.");}
    }
    private void reviewRepositoryFolder(Uri uri,FolderDocuments tree,RepositoryFolderIntake.Inventory inventory,FolderBundle.Summary restored){
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(20),dp(10),dp(20),dp(10));
        form.addView(text(inventory.files().size()+" text files · "+inventory.directories().size()+" folders · "+inventory.omissions().size()+" omitted entries",16,DesignSystem.TEXT,true));
        form.addView(text(inventory.knownBytes()+" known bytes"+(inventory.unknownExtents()>0?" · "+inventory.unknownExtents()+" unknown extents":"")+
            ". Original bytes will be retained in the private source store. The index is durable and read-only; unsupported text structure remains explicitly unresolved. This does not authenticate a Git revision.",13,DesignSystem.MUTED,false));
        EditText project=editor("Project",false);project.setText("General");
        EditText repository=editor("Repository identifier",false),revision=editor("Exact revision or snapshot label",false),
            moduleRoot=editor("Python import root (optional; . = selected folder)",false);
        if(restored!=null){
            repository.setText(restored.root);revision.setText("verified-folder:"+restored.restored.manifestSha256());revision.setEnabled(false);
            form.addView(text("Original restored folder manifest locked. Each imported source must match its verified original bytes. This is not a Git commit authentication.",13,DesignSystem.MUTED,false));
        }
        form.addView(project);form.addView(repository);form.addView(revision);form.addView(moduleRoot);
        android.widget.ScrollView scroll=new android.widget.ScrollView(this);scroll.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Import and index reviewed snapshot").setView(scroll)
            .setNeutralButton("Review inventory",null).setNegativeButton("Cancel",null).setPositiveButton("Import and index",null).create();
        dialog.setOnShowListener(ignored->{
            dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(v->{
                ArrayList<String> rows=new ArrayList<>();
                for(var entry:inventory.files())rows.add("Import: "+entry.path());
                for(var omitted:inventory.omissions())rows.add("Omitted: "+omitted.path()+" · "+omitted.reason());
                new AlertDialog.Builder(this).setTitle("Reviewed file inventory").setItems(rows.toArray(new String[0]),null)
                    .setPositiveButton("Close",null).show();
            });
            dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
                if(!alive||!started||readingImport||!readableRepository(uri)){showNotice("The reviewed folder grant is no longer available.");return;}
                String scope=project.getText().toString().strip(),repo=repository.getText().toString().strip(),rev=revision.getText().toString().strip(),root=moduleRoot.getText().toString().strip();
                if(scope.isBlank()||repo.isBlank()||rev.isBlank()){showNotice("Enter a project, repository and revision label.");return;}
                try{
                    java.util.HashSet<String> moduleIds=new java.util.HashSet<>();
                    for(var entry:inventory.files()){
                        String module=RepositoryFolderIntake.module(entry.path(),root);
                        if(!module.isEmpty()&&!moduleIds.add(module))throw new IllegalArgumentException("duplicate module identity");
                    }
                    if(!root.isBlank()&&moduleIds.isEmpty()){showNotice("No Python module identities match that import root. Correct it or leave it blank.");return;}
                    if(inventory.largestKnown()>RepositoryFolderIntake.currentStagingAllowance()||inventory.knownBytes()>getNoBackupFilesDir().getUsableSpace()/2){
                        showNotice("The reviewed source snapshot exceeds current staging memory or available storage. No file was imported.");return;}
                }catch(Exception invalid){showNotice("The optional Python import root is invalid or maps duplicate modules.");return;}
                dialog.dismiss();importRepositoryFolder(uri,tree,inventory,scope,repo,rev,root,restored);
            });
        });
        dialog.show();
    }
    private void importRepositoryFolder(Uri uri,FolderDocuments tree,RepositoryFolderIntake.Inventory inventory,String project,String repository,String revision,String moduleRoot,FolderBundle.Summary restored){
        readingImport=true;repositoryImporting=true;
        repositoryProgress=new AlertDialog.Builder(this).setTitle("Importing repository sources")
            .setMessage("Reading exact reviewed files into their private project, then queuing durable native indexing.")
            .setNegativeButton("Cancel",(d,w)->repositoryImporting=false).setCancelable(false).create();repositoryProgress.show();
        try{reads.execute(()->{
            ArrayList<ControlRepositoryAcquisition.Selection> sources=new ArrayList<>();
            String issue="",failedPath="",taskId="";boolean submissionStarted=false;
            try{
                java.util.function.BooleanSupplier active=()->alive&&repositoryImporting&&readableRepository(uri);
                for(var entry:inventory.files()){
                    failedPath=entry.path();
                    if(!active.getAsBoolean())throw new InterruptedException("Repository selection ended");
                    RepositoryFolderIntake.Original original=restored==null?RepositoryFolderIntake.read(tree,entry,active):
                        RepositoryFolderIntake.readRestored(tree,entry,restored.restored,active);
                    if(!active.getAsBoolean())throw new InterruptedException("Repository selection ended");
                    if(original.bytes()>getNoBackupFilesDir().getUsableSpace()/2)throw new java.io.IOException("Insufficient source storage");
                    JSONObject receipt=runtime.retainRepositoryFile(project,repository,revision,entry.path(),original.text(),original.sha256());
                    JSONObject retained=receipt.optJSONObject("receipt");
                    if(!original.sha256().equals(receipt.opt("sha256"))||!"project".equals(receipt.opt("retention"))||
                        retained==null||!Boolean.TRUE.equals(retained.opt("committed")))
                        throw new java.io.IOException("Original source retention was not confirmed");
                    sources.add(new ControlRepositoryAcquisition.Selection(receipt.getString("source_id"),revision,original.sha256(),entry.path(),RepositoryFolderIntake.module(entry.path(),moduleRoot)));
                }
                failedPath="";
                if(!inventory.same(RepositoryFolderIntake.inventory(tree,tree.rootId,active)))throw new java.io.IOException("Folder inventory changed during acquisition");
                if(!active.getAsBoolean())throw new InterruptedException("Repository selection ended");
                submissionStarted=true;taskId=runtime.submitRetainedRepository(project,repository,revision,java.util.List.copyOf(sources));
            }catch(InterruptedException stopped){issue="Import stopped. Confirmed individual source copies were retained; no partial snapshot was queued.";}
            catch(java.nio.charset.CharacterCodingException invalid){issue="A selected source is not valid UTF-8. Confirmed source copies were preserved; no partial snapshot was queued.";}
            catch(Exception unavailable){issue=submissionStarted?"Index submission was not confirmed. Inspect Native Work before trying again; the confirmed source copies were preserved.":"The complete reviewed snapshot could not be confirmed. Existing and individually confirmed source copies were preserved; no partial snapshot was queued."; }
            final String resultId=taskId,resultIssue=issue,resultPath=failedPath;final int imported=sources.size();
            ui.post(()->{
                readingImport=false;repositoryImporting=false;
                if(repositoryProgress!=null){repositoryProgress.dismiss();repositoryProgress=null;}
                if(!alive||!started)return;
                if(!resultId.isEmpty()){select("Work");showNotice("Exact repository snapshot retained: "+imported+" files. Native indexing queued.");refresh();return;}
                showNotice(resultIssue+" Confirmed files: "+imported+" of "+inventory.files().size()+(resultPath.isEmpty()?"":". Last reviewed path: "+resultPath));refresh();
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){
            repositoryImporting=false;readingImport=false;if(repositoryProgress!=null){repositoryProgress.dismiss();repositoryProgress=null;}
            showNotice("Repository import could not start.");
        }
    }
    private boolean readableSource(Uri uri){
        try{
            return uri!=null&&"content".equals(uri.getScheme())&&uri.getAuthority()!=null&&!uri.getAuthority().isBlank()
                &&android.provider.DocumentsContract.isDocumentUri(this,uri)
                &&checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),
                    Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;
        }catch(RuntimeException unavailable){return false;}
    }
    private record SourceImport(JSONObject report,String issue){}
    /** The receipt establishes the actual source write, not inferred meaning
     * or project identity by itself. Match exactly one current source in the
     * explicitly requested project, including its original hash and revision. */
    static boolean confirmedImportReceipt(JSONObject report){
        if(report==null)return false;
        JSONObject receipt=report.optJSONObject("receipt");
        JSONArray affected=receipt==null?null:receipt.optJSONArray("affected");
        return receipt!=null&&Boolean.TRUE.equals(receipt.opt("ok"))&&Boolean.TRUE.equals(receipt.opt("committed"))
            &&"source.put".equals(receipt.opt("kind"))&&"project".equals(report.opt("retention"))
            &&report.opt("source_id") instanceof String id&&!id.isBlank()&&id.length()<=200
            &&affected!=null&&affected.length()==1&&id.equals(affected.opt(0))
            &&report.opt("sha256") instanceof String digest&&digest.matches("[0-9a-f]{64}");
    }
    static boolean sameImportedSource(JSONObject report,JSONObject source){
        return confirmedImportReceipt(report)&&source!=null&&ControlDocumentObjectiveWork.SOURCE_KIND.equals(source.opt("sourceKind"))
            &&report.opt("source_id").equals(source.opt("sourceRoot"))&&report.opt("sha256").equals(source.opt("sourceSha256"))
            &&report.opt("sha256").equals(source.opt("sourceRevision"));
    }
    static JSONObject confirmedRetainedImport(JSONObject report,JSONArray projectSources){
        JSONObject found=null;
        if(!confirmedImportReceipt(report))return null;
        for(int i=0;projectSources!=null&&i<projectSources.length();i++){
            JSONObject source=projectSources.optJSONObject(i);
            if(!sameImportedSource(report,source))continue;
            if(found!=null)return null; // ambiguous duplicate identity, never claim a scope match
            found=source;
        }
        return found;
    }
    private SourceImport readSelectedSource(Uri uri,String project){
        String issue="Could not read the selected document. Select a readable text file and try again.";
        try{
            if(!exactWorkProject(project)||!readingImport||!readableSource(uri)||Thread.currentThread().isInterrupted())return new SourceImport(null,issue);
            ByteArrayOutputStream bytes=new ByteArrayOutputStream();
            try(InputStream input=getContentResolver().openInputStream(uri)){
                if(input==null)return new SourceImport(null,issue);
                byte[] buffer=new byte[32768];int count;
                while((count=input.read(buffer))!=-1){
                    if(count==0||!readingImport||Thread.currentThread().isInterrupted())return new SourceImport(null,issue);
                    if(bytes.size()+count>8*1024*1024)return new SourceImport(null,"This text import has an 8 MiB staging allowance. Keep larger sources in the existing Nexus Library.");
                    bytes.write(buffer,0,count);
                }
            }
            if(bytes.size()==0)return new SourceImport(null,"The selected document is empty. Choose a nonempty UTF-8 text file.");
            byte[] original=bytes.toByteArray();String source;
            try{source=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(original)).toString();}
            catch(java.nio.charset.CharacterCodingException invalid){return new SourceImport(null,"Choose a UTF-8 text document.");}
            StringBuilder hash=new StringBuilder();
            for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(original))hash.append(String.format(Locale.ROOT,"%02x",b&255));
            JSONObject request=new JSONObject().put("operation","source.acquire").put("content",source)
                .put("title",uri.getLastPathSegment()).put("uri",uri.toString()).put("sha256",hash.toString()).put("retention","project").put("project",project);
            if(!readableSource(uri)||!readingImport||Thread.currentThread().isInterrupted())return new SourceImport(null,issue);
            // A storage error can occur after a partial commit. Do not retry
            // automatically or echo provider/runtime diagnostics into the UI.
            issue="Text import not confirmed. Check "+project+" before trying again.";
            JSONObject report=runtime.execute(request);
            if(report==null||report.has("ok")&&!Boolean.TRUE.equals(report.opt("ok"))
                ||!hash.toString().equals(report.opt("sha256")))return new SourceImport(null,issue);
            report.put("hostRequestedProject",project);
            JSONObject matched=null;
            // Keep the original write receipt even when the subsequent scope
            // read is unavailable; a successful write must never be replayed automatically.
            try{matched=confirmedRetainedImport(report,runtime.reviewedParallelDocumentChoices(project));}
            catch(Exception unavailable){/* exact scope not observed */}
            if(matched!=null){
                report.put("project",project).put("hostVerifiedRetainedProject",project)
                    .put("hostReviewedRetainedSource",matched);
                if(ControlContractWork.looksLikeSource(source))report.put("reviewableOriginalOpenApi",true);
                if(ControlRepositoryDifferentialStudy.looksLikeRepositorySnapshot(source))report.put("reviewableOriginalRepositorySnapshot",true);
            }
            return new SourceImport(report,null);
        }catch(Exception unavailable){return new SourceImport(null,issue);}
    }
    private void receiveSource(int code,int result,Intent data){
        if(code!=pendingImportRequest){
            if(alive&&started&&result==RESULT_OK&&code<restoredImportFloor&&nextImportRequest==restoredImportFloor)
                showNotice("This selection expired when the workspace reopened. Select the text document again.");
            return;
        }
        final String project=pendingImportProject;pendingImportProject="";pendingImportRequest=-1;
        if(!alive||!started)return;
        if(result!=RESULT_OK){showNotice("Selection canceled. No document was imported.");return;}
        if(!exactWorkProject(project)){showNotice("This project's selection expired. Select its destination and document again.");return;}
        if(runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        final Uri uri;
        try{uri=data==null?null:data.getData();}
        catch(RuntimeException malformed){showNotice("Document selection unavailable. Please choose the file again.");return;}
        if(uri==null){showNotice("No document was returned. Please select a text file.");return;}
        readingImport=true;
        try{reads.execute(()->{
            SourceImport outcome=readSelectedSource(uri,project);
            ui.post(()->{
                readingImport=false;
                if(!alive||!started)return;
                if(outcome.issue()!=null){showNotice(outcome.issue());return;}
                showNotice("");showResult("Source acquisition",outcome.report(),null,importPreview(outcome.report()));refresh();
            });
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){
            readingImport=false;showNotice("Could not start the text import. Please try again.");
        }
    }
    @Override protected void onActivityResult(int requestCode,int resultCode,Intent data){
        super.onActivityResult(requestCode,resultCode,data);
        if(requestCode==ElysiumCharacterPicker.REQUEST){characters.receive(resultCode,data);return;}
        if(requestCode==ElysiumCharacterPicker.LIBRARY_REQUEST){characters.receiveLibrary(resultCode,data);return;}
        if(nexusOperationalPanel!=null&&nexusOperationalPanel.receive(requestCode,resultCode,data))return;
        if(officeRevisionPanel!=null&&officeRevisionPanel.receive(requestCode,resultCode,data))return;
        if(binaryInspectionPanel!=null&&binaryInspectionPanel.receive(requestCode,resultCode,data))return;
        if(artifactLabPanel!=null&&artifactLabPanel.receive(requestCode,resultCode,data))return;
        if(requestCode==pendingRepositoryRequest){receiveRepositoryFolder(requestCode,resultCode,data);return;}
        if(requestCode>=IMPORT_SOURCE&&requestCode<=0xffff){receiveSource(requestCode,resultCode,data);return;}
        if(requestCode==EXPORT_RESULT)receiveExport(resultCode,data);
    }
    private void perform(RequestWork work,Response response){
        if(!alive||runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        try{reads.execute(()->{
            try{JSONObject result=work.run();ui.post(()->{if(!alive||!started)return;if(result!=null&&result.has("ok")&&!result.optBoolean("ok")){showNotice(result.optString("error","The operation did not succeed."));return;}showNotice("");response.accept(result==null?new JSONObject():result);});}
            catch(Exception failure){String message=failure.getMessage();if(message==null||message.isBlank())message="The operation could not be completed.";final String issue=message;ui.post(()->{if(alive)showNotice(issue);});}
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    // Keep the verified write and exact project scope ahead of potentially
    // thousands of analysis rows. Earlier General-only reports remain readable.
    static String importPreview(JSONObject report){
        if(!confirmedImportReceipt(report))return "Text import not confirmed. Open Exact evidence to review the report.";
        String id=report.optString("source_id"),digest=report.optString("sha256");
        String project="General";
        if(report.has("hostRequestedProject")){
            String requested=report.optString("hostRequestedProject","");
            if(!exactWorkProject(requested)||!requested.equals(report.opt("hostVerifiedRetainedProject"))
                ||!requested.equals(report.opt("project"))||!sameImportedSource(report,report.optJSONObject("hostReviewedRetainedSource")))
                return "A source write receipt was recorded, but the exact destination project could not be revalidated. Review the requested project and Exact evidence before trying again. Do not re-import automatically.\n\nSource ID: "+id+"\nSHA-256: "+digest;
            project=requested;
        }
        String lead="Text saved in the "+project+" project. Deleting a conversation won’t remove this copy.\n"
            +"The JSON export saves the import report, not the original file.\n\nSource ID: "+id+"\nSHA-256: "+digest+"\n\n";
        JSONObject analysis=report.optJSONObject("analysis");
        if("native_document_acquisition".equals(report.opt("analysis_status"))&&report.opt("analysis_task_id") instanceof String work&&!work.isBlank())
            return lead+"Native conditional document acquisition is recorded in Native work. Interpretation and independent evidence remain separate.\nWork ID: "+work;
        if("native_document_acquisition_unavailable".equals(report.opt("analysis_status")))
            return lead+"The source is retained, but native document acquisition could not be admitted.";
        if("unavailable_for_this_source".equals(report.opt("analysis_status"))){
            if(analysis==null)return lead+"Structure analysis unavailable for this source.";
            lead+="Control flagged the analysis as unavailable despite returning these details.\n";
        }
        return lead+(analysis==null?"No structure analysis was returned.":summary(analysis,50000-lead.length()));
    }
    private void showResult(String title,Object value){showResult(title,value,null);}
    private void showResult(String title,Object value,WorkEvidence work){
        showResult(title,value,work,summary(value,50000));
    }
    private void showResult(String title,Object value,WorkEvidence work,String preview){showResult(title,value,work,preview,null);}
    private void showResult(String title,Object value,WorkEvidence work,String preview,java.util.function.Consumer<AlertDialog> displayed){
        WorkEvidence sheet=work==null?null:work.resultPreview();
        LinearLayout content=form();
        WorkActions row=new WorkActions(()->alive&&(sheet==null||evidenceDialogs.containsValue(sheet)));
        row.evidence("Exact evidence",()->{
            if(sheet==null||evidenceDialogs.containsValue(sheet))showEvidence(title,value,work);
        });
        row.evidence("Export result (JSON)",()->export(title,value,sheet));
        if(sheet!=null&&value instanceof JSONObject localProject){
            boolean compare=ControlObservedProjectStudy.supported(localProject),active=ControlActiveProjectStudy.supported(localProject);
            if(compare&&active)addAction(row,"Study this project…",()->{if(!evidenceDialogs.containsValue(sheet))return;track(new AlertDialog.Builder(this).setTitle("Study the selected project").setItems(new String[]{"Compare with independent observations","Investigate how the project works"},(d,k)->{if(k==0)observedProjectSources(localProject,sheet);else activeProjectReview(localProject,sheet);}).setNegativeButton("Cancel",null).create(),sheet);});
            else if(compare)addAction(row,"Compare with observations…",()->observedProjectSources(localProject,sheet));else if(active)addAction(row,"Study this program…",()->activeProjectReview(localProject,sheet));}
        if(sheet!=null&&value instanceof JSONObject failedUpgrade&&"actual_self_upgrade_candidate_needs_revision".equals(failedUpgrade.opt("state"))&&Boolean.TRUE.equals(failedUpgrade.opt("exactPairedWorkerReceiptRevalidated")))addAction(row,"Revise from actual worker failure…",()->reviewFailedSelfUpgrade(failedUpgrade,sheet));
        if(sheet!=null&&value instanceof JSONObject suiteCandidate&&suiteCandidate.optJSONObject("selfSourceEvolutionTransaction")!=null){
            addAction(row,"Prepare independent behavior suite…",()->prepareIndependentSuiteFromSource(suiteCandidate,sheet));
            if("Control".equals(AssistantSession.INSTANCE.conversation.project))
                addAction(row,"Use an actual conversation correction…",()->prepareIndependentConversationSuite(suiteCandidate,sheet));
        }
        if(sheet!=null&&value instanceof JSONObject frozenSuite&&"asterion.control.durable-independent-intelligence-suite-work/1".equals(frozenSuite.opt("schema"))&&frozenSuite.optJSONObject("suite")!=null&&frozenSuite.optJSONObject("inputSuite")!=null){
            addAction(row,"Export trusted oracle suite",()->exportOriginalIndependentSuite(frozenSuite,sheet,false));
            addAction(row,"Export input-only suite",()->exportOriginalIndependentSuite(frozenSuite,sheet,true));
        }
        if(sheet!=null&&value instanceof JSONObject upgrade&&upgrade.optJSONObject("selfSourceEvolutionTransaction")!=null)addAction(row,"Review worker upgrade evidence…",()->reviewSelfUpgradeEvidence(upgrade,sheet));
        if(sheet!=null&&value instanceof JSONObject evolved&&"native-interconnected-self-evolution-independently-qualified".equals(evolved.opt("state"))&&evolved.optJSONObject("qualifiedEvolutionBundle")!=null)addAction(row,"Use evolved capability…",()->evolvingCapabilityActivation(evolved,sheet));
        if(sheet!=null&&value instanceof JSONObject live&&"asterion.control.native-evolving-capability-transition/1".equals(live.opt("schema"))&&Boolean.TRUE.equals(live.opt("durableRuntimeStateCommitted")))addAction(row,"Continue evolved capability…",()->evolvingCapabilityUse(live,sheet));
        if(sheet!=null&&value instanceof JSONObject mismatch&&ControlProjectIntervention.supported(mismatch))addAction(row,"Investigate difference…",()->chooseProjectExperiment(mismatch,sheet));
        if(sheet==null&&value instanceof JSONObject doc&&doc.optBoolean("reviewableOriginalOpenApi")&&"project".equals(doc.opt("retention")))addAction(row,"Use service definition…",()->originalContractDesign(doc));
        if(sheet==null&&value instanceof JSONObject repo&&repo.optBoolean("reviewableOriginalRepositorySnapshot")&&"project".equals(repo.opt("retention")))addAction(row,"Use repository…",()->reviewOriginalRepositoryPurpose(repo));
        if(sheet!=null&&value instanceof JSONObject observed&&"asterion.control.one-approved-contract-get-result/1".equals(observed.opt("schema"))&&"observed-original-service-result".equals(observed.opt("state"))){
            addAction(row,"Ask about captured data…",()->askCapturedContract(observed,sheet));
            addAction(row,"Use with new inputs…",()->repeatOriginalContract(observed,sheet));
            addAction(row,"Create document…",()->originalServiceReport(observed,sheet));
        }
        if(sheet!=null&&value instanceof JSONObject follow&&"asterion.control.one-approved-contract-get-result/1".equals(follow.opt("schema"))&&"review-next-concrete-service-get".equals(follow.opt("state")))addAction(row,"Review next read…",()->continueOriginalContract(follow,sheet));
        if(sheet!=null&&value instanceof JSONObject acquired&&acquired.optJSONObject("sourceWorkSkill")!=null&&"asterion.control.source-evidence-document/1".equals(acquired.opt("schema")))addAction(row,"Reuse learned workflow…",()->reuseOriginalServiceSkill(acquired,sheet));
        if(sheet!=null&&value instanceof JSONObject candidate&&candidate.optJSONObject("editableCandidateArtifact")!=null)row.primary("Export source candidate…",()->exportDocumentedCandidate(candidate,sheet));
        if(sheet!=null&&value instanceof JSONObject source&&ControlReviewedSourceComparison.available(source))
            row.primary("Review original and proposed source",()->reviewOriginalSourceComparison(source,sheet));
        if(sheet!=null&&value instanceof JSONObject repair&&NexusImprovementInvestigation.hasBinding(this,
            sheet.row(state)==null?"":sheet.row(state).optString("id"))&&(sourceDraftChanges(repair)!=null||repair.optJSONObject("editableCandidateArtifact")!=null))
            row.primary("Export reviewed Nexus repair…",()->exportNexusRepairPackage(repair,sheet));
        if(sheet!=null&&value instanceof JSONObject captured&&ControlArchivedResearchStudy.supported(captured))addAction(row,"Compare earlier capture…",()->earlierResearchSources(captured,sheet));
        if(sheet!=null&&value instanceof JSONObject discovered&&ControlResearchFollowup.supported(discovered))addAction(row,"Continue from discovered sources…",()->crossOriginResearchSources(discovered,sheet));
        if(sheet!=null&&value instanceof JSONObject built&&ControlObservedProjectBuild.supported(built))addAction(row,"Check prior builds…",()->previousBuildForDraft(built,sheet));
        if(sheet!=null&&value instanceof JSONObject local&&ControlPrivateEvidenceWorkbook.supported(local))addAction(row,"Create private workbook…",()->privateWorkbookChoices(local,sheet));
        if(sheet!=null&&value instanceof JSONObject measured&&ControlMeasurementPlot.supported(measured))addAction(row,"Export measurement plots…",()->privateMeasurementPlot(measured,sheet));
        if(sheet!=null&&value instanceof JSONObject capsule&&ControlPrivateLabSkill.portableExportSupported(capsule))addAction(row,"Export exact portable skill…",()->privatePortableSkillExport(capsule,sheet));
        if(sheet!=null&&value instanceof JSONObject failed&&ControlCompetenceAcquisitionWork.supportsRevision(failed))
            addAction(row,"Revise failed competence with fresh evidence…",()->reviseFailedProjectCompetence(failed,sheet));
        if(sheet!=null&&value instanceof JSONObject learned&&ControlProjectCompetence.supportsRetention(learned))
            addAction(row,"Retain reusable project competence…",()->retainOriginalProjectCompetence(learned,sheet));
        if(sheet!=null&&value instanceof JSONObject retained&&ControlProjectCompetence.SCHEMA.equals(retained.opt("schema"))&&!retained.optString("predecessorRecord","").isEmpty())
            addAction(row,"Restore previously qualified competence…",()->restoreOriginalProjectCompetence(retained,sheet));
        if(sheet!=null&&value instanceof JSONObject portable&&ControlProjectCompetence.SCHEMA.equals(portable.opt("schema"))&&
            "project-competence-retained".equals(portable.opt("state"))&&portable.optJSONObject("descriptor")!=null&&
            java.util.Set.of("native-computation","source-work-method","conditional-research-method","conditional-source-synthesis-method","conditional-relation-abstraction").contains(portable.optJSONObject("descriptor").optString("artifactKind")))
            addAction(row,"Requalify in another project…",()->crossProjectCompetenceDestination(portable,sheet));
        if(sheet!=null&&value instanceof JSONObject software&&(java.util.Set.of("asterion.control.whole-project-original-goal/1","asterion.control.natural-source-project/1","asterion.control.invented-source-system/1","asterion.control.repository-algorithm-extension/1").contains(software.optString("schema"))||
            ControlRepositoryAcquisition.productionCandidateQualification(software)||ControlExactCompilerSource.staticCandidateAvailable(software)))
            addAction(row,"Prepare independent compiler verification…",()->prepareOriginalProjectCompiler(software,sheet));
        if(sheet!=null&&value instanceof JSONObject originalRepository&&originalRepository.optBoolean("actualOriginalCompilerDiagnosticAlternativeAvailable",false))
            addAction(row,"Prepare original source compiler diagnosis…",()->prepareOriginalCompilerDiagnostics(originalRepository,sheet));
        if(sheet!=null&&value instanceof JSONObject compiler&&(compiler.optJSONObject("plan")!=null&&"asterion.control.project-compiler-review-plan/1".equals(compiler.opt("schema"))||(compiler.optJSONObject("nextReviewedWorkerPlan")!=null||compiler.optJSONArray("actualReviewedCompilerRepairAlternativePlans")!=null&&compiler.optJSONArray("actualReviewedCompilerRepairAlternativePlans").length()>0)&&"asterion.control.project-compiler-repair-continuation/1".equals(compiler.opt("schema")))){
            addAction(row,"Export exact isolated compiler plan",()->exportOriginalProjectCompiler(compiler,sheet));
            addAction(row,"Review earlier compiler and test evidence…",()->continueOriginalProjectCompiler(compiler,sheet));
        }
        if(sheet!=null&&value instanceof JSONObject observedSource&&Boolean.TRUE.equals(observedSource.opt("actualFreshSourceAssessmentPreparationAvailable"))&&Boolean.TRUE.equals(observedSource.opt("actualPairedWorkerReceiptSourceMatched")))
            addAction(row,"Prepare fresh independent behavior assessment…",()->prepareFreshProjectCompilerAssessment(observedSource,sheet));
        if(sheet!=null&&value instanceof JSONObject compilerSearch&&ControlProjectCompilerContinuation.hasResumeCheckpoint(compilerSearch))
            addAction(row,"Continue source repair alternative search…",()->resumeOriginalProjectCompilerSearch(compilerSearch,sheet));
        if(sheet!=null&&value instanceof JSONObject procedure&&procedure.optJSONObject("retainedExecutedProcedureCandidate")!=null&&"reported-actual-candidate-compilation-and-original-behavior-qualified".equals(procedure.opt("state"))&&Boolean.TRUE.equals(procedure.opt("actualPairedWorkerReceiptSourceMatched")))
            addAction(row,"Compose executed source procedures…",()->composeExecutedSourceProcedures(procedure,sheet));
        if(sheet!=null&&value instanceof JSONObject composite&&"asterion.control.invented-source-system/1".equals(composite.opt("schema"))&&"native-independent-source-system-package-proposed".equals(composite.opt("state"))&&composite.optJSONArray("derivedCompositeSourceAbstractions")!=null&&composite.optJSONArray("derivedCompositeSourceAbstractions").length()>0)
            addAction(row,"Retain reusable source system…",()->retainCompositeSourceSystem(composite,sheet));
        if(sheet!=null&&value instanceof JSONObject alternative&&hasUnselectedGeneratedPortfolio(alternative))
            row.primary("Review generated source alternatives",()->chooseGeneratedPortfolio(alternative,sheet));
        if(sheet!=null&&value instanceof JSONObject visual&&nativeVisualPreviewCandidate(visual)!=null)row.primary("Open native visual locally…",()->previewWorkVisual(visual,sheet));
        if(sheet!=null&&value instanceof JSONObject office&&generatedOfficeReviewAvailable(office))
            row.primary("Revise or export generated document…",()->reviewGeneratedOfficeResult(office,sheet));
        if(sheet!=null&&value instanceof JSONObject generated&&generatedSystemFiles(generated)!=null){
            row.primary("Browse generated files",()->browseGeneratedSystem(generated,sheet));
            addAction(row,"Continue from generated project source…",()->reviewGeneratedRepository(generated,sheet));
            row.primary("asterion.control.mechanism-invention/1".equals(generated.opt("schema"))?"Export invented mechanism source ZIP":"asterion.control.interface-invention/1".equals(generated.opt("schema"))?"Export interactive application source ZIP":"Export generated project ZIP",()->exportGeneratedSystem(generated,sheet));
        }
        if(sheet!=null&&value instanceof JSONObject result&&sourceDraftChanges(result)!=null){
            if("asterion.control.repository-assembly/1".equals(result.opt("schema")))addAction(row,"Index isolated draft",()->indexAssessedDraft(result,sheet));
            row.primary("Export source file",()->chooseDraftSource(result,sheet));
            if("asterion.control.objective-source-repair/1".equals(result.opt("schema"))&&("objective-derived-isolated-repair-proposed".equals(result.opt("state"))||ControlRepositoryAcquisition.authoredNeedsEvidenceQualification(result))&&
                Boolean.FALSE.equals(result.opt("ownerSuppliedEntryPoints")))addAction(row,"Export qualification bundle",()->exportNativeQualification(result,sheet));
        }
        if(sheet!=null&&value instanceof JSONObject authored&&"asterion.control.original-source-behavior-probes/1".equals(authored.opt("schema"))&&
            "source-probes-observed".equals(authored.opt("state"))&&Boolean.FALSE.equals(authored.opt("ownerSuppliedEntryPoints"))&&authored.optInt("repositoryAuthoredEvidenceContradictions",0)>0)
            addAction(row,"Prepare correction from original tests",()->prepareAuthoredSourceRepair(authored,sheet));
        // Reading the original result is the main surface. Only actual
        // deliverable controls sit near it; advanced actions and evidence stay
        // in a fixed dialog action, reachable even during long-result scrolling.
        LinearLayout outputs=DesignSystem.vertical(this);content.addView(outputs);
        TextView result=text(preview,15,DesignSystem.TEXT,false);
        result.setTextIsSelectable(true);content.addView(result);
        ScrollView scroll=new ScrollView(this);scroll.addView(content);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setView(scroll)
            .setNeutralButton("Actions",null).setPositiveButton("Close",null).create();
        row.bindResultOutput(outputs,dialog,sheet);
        if(displayed!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.setOnShowListener(ignored->{
            android.widget.Button actions=dialog.getButton(AlertDialog.BUTTON_NEUTRAL);
            actions.setContentDescription("Result actions and exact evidence");
            actions.setOnClickListener(v->row.showResultDetails(dialog,sheet));
            if(displayed!=null)displayed.accept(dialog);
        });
        track(dialog,sheet);
    }
    record EvidencePreview(String text,boolean partial){
        static EvidencePreview from(Object value){
            String json=pretty(value);int end=120000;
            if(json.length()<=end)return new EvidencePreview(json,false);
            // The selectable prefix must not contain half a Unicode character or a UI notice.
            if(Character.isSurrogatePair(json.charAt(end-1),json.charAt(end)))end--;
            return new EvidencePreview(json.substring(0,end),true);
        }
    }
    private void showEvidence(String title,Object value){showEvidence(title,value,null);}
    private void showEvidence(String title,Object value,WorkEvidence work){
        LinearLayout content=form();EvidencePreview preview=EvidencePreview.from(value);
        if(preview.partial()){
            content.addView(text("Partial JSON preview. Export to get the complete report.",13,DesignSystem.WARNING,false));
            gap(content,8);
        }
        content.addView(button("Export complete evidence (JSON)",()->export(title,value,work)));gap(content,12);
        TextView exact=text(preview.text(),12,DesignSystem.TEXT,false);
        exact.setTypeface(android.graphics.Typeface.MONOSPACE);exact.setTextIsSelectable(true);content.addView(exact);
        ScrollView scroll=new ScrollView(this);scroll.addView(content);track(new AlertDialog.Builder(this).setTitle(title+" · evidence").setView(scroll).setPositiveButton("Close",null).create(),work);
    }
    private void track(AlertDialog dialog){track(dialog,null);}
    private void track(AlertDialog dialog,WorkEvidence work){
        evidenceDialogs.put(dialog,work);
        dialog.setOnDismissListener(d->{
            evidenceDialogs.remove(dialog);
            if(characterTransform==dialog)characterTransform=null;
        });
        dialog.show();
    }
    private static JSONArray verifiedIsolatedProjectPreview(JSONObject draft){
        try{return ControlGeneratedSourcePortfolio.preview(draft,draft.getString("originalObjective"),draft.getString("sourceRoot"),"native original source").files();}
        catch(Exception invalid){return null;}
    }
    private static ControlGeneratedSourcePortfolio.Assessment generatedProjectAssessment(JSONObject result)throws Exception{
        if("asterion.control.whole-project-original-goal/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("exactReviewedOriginalSourcesStillLive")))
            return ControlGeneratedSourcePortfolio.assessWork(result);
        if("asterion.control.interaction-result/1".equals(result.opt("schema"))&&"answered".equals(result.opt("state"))){
            JSONObject answers=result.optJSONObject("answers"),intent=answers==null?null:answers.optJSONObject("wholeProjectIntent");
            if(intent!=null)return ControlGeneratedSourcePortfolio.assessInteraction(result,intent.getString("originalObjective"),intent.getString("sourceRoot"));
        }
        return new ControlGeneratedSourcePortfolio.Assessment(java.util.List.of(),0);
    }
    private static java.util.List<ControlGeneratedSourcePortfolio.Choice> generatedProjectChoices(JSONObject result)throws Exception{return generatedProjectAssessment(result).choices();}
    private static JSONArray selectedGeneratedFiles(JSONObject result,String candidatePin)throws Exception{
        if(candidatePin==null)return generatedSystemFiles(result);
        for(var choice:generatedProjectChoices(result))if(candidatePin.equals(choice.pin()))return choice.files();
        throw new SecurityException("The selected original source candidate changed.");
    }
    private static boolean hasUnselectedGeneratedPortfolio(JSONObject result){
        if("asterion.control.whole-project-original-goal/1".equals(result.opt("schema"))&&Boolean.TRUE.equals(result.opt("exactReviewedOriginalSourcesStillLive"))){
            JSONArray routes=result.optJSONArray("nativeEngineeringRouteResults");int packages=0;
            for(int i=0;routes!=null&&i<routes.length();i++){JSONObject route=routes.optJSONObject(i),candidate=route==null?null:route.optJSONObject("result");JSONArray files=candidate==null?null:candidate.optJSONArray("generatedFiles");if(files!=null&&files.length()>0)packages++;}
            return packages>1||packages==1&&result.optJSONObject("selectedGeneratedPackage")==null;
        }
        JSONObject answers=result.optJSONObject("answers");
        if(!"asterion.control.interaction-result/1".equals(result.opt("schema"))||answers==null)return false;
        for(String key:new String[]{"actualOtherOriginalProjectSourceCandidates","actualIsolatedSourcePreviewAlternatives"}){
            JSONArray rows=answers.optJSONArray(key);if(rows!=null&&rows.length()>0)return true;
        }
        return false;
    }
    private void chooseGeneratedPortfolio(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));
            if(!owner.current(state))return;
            reads.execute(()->{
                try{
                    var assessment=generatedProjectAssessment(result);
                    java.util.List<ControlGeneratedSourcePortfolio.Choice> choices=assessment.choices();
                    ui.post(()->{
                        if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state))return;
                        if(choices.isEmpty()){showNotice(assessment.unavailable()>0?assessment.notice():"No reviewable exact generated source candidate remains.");return;}
                        if(assessment.unavailable()>0)showNotice(assessment.notice());
                        String[] labels=choices.stream().map(ControlGeneratedSourcePortfolio.Choice::label).toArray(String[]::new);
                        track(new AlertDialog.Builder(this).setTitle("Choose the exact generated source candidate").setItems(labels,(d,i)->{
                            if(!owner.current(state)||!evidenceDialogs.containsValue(sheet)||i<0||i>=choices.size())return;
                            String pin=choices.get(i).pin();track(new AlertDialog.Builder(this).setTitle(choices.get(i).label())
                                .setItems(new String[]{"Browse exact source files","Export exact candidate ZIP","Continue in original project"},(x,k)->{
                                    if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                                    if(k==0)browseGeneratedSystem(result,sheet,pin);
                                    else if(k==1)exportGeneratedSystem(result,sheet,pin);
                                    else if(k==2)reviewGeneratedRepository(result,sheet,pin);
                                }).setNegativeButton("Cancel",null).create(),sheet);
                        }).setNegativeButton("Cancel",null).create(),sheet);
                    });
                }catch(Exception changed){ui.post(()->{if(alive&&started)showNotice("Original candidate portfolio could not be verified.");});}
            });
        }catch(Exception unavailable){showNotice("Original generated portfolio unavailable.");}
    }
    private static JSONArray generatedSystemFiles(JSONObject result){
        if("asterion.control.whole-project-original-goal/1".equals(result.opt("schema"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.TRUE.equals(result.opt("exactReviewedOriginalSourcesStillLive"))){JSONObject selected=result.optJSONObject("selectedGeneratedPackage");return selected==null?null:selected.optJSONArray("generatedFiles");}
        JSONArray protocol=ControlCognitivePresentation.protocolProjectFiles(result);if(protocol!=null)return protocol;
        if("asterion.control.hybrid-work-task/1".equals(result.opt("schema"))&&"completed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("objectiveComplete"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONObject execution=result.optJSONObject("execution"),candidate=result.optJSONObject("candidate");
            if(execution==null||candidate==null||!result.optString("workflowDigest").equals(execution.optString("workflowDigest"))||!result.optString("workflowRequestId").equals(execution.optString("requestId"))||!result.optString("ownerSource").equals(candidate.optString("sourceRoot")))return null;
            try{JSONObject outputs=execution.getJSONObject("outputs"),copy=new JSONObject(candidate.toString());copy.remove("sourceRoot");String exact=ControlCognitiveTasks.requestSha256(copy);boolean matched=false;
                for(java.util.Iterator<String> it=outputs.keys();it.hasNext();){JSONObject actual=outputs.optJSONObject(it.next());if(actual!=null&&"asterion.control.source-evidence-document/1".equals(actual.opt("schema"))&&exact.equals(ControlCognitiveTasks.requestSha256(actual))){if(matched)return null;matched=true;}}
                return matched?generatedSystemFiles(candidate):null;
            }catch(Exception invalid){return null;}
        }
        if("asterion.control.interaction-result/1".equals(result.opt("schema"))&&"answered".equals(result.opt("state"))){
            JSONObject answers=result.optJSONObject("answers"),meaning=result.optJSONObject("meaning");
            if(answers!=null&&meaning!=null&&"hybrid-workflow-executed".equals(answers.opt("status"))&&"owner-source-hybrid-workflow/1".equals(meaning.opt("composition"))&&"invoke".equals(meaning.opt("act"))&&Boolean.FALSE.equals(answers.opt("publicationAuthorized"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))){
                JSONObject plan=result.optJSONObject("plan"),execution=answers.optJSONObject("execution"),candidate=answers.optJSONObject("candidate");
                if(plan==null||execution==null||candidate==null||!"completed".equals(execution.opt("state"))||!plan.optString("request_id").equals(execution.optString("requestId"))||!answers.optString("workflowDigest").equals(execution.optString("workflowDigest"))||!meaning.optString("utteranceSource").equals(candidate.optString("sourceRoot")))return null;
                try{
                    JSONObject outputs=execution.getJSONObject("outputs"),copy=new JSONObject(candidate.toString());copy.remove("sourceRoot");String exact=ControlCognitiveTasks.requestSha256(copy);boolean matched=false;
                    for(java.util.Iterator<String> it=outputs.keys();it.hasNext();){JSONObject actual=outputs.optJSONObject(it.next());if(actual!=null&&"asterion.control.source-evidence-document/1".equals(actual.opt("schema"))&&exact.equals(ControlCognitiveTasks.requestSha256(actual))){if(matched)return null;matched=true;}}
                    return matched?generatedSystemFiles(candidate):null;
                }catch(Exception invalid){return null;}
            }
            // A concrete isolated preview remains exportable for owner review even
            // when some requirements are unqualified. Never treat it as an
            // activated application or eligible compiler authorization.
            if(answers!=null&&meaning!=null&&java.util.Set.of("original-native-source-constructed","original-native-construction-unresolved").contains(answers.optString("status"))&&
                "construct-original-native-mechanism".equals(meaning.opt("act"))&&Boolean.FALSE.equals(answers.opt("publicationAuthorized"))&&Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))){
                JSONObject draft=answers.optJSONObject("candidate"),owner=result.optJSONObject("actualOriginalOwnerSourceIdentity");
                if(draft!=null&&owner!=null&&"asterion.control.isolated-original-project-source-preview/1".equals(draft.opt("schema"))&&
                    meaning.optString("utteranceSource").equals(draft.optString("sourceRoot"))&&draft.optString("sourceRoot").equals(owner.optString("actualOriginalOwnerSource"))&&
                    draft.optString("originalObjectiveSha256").equals(owner.optString("actualOriginalOwnerTextSha256"))){
                    JSONArray preview=verifiedIsolatedProjectPreview(draft);if(preview!=null)return preview;
                }
            }
            if(answers==null||meaning==null||!java.util.Set.of("original-native-source-constructed","original-native-document-created").contains(answers.optString("status"))||
                !java.util.Set.of("construct-original-native-mechanism","construct-original-native-document").contains(meaning.optString("act"))||!Boolean.FALSE.equals(answers.opt("publicationAuthorized"))||
                !Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized")))return null;
            JSONObject candidate=answers.optJSONObject("candidate");
            if(candidate==null||!meaning.optString("utteranceSource").equals(candidate.optString("sourceRoot")))return null;
            return generatedSystemFiles(candidate);
        }
        if("asterion.control.native-program-application/1".equals(result.opt("schema"))&&"native-program-android-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-project-dataflow/1".equals(result.opt("schema"))&&"native-source-project-dataflow-proposed".equals(result.opt("state"))||
            "asterion.control.native-program-service/1".equals(result.opt("schema"))&&"native-program-service-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-event-project/1".equals(result.opt("schema"))&&"native-event-project-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-relational-report/1".equals(result.opt("schema"))&&"native-relational-report-source-proposed".equals(result.opt("state"))||
            "asterion.control.portable-native-skill-source/1".equals(result.opt("schema"))&&"native-skill-capsule-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-event-workspace/1".equals(result.opt("schema"))&&"native-event-workspace-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-network-application/1".equals(result.opt("schema"))&&"native-network-application-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-relational-fixed-point/1".equals(result.opt("schema"))&&"native-relational-fixed-point-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-minimum-cost-planning/1".equals(result.opt("schema"))&&"native-minimum-cost-planning-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-protocol-goal-planner/1".equals(result.opt("schema"))&&"native-protocol-goal-planning-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-multi-skill-goal-planner/1".equals(result.opt("schema"))&&"native-multi-skill-goal-planning-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-learned-state-goal-planner/1".equals(result.opt("schema"))&&"native-learned-state-goal-planning-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-declarative-transition/1".equals(result.opt("schema"))&&"native-declarative-transition-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-integrated-product/1".equals(result.opt("schema"))&&"native-integrated-product-source-proposed".equals(result.opt("state"))||
            "asterion.control.native-constrained-scheduler/1".equals(result.opt("schema"))&&"native-constrained-scheduler-source-proposed".equals(result.opt("state"))){
            if(!Boolean.TRUE.equals(result.opt("complete"))||!Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))return null;
            return result.optJSONArray("generatedFiles");
        }
        if("asterion.control.local-visual-document/1".equals(result.opt("schema"))&&"native-visual-document-source-created".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("actualDocumentSourceCreated"))&&Boolean.FALSE.equals(result.opt("actualVisualRenderedInThisRequest"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONArray files=result.optJSONArray("generatedFiles");JSONObject file=files==null||files.length()!=1?null:files.optJSONObject(0);
            return file!=null&&"visual.html".equals(file.optString("path"))&&"text/html".equals(file.optString("mime"))?files:null;
        }
        if("asterion.control.source-evidence-document/1".equals(result.opt("schema"))&&"native-document-created".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONArray artifacts=result.optJSONArray("generatedArtifacts"),files=new JSONArray();if(artifacts==null)return null;
            try{for(int j=0;j<artifacts.length();j++){JSONObject a=new JSONObject(artifacts.getJSONObject(j).toString());a.put("path",a.getString("filename"));files.put(a);}return files;}catch(Exception invalid){return null;}
        }
        if("asterion.control.native-target-project/1".equals(result.opt("schema"))&&
            "native-target-project-source-proposed".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("complete"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONArray files=result.optJSONArray("generatedFiles");
            return files==null||files.length()==0?null:files;
        }
        boolean indexCandidate="asterion.control.index-mechanism-invention/1".equals(result.opt("schema"))&&java.util.Set.of("native-indexed-catalog-source-proposed","native-index-interface-revision-proposed","native-index-interface-render-assessed").contains(result.optString("state"));
        boolean replicaCandidate="asterion.control.replica-algebra-invention/1".equals(result.opt("schema"))&&java.util.Set.of("native-replica-algebra-source-proposed","native-replica-interface-revision-proposed").contains(result.optString("state"));
        if((indexCandidate||replicaCandidate)&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONArray host=result.optJSONArray("generatedFiles");JSONObject android=result.optJSONObject("androidCandidate");JSONArray mobile=android==null?null:android.optJSONArray("generatedFiles");
            if(host==null||host.length()==0||android==null||!(replicaCandidate?"asterion.control.replica-algebra-android/1":"asterion.control.generated-record-index-android/1").equals(android.opt("schema"))||!Boolean.FALSE.equals(android.opt("publicationAuthorized"))||mobile==null||mobile.length()==0)return null;
            try{
                JSONArray exported=new JSONArray();
                for(int i=0;i<host.length();i++){JSONObject f=new JSONObject(host.getJSONObject(i).toString());f.put("path","host/"+f.getString("path"));exported.put(f);}
                for(int i=0;i<mobile.length();i++){JSONObject f=new JSONObject(mobile.getJSONObject(i).toString());f.put("path","android/"+f.getString("path"));exported.put(f);}
                return exported;
            }catch(Exception invalid){return null;}
        }
        if("asterion.control.graph-recurrence-invention/1".equals(result.opt("schema"))&&"native-incremental-graph-source-proposed".equals(result.opt("state"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONArray files=result.optJSONArray("generatedFiles");
            if(files==null||files.length()==0)return null;
            JSONObject workspace=result.optJSONObject("interfaceCandidate");
            // Preserve export of preceding retained results, while a new
            // candidate exports every exact source byte of the workspace.
            if(workspace==null)return files;
            if(!"asterion.control.graph-workspace-interface/1".equals(workspace.opt("schema"))||
                !result.optString("mechanismDigest").equals(workspace.optString("originalMechanismDigest"))||
                !Boolean.FALSE.equals(workspace.opt("publicationAuthorized")))return null;
            JSONObject android=workspace.optJSONObject("androidCandidate");
            JSONArray web=workspace.optJSONArray("generatedFiles"),mobile=android==null?null:android.optJSONArray("generatedFiles");
            if(web==null||web.length()==0||mobile==null||mobile.length()==0)return null;
            try{
                JSONArray exported=new JSONArray();
                for(int i=0;i<files.length();i++)exported.put(files.getJSONObject(i));
                for(int i=0;i<web.length();i++){JSONObject f=new JSONObject(web.getJSONObject(i).toString());f.put("path","browser/"+f.getString("path"));exported.put(f);}
                for(int i=0;i<mobile.length();i++){JSONObject f=new JSONObject(mobile.getJSONObject(i).toString());f.put("path","android/"+f.getString("path"));exported.put(f);}
                return exported;
            }catch(Exception invalid){return null;}
        }

        if("asterion.control.compiler-feedback-continuation/1".equals(result.opt("schema"))&&
            java.util.Set.of("compiler-guided-source-candidate","compiler-guided-source-candidate-compiled").contains(result.optString("state"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONArray files=result.optJSONArray("candidateFiles");return files==null||files.length()==0?null:files;
        }

        if("asterion.control.compiler-feedback-source-candidate/1".equals(result.opt("schema"))&&"compiler-guided-source-candidate".equals(result.opt("state"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONArray files=result.optJSONArray("candidateFiles");return files==null||files.length()==0?null:files;
        }

        if("asterion.control.lifecycle-interface-source/1".equals(result.opt("schema"))&&"native-lifecycle-interface-source-proposed".equals(result.opt("state"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))){
            JSONArray files=result.optJSONArray("generatedFiles");return files==null||files.length()==0?null:files;
        }

        if("asterion.control.interface-invention/1".equals(result.opt("schema"))&&"native-interactive-source-proposed".equals(result.opt("state"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))){
            JSONArray files=result.optJSONArray("generatedFiles");return files==null||files.length()==0?null:files;
        }

        if("asterion.control.lifecycle-invention/1".equals(result.opt("schema"))&&"native-lifecycle-source-proposed".equals(result.opt("state"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))){
            JSONArray files=result.optJSONArray("generatedFiles");return files==null||files.length()==0?null:files;
        }
        if("asterion.control.mechanism-invention/1".equals(result.opt("schema"))&&"constraint-derived-mechanism-source-proposed".equals(result.opt("state"))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))){
            JSONArray files=result.optJSONArray("generatedFiles");return files==null||files.length()==0?null:files;
        }

        if("asterion.control.invented-source-system/1".equals(result.opt("schema"))&&
            java.util.Set.of("native-independent-source-system-package-proposed","native-source-system-package-needs-independent-objective-evidence").contains(result.optString("state"))&&
            Boolean.FALSE.equals(result.opt("productionActivationAuthorized"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&
            Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&Boolean.TRUE.equals(result.opt("exactReviewedOriginalSourcesStillLive"))){
            JSONArray files=result.optJSONArray("generatedFiles");return files==null||files.length()==0?null:files;
        }
        if(!"asterion.control.complete-system-source-draft/1".equals(result.opt("schema"))||
            !"isolated-interconnected-system-source-constructed".equals(result.opt("state"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("originalSnapshotModified")))return null;
        JSONArray files=result.optJSONArray("files");return files==null||files.length()==0?null:files;
    }
    private record GeneratedRepositoryOwner(WorkOwner work,String project,String conversation,String candidatePin){
        boolean current(ControlCognitionRuntime runtime){
            return runtime!=null&&runtime==ControlCognitionRuntime.existing()&&
                runtime.generatedWorkSnapshotCurrent(work.id(),work.exactResultDigest(),project,conversation);
        }
    }
    private void reviewGeneratedRepository(JSONObject result,WorkEvidence sheet){reviewGeneratedRepository(result,sheet,null);}
    private void reviewGeneratedRepository(JSONObject result,WorkEvidence sheet,String candidatePin){
        if(!alive||!started||repositoryImporting||readingImport||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);JSONObject task=sheet.row(state);
            if(selected==null||task==null)return;
            WorkOwner work=selected.exactResult(ControlCognitiveTasks.requestSha256(result));JSONObject request=task.getJSONObject("request");
            String project=request.optString("project","General"),conversation=request.optString("conversation_id","");
            if(!exactWorkProject(project)||!work.current(state))throw new SecurityException("Generated source scope changed");
            GeneratedRepositoryOwner origin=new GeneratedRepositoryOwner(work,project,conversation,candidatePin);
            ControlCognitionRuntime currentRuntime=runtime;
            showNotice("Reviewing exact generated source inventory…");
            reads.execute(()->{
                try{
                    JSONObject reopened=currentRuntime.reviewGeneratedWorkSnapshot(work.id(),work.exactResultDigest(),project,conversation);
                    GeneratedRepositorySnapshot.Inventory inventory=GeneratedRepositorySnapshot.inspect(selectedGeneratedFiles(reopened,candidatePin),work.id(),work.exactResultDigest(),candidatePin);
                    ui.post(()->{
                        if(!alive||!started||!work.current(state)||!evidenceDialogs.containsValue(sheet)||repositoryImporting||readingImport)return;
                        if(inventory.included()==0){showNotice("This generated result has no eligible repository text sources. Its exact files remain exportable.");return;}
                        showGeneratedRepositoryReview(origin,inventory,sheet);
                    });
                }catch(Exception changed){ui.post(()->{if(alive&&started)showNotice("The original generated source inventory could not be verified. No material retained.");});}
            });
        }catch(Exception unavailable){showNotice("The exact generated Work source is not available for continuation.");}
    }
    private void showGeneratedRepositoryReview(GeneratedRepositoryOwner origin,GeneratedRepositorySnapshot.Inventory inventory,WorkEvidence sheet){
        if(!alive||!started||!origin.work().current(state)||!evidenceDialogs.containsValue(sheet)||readingImport||repositoryImporting)return;
        LinearLayout form=form();
        form.addView(text("Original project: "+origin.project(),16,DesignSystem.TEXT,true));gap(form,8);
        form.addView(text(inventory.repository()+"\n"+inventory.revision(),12,DesignSystem.MUTED,false));gap(form,8);
        form.addView(text(inventory.included()+" source files to retain · "+(inventory.rows().size()-inventory.included())+" omitted · "+inventory.bytes()+" bytes",14,DesignSystem.TEXT,true));
        form.addView(text("Control will retain only the listed exact textual sources as a generated candidate snapshot in this original project. It is not a Git revision, a qualified implementation, a complete binary artifact or an authorization to run, compile, publish or replace the original. Omitted assets remain in the original Work result.",13,DesignSystem.MUTED,false));
        EditText moduleRoot=editor("Python import root (optional; . = generated root)",false);form.addView(moduleRoot);gap(form,8);
        for(var row:inventory.rows()){
            TextView detail=text(row.label(),12,row.included()?DesignSystem.TEXT:DesignSystem.MUTED,false);detail.setTextIsSelectable(true);form.addView(detail);
        }
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        AlertDialog confirm=new AlertDialog.Builder(this).setTitle("Retain generated source for continued engineering").setView(scroll)
            .setNegativeButton("Cancel",null).setPositiveButton("Retain and index",null).create();
        confirm.setOnShowListener(ignored->confirm.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!alive||!started||!origin.work().current(state)||!evidenceDialogs.containsValue(sheet)||readingImport||repositoryImporting)return;
            try{
                String root=moduleRoot.getText().toString().strip();
                java.util.List<String> modules=GeneratedRepositorySnapshot.modules(inventory,root);
                if(inventory.largest()>RepositoryFolderIntake.currentStagingAllowance()||inventory.bytes()>getNoBackupFilesDir().getUsableSpace()/2){
                    showNotice("The reviewed source snapshot exceeds current staging memory or available storage. No file was retained.");return;
                }
                confirm.dismiss();retainGeneratedRepository(origin,inventory,modules);
            }catch(Exception invalid){moduleRoot.setError("Invalid import root or duplicate Python module identity");}
        }));
        evidenceDialogs.put(confirm,sheet);confirm.setOnDismissListener(d->evidenceDialogs.remove(confirm));confirm.show();
    }
    private void retainGeneratedRepository(GeneratedRepositoryOwner origin,GeneratedRepositorySnapshot.Inventory inventory,java.util.List<String> modules){
        if(!alive||!started||readingImport||repositoryImporting||!origin.work().current(state))return;
        readingImport=true;repositoryImporting=true;
        ControlCognitionRuntime currentRuntime=runtime;
        repositoryProgress=new AlertDialog.Builder(this).setTitle("Retaining generated source snapshot")
            .setMessage("Verifying original candidate bytes, retaining selected sources and queuing the existing native repository index. No source executes.")
            .setNegativeButton("Cancel",(d,w)->repositoryImporting=false).setCancelable(false).create();repositoryProgress.show();
        try{reads.execute(()->{
            ArrayList<ControlRepositoryAcquisition.Selection> sources=new ArrayList<>();
            String issue="",id="";boolean submitted=false;
            try{
                WorkOwner owner=origin.work();
                if(!alive||!repositoryImporting||!origin.current(currentRuntime))throw new InterruptedException("Generated source selection ended");
                JSONObject reopened=currentRuntime.reviewGeneratedWorkSnapshot(owner.id(),owner.exactResultDigest(),origin.project(),origin.conversation());
                JSONArray files=selectedGeneratedFiles(reopened,origin.candidatePin());
                GeneratedRepositorySnapshot.Inventory current=GeneratedRepositorySnapshot.inspect(files,owner.id(),owner.exactResultDigest(),origin.candidatePin());
                if(!inventory.equals(current)||modules.size()!=inventory.rows().size())throw new SecurityException("Original generated inventory changed");
                java.util.List<GeneratedWorkFiles.Entry> entries=GeneratedWorkFiles.manifest(files);
                for(int i=0;i<inventory.rows().size();i++){
                    GeneratedRepositorySnapshot.Row row=inventory.rows().get(i);if(!row.included())continue;
                    if(!alive||!repositoryImporting||Thread.currentThread().isInterrupted()||!origin.current(currentRuntime))
                        throw new InterruptedException("Generated source selection ended");
                    String original=GeneratedRepositorySnapshot.read(entries.get(i),row);
                    if(row.extent()>getNoBackupFilesDir().getUsableSpace()/2)throw new java.io.IOException("Insufficient source storage");
                    JSONObject receipt=currentRuntime.retainRepositoryFile(origin.project(),inventory.repository(),inventory.revision(),row.path(),original,row.sha256());
                    JSONObject retained=receipt.optJSONObject("receipt");
                    if(!row.sha256().equals(receipt.opt("sha256"))||!"project".equals(receipt.opt("retention"))||
                        retained==null||!Boolean.TRUE.equals(retained.opt("committed")))throw new java.io.IOException("Generated source retention not confirmed");
                    sources.add(new ControlRepositoryAcquisition.Selection(receipt.getString("source_id"),inventory.revision(),row.sha256(),row.path(),modules.get(i)));
                }
                if(sources.size()!=inventory.included()||!alive||!repositoryImporting||!origin.current(currentRuntime))
                    throw new InterruptedException("Generated source selection ended");
                submitted=true;id=currentRuntime.submitRetainedRepository(origin.project(),inventory.repository(),inventory.revision(),java.util.List.copyOf(sources));
            }catch(InterruptedException stopped){issue="Retention stopped. Confirmed individual candidate files remain in the original project; no partial repository index was queued.";}
            catch(Exception unavailable){issue=submitted?"Index submission was not confirmed. Inspect Native Work before retrying. Confirmed source files remain retained.":"The complete reviewed generated source selection could not be confirmed. Individual confirmed files remain retained; no partial repository index was queued.";}
            String resultId=id,resultIssue=issue;int retained=sources.size();
            ui.post(()->{
                readingImport=false;repositoryImporting=false;if(repositoryProgress!=null){repositoryProgress.dismiss();repositoryProgress=null;}
                if(!alive||!started)return;
                if(!resultId.isEmpty()){select("Work");showNotice("Generated candidate snapshot retained in "+origin.project()+": "+retained+" source files. Native repository indexing queued; no execution or qualification.");refresh();}
                else{showNotice(resultIssue+" Confirmed files: "+retained+" of "+inventory.included());refresh();}
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){
            readingImport=false;repositoryImporting=false;if(repositoryProgress!=null){repositoryProgress.dismiss();repositoryProgress=null;}showNotice("Generated source continuation could not start.");
        }
    }
    private static JSONObject nativeVisualPreviewCandidate(JSONObject result){
        try{JSONObject c=result;if("asterion.control.interaction-result/1".equals(result.opt("schema"))){JSONObject a=result.optJSONObject("answers"),m=result.optJSONObject("meaning");if(a==null||m==null||!"original-native-document-created".equals(a.opt("status"))||!Boolean.FALSE.equals(a.opt("publicationAuthorized"))||!Boolean.FALSE.equals(a.opt("externalEffectsAuthorized")))return null;c=a.optJSONObject("candidate");if(c==null||!c.getString("sourceRoot").equals(m.opt("utteranceSource")))return null;}
            return AssistantNativeVisualDocumentPublication.file(c)!=null?c:null;
        }catch(Exception unavailable){return null;}
    }
    private void previewWorkVisual(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));JSONObject candidate=nativeVisualPreviewCandidate(result);if(candidate==null||!owner.current(state))return;
            java.util.function.BooleanSupplier current=()->alive&&started&&evidenceDialogs.containsValue(sheet)&&owner.current(state);
            track(new AlertDialog.Builder(this).setTitle("Open exact native visual locally?").setMessage("Control runs its currently verified fixed visual renderer only, with no network or other file access. This Work view allows local rendering, editing and explicitly reviewed output saves; new source inputs and printing are disabled here. Actual quality remains unverified.")
                .setNegativeButton("Cancel",null).setPositiveButton("Open locally",(d,w)->{if(current.getAsBoolean())perform(()->AssistantNativeVisualDocumentPublication.verifyPreview(candidate),receipt->{if(!current.getAsBoolean())return;try{if(visualDocumentPreview!=null)visualDocumentPreview.close();visualDocumentPreview=NativeVisualDocumentPreview.show(this,reads,current,this::showNotice,out->stageRenderedWorkOutput(out,owner,sheet),false,candidate,receipt);}catch(Exception unavailable){showNotice("The verified local visual preview is unavailable.");}});}).create(),sheet);
        }catch(Exception changed){showNotice("Reopen the exact native visual result.");}}
    private void stageRenderedWorkOutput(NativeVisualDocumentPreview.Output out,WorkOwner owner,WorkEvidence sheet){
        if(out==null)return;PendingExport staged=null;try{
            if(pendingExport!=null||!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet)||!out.sha256().equals(NexusLibraryProtocol.hash(out.bytes())))throw new SecurityException("Rendered output source changed");
            staged=new PendingExport(out.bytes().clone(),owner,false,null,out.sha256());pendingExport=staged;startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(out.mime()).addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,out.filename()).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),EXPORT_RESULT);
        }catch(Exception unavailable){if(staged!=null&&pendingExport==staged){staged.wipePrivateCapsule();pendingExport=null;}showNotice("The actual local visual output or destination could not be admitted.");}finally{out.wipe();}
    }
    /** An editable Office package emitted by native source-document creation
     * is already a Work deliverable. Reuse its exact original publication
     * validation and the isolated revision engine, not export/re-import. */
    private static boolean generatedOfficeReviewAvailable(JSONObject result){
        if(result==null||!"asterion.control.interaction-result/1".equals(result.opt("schema")))return false;
        JSONObject answers=result.optJSONObject("answers"),candidate=answers==null?null:answers.optJSONObject("candidate");
        if(candidate==null||!"original-native-document-created".equals(answers.opt("status"))||
            !"asterion.control.source-evidence-document/1".equals(candidate.opt("schema"))||!"native-document-created".equals(candidate.opt("state"))||
            !Boolean.TRUE.equals(candidate.opt("actualConventionalDocumentEncoded"))||!Boolean.FALSE.equals(candidate.opt("externalEffectsAuthorized"))||
            !Boolean.FALSE.equals(candidate.opt("publicationAuthorized")))return false;
        JSONArray files=candidate.optJSONArray("generatedArtifacts");
        for(int i=0;files!=null&&i<files.length();i++){JSONObject file=files.optJSONObject(i);
            if(file!=null&&ControlOfficeSourceProjection.ordinaryDocumentSupports(file.optString("mime")))return true;
        }
        return false;
    }
    private void reviewGeneratedOfficeResult(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||runtime==null||!evidenceDialogs.containsValue(sheet)||pendingExport!=null||readingImport||repositoryImporting||
            officeRevisionPanel!=null&&officeRevisionPanel.pending())return;
        try{
            WorkOwner selected=sheet.exportOwner(state);JSONObject task=sheet.row(state);
            if(selected==null||task==null)return;
            WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));JSONObject request=task.getJSONObject("request");
            String project=request.optString("project","General"),conversation=request.optString("conversation_id",""),objective=request.optString("text","");
            if(!owner.current(state)||!exactWorkProject(project)||objective.isBlank())throw new SecurityException("Generated Office original objective unavailable");
            ControlCognitionRuntime currentRuntime=runtime;
            // Durable identity rather than dialog position: Android's output
            // picker stops Work and clears its transient snapshot and sheets.
            java.util.function.BooleanSupplier current=()->alive&&currentRuntime==ControlCognitionRuntime.existing()&&
                currentRuntime.generatedWorkSnapshotCurrent(owner.id(),owner.exactResultDigest(),project,conversation);
            reads.execute(()->{
                try{
                    if(!current.getAsBoolean())throw new SecurityException("Original Office Work withdrawn");
                    JSONObject reopened=currentRuntime.reviewGeneratedWorkSnapshot(owner.id(),owner.exactResultDigest(),project,conversation);
                    JSONObject publication=AssistantNativeOfficePublication.fromResult(reopened,objective);
                    if(publication==null)throw new SecurityException("Exact native Office publication not established");
                    String receipt=AssistantNativeOfficePublication.receipt(publication);
                    java.util.List<AssistantNativePublication.Choice> choices=AssistantNativeOfficePublication.choices(publication,receipt).stream()
                        .filter(c->ControlOfficeSourceProjection.ordinaryDocumentSupports(c.mime())||NativeReflowableBook.MIME.equals(c.mime())).toList();
                    ui.post(()->{
                        if(!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                        if(choices.isEmpty()){showNotice("No supported editable generated Office artifact is available. The original files remain exportable.");return;}
                        String[] labels=choices.stream().map(c->(NativeReflowableBook.MIME.equals(c.mime())?"Reflowable EPUB copy — save":c.filename()+" — revise")+" · "+c.sha256().substring(0,12)).toArray(String[]::new);
                        track(new AlertDialog.Builder(this).setTitle("Choose a reviewed document artifact")
                            .setItems(labels,(d,which)->{
                                if(!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet)||officeRevisionPanel!=null&&officeRevisionPanel.pending())return;
                                startGeneratedOfficeRevision(publication,choices.get(which),owner,sheet,current);
                            }).setNegativeButton("Cancel",null).create(),sheet);
                    });
                }catch(Exception|OutOfMemoryError unavailable){ui.post(()->{if(alive&&started)showNotice("The exact source-authored Office artifact could not be verified. No revision prepared.");});}
            });
        }catch(Exception unavailable){showNotice("Reopen the original generated Office Work result.");}
    }
    private void startGeneratedOfficeRevision(JSONObject publication,AssistantNativePublication.Choice choice,WorkOwner owner,WorkEvidence sheet,java.util.function.BooleanSupplier current){
        try{reads.execute(()->{try{
            if(!current.getAsBoolean()||!choice.receiptDigest().equals(AssistantNativeOfficePublication.receipt(publication)))throw new SecurityException("Original Office publication withdrawn");
            AssistantArtifact artifact=AssistantNativeOfficePublication.selected(publication,choice);
            if(artifact==null||!choice.mime().equals(artifact.mime)||!choice.sha256().equals(artifact.digest())||!current.getAsBoolean())throw new SecurityException("Exact generated Office bytes changed");
            ui.post(()->{
                if(!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet)||officeRevisionPanel!=null&&officeRevisionPanel.pending())return;
                try{if(NativeReflowableBook.MIME.equals(artifact.mime)){stageReviewedBook(artifact,owner,sheet,current);return;}officeRevisionPanel().startGenerated(artifact,choice.sha256(),current);}
                catch(Exception|OutOfMemoryError unavailable){showNotice("The exact generated Office file could not be opened for isolated revision.");}
            });
        }catch(Exception|OutOfMemoryError unavailable){ui.post(()->{if(alive&&started)showNotice("The original editable Office artifact changed or is unavailable.");});}});}
        catch(java.util.concurrent.RejectedExecutionException unavailable){showNotice("Office review is unavailable.");}
    }
    private void stageReviewedBook(AssistantArtifact book,WorkOwner owner,WorkEvidence sheet,java.util.function.BooleanSupplier current){
        if(!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet)||!current.getAsBoolean()||pendingExport!=null)return;
        track(new AlertDialog.Builder(this).setTitle("Save reflowable EPUB copy?").setMessage(book.filename+" · "+book.size()+" bytes\nSHA-256: "+book.digest()+"\n\nHost conversion preserves the native-authored heading and text blocks with an EPUB navigation hierarchy. This is a separate editable source copy, not a rendered-quality or publication claim. Choose device-local storage.")
            .setNegativeButton("Cancel",null).setPositiveButton("Save exact EPUB",(d,w)->{
                if(!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet)||!current.getAsBoolean()||pendingExport!=null)return;
                try{pendingExport=new PendingExport(book.data(),owner,false,null,book.digest());startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(NativeReflowableBook.MIME).addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,book.filename).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),EXPORT_RESULT);}
                catch(Exception unavailable){if(pendingExport!=null)pendingExport.wipePrivateCapsule();pendingExport=null;showNotice("Local EPUB destination unavailable.");}
            }).create(),sheet);
    }
    private void browseGeneratedSystem(JSONObject result,WorkEvidence sheet){browseGeneratedSystem(result,sheet,null);}
    private void browseGeneratedSystem(JSONObject result,WorkEvidence sheet,String candidatePin){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);
            if(selected==null)throw new SecurityException("Generated source withdrawn");
            WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));
            if(!owner.current(state))throw new SecurityException("Generated source changed");
            java.util.List<GeneratedWorkFiles.Entry> files=GeneratedWorkFiles.manifest(selectedGeneratedFiles(result,candidatePin));
            String[] labels=files.stream().map(GeneratedWorkFiles.Entry::label).toArray(String[]::new);
            track(new AlertDialog.Builder(this).setTitle("Generated files · "+files.size())
                .setItems(labels,(d,i)->{
                    if(i>=0&&i<files.size()&&alive&&started&&evidenceDialogs.containsValue(sheet)&&owner.current(state))
                        openGeneratedFile(files.get(i),files,owner,sheet);
                }).setNegativeButton("Close",null).create(),sheet);
        }catch(Exception invalid){showNotice("The retained generated file manifest changed or is unavailable.");}
    }
    private void openGeneratedFile(GeneratedWorkFiles.Entry file,java.util.List<GeneratedWorkFiles.Entry> entries,WorkOwner owner,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state))return;
        try{reads.execute(()->{
            try{
                byte[] original=GeneratedWorkFiles.checkedBytes(file);
                String source=GeneratedWorkFiles.previewText(file,original);
                android.graphics.Bitmap image=null;
                if(source==null&&java.util.Set.of("image/png","image/jpeg","image/webp").contains(file.mime())){
                    try{
                        android.graphics.BitmapFactory.Options info=new android.graphics.BitmapFactory.Options();
                        info.inJustDecodeBounds=true;android.graphics.BitmapFactory.decodeByteArray(original,0,original.length,info);
                        if(info.outWidth>0&&info.outHeight>0){
                            int sample=1;while(Math.max(info.outWidth,info.outHeight)/(long)sample>1600)sample*=2;
                            android.graphics.BitmapFactory.Options display=new android.graphics.BitmapFactory.Options();display.inSampleSize=sample;
                            image=android.graphics.BitmapFactory.decodeByteArray(original,0,original.length,display);
                        }
                    }catch(RuntimeException|OutOfMemoryError unavailable){/* exact original remains exportable */}
                }
                android.graphics.Bitmap previewImage=image;
                ui.post(()->{
                    if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state))return;
                    showGeneratedFile(file,entries,original,source,previewImage,owner,sheet);
                });
            }catch(Exception invalid){ui.post(()->{if(alive&&started)showNotice("Generated file bytes do not match the retained result.");});}
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){showNotice("Generated file review unavailable.");}
    }
    private void showGeneratedFile(GeneratedWorkFiles.Entry file,java.util.List<GeneratedWorkFiles.Entry> entries,byte[] original,String source,android.graphics.Bitmap image,WorkOwner owner,WorkEvidence sheet){
        if(!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
        LinearLayout content=form();
        content.addView(text(file.path(),16,DesignSystem.TEXT,true));gap(content,8);
        TextView metadata=text(file.mime()+" · "+original.length+" bytes\nSHA-256: "+file.sha256(),12,DesignSystem.MUTED,false);
        metadata.setTextIsSelectable(true);content.addView(metadata);
        gap(content,10);content.addView(button("Export exact file",()->exportGeneratedFile(file,original,owner,sheet)));
        if(source!=null){
            if("text/html".equals(file.mime())){gap(content,8);content.addView(button("Static page preview",()->showGeneratedHtml(file,entries,owner,sheet)));}
            gap(content,12);
            TextView position=text("",12,DesignSystem.MUTED,false);content.addView(position);
            TextView page=text("",14,DesignSystem.TEXT,false);page.setTypeface(android.graphics.Typeface.MONOSPACE);page.setTextIsSelectable(true);content.addView(page);
            java.util.ArrayList<Integer> offsets=new java.util.ArrayList<>();int[] start={0},end={0};
            LinearLayout paging=DesignSystem.horizontal(this);
            TextView previous=button("Previous",()->{}),next=button("Next",()->{});
            paging.addView(previous,new LinearLayout.LayoutParams(0,-2,1));paging.addView(next,new LinearLayout.LayoutParams(0,-2,1));
            content.addView(paging);
            Runnable refresh=()->{
                end[0]=GeneratedWorkFiles.pageEnd(source,start[0],32000);
                page.setText(source.substring(start[0],end[0]));
                position.setText(source.isEmpty()?"Empty text file":"Source characters "+(start[0]+1)+"–"+end[0]+" of "+source.length());
                previous.setEnabled(!offsets.isEmpty());next.setEnabled(end[0]<source.length());
            };
            previous.setOnClickListener(v->{if(!offsets.isEmpty()&&owner.current(state)){start[0]=offsets.remove(offsets.size()-1);refresh.run();}});
            next.setOnClickListener(v->{if(end[0]<source.length()&&owner.current(state)){offsets.add(start[0]);start[0]=end[0];refresh.run();}});
            refresh.run();
        }else if(image!=null){
            gap(content,12);ImageView view=new ImageView(this);view.setAdjustViewBounds(true);view.setScaleType(ImageView.ScaleType.FIT_CENTER);
            view.setImageBitmap(image);view.setContentDescription("Verified local generated image preview");content.addView(view,new LinearLayout.LayoutParams(-1,-2));
            content.addView(text("Scaled preview. Export the exact original bytes.",12,DesignSystem.MUTED,false));
        }else{
            gap(content,12);content.addView(text("The exact original is available for export; this binary format has no local preview here.",13,DesignSystem.MUTED,false));
        }
        ScrollView scroll=new ScrollView(this);scroll.addView(content);
        track(new AlertDialog.Builder(this).setTitle("Generated file").setView(scroll).setPositiveButton("Close",null).create(),sheet);
    }
    private boolean staticPagePreparing;
    private AlertDialog staticPageDialog;
    private void showGeneratedHtml(GeneratedWorkFiles.Entry file,java.util.List<GeneratedWorkFiles.Entry> entries,WorkOwner owner,WorkEvidence sheet){
        if(!alive||!started||staticPagePreparing||staticPageDialog!=null||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
        staticPagePreparing=true;
        try{reads.execute(()->{
            GeneratedStaticPageBundle bundle=null;
            try{bundle=GeneratedStaticPageBundle.prepare(file,entries,ProjectSourceText.availableHeap()/12L,()->Thread.currentThread().isInterrupted());}
            catch(Exception|OutOfMemoryError unavailable){/* fail closed; source and exact ZIP remain available */}
            final GeneratedStaticPageBundle admitted=bundle;
            ui.post(()->{staticPagePreparing=false;if(admitted==null){if(alive&&started)showNotice("The exact manifest-local static preview is unavailable. Source export is unchanged.");return;}
                if(!alive||!started||staticPageDialog!=null||!owner.current(state)||!evidenceDialogs.containsValue(sheet)){admitted.close();return;}
                openVerifiedGeneratedPage(file,admitted,owner,sheet);
            });
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){staticPagePreparing=false;showNotice("Static page preview unavailable.");}
    }
    private void openVerifiedGeneratedPage(GeneratedWorkFiles.Entry file,GeneratedStaticPageBundle bundle,WorkOwner owner,WorkEvidence sheet){
        WorkEvidence previewScope=sheet.withExactPreview(owner.exactResultDigest());
        if(!owner.current(state)||!previewScope.current(state,state)){bundle.close();return;}
        android.webkit.WebView preview=new android.webkit.WebView(this);
        android.webkit.WebSettings settings=preview.getSettings();
        settings.setJavaScriptEnabled(false);settings.setJavaScriptCanOpenWindowsAutomatically(false);settings.setSupportMultipleWindows(false);
        settings.setAllowFileAccess(false);settings.setAllowContentAccess(false);settings.setAllowFileAccessFromFileURLs(false);settings.setAllowUniversalAccessFromFileURLs(false);
        settings.setDomStorageEnabled(false);settings.setDatabaseEnabled(false);settings.setGeolocationEnabled(false);settings.setBlockNetworkLoads(true);
        settings.setMixedContentMode(android.webkit.WebSettings.MIXED_CONTENT_NEVER_ALLOW);settings.setCacheMode(android.webkit.WebSettings.LOAD_NO_CACHE);
        settings.setMediaPlaybackRequiresUserGesture(true);settings.setUseWideViewPort(true);settings.setLoadWithOverviewMode(true);
        java.util.concurrent.atomic.AtomicBoolean live=new java.util.concurrent.atomic.AtomicBoolean(true),failed=new java.util.concurrent.atomic.AtomicBoolean();
        LinearLayout content=form();TextView status=text("Opening the exact selected page and verified manifest-local resources…",13,DesignSystem.MUTED,false);content.addView(status);
        content.addView(text("Static rendering only. Scripts, interactive behavior, external resources, navigation, local file access and downloads are disabled. Original files are unchanged.",12,DesignSystem.MUTED,false));
        if(bundle.skipped()>0)content.addView(text(bundle.skipped()+" local stylesheet/raster resource(s) could not be admitted within this preview's format or resource scope. Layout may be partial.",12,DesignSystem.WARNING,false));
        preview.setWebViewClient(new android.webkit.WebViewClient(){
            @Override public boolean shouldOverrideUrlLoading(android.webkit.WebView view,android.webkit.WebResourceRequest request){return true;}
            @Override public boolean shouldOverrideUrlLoading(android.webkit.WebView view,String url){return true;}
            @Override public android.webkit.WebResourceResponse shouldInterceptRequest(android.webkit.WebView view,android.webkit.WebResourceRequest request){
                GeneratedStaticPageBundle.Asset asset=live.get()?bundle.request(request.getUrl().toString(),request.getMethod(),request.isForMainFrame()):null;
                if(asset==null)return new android.webkit.WebResourceResponse("text/plain","UTF-8",403,"Blocked",java.util.Map.of("Cache-Control","no-store"),new java.io.ByteArrayInputStream(new byte[0]));
                java.util.Map<String,String> headers=new java.util.HashMap<>();headers.put("Cache-Control","no-store");headers.put("X-Content-Type-Options","nosniff");headers.put("Content-Security-Policy",GeneratedStaticPageBundle.STATIC_CSP);
                return new android.webkit.WebResourceResponse(asset.mime(),asset.mime().startsWith("text/")?"UTF-8":null,200,"OK",headers,asset.input());
            }
            @Override public void onPageFinished(android.webkit.WebView view,String url){if(live.get()&&!failed.get()&&bundle.pageUrl().equals(url))status.setText(bundle.mainReturned()?"Static document loaded · "+bundle.returnedCompanions()+" verified local resource(s) returned; "+bundle.deniedRequests()+" other request(s) denied. No interactive or quality acceptance.":"The local exact page response was not established. Source export is unchanged.");}
            @Override public void onReceivedError(android.webkit.WebView view,android.webkit.WebResourceRequest request,android.webkit.WebResourceError error){if(live.get()&&request.isForMainFrame()){failed.set(true);status.setText("Static preview could not load the exact local page. Original source remains available.");}}
            @Override public void onReceivedHttpError(android.webkit.WebView view,android.webkit.WebResourceRequest request,android.webkit.WebResourceResponse response){if(live.get()&&request.isForMainFrame()){failed.set(true);status.setText("Exact static page response was refused. Original source remains available.");}}
        });
        preview.setWebChromeClient(new android.webkit.WebChromeClient(){
            @Override public void onPermissionRequest(android.webkit.PermissionRequest request){request.deny();}
            @Override public void onGeolocationPermissionsShowPrompt(String origin,android.webkit.GeolocationPermissions.Callback callback){callback.invoke(origin,false,false);}
            @Override public boolean onShowFileChooser(android.webkit.WebView view,android.webkit.ValueCallback<Uri[]> callback,FileChooserParams parameters){callback.onReceiveValue(null);return true;}
            @Override public boolean onJsAlert(android.webkit.WebView view,String url,String message,android.webkit.JsResult result){result.cancel();return true;}
            @Override public boolean onJsConfirm(android.webkit.WebView view,String url,String message,android.webkit.JsResult result){result.cancel();return true;}
        });
        preview.setDownloadListener((u,a,d,m,l)->{if(live.get())status.setText("Preview downloads are disabled. Export the exact original generated files instead.");});
        content.addView(preview,new LinearLayout.LayoutParams(-1,Math.max(dp(240),(int)(getResources().getDisplayMetrics().heightPixels*.60))));
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(file.filename()+" · static preview").setView(content).setPositiveButton("Close",null).create();
        staticPageDialog=dialog;evidenceDialogs.put(dialog,previewScope);dialog.setOnDismissListener(d->{
            evidenceDialogs.remove(dialog);if(staticPageDialog==dialog)staticPageDialog=null;live.set(false);preview.stopLoading();preview.destroy();bundle.close();
        });
        try{dialog.show();preview.loadUrl(bundle.pageUrl());}catch(RuntimeException unavailable){if(dialog.isShowing())dialog.dismiss();else{evidenceDialogs.remove(dialog);staticPageDialog=null;live.set(false);preview.destroy();bundle.close();}showNotice("Static preview could not open.");}
    }
    private void exportGeneratedFile(GeneratedWorkFiles.Entry file,byte[] original,WorkOwner owner,WorkEvidence sheet){
        if(pendingExport!=null){toast("Finish the current export first.");return;}
        if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state))return;
        try{
            // Exact bytes already verified on the worker; pending export rechecks
            // the retained Work identity before opening the Android destination.
            pendingExport=new PendingExport(original,owner);
            startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(file.mime()).addCategory(Intent.CATEGORY_OPENABLE)
                .putExtra(Intent.EXTRA_TITLE,file.filename()).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),EXPORT_RESULT);
        }catch(Exception unavailable){pendingExport=null;showNotice("The generated file export destination is no longer available.");}
    }
    private void exportGeneratedSystem(JSONObject result,WorkEvidence sheet){exportGeneratedSystem(result,sheet,null);}
    private void exportGeneratedSystem(JSONObject result,WorkEvidence sheet,String candidatePin){
        if(pendingExport!=null){toast("Finish the current export first.");return;}
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            java.util.List<GeneratedWorkFiles.Entry> files=GeneratedWorkFiles.manifest(selectedGeneratedFiles(result,candidatePin));
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)throw new SecurityException("Generated source withdrawn");
            WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))throw new SecurityException("Generated source changed");
            java.io.ByteArrayOutputStream buffer=new java.io.ByteArrayOutputStream();
            try(java.util.zip.ZipOutputStream zip=new java.util.zip.ZipOutputStream(buffer)){
                for(GeneratedWorkFiles.Entry file:files){
                    byte[] bytes=GeneratedWorkFiles.checkedBytes(file);
                    java.util.zip.ZipEntry entry=new java.util.zip.ZipEntry(file.path());entry.setTime(0L);zip.putNextEntry(entry);zip.write(bytes);zip.closeEntry();
                }
            }
            if(!owner.current(state))throw new SecurityException("Generated source changed before export");
            pendingExport=new PendingExport(buffer.toByteArray(),owner);
            Intent create=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/zip").addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_TITLE,candidatePin==null?"generated-system-source.zip":"generated-source-"+candidatePin.substring(0,12)+".zip").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            startActivityForResult(create,EXPORT_RESULT);
        }catch(Exception unavailable){pendingExport=null;showNotice("The exact generated project or export destination is no longer available.");}
    }
    private boolean sourceComparisonCurrent(WorkOwner owner,WorkEvidence sheet,JSONObject comparison){
        return alive&&started&&evidenceDialogs.containsValue(sheet)&&owner.current(state)&&runtime!=null&&owner.id().equals(comparison.opt("taskId"))&&owner.exactResultDigest().equals(comparison.opt("resultPin"))&&runtime.originalSourceComparisonCurrent(owner.id(),owner.exactResultDigest(),comparison.optString("project"),comparison.optString("conversation"));
    }
    private void reviewOriginalSourceComparison(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            perform(()->runtime.reviewOriginalSourceComparison(owner.id(),owner.exactResultDigest()),comparison->{
                if(!sourceComparisonCurrent(owner,sheet,comparison))return;
                try{
                    JSONArray files=comparison.getJSONArray("files");String[] names=new String[files.length()];for(int i=0;i<names.length;i++)names[i]=files.getJSONObject(i).getString("path");
                    LinearLayout content=form();content.addView(text(comparison.getString("repositoryId")+"\nOriginal revision: "+comparison.getString("originalRevision"),14,DesignSystem.TEXT,true));
                    content.addView(text(files.length()+" proposed changed files of "+comparison.optInt("originalSourceFileCount")+" retained original files. Exact pre/postimage bytes reviewed. Source only; no compilation, independent behavior verification, Git write or execution is implied.",13,DesignSystem.MUTED,false));
                    for(int i=0;i<names.length;i++){JSONObject file=files.getJSONObject(i);content.addView(button(names[i],()->{if(sourceComparisonCurrent(owner,sheet,comparison))showOriginalSourceComparisonFile(file,comparison,owner,sheet);}));}
                    ScrollView scroll=new ScrollView(this);scroll.addView(content);track(new AlertDialog.Builder(this).setTitle("Original and proposed source changes").setView(scroll).setPositiveButton("Close",null).create(),sheet);
                }catch(Exception changed){showNotice("The exact source comparison is unavailable.");}
            });
        }catch(Exception changed){showNotice("The original source repair changed.");}
    }
    private void showOriginalSourceComparisonFile(JSONObject file,JSONObject comparison,WorkOwner owner,WorkEvidence sheet){
        if(!sourceComparisonCurrent(owner,sheet,comparison))return;
        try{
            String path=file.getString("path"),original=file.getString("originalSource"),candidate=file.getString("candidateSource");
            int prefix=file.getInt("commonPrefixChars"),oldEnd=file.getInt("originalChangedEnd"),newEnd=file.getInt("candidateChangedEnd");
            String[] sources={original,candidate,original,candidate};int[] lower={prefix,prefix,0,0},upper={oldEnd,newEnd,original.length(),candidate.length()};
            LinearLayout content=form();content.addView(text(path,16,DesignSystem.TEXT,true));TextView pins=text("Original SHA-256: "+file.getString("beforeSha256")+"\nProposed SHA-256: "+file.getString("afterSha256"),12,DesignSystem.MUTED,false);pins.setTextIsSelectable(true);content.addView(pins);
            content.addView(text("Changed span strips the exact common prefix and suffix. It may include unchanged interior text between separate edits. Select either complete original or complete candidate to inspect every source character.",13,DesignSystem.MUTED,false));
            android.widget.Spinner mode=new android.widget.Spinner(this);mode.setAdapter(new android.widget.ArrayAdapter<>(this,android.R.layout.simple_spinner_dropdown_item,new String[]{"Original changed span","Proposed changed span","Complete original","Complete proposed"}));content.addView(mode);
            TextView position=text("",12,DesignSystem.MUTED,false);content.addView(position);TextView page=text("",14,DesignSystem.TEXT,false);page.setTypeface(android.graphics.Typeface.MONOSPACE);page.setTextIsSelectable(true);content.addView(page);
            int[] selected={0},start={prefix},end={prefix};java.util.ArrayList<Integer> offsets=new java.util.ArrayList<>();
            LinearLayout paging=DesignSystem.horizontal(this);TextView back=button("Previous",()->{}),next=button("Next",()->{});paging.addView(back,new LinearLayout.LayoutParams(0,-2,1));paging.addView(next,new LinearLayout.LayoutParams(0,-2,1));content.addView(paging);
            Runnable refresh=()->{
                if(!sourceComparisonCurrent(owner,sheet,comparison)){page.setText("");position.setText("Original source review no longer current.");back.setEnabled(false);next.setEnabled(false);mode.setEnabled(false);return;}
                int i=selected[0];end[0]=Math.min(upper[i],GeneratedWorkFiles.pageEnd(sources[i],start[0],32000));page.setText(sources[i].substring(start[0],end[0]));
                position.setText(lower[i]==upper[i]?"Empty span (insertion or deletion)": "Source UTF-16 offsets "+start[0]+"–"+end[0]+" (exclusive) of selected "+lower[i]+"–"+upper[i]);back.setEnabled(!offsets.isEmpty());next.setEnabled(end[0]<upper[i]);
            };
            mode.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener(){public void onItemSelected(android.widget.AdapterView<?> a,View v,int which,long id){if(which<0||which>=sources.length)return;selected[0]=which;offsets.clear();start[0]=lower[which];refresh.run();}public void onNothingSelected(android.widget.AdapterView<?> a){}});
            back.setOnClickListener(v->{if(!offsets.isEmpty()){start[0]=offsets.remove(offsets.size()-1);refresh.run();}});next.setOnClickListener(v->{if(end[0]<upper[selected[0]]){offsets.add(start[0]);start[0]=end[0];refresh.run();}});refresh.run();
            ScrollView scroll=new ScrollView(this);scroll.addView(content);AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Review isolated source change").setView(scroll).setPositiveButton("Close",null).create();dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);track(dialog,sheet);
        }catch(Exception changed){showNotice("The exact source comparison changed.");}
    }
    private static JSONArray sourceDraftChanges(JSONObject result){
        if(("asterion.control.objective-source-repair/1".equals(result.opt("schema"))&&
            ("objective-derived-isolated-repair-proposed".equals(result.opt("state"))||"objective-derived-isolated-repair-needs-evidence".equals(result.opt("state")))||
            "asterion.control.repository-transfer-source-candidate/1".equals(result.opt("schema"))&&"learned-repository-transfer-source-proposed".equals(result.opt("state")))&&
            Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("originalSnapshotModified"))){
            JSONObject proposal=result.optJSONObject("candidate");
            JSONArray sourceSet=proposal==null?null:proposal.optJSONArray("sourceEdits");
            if(sourceSet!=null&&"asterion.control.interprocedural-source-set/1".equals(proposal.opt("schema"))&&Boolean.TRUE.equals(proposal.opt("nativeAuthoredSource"))&&Boolean.FALSE.equals(proposal.opt("publicationAuthorized"))&&(Boolean.TRUE.equals(proposal.opt("actualCallerRelinkAlphaEquivalent"))||Boolean.TRUE.equals(proposal.opt("actualCallerRelinkExactProgramDigest")))){
                try{JSONArray changes=new JSONArray();java.util.HashSet<String> paths=new java.util.HashSet<>();
                    for(int i=0;i<sourceSet.length();i++){JSONObject source=sourceSet.getJSONObject(i);String path=source.getString("path"),before=source.getString("beforeSha256"),after=source.getString("afterSha256");
                        if(path.isBlank()||!paths.add(path)||!before.matches("[a-f0-9]{64}")||!after.matches("[a-f0-9]{64}")||before.equals(after))return null;
                        changes.put(new JSONObject().put("path",path).put("beforeSha256",before).put("afterSha256",after).put("replacementSource",source.getString("replacementSource")));}
                    return changes.length()==0?null:changes;
                }catch(Exception invalid){return null;}
            }
            if(proposal!=null&&proposal.optString("afterSha256","").matches("[a-f0-9]{64}")&&proposal.opt("replacementSource") instanceof String&&proposal.opt("sourcePath") instanceof String){
                try{return new JSONArray().put(new JSONObject().put("path",proposal.getString("sourcePath")).put("replacementSource",proposal.getString("replacementSource")).put("afterSha256",proposal.getString("afterSha256")));}
                catch(Exception invalid){return null;}
            }
        }

        if(!"asterion.control.repository-assembly/1".equals(result.opt("schema"))||
            !"draft-contracts-assessed".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("compatibilityChecksPassed"))||
            !Boolean.FALSE.equals(result.opt("publicationAuthorized"))||!Boolean.FALSE.equals(result.opt("originalSnapshotModified")))return null;
        JSONObject draft=result.optJSONObject("draft");JSONArray changes=draft==null?null:draft.optJSONArray("changes");
        return changes==null||changes.length()==0?null:changes;
    }
    private void indexAssessedDraft(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet)||sourceDraftChanges(result)==null)return;
        try{
            WorkOwner selected=sheet.exportOwner(state);
            if(selected==null)throw new SecurityException("Source draft withdrawn");
            WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));
            if(!owner.current(state))throw new SecurityException("Source draft changed");
            new AlertDialog.Builder(this).setTitle("Continue development on isolated draft?")
                .setMessage("Index the exact assessed replacement alongside unchanged original files. The original source and remote repository remain unchanged. You can review and assess the new candidate revision in Native Work.")
                .setNegativeButton("Cancel",null).setPositiveButton("Index draft",(d,w)->{
                    if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state)){showNotice("The draft is no longer available.");return;}
                    perform(()->new JSONObject().put("id",runtime.submitAssessedDraftIndex(owner.id(),owner.exactResultDigest())),
                        r->{select("Work");toast("Isolated draft indexing queued");refresh();});
                }).show();
        }catch(Exception unavailable){showNotice("The exact assessed source draft is no longer available.");}
    }
    private void prepareAuthoredSourceRepair(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)throw new SecurityException("Original source evidence withdrawn");
            WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))throw new SecurityException("Original source evidence changed");
            new AlertDialog.Builder(this).setTitle("Prepare isolated source correction?").setMessage("Use the original repository-authored test expectations to construct and assess an isolated candidate. Behavior not covered by those assertions remains unqualified. Original files, host execution and publication are unaffected.")
                .setNegativeButton("Cancel",null).setPositiveButton("Prepare correction",(d,w)->{if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state)){showNotice("The original source evidence changed.");return;}
                    perform(()->new JSONObject().put("id",runtime.submitRepositoryAuthoredRepair(owner.id(),owner.exactResultDigest())),r->{select("Work");toast("Original-test source correction queued");refresh();});}).show();
        }catch(Exception unavailable){showNotice("The exact original test evidence is no longer available.");}
    }
    private void exportNativeQualification(JSONObject result,WorkEvidence sheet){
        if(pendingExport!=null||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);JSONArray edits=sourceDraftChanges(result);
            if(selected==null||edits==null)throw new SecurityException("The candidate is no longer available");
            WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));
            if(!owner.current(state))throw new SecurityException("The candidate changed");
            java.util.TreeSet<String> changed=new java.util.TreeSet<>();
            for(int i=0;i<edits.length();i++)changed.add(edits.getJSONObject(i).getString("path"));
            JSONObject row=owner.work().row(state),request=row==null?null:row.optJSONObject("request");
            LinearLayout content=form();String explanation="Export all replacement files and the original source pins together for independent host testing. No execution, repository change or publication is authorized by this export.";if(ControlRepositoryAcquisition.authoredNeedsEvidenceQualification(result))explanation+=" All original authored assertions passed native replay; "+result.getJSONObject("detail").getInt("unresolvedDownstreamBehaviorChanges")+" other observed behavior changes remain unqualified.";content.addView(text(explanation,14,DesignSystem.MUTED,false));
            EditText baseline=editor("Exact original Git commit",false),profile=editor("Existing reviewed host qualification profile",false);
            if(request!=null&&request.optString("repositoryRevision").matches("[a-f0-9]{40}"))baseline.setText(request.getString("repositoryRevision"));
            content.addView(baseline);content.addView(profile);content.addView(text("Changed source files:\n"+String.join("\n",changed),13,DesignSystem.MUTED,false));
            new AlertDialog.Builder(this).setTitle("Prepare independent source qualification").setView(content).setNegativeButton("Cancel",null).setPositiveButton("Export bundle",(d,w)->{
                if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state)){showNotice("The candidate is no longer available.");return;}
                String revision=baseline.getText().toString().strip(),hostTask=profile.getText().toString().strip();
                perform(()->runtime.reviewedNativeCandidateEnvelope(owner.id(),owner.exactResultDigest(),revision,new JSONArray(changed),hostTask),envelope->{
                    if(pendingExport!=null||!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state)){showNotice("The candidate changed before export.");return;}
                    pendingExport=new PendingExport(envelope.toString().getBytes(StandardCharsets.UTF_8),owner);
                    Intent create=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_TITLE,"native-source-qualification.json").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
                    try{startActivityForResult(create,EXPORT_RESULT);}catch(RuntimeException unavailable){pendingExport=null;showNotice("No export destination is available.");}
                });
            }).show();
        }catch(Exception unavailable){showNotice("The exact source candidate is no longer available.");}
    }
    private void chooseDraftSource(JSONObject result,WorkEvidence sheet){
        JSONArray changes=sourceDraftChanges(result);
        if(changes==null||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        String[] files=new String[changes.length()];
        for(int i=0;i<files.length;i++){JSONObject row=changes.optJSONObject(i);if(row==null)return;files[i]=row.optString("path");}
        new AlertDialog.Builder(this).setTitle("Export isolated source draft").setItems(files,(d,which)->{
            if(which<0||which>=files.length||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
            exportDraftSource(result,changes.optJSONObject(which),sheet);
        }).setNegativeButton("Cancel",null).show();
    }
    private void exportDraftSource(JSONObject result,JSONObject change,WorkEvidence sheet){
        if(pendingExport!=null){toast("Finish the current export first.");return;}
        if(change==null||sourceDraftChanges(result)==null||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner owner=sheet.exportOwner(state);
            if(owner==null)throw new SecurityException("Source draft withdrawn");
            owner=owner.exactResult(ControlCognitiveTasks.requestSha256(result));
            if(!owner.current(state))throw new SecurityException("Source draft changed");
            String path=change.getString("path"),source=change.getString("replacementSource");
            byte[] bytes=source.getBytes(StandardCharsets.UTF_8);
            StringBuilder digest=new StringBuilder(64);for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(bytes))digest.append(String.format(Locale.ROOT,"%02x",b&255));
            if(!digest.toString().equals(change.getString("afterSha256")))throw new SecurityException("Source draft bytes changed");
            String name=path.substring(path.lastIndexOf('/')+1);
            if(!name.matches("[A-Za-z0-9_.-]+")||name.equals(".")||name.equals(".."))name="draft-source.txt";
            pendingExport=new PendingExport(bytes,owner);
            Intent create=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("text/plain").addCategory(Intent.CATEGORY_OPENABLE)
                .putExtra(Intent.EXTRA_TITLE,name);
            startActivityForResult(create.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),EXPORT_RESULT);
        }catch(Exception unavailable){pendingExport=null;showNotice("The exact source draft or export destination is no longer available.");}
    }
    private void export(String title,Object value,WorkEvidence work){
        if(pendingExport!=null){toast("Finish the current export first.");return;}
        if(work!=null&&(!alive||!started||!evidenceDialogs.containsValue(work)))return;
        WorkOwner owner=work==null?null:work.exportOwner(state);
        if(work!=null){
            try{
                if(owner==null||!(value instanceof JSONObject reviewed))throw new SecurityException("Original Work review changed");
                JSONObject row=work.row(state),result=row.optJSONObject("result");String pin=ControlCognitiveTasks.requestSha256(reviewed);
                if(result!=null&&pin.equals(ControlCognitiveTasks.requestSha256(result)))owner=owner.exactResult(pin);
                else if(pin.equals(ControlCognitiveTasks.requestSha256(row)))owner=owner.exactRow(pin);
                else throw new SecurityException("Original Work result changed");
            }catch(Exception stale){showNotice("Reopen Work to check the latest exact result before exporting.");return;}
        }
        startJsonExport(title,value,owner);
    }
    private void exportReviewedDerived(String title,JSONObject value,WorkEvidence sheet,WorkOwner owner){
        if(pendingExport!=null||!alive||!started||!evidenceDialogs.containsValue(sheet)||owner==null||
            owner.exactResultDigest()==null||!owner.current(state))return;
        startJsonExport(title,value,owner);
    }
    private void startJsonExport(String title,Object value,WorkOwner owner){
        pendingExport=new PendingExport(pretty(value).getBytes(StandardCharsets.UTF_8),owner);
        Intent create=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE)
            .putExtra(Intent.EXTRA_TITLE,suggestedJsonName(title,pendingExport.bytes()))
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
        try{startActivityForResult(create,EXPORT_RESULT);}catch(RuntimeException unavailable){pendingExport=null;showNotice("No export destination is available.");}
    }
    private void composeExecutedSourceProcedures(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            perform(()->new JSONObject().put("choices",runtime.executedProcedureCompositionChoices(owner.id(),owner.exactResultDigest())),v->{if(!owner.current(state))return;try{JSONArray choices=v.getJSONArray("choices");if(choices.length()<2){showNotice("Select a second independently executed procedure or an exact reviewed repository in this project.");return;}String[] labels=new String[choices.length()];boolean[] checked=new boolean[choices.length()];for(int i=0;i<choices.length();i++){JSONObject choice=choices.getJSONObject(i);labels[i]=choice.getString("name");checked[i]=owner.id().equals(choice.opt("taskId"));}
                track(new AlertDialog.Builder(this).setTitle("Choose executed procedures and reviewed repositories").setMultiChoiceItems(labels,checked,(d,j,on)->checked[j]=on).setNegativeButton("Cancel",null).setPositiveButton("Specify objective",(d,k)->{
                    JSONArray exact=new JSONArray();int prior=0,repositories=0;for(int i=0;i<choices.length();i++)if(checked[i]){JSONObject row=choices.optJSONObject(i);exact.put(row);if("indexed-source-repository".equals(row.optString("kind")))repositories++;else prior++;}if(prior<1||prior>6||repositories>8||(prior<2&&repositories==0)){showNotice("Select two executed procedures, or an executed procedure and a reviewed repository.");return;}EditText objective=editor("Describe the new software objective and intended interaction",true);
                    track(new AlertDialog.Builder(this).setTitle("New original software objective").setMessage("Control imports exact independently executed procedure sources and selected reviewed repositories, then searches for compatible typed roles and newly constructed native source components. The new project remains an isolated source proposal requiring fresh independent verification; no prior approval authorizes execution.").setView(objective).setNegativeButton("Cancel",null).setPositiveButton("Construct",(dd,kk)->{if(owner.current(state)&&!objective.getText().toString().isBlank())perform(()->new JSONObject().put("id",runtime.submitExecutedProcedureComposition(owner.id(),owner.exactResultDigest(),objective.getText().toString(),exact)),answer->{select("Work");toast("Executed source procedure composition queued.");refresh();});}).create(),sheet);
                }).create(),sheet);
            }catch(Exception changed){showNotice("Original executed source procedure review changed.");}});
        }catch(Exception changed){showNotice("Reopen the original independently executed source Work.");}
    }
    private void retainCompositeSourceSystem(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            track(new AlertDialog.Builder(this).setTitle("Retain reusable source system?").setMessage("Save the exact independently assessed composition to this project's private sources. In a new objective, select this saved system together with its original repositories and separate prior assessment. The new objective will independently reopen the source mechanism and verify its own behavior.").setNegativeButton("Cancel",null).setPositiveButton("Retain",(d,k)->{if(owner.current(state))perform(()->runtime.retainCompositeSourceSystem(owner.id(),owner.exactResultDigest()),v->{if("project".equals(v.opt("retention")))toast("Reusable source system retained in project sources.");else showNotice("Retention could not be verified.");});}).create(),sheet);
        }catch(Exception changed){showNotice("Reopen the original source system Work result.");}
    }
    /** A selected actual failed Work can enter the existing durable local
     * competence acquisition path, with newly reviewed independent sources. */
    private void reviseFailedProjectCompetence(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;WorkOwner owner=selection.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            JSONObject request=owner.work().row(state).getJSONObject("request");String project=request.getString("project"),conversation=request.getString("conversation_id");
            perform(()->runtime.failedProjectCompetenceRevisionBasis(project,conversation,owner.id(),owner.exactResultDigest()).put("choices",runtime.originalSourceStudyChoices(project,conversation)),basis->{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;try{JSONArray choices=basis.getJSONArray("choices");if(choices.length()<2){showNotice("Select fresh original construction and separate assessment sources in this project first.");return;}
                    String[] labels=new String[choices.length()];boolean[] checked=new boolean[choices.length()];for(int i=0;i<choices.length();i++)labels[i]=choices.getJSONObject(i).optString("name","Original source");
                    track(new AlertDialog.Builder(this).setTitle("Choose fresh original repair evidence").setMultiChoiceItems(labels,checked,(d,j,on)->checked[j]=on).setNegativeButton("Cancel",null).setPositiveButton("Review roles",(d,k)->{
                        if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;try{JSONArray refs=new JSONArray();for(int i=0;i<checked.length;i++)if(checked[i]){JSONObject x=choices.getJSONObject(i);String kind=x.optString("kind");if(java.util.Set.of("source-experience",ControlProjectCompilerContinuation.REVISION_STUDY_KIND,ControlOriginalRelationStudySources.KIND,ControlFailedCompetenceOperatorSource.KIND).contains(kind)){JSONObject ref=new JSONObject().put("kind",kind).put("taskId",x.getString("taskId")).put("resultPin",x.getString("resultPin"));if(x.has("originalPointer"))ref.put("originalPointer",x.getString("originalPointer"));refs.put(ref);}else refs.put(new JSONObject().put("kind","document").put("source",x));}
                            if(refs.length()<2||refs.length()>16){showNotice("Choose 2–16 separate actual sources.");return;}JSONObject prior=basis.getJSONObject("reviewedPriorFailureRef");perform(()->runtime.projectCompetenceRevisionSourceChoices(project,conversation,prior,refs),roles->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))revisionSourceRoles(project,conversation,prior,refs,roles,owner,sheet);});
                        }catch(Exception changed){showNotice("The exact source review changed.");}
                    }).create(),sheet);
                }catch(Exception changed){showNotice("Original failed mechanism or fresh sources unavailable.");}
            });
        }catch(Exception changed){showNotice("Reopen the original failed competence Work.");}
    }
    private void revisionSourceRoles(String project,String conversation,JSONObject prior,JSONArray refs,JSONObject basis,WorkOwner owner,WorkEvidence sheet){
        try{JSONArray rows=basis.getJSONArray("actualOriginalStudySources");LinearLayout content=form();android.widget.Spinner[] picks=new android.widget.Spinner[rows.length()];java.util.ArrayList<java.util.List<String>> roles=new java.util.ArrayList<>();
            content.addView(text("The old failed independent source cannot become construction data. Select new evidence to distinguish the old computation and a separate independent outcome set. The earlier mechanism is only an isolated repair donor.",14,DesignSystem.MUTED,false));
            for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);JSONArray available=row.getJSONArray("allowedRevisionRoles");java.util.List<String> keys=new java.util.ArrayList<>(),labels=new java.util.ArrayList<>();for(int j=0;j<available.length();j++){String key=available.getString(j);keys.add(key);labels.add(switch(key){case "fitSourceIds"->"Original construction observations";case "competenceEvaluationSourceIds"->"Fresh independent outcomes";default->"Original implementation / operator";});}
                if(keys.isEmpty()){showNotice("A selected source is protected prior assessment evidence or has no eligible original role. Choose a different source.");return;}roles.add(keys);
                content.addView(text(row.getString("label"),13,DesignSystem.MUTED,true));android.widget.Spinner picker=new android.widget.Spinner(this);picks[i]=picker;picker.setAdapter(new android.widget.ArrayAdapter<>(this,android.R.layout.simple_spinner_dropdown_item,labels));int suggested=keys.indexOf(row.optString("suggestedStudyRole"));if(suggested>=0)picker.setSelection(suggested);content.addView(picker,new LinearLayout.LayoutParams(-1,-2));}
            ScrollView scroll=new ScrollView(this);scroll.addView(content);track(new AlertDialog.Builder(this).setTitle("Review fresh repair source roles").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Inspect mappings",(d,k)->{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;try{JSONArray fit=new JSONArray(),evaluation=new JSONArray(),operators=new JSONArray();for(int i=0;i<rows.length();i++){String id=rows.getJSONObject(i).getString("sourceId"),key=roles.get(i).get(picks[i].getSelectedItemPosition());switch(key){case "fitSourceIds"->fit.put(id);case "competenceEvaluationSourceIds"->evaluation.put(id);default->operators.put(id);}}if(fit.length()==0||evaluation.length()==0){showNotice("Choose original construction and separate independent outcomes.");return;}
                    perform(()->runtime.previewProjectCompetenceRevision(project,conversation,prior,refs,fit,evaluation,operators),preview->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))revisionMappings(project,conversation,prior,refs,fit,evaluation,operators,preview,owner,sheet);});
                }catch(Exception changed){showNotice("Original repair source roles changed.");}
            }).create(),sheet);
        }catch(Exception changed){showNotice("Fresh original repair evidence is unavailable.");}
    }
    private void revisionMappings(String project,String conversation,JSONObject prior,JSONArray refs,JSONArray fit,JSONArray evaluation,JSONArray operators,JSONObject preview,WorkOwner owner,WorkEvidence sheet){
        try{JSONArray mappings=preview.getJSONArray("choices");if(mappings.length()==0){showNotice("No compatible original construction and independent outcome role mapping was established.");return;}String[] labels=new String[mappings.length()];for(int i=0;i<mappings.length();i++){JSONObject m=mappings.getJSONObject(i);JSONArray roles=m.getJSONArray("inputRoles");java.util.ArrayList<String> names=new java.util.ArrayList<>();for(int j=0;j<roles.length();j++){JSONObject r=roles.getJSONObject(j);names.add(r.getString("fitField")+" → "+r.getString("evaluationField"));}labels[i]=String.join(", ",names)+" → "+m.getString("fieldRole");}
            track(new AlertDialog.Builder(this).setTitle("Select the exact independent role mapping").setItems(labels,(d,i)->{if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;try{String scope=preview.getString("scopeDigest"),mapping=mappings.getJSONObject(i).getString("mappingDigest");perform(()->runtime.reviewProjectCompetenceRevision(project,conversation,prior,refs,fit,evaluation,operators,scope,mapping),review->{if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;track(new AlertDialog.Builder(this).setTitle("Start isolated competence repair?").setMessage("Control will use fresh construction evidence to revise the earlier local mechanism, compare the frozen candidate and baseline on separately selected original outcomes, and save actual results in Work. Nothing is activated, published or deployed automatically.").setNegativeButton("Cancel",null).setPositiveButton("Start Work",(dd,k)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitProjectCompetenceAcquisition(review)),queued->{select("Work");toast("Isolated competence repair queued.");refresh();});}).create(),sheet);});}catch(Exception changed){showNotice("Exact repair mapping changed.");}}).setNegativeButton("Cancel",null).create(),sheet);
        }catch(Exception changed){showNotice("The exact repair mapping is unavailable.");}
    }
    private void retainOriginalProjectCompetence(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            JSONArray choices=ControlProjectCompetence.retentionStudyChoices(result);
            if(choices.length()>1){
                String[] labels=new String[choices.length()];for(int i=0;i<choices.length();i++){JSONObject choice=choices.getJSONObject(i);String title=choice.getString("name");if(title.length()>160)title=title.substring(0,157)+"…";labels[i]=title+" · "+choice.getString("artifactDigest").substring(0,12);}
                track(new AlertDialog.Builder(this).setTitle("Choose the exact independently assessed capability").setItems(labels,(d,which)->{
                    if(!owner.current(state))return;JSONObject choice=choices.optJSONObject(which);if(choice!=null)retainOriginalProjectCompetenceSelection(owner,choice.optString("artifactDigest"),choice.optBoolean("componentOnly"),sheet);
                }).setNegativeButton("Cancel",null).create(),sheet);return;
            }
            JSONObject choice=choices.length()==1?choices.getJSONObject(0):null;
            retainOriginalProjectCompetenceSelection(owner,choice==null?"":choice.getString("artifactDigest"),choice!=null&&choice.optBoolean("componentOnly"),sheet);
        }catch(Exception changed){showNotice("Reopen the original assessed competence.");}
    }
    private void retainOriginalProjectCompetenceSelection(WorkOwner owner,String artifactDigest,boolean componentOnly,WorkEvidence sheet){
        if(!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
        try{
            EditText name=editor("Reusable name, e.g. source-analysis",false);
            track(new AlertDialog.Builder(this).setTitle(componentOnly?"Retain this independently assessed component?":"Retain this genuinely assessed capability?")
                .setMessage(componentOnly?"This exact component passed its separate original assessment. Retaining it does not establish that the complete original goal was solved. Later tasks still require fresh inputs.":"The same project intelligence can reuse its qualified computation or source-backed research method in later objectives. No historical input values or permission to access new sources is copied.")
                .setView(name).setNegativeButton("Cancel",null).setPositiveButton("Review",(d,k)->{
                    if(!owner.current(state))return;String alias=name.getText().toString().strip().toLowerCase(java.util.Locale.ROOT);
                    if(!alias.matches("[a-z0-9][a-z0-9_-]{0,62}")){showNotice("Use a short name with letters, digits, hyphens or underscores.");return;}
                    perform(()->runtime.reviewProjectCompetenceFromWork(owner.id(),owner.exactResultDigest(),alias,artifactDigest),scope->{
                        if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                        JSONObject descriptor=scope.optJSONObject("descriptor");String details=descriptor==null?"":descriptor.optString("originalObjective","");
                        track(new AlertDialog.Builder(this).setTitle("Retain "+alias+"?").setMessage(details+"\n\n"+("replace".equals(scope.optString("retentionAction"))?"A qualified differential improvement will replace the exact prior revision; it remains available for rollback.":"The independently assessed source and original Work will remain live dependencies."))
                            .setNegativeButton("Cancel",null).setPositiveButton("Retain",(d2,k2)->{
                                if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitProjectCompetenceRetention(scope)),r->toast("Original project competence retention queued."));
                            }).create(),sheet);
                    });
                }).create(),sheet);
        }catch(Exception changed){showNotice("Reopen the original assessed competence.");}
    }
    /** Contextual transfer starts from an actual retained origin Work
     * receipt, obtains a separately selected destination scope and fresh
     * original case documents, and queues existing durable Work. */
    private void crossProjectCompetenceDestination(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;
            WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            String origin=result.getString("project"),alias=result.getString("alias"),record=result.getString("recordId");
            java.util.TreeSet<String> projects=new java.util.TreeSet<>(MemoryPage.projects(state));projects.remove("*");projects.remove(origin);
            JSONObject sources=state.optJSONObject("sources");if(sources!=null)for(var it=sources.keys();it.hasNext();){JSONObject x=sources.optJSONObject(it.next());
                if(x!=null&&"project".equals(x.opt("kind"))){String p=x.optString("project");if(!p.isBlank()&&!p.equals(origin)&&!"*".equals(p))projects.add(p);}}
            if(projects.isEmpty()){showNotice("Import original destination evidence into another project first.");return;}
            String[] destinations=projects.toArray(new String[0]);
            track(new AlertDialog.Builder(this).setTitle("Requalify "+alias+" in which project?")
                .setItems(destinations,(d,i)->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))crossProjectCompetenceObjective(origin,alias,record,destinations[i],owner,sheet);})
                .setNegativeButton("Cancel",null).create(),sheet);
        }catch(Exception changed){showNotice("Reopen the exact current retained project competence.");}
    }
    private void crossProjectCompetenceObjective(String origin,String alias,String record,String destination,WorkOwner owner,WorkEvidence sheet){
        if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
        EditText objective=editor("What should the transferred intelligence accomplish in "+destination+"?",true);
        track(new AlertDialog.Builder(this).setTitle("New original objective").setView(objective)
            .setMessage("Use a genuinely new destination objective and original evidence. Control will requalify the retained computation or research method locally; old project examples or permissions will not be copied.")
            .setNegativeButton("Cancel",null).setPositiveButton("Choose original sources",(d,k)->{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                String goal=objective.getText().toString().strip();if(goal.isEmpty()){showNotice("Enter the new original destination objective.");return;}
                // A private Work scope only, not a new conversation or
                // automatic transfer of the source project's chat history.
                String workScope=java.util.UUID.randomUUID().toString();
                perform(()->new JSONObject().put("documents",runtime.reviewedParallelDocumentChoices(destination)),v->{
                    if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                    JSONArray docs=v.optJSONArray("documents");if(docs==null||docs.length()<2){showNotice("Select at least two fresh original destination documents, with separate construction evidence and independent outcome or research evidence.");return;}
                    String[] labels=new String[docs.length()];boolean[] checked=new boolean[docs.length()];
                    for(int i=0;i<docs.length();i++){JSONObject row=docs.optJSONObject(i);labels[i]=row==null?"Unavailable original":row.optString("name",row.optString("alias","Original source"));}
                    track(new AlertDialog.Builder(this).setTitle("Select original destination case sources")
                        .setMultiChoiceItems(labels,checked,(dd,i,on)->checked[i]=on)
                        .setNegativeButton("Cancel",null).setPositiveButton("Review roles",(dd,w)->{
                            if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                            try{JSONArray refs=new JSONArray();for(int i=0;i<checked.length;i++)if(checked[i])refs.put(new JSONObject().put("kind","document").put("source",docs.getJSONObject(i)));
                                if(refs.length()<2||refs.length()>16){showNotice("Select 2–16 separate original documents.");return;}
                                perform(()->runtime.crossProjectLearningSourceChoices(origin,alias,record,destination,workScope,goal,refs),basis->{
                                    if(owner.current(state)&&evidenceDialogs.containsValue(sheet))crossProjectCompetenceRoles(origin,alias,record,destination,workScope,goal,refs,basis,owner,sheet);
                                });
                            }catch(Exception changed){showNotice("Selected destination originals changed.");}
                        }).create(),sheet);
                });
            }).create(),sheet);
    }
    private void crossProjectCompetenceRoles(String origin,String alias,String record,String destination,String conversation,String goal,JSONArray refs,
            JSONObject basis,WorkOwner owner,WorkEvidence sheet){
        try{
            JSONArray choices=basis.getJSONArray("actualDestinationOriginalSourceChoices");
            java.util.HashSet<String> proposedAssessment=new java.util.HashSet<>();
            JSONArray suggestion=basis.getJSONObject("suggestedDestinationPartitions").getJSONArray("evaluationSourceIds");
            for(int i=0;i<suggestion.length();i++)proposedAssessment.add(suggestion.getString(i));
            LinearLayout content=form();android.widget.Spinner[] picks=new android.widget.Spinner[choices.length()];
            boolean[] replay=new boolean[choices.length()],assessment=new boolean[choices.length()];
            for(int i=0;i<choices.length();i++){
                JSONObject x=choices.getJSONObject(i);replay[i]=x.optBoolean("freshFitReplayAllowed");assessment[i]=x.optBoolean("freshIndependentAssessmentAllowed");
                if(!replay[i]&&!assessment[i]){showNotice("One selected original is not an eligible destination case observation.");return;}
                String sha=x.getString("sourceSha256");content.addView(text(x.optString("label","Original source")+" · "+sha.substring(0,12),13,DesignSystem.MUTED,true));
                android.widget.Spinner picker=new android.widget.Spinner(this);picks[i]=picker;
                String[] roles=replay[i]&&assessment[i]?new String[]{"Fresh construction evidence","Separate independent evidence"}:
                    replay[i]?new String[]{"Fresh construction evidence"}:new String[]{"Separate independent evidence"};
                android.widget.ArrayAdapter<String> adapter=new android.widget.ArrayAdapter<>(this,android.R.layout.simple_spinner_dropdown_item,roles);picker.setAdapter(adapter);
                if(roles.length==2&&(proposedAssessment.contains(x.getString("sourceId"))||(proposedAssessment.isEmpty()&&i==choices.length()-1)))picker.setSelection(1);
                content.addView(picker,new LinearLayout.LayoutParams(-1,-2));
            }
            ScrollView scroll=new ScrollView(this);scroll.addView(content);
            track(new AlertDialog.Builder(this).setTitle("Separate construction from independent evidence").setView(scroll)
                .setMessage("Confirm which original records supply fresh construction inputs and which supply separate independent outcomes or research evidence. Suggestions use source labels only, not outcome values.")
                .setNegativeButton("Cancel",null).setPositiveButton("Review study",(d,k)->{
                    if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                    try{
                        JSONArray fit=new JSONArray(),eval=new JSONArray();for(int i=0;i<choices.length();i++){String id=choices.getJSONObject(i).getString("sourceId");
                            boolean independent=!replay[i]||assessment[i]&&picks[i].getSelectedItemPosition()==1;
                            if(independent)eval.put(id);else fit.put(id);
                        }
                        if(fit.length()==0||eval.length()==0){showNotice("Select separate replay and independent outcome sources.");return;}
                        perform(()->runtime.reviewCrossProjectLearningStudy(origin,alias,record,destination,conversation,goal,refs,fit,eval),scope->{
                            if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                            track(new AlertDialog.Builder(this).setTitle("Run the destination competence study?")
                                .setMessage("Origin: "+origin+" / "+alias+"\nDestination: "+destination+"\n\n"+goal+"\n\nControl will requalify the actual retained computation or source method using fresh destination originals and separately selected evidence. No origin edits, historical examples, external effects or automatic activation. A successfully requalified skill can be retained separately in destination Work.")
                                .setNegativeButton("Cancel",null).setPositiveButton("Run locally",(dd,j)->{
                                    if(owner.current(state)&&evidenceDialogs.containsValue(sheet))perform(()->new JSONObject().put("id",runtime.submitCrossProjectLearningStudy(scope)),r->toast("Destination requalification queued in Work."));
                                }).create(),sheet);
                        });
                    }catch(Exception changed){showNotice("The selected destination source roles changed.");}
                }).create(),sheet);
        }catch(Exception changed){showNotice("Original destination source identities changed.");}
    }
    private void restoreOriginalProjectCompetence(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            perform(()->runtime.reviewProjectCompetenceRollbackFromWork(owner.id(),owner.exactResultDigest()),scope->{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                track(new AlertDialog.Builder(this).setTitle("Restore the exact earlier qualified project competence?")
                    .setMessage("The earlier original Work, source dependencies and assessment must still be valid. This changes only the active project competence pointer, not the underlying source or any external system.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Restore",(d,k)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitProjectCompetenceRetention(scope)),r->toast("Exact project competence rollback queued."));}).create(),sheet);
            });
        }catch(Exception changed){showNotice("The original retained competence changed.");}
    }
    private void prepareOriginalCompilerDiagnostics(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            perform(()->runtime.reviewProjectCompilerDiagnostics(owner.id(),owner.exactResultDigest()),scope->{if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                track(new AlertDialog.Builder(this).setTitle("Prepare original source compiler diagnosis?").setMessage("Freeze the exact original repository for a separate, owner-reviewed isolated compiler observation. No compiler runs now, and compilation alone cannot establish intended behavior.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Prepare diagnostic plan",(d,k)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitProjectCompilerContinuation(scope)),r->toast("Original compiler diagnostic plan queued in Work."));}).create(),sheet);
            });
        }catch(Exception changed){showNotice("The exact original repository is unavailable for compiler diagnosis.");}
    }
    private void prepareOriginalProjectCompiler(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            perform(()->new JSONObject().put("candidates",runtime.projectCompilerCandidateChoices(owner.id(),owner.exactResultDigest())),v->{try{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                JSONArray alternatives=v.getJSONArray("candidates");if(alternatives.length()==0){showNotice("No exact original source candidate is available.");return;}
                if(alternatives.length()==1){prepareCompilerEvidence(owner,sheet,alternatives.getJSONObject(0).optString("selector",""));return;}
                String[] labels=new String[alternatives.length()];for(int i=0;i<labels.length;i++){JSONObject row=alternatives.getJSONObject(i);String pin=row.getString("selector");labels[i]=row.getString("name")+" · "+pin.substring(0,12);}
                track(new AlertDialog.Builder(this).setTitle("Choose the exact original generated source candidate").setItems(labels,(d,k)->{try{if(owner.current(state))prepareCompilerEvidence(owner,sheet,alternatives.getJSONObject(k).getString("selector"));}catch(Exception changed){showNotice("The original source candidate changed.");}}).setNegativeButton("Cancel",null).create(),sheet);
            }catch(Exception changed){showNotice("Exact original source candidates unavailable.");}});
        }catch(Exception changed){showNotice("Reopen the original settled software candidate.");}
    }
    private void prepareCompilerEvidence(WorkOwner owner,WorkEvidence sheet,String selector){
        if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
        perform(()->new JSONObject().put("choices",runtime.projectCompilerAssessmentChoices(owner.id(),owner.exactResultDigest())),v->{try{
            if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
            JSONArray choices=v.getJSONArray("choices");String[] labels=new String[choices.length()+1];
            labels[0]="Compile-only diagnostic (no behavioral qualification)";
            for(int i=0;i<choices.length();i++)labels[i+1]=choices.getJSONObject(i).getString("name");
            track(new AlertDialog.Builder(this).setTitle("Choose source verification evidence").setItems(labels,(d,k)->{
                if(!owner.current(state))return;try{
                    if(k==0){track(new AlertDialog.Builder(this).setTitle("Freeze this source candidate for compiler diagnosis?").setMessage("Prepare a separately reviewed isolated compile-only plan for the exact generated source. No compiler runs now. No existing tests or acceptance documents are required; compilation cannot qualify intended behavior.")
                        .setNegativeButton("Cancel",null).setPositiveButton("Prepare diagnostic plan",(d2,k2)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitProjectCompilerContinuation(runtime.reviewProjectCompilerCandidateDiagnostics(owner.id(),owner.exactResultDigest(),selector))),r->toast("Exact source candidate diagnostic plan queued in Work."));}).create(),sheet);return;}
                    JSONObject doc=choices.getJSONObject(k-1);track(new AlertDialog.Builder(this).setTitle("Freeze this isolated project verification plan?").setMessage("Control will derive a precise compiler and original-behavior verification plan. No compiler, original repository modification, installation or publication runs from this action.")
                        .setNegativeButton("Cancel",null).setPositiveButton("Prepare plan",(d2,k2)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitProjectCompilerContinuation(runtime.reviewProjectCompilerPrepare(owner.id(),owner.exactResultDigest(),doc,selector))),r->toast("Exact isolated compiler plan queued in Work."));}).create(),sheet);
                }catch(Exception changed){showNotice("The original independent assessment changed.");}
            }).setNegativeButton("Cancel",null).create(),sheet);
        }catch(Exception changed){showNotice("Original source verification evidence unavailable.");}});
    }
    private void prepareFreshProjectCompilerAssessment(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            perform(()->new JSONObject().put("choices",runtime.projectCompilerFreshAssessmentChoices(owner.id(),owner.exactResultDigest())),v->{try{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;JSONArray choices=v.getJSONArray("choices");if(choices.length()==0){showNotice("A new independently authored behavior document is required. Previous construction and development evidence cannot be reused as fresh qualification.");return;}
                String[] labels=new String[choices.length()];for(int i=0;i<labels.length;i++)labels[i]=choices.getJSONObject(i).getString("name");
                track(new AlertDialog.Builder(this).setTitle("Choose fresh independent behavior evidence").setItems(labels,(d,k)->{try{if(!owner.current(state))return;JSONObject doc=choices.getJSONObject(k);
                    track(new AlertDialog.Builder(this).setTitle("Prepare independent assessment of these exact source bytes?").setMessage("The prior paired worker receipt and source revision remain unchanged. The new assessment has separate evidence and requires a separate worker review. This prepares a plan only; no compiler or application runs now.").setNegativeButton("Cancel",null).setPositiveButton("Prepare assessment",(d2,k2)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitProjectCompilerContinuation(runtime.reviewProjectCompilerFreshAssessment(owner.id(),owner.exactResultDigest(),doc))),r->toast("Fresh independent source verification plan queued in Work."));}).create(),sheet);
                }catch(Exception changed){showNotice("Fresh independent evidence changed.");}}).setNegativeButton("Cancel",null).create(),sheet);
            }catch(Exception changed){showNotice("Fresh independently authored behavior evidence unavailable.");}});
        }catch(Exception changed){showNotice("Reopen the exact earlier reviewed source observation.");}
    }
    private void chooseCompilerAlternative(JSONObject result,WorkEvidence sheet,java.util.function.Consumer<String> selected){
        try{
            JSONArray alternatives=result.optJSONArray("actualReviewedCompilerRepairAlternativePlans");
            if(alternatives==null||alternatives.length()==0||alternatives.length()==1&&result.optJSONObject("nextReviewedWorkerPlan")!=null){selected.accept("");return;}
            String[] labels=new String[alternatives.length()];for(int i=0;i<labels.length;i++){JSONObject row=alternatives.getJSONObject(i),artifact=row.getJSONObject("actualExactOriginalCauseSourceRepair");JSONArray edits=artifact.getJSONArray("exactSourceExpressionEdits");JSONObject first=edits.getJSONObject(0);
                String change=behaviorLabel(first.optString("exactBefore")+" → "+first.optString("replacement"));JSONObject causal=row.optJSONObject("actualOriginalSourceCausalConsequenceAssessment");String scope="";if(causal!=null){JSONArray failed=causal.optJSONArray("actualPriorFailedProbeIdsPotentiallyAffected"),passing=causal.optJSONArray("actualPriorPassingProbeIdsPotentiallyAffected");scope=" · may affect "+(failed==null?0:failed.length())+" failed / "+(passing==null?0:passing.length())+" passing observations";}labels[i]=first.optString("path")+" · "+change+(edits.length()>1?" · "+edits.length()+" edits":"")+scope+" · "+row.getString("alternativeId").substring(0,12);}
            track(new AlertDialog.Builder(this).setTitle("Choose the exact isolated repair alternative").setItems(labels,(d,i)->{try{selected.accept(alternatives.getJSONObject(i).getString("alternativeId"));}catch(Exception changed){showNotice("Original source alternative changed.");}}).setNegativeButton("Cancel",null).create(),sheet);
        }catch(Exception changed){showNotice("Original source alternatives unavailable.");}
    }
    private void exportOriginalProjectCompiler(JSONObject result,WorkEvidence sheet){
        try{
            if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            chooseCompilerAlternative(result,sheet,alternative->{if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;perform(()->runtime.exportExactProjectCompilerPlan(owner.id(),owner.exactResultDigest(),alternative),v->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))exportReviewedDerived("Exact isolated project verification plan",v,sheet,owner);});});
        }catch(Exception changed){showNotice("The exact source and assessment plan changed.");}
    }
    private void continueOriginalProjectCompiler(JSONObject result,WorkEvidence sheet){
        try{
            if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            chooseCompilerAlternative(result,sheet,alternative->{if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
            track(new AlertDialog.Builder(this).setTitle("Check earlier isolated worker observations?")
                .setMessage("Only the selected plan and source manifest identities are sent to the paired worker. No new build is requested.")
                .setNegativeButton("Cancel",null).setPositiveButton("Check",(d,k)->perform(()->new JSONObject().put("choices",runtime.projectCompilerObservationChoices(owner.id(),owner.exactResultDigest(),alternative)),v->{try{
                    if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;JSONArray choices=v.getJSONArray("choices");
                    if(choices.length()==0){showNotice("No matching actual earlier isolated compiler receipt has been retained.");return;}
                    String[] labels=new String[choices.length()];for(int i=0;i<labels.length;i++){JSONObject r=choices.getJSONObject(i).getJSONObject("choice");labels[i]="Compiler exit "+r.getInt("compilerExitCode")+" · "+r.getString("receiptSha256").substring(0,12);}
                    track(new AlertDialog.Builder(this).setTitle("Choose the exact previous worker observation").setItems(labels,(dd,j)->{
                        if(owner.current(state)&&evidenceDialogs.containsValue(sheet))try{
                            JSONObject choice=choices.getJSONObject(j);perform(()->runtime.reviewPriorWorkerTest(choice),reviewed->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))showPriorWorkerTest(choice,reviewed,owner,sheet);});
                        }catch(Exception changed){showNotice("The exact selected test receipt changed.");}
                    }).setNegativeButton("Cancel",null).create(),sheet);
                }catch(Exception changed){showNotice("Exact previous worker observation unavailable.");}})).create(),sheet);});
        }catch(Exception changed){showNotice("Reopen the original compiler plan.");}
    }
    private boolean priorWorkerTestCurrent(JSONObject choice,JSONObject reviewed,WorkOwner owner,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state))return false;
        try{return owner.id().equals(reviewed.opt("originalTaskId"))&&owner.exactResultDigest().equals(reviewed.opt("originalResultPin"))&&choice.getJSONObject("choice").getString("receiptSha256").equals(reviewed.opt("receiptSha256"))&&choice.getString("pair").equals(ControlIntegrationServices.pairedScope(this));}catch(Exception changed){return false;}
    }
    private void showPriorWorkerTest(JSONObject choice,JSONObject reviewed,WorkOwner owner,WorkEvidence sheet){
        if(!priorWorkerTestCurrent(choice,reviewed,owner,sheet))return;
        try{
            JSONObject summary=reviewed.getJSONObject("summary");String raw=reviewed.getString("receiptJson"),pin=reviewed.getString("receiptSha256");
            if(!pin.equals(ControlWorkExportVerification.digest(raw.getBytes(StandardCharsets.UTF_8))))throw new SecurityException("Original worker test bytes changed");
            LinearLayout content=form();content.addView(text("Compiler exit "+summary.getInt("compilerExitCode")+" · Independent acceptance "+(summary.isNull("independentAcceptanceExitCode")?"not run":"exit "+summary.getInt("independentAcceptanceExitCode")),16,DesignSystem.TEXT,true));
            content.addView(text(summary.getInt("actualReportedProbeCount")+" actual reported probe outputs of "+summary.getInt("originalPlannedProbeCount")+" planned. No independent expected-value comparison is performed by this read. No physical device or new execution is established.",14,DesignSystem.MUTED,false));
            TextView ids=text("Worker profile: "+summary.getString("workerProfileKind")+"\nProfile SHA-256: "+summary.getString("workerProfileSha256")+"\nImage: "+summary.optString("workerImageDigest")+"\nApproved plan: "+reviewed.getString("originalPlanSha256")+"\nSource manifest: "+reviewed.getString("originalSourceManifestSha256")+"\nOriginal receipt: "+pin,12,DesignSystem.MUTED,false);ids.setTextIsSelectable(true);content.addView(ids);
            JSONObject worker=new JSONObject(raw);TextView diagnostics=text(worker.getString("diagnosticText"),13,DesignSystem.TEXT,false);diagnostics.setTypeface(android.graphics.Typeface.MONOSPACE);diagnostics.setTextIsSelectable(true);
            content.addView(text(summary.optBoolean("diagnosticTranscriptComplete")?"Complete retained final compiler transcript":"Retained compiler diagnostic excerpt; full output is not available in this receipt.",13,DesignSystem.MUTED,true));content.addView(diagnostics);
            if(summary.optBoolean("runtimeDiagnosticStreamsPresent"))content.addView(text("Retained acceptance failure/incomplete runtime diagnostic streams are included in exact receipt JSON.",13,DesignSystem.MUTED,false));
            if(summary.optBoolean("candidateDerivedAssessmentPresent"))content.addView(text("Candidate-derived assessment is present but is not independent oracle evidence.",13,DesignSystem.MUTED,false));
            content.addView(button("Inspect exact receipt JSON",()->inspectPriorWorkerTestRaw(raw,choice,reviewed,owner,sheet)));
            content.addView(button("Save exact receipt JSON",()->{
                if(pendingExport!=null||!priorWorkerTestCurrent(choice,reviewed,owner,sheet))return;
                // The exact receipt is already observed; saving does not read or execute on the worker again.
                byte[] bytes=raw.getBytes(StandardCharsets.UTF_8);try{if(!pin.equals(ControlWorkExportVerification.digest(bytes)))throw new SecurityException("Worker receipt bytes changed");pendingExport=new PendingExport(bytes,owner);Intent create=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_TITLE,"isolated-worker-test-"+pin.substring(0,12)+".json").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);startActivityForResult(create,EXPORT_RESULT);}catch(Exception changed){pendingExport=null;showNotice("Original receipt or export destination unavailable.");}
            }));
            content.addView(button("Continue using this observation…",()->{
                if(!priorWorkerTestCurrent(choice,reviewed,owner,sheet))return;
                track(new AlertDialog.Builder(this).setTitle("Continue original objective from this exact observation?").setMessage("The original plan and prior worker report remain unchanged. This requests native analysis or an isolated source proposal, not a new build, test, publication or device execution.").setNegativeButton("Cancel",null).setPositiveButton("Continue",(d,k)->{
                    if(!priorWorkerTestCurrent(choice,reviewed,owner,sheet))return;
                    perform(()->{JSONObject scope=runtime.reviewProjectCompilerAdvance(choice);if(!reviewed.getString("reviewScopeDigest").equals(scope.opt("reviewDigest")))throw new SecurityException("Original source/receipt review changed");return new JSONObject().put("id",runtime.submitProjectCompilerContinuation(scope));},r->toast("Original compiler continuation queued in Work."));
                }).create(),sheet);
            }));
            ScrollView scroll=new ScrollView(this);scroll.addView(content);AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Actual earlier isolated worker observation").setView(scroll).setPositiveButton("Close",null).create();dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);track(dialog,sheet);
        }catch(Exception changed){showNotice("The exact retained worker receipt could not be displayed.");}
    }
    private void inspectPriorWorkerTestRaw(String raw,JSONObject choice,JSONObject reviewed,WorkOwner owner,WorkEvidence sheet){
        if(!priorWorkerTestCurrent(choice,reviewed,owner,sheet))return;
        LinearLayout content=form();TextView position=text("",12,DesignSystem.MUTED,false),page=text("",13,DesignSystem.TEXT,false);page.setTypeface(android.graphics.Typeface.MONOSPACE);page.setTextIsSelectable(true);content.addView(position);content.addView(page);
        java.util.ArrayList<Integer> offsets=new java.util.ArrayList<>();int[] start={0},end={0};LinearLayout nav=DesignSystem.horizontal(this);TextView back=button("Previous",()->{}),next=button("Next",()->{});nav.addView(back,new LinearLayout.LayoutParams(0,-2,1));nav.addView(next,new LinearLayout.LayoutParams(0,-2,1));content.addView(nav);
        Runnable refresh=()->{if(!priorWorkerTestCurrent(choice,reviewed,owner,sheet)){page.setText("");position.setText("Original receipt no longer current.");back.setEnabled(false);next.setEnabled(false);return;}end[0]=GeneratedWorkFiles.pageEnd(raw,start[0],32000);page.setText(raw.substring(start[0],end[0]));position.setText("Exact receipt characters "+(start[0]+1)+"–"+end[0]+" of "+raw.length());back.setEnabled(!offsets.isEmpty());next.setEnabled(end[0]<raw.length());};
        back.setOnClickListener(v->{if(!offsets.isEmpty()){start[0]=offsets.remove(offsets.size()-1);refresh.run();}});next.setOnClickListener(v->{if(end[0]<raw.length()){offsets.add(start[0]);start[0]=end[0];refresh.run();}});refresh.run();ScrollView scroll=new ScrollView(this);scroll.addView(content);AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Unedited worker receipt JSON").setView(scroll).setPositiveButton("Close",null).create();dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);track(dialog,sheet);
    }
    private void resumeOriginalProjectCompilerSearch(JSONObject result,WorkEvidence sheet){
        try{if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;WorkOwner owner=selected.exactResult(ControlCognitiveTasks.requestSha256(result));if(!owner.current(state))return;
            track(new AlertDialog.Builder(this).setTitle("Continue examining source repair alternatives?").setMessage("Reuse the exact previously reviewed failed compiler evidence. No new build or execution is requested.").setNegativeButton("Cancel",null).setPositiveButton("Continue",(d,k)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitProjectCompilerContinuation(runtime.reviewProjectCompilerSearchResume(owner.id(),owner.exactResultDigest()))),v->toast("Source repair alternative investigation queued in Work."));}).create(),sheet);
        }catch(Exception changed){showNotice("Reopen the exact original compiler search result.");}
    }
    private void exportOriginalIndependentSuite(JSONObject result,WorkEvidence sheet,boolean inputOnly){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selection.exactResult(pin);if(!owner.current(state))return;perform(()->runtime.exportExactIndependentSuite(owner.id(),pin,inputOnly),v->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))exportReviewedDerived(inputOnly?"Independent inputs only":"Trusted independent oracle suite",v,sheet,owner);});}catch(Exception unavailable){showNotice("Original independent evidence changed or was withdrawn.");}}
    /** Select actual separately authored evidence rather than inventing
     * expected answers from the candidate. The native mapper proposes exact
     * observable outcome roles and the owner reviews ambiguity. */
    /** Reuse a real, retained conversational failure and its later authored
     * correction as an original independent case. Neither the old answer nor
     * Control's own proposed fix supplies the expected outcome. */
    private static String behaviorLabel(String raw){
        String text=raw==null?"":raw.strip().replaceAll("\\s+"," ");int end=text.offsetByCodePoints(0,Math.min(150,text.codePointCount(0,text.length())));
        return text.substring(0,end)+(end<text.length()?"…":"");
    }
    private void prepareIndependentConversationSuite(JSONObject candidate,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;
            WorkOwner owner=selection.exactResult(ControlCognitiveTasks.requestSha256(candidate));if(!owner.current(state))return;
            AssistantConversation chat=AssistantSession.INSTANCE.conversation;
            if(!"Control".equals(chat.project)){showNotice("Open the retained Control conversation containing the actual correction.");return;}
            AssistantConversation.Review chatReview=chat.review();String objective=candidate.getString("originalControlSourceObjective");
            java.util.ArrayList<Integer> pairs=new java.util.ArrayList<>();java.util.ArrayList<String> labels=new java.util.ArrayList<>();
            for(int i=chat.messages.size()-3;i>=0;i--){
                AssistantConversation.Message u=chat.messages.get(i),r=chat.messages.get(i+1);
                if(!"user".equals(u.role)||!"assistant".equals(r.role)||java.util.Set.of("running","interrupted","cancelled").contains(r.state)||u.text==null||u.text.isBlank())continue;
                boolean later=false;for(int j=i+2;j<chat.messages.size();j++)if("user".equals(chat.messages.get(j).role)&&chat.messages.get(j).text!=null&&!chat.messages.get(j).text.isBlank()){later=true;break;}
                if(later){pairs.add(i);labels.add(behaviorLabel(u.text)+"\nActual reply: "+behaviorLabel(r.text));}
            }
            if(pairs.isEmpty()){showNotice("No settled original request and later correction in this conversation.");return;}
            track(new AlertDialog.Builder(this).setTitle("Choose the original request and actual reply").setItems(labels.toArray(new String[0]),(d,k)->{
                if(!chatReview.matches(AssistantSession.INSTANCE.conversation)||!owner.current(state))return;
                int a=pairs.get(k);java.util.ArrayList<Integer> corrections=new java.util.ArrayList<>();java.util.ArrayList<String> choices=new java.util.ArrayList<>();
                for(int j=a+2;j<chat.messages.size();j++){AssistantConversation.Message m=chat.messages.get(j);if("user".equals(m.role)&&m.text!=null&&!m.text.isBlank()){corrections.add(j);choices.add(behaviorLabel(m.text));}}
                track(new AlertDialog.Builder(this).setTitle("Choose the later correction that actually establishes the expected behavior").setItems(choices.toArray(new String[0]),(d2,k2)->{
                    if(!chatReview.matches(AssistantSession.INSTANCE.conversation)||!owner.current(state))return;
                    int first=a;while(first>=2&&a-first<16&&"user".equals(chat.messages.get(first-2).role)&&"assistant".equals(chat.messages.get(first-1).role)&&"completed".equals(chat.messages.get(first-1).state))first-=2;
                    final int prefix=first;final int correction=corrections.get(k2);
                    Runnable without=()->acquireIndependentConversationSuite(owner,sheet,chat,chatReview,objective,a,a,correction);
                    if(prefix==a){without.run();return;}
                    track(new AlertDialog.Builder(this).setTitle("Retain the original context for replay?").setMessage("Includes "+((a-prefix)/2)+" actual preceding completed turns as inputs, not the later correction. The correction stays in the separately authored oracle.")
                        .setNegativeButton("Cancel",null).setNeutralButton("Request only",(d3,k3)->without.run())
                        .setPositiveButton("Replay original context",(d3,k3)->acquireIndependentConversationSuite(owner,sheet,chat,chatReview,objective,a,prefix,correction)).create(),sheet);
                }).setNegativeButton("Cancel",null).create(),sheet);
            }).setNegativeButton("Cancel",null).create(),sheet);
        }catch(Exception changed){showNotice("The original candidate or retained conversation changed.");}
    }
    private void acquireIndependentConversationSuite(WorkOwner owner,WorkEvidence sheet,AssistantConversation chat,AssistantConversation.Review chatReview,String objective,int a,int prefix,int correction){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet)||!owner.current(state)||!chatReview.matches(AssistantSession.INSTANCE.conversation))return;
        try{
            JSONObject ref=new JSONObject().put("kind","conversation").put("replayLanguageMode","auto").put("originalRequestId",chat.messages.get(a).id)
                .put("actualReplyId",chat.messages.get(a+1).id).put("selectedCorrectionId",chat.messages.get(correction).id);
            if(prefix<a)ref.put("selectedReplayPrefixStartId",chat.messages.get(prefix).id);
            JSONArray inputs=new JSONArray().put(ref),oracles=new JSONArray();String conversation=chat.id;
            perform(()->runtime.acquireIndependentIntelligenceCases("Control",conversation,objective,inputs,oracles,owner.id(),owner.exactResultDigest(),true,null,null),
                v->reviewIndependentSuiteMappings(owner,sheet,conversation,objective,inputs,oracles,v));
        }catch(Exception changed){showNotice("The exact original behavior evidence changed.");}
    }
    private void prepareIndependentSuiteFromSource(JSONObject candidate,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{
        WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;String candidatePin=ControlCognitiveTasks.requestSha256(candidate);WorkOwner owner=selection.exactResult(candidatePin);if(!owner.current(state))return;
        perform(()->new JSONObject().put("documents",runtime.sourceSystemInventionChoices("Control")),v->{try{
            if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;JSONArray docs=v.getJSONArray("documents");if(docs.length()==0){showNotice("Retain actual original objectives and separate authors' expected outcomes before qualifying an upgrade.");return;}
            String[] labels=new String[docs.length()];boolean[] checked=new boolean[docs.length()];for(int i=0;i<labels.length;i++)labels[i]=docs.getJSONObject(i).getString("name");
            track(new AlertDialog.Builder(this).setTitle("Choose actual original behavior input documents").setMultiChoiceItems(labels,checked,(d,k,on)->checked[k]=on).setNegativeButton("Cancel",null).setPositiveButton("Next",(d,k)->{
                try{JSONArray inputs=new JSONArray(),remaining=new JSONArray();for(int j=0;j<docs.length();j++)if(checked[j])inputs.put(new JSONObject().put("kind","document").put("source",docs.getJSONObject(j)));else remaining.put(docs.getJSONObject(j));
                    if(inputs.length()==0||remaining.length()==0){showNotice("Choose original inputs and leave separate original oracle documents.");return;}chooseIndependentSuiteOracles(candidate,owner,sheet,inputs,remaining);
                }catch(Exception changed){showNotice("Original evidence selection changed.");}}).create(),sheet);
        }catch(Exception unavailable){showNotice("Original behavior source choices unavailable.");}});
    }catch(Exception unavailable){showNotice("Reopen the original source candidate.");}}
    private void chooseIndependentSuiteOracles(JSONObject candidate,WorkOwner owner,WorkEvidence sheet,JSONArray inputs,JSONArray docs)throws Exception{
        String[] labels=new String[docs.length()];boolean[] checked=new boolean[docs.length()];for(int i=0;i<labels.length;i++)labels[i]=docs.getJSONObject(i).getString("name");
        track(new AlertDialog.Builder(this).setTitle("Choose separately authored original expected outcomes").setMultiChoiceItems(labels,checked,(d,k,on)->checked[k]=on).setNegativeButton("Cancel",null).setPositiveButton("Review original evidence",(d,k)->{try{JSONArray oracles=new JSONArray();for(int j=0;j<docs.length();j++)if(checked[j])oracles.put(new JSONObject().put("kind","document").put("source",docs.getJSONObject(j)));if(oracles.length()==0){showNotice("Select original separately authored reference outcomes.");return;}
            String conversation="project-suite:"+owner.id();String objective=candidate.getString("originalControlSourceObjective");perform(()->runtime.acquireIndependentIntelligenceCases("Control",conversation,objective,inputs,oracles,owner.id(),owner.exactResultDigest(),true,null,null),v->reviewIndependentSuiteMappings(owner,sheet,conversation,objective,inputs,oracles,v));
        }catch(Exception changed){showNotice("Original reference evidence changed.");}}).create(),sheet);
    }
    private void reviewIndependentSuiteMappings(WorkOwner owner,WorkEvidence sheet,String conversation,String objective,JSONArray inputs,JSONArray oracles,JSONObject proposal){try{
        if(!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;JSONArray choices=proposal.getJSONArray("originalOracleBindingChoices"),unique=proposal.optJSONArray("uniquelyEstablishedOriginalBindingDigests"),unresolved=proposal.optJSONArray("underdeterminedCases");if(choices.length()==0){showNotice("The original material does not yet establish exact observable expected outcomes.");return;}
        java.util.HashSet<String> auto=new java.util.HashSet<>();for(int i=0;unique!=null&&i<unique.length();i++)auto.add(unique.getString(i));String[] labels=new String[choices.length()];boolean[] checked=new boolean[choices.length()];for(int i=0;i<choices.length();i++){JSONObject row=choices.getJSONObject(i),a=row.getJSONObject("proposedAssertion");labels[i]=row.optString("originalDomain")+" · "+a.getString("outputPointer")+" "+a.getString("comparison")+" "+a.opt("expected");checked[i]=auto.contains(row.getString("bindingDigest"));}
        String title="Review exact independent outcome roles"+(unresolved!=null&&unresolved.length()>0?" · "+unresolved.length()+" unresolved":"");track(new AlertDialog.Builder(this).setTitle(title).setMultiChoiceItems(labels,checked,(d,k,on)->checked[k]=on).setNegativeButton("Cancel",null).setPositiveButton("Retain selected original mappings",(d,k)->{try{JSONArray selected=new JSONArray();for(int j=0;j<choices.length();j++)if(checked[j])selected.put(choices.getJSONObject(j).getString("bindingDigest"));if(selected.length()==0){showNotice("No exact independently authored outcome mapping selected.");return;}String scope=proposal.getString("scopeDigest");perform(()->runtime.reviewIndependentIntelligenceSuiteWork("Control",conversation,objective,inputs,oracles,owner.id(),owner.exactResultDigest(),true,scope,selected),frozen->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))perform(()->new JSONObject().put("id",runtime.submitIndependentIntelligenceSuiteWork(frozen)),r->toast("Frozen original behavior suite queued for independent worker export."));});}catch(Exception changed){showNotice("Original behavior mapping changed.");}}).create(),sheet);
    }catch(Exception unavailable){showNotice("Independent behavior mapping is unavailable.");}}
    private void reviewFailedSelfUpgrade(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selection.exactResult(pin);if(!owner.current(state))return;perform(()->runtime.reviewFailedSelfUpgrade(owner.id(),pin),v->{try{if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;String objective=v.getJSONObject("body").getString("revisionObjective"),digest=v.getString("digest");track(new AlertDialog.Builder(this).setTitle("Revise the exact failed source candidate?").setMessage(objective+"\n\nThe previous candidate is reopened in memory; the new changes are composed against the exact original built source so rollback remains possible.").setNegativeButton("Cancel",null).setPositiveButton("Revise",(d,k)->perform(()->new JSONObject().put("id",runtime.submitFailedSelfUpgradeRevision(owner.id(),pin,digest)),r->toast("Worker-grounded source revision queued."))).create(),sheet);}catch(Exception changed){showNotice("Exact earlier worker failure changed.");}});}catch(Exception unavailable){showNotice("Reopen the original worker assessment.");}}
    private void reviewSelfUpgradeEvidence(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selection.exactResult(pin);if(!owner.current(state))return;perform(()->runtime.selfUpgradeAssessmentChoices(owner.id(),pin),v->{try{JSONArray a=v.getJSONArray("choices");if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;if(a.length()==0){showNotice("No exact prior worker verification has been retained for this source upgrade.");return;}String[] labels=new String[a.length()];for(int i=0;i<a.length();i++){JSONObject r=a.getJSONObject(i);labels[i]=(r.optBoolean("allCandidateConfiguredGatesPassed")?"Configured gates passed":"Candidate needs revision")+" · "+r.getString("receiptSha256").substring(0,12);}track(new AlertDialog.Builder(this).setTitle("Choose actual prior worker verification").setItems(labels,(d,k)->{try{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitSelfUpgradeAssessment(owner.id(),pin,v.getString("pairedScope"),a.getJSONObject(k).getString("receiptSha256"))),r->toast("Exact prior upgrade assessment queued."));}catch(Exception changed){showNotice("The exact assessment changed.");}}).setNegativeButton("Cancel",null).create(),sheet);}catch(Exception unavailable){showNotice("Previous worker assessment unavailable.");}});}catch(Exception unavailable){showNotice("Reopen the original source upgrade.");}}
    private void evolvingCapabilityActivation(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selection.exactResult(pin);if(!owner.current(state))return;
            perform(()->runtime.selfEvolutionRuntimeActivationChoices(owner.id(),pin),choices->{try{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;JSONArray active=choices.getJSONArray("activePredecessors"),docs=choices.getJSONArray("initialStateDocuments");
                String[] labels=new String[active.length()+docs.length()];for(int i=0;i<active.length();i++)labels[i]="Upgrade live: "+active.getJSONObject(i).getString("componentId");for(int i=0;i<docs.length();i++)labels[active.length()+i]="Initial state: "+docs.getJSONObject(i).getString("name");
                if(labels.length==0){showNotice("Select an original durable state document before initial activation.");return;}
                track(new AlertDialog.Builder(this).setTitle("Choose the actual predecessor state").setItems(labels,(d,index)->{try{if(!owner.current(state))return;
                    String component=index<active.length()?active.getJSONObject(index).getString("componentId"):choices.getString("suggestedComponentId");
                    JSONObject intent=new JSONObject().put("project",choices.getString("project")).put("componentId",component).put("runtimeAction","activate").put("qualifiedWorkId",owner.id()).put("qualifiedResultDigest",pin);
                    if(index>=active.length())intent.put("initialStateDocument",docs.getJSONObject(index-active.length()));reviewEvolvedRuntime(intent,sheet);
                }catch(Exception changed){showNotice("The exact source state is no longer available.");}}).setNegativeButton("Cancel",null).create(),sheet);
            }catch(Exception unavailable){showNotice("The qualified evolution changed.");}});
        }catch(Exception unavailable){showNotice("Reopen the original qualified evolution result.");}
    }
    private void evolvingCapabilityUse(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{String project=result.getString("runtimeProject"),component=result.getString("runtimeComponentId");EditText input=editor("New public input record as JSON",true);
            track(new AlertDialog.Builder(this).setTitle("Continue "+component).setMessage("The current retained version executes on its actual durable state. The live state is bound by the next review.").setView(input).setNegativeButton("Cancel",null)
                .setNeutralButton("Review rollback",(d,k)->{try{reviewEvolvedRuntime(new JSONObject().put("project",project).put("componentId",component).put("runtimeAction","rollback"),sheet);}catch(Exception unavailable){showNotice("No current rollback available.");}})
                .setPositiveButton("Review invocation",(d,k)->{try{reviewEvolvedRuntime(new JSONObject().put("project",project).put("componentId",component).put("runtimeAction","invoke").put("input",new JSONObject(input.getText().toString())),sheet);}catch(Exception unavailable){showNotice("Enter a valid JSON input record.");}}).create(),sheet);
        }catch(Exception unavailable){showNotice("The live runtime record is no longer available.");}
    }
    private void reviewEvolvedRuntime(JSONObject intent,WorkEvidence sheet){
        perform(()->runtime.reviewSelfEvolutionRuntime(intent),scope->{try{if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
            String action=scope.getString("runtimeAction"),message="Component: "+scope.getString("componentId")+"\nProgram: "+scope.getString("expectedProgramDigest").substring(0,12)+"\n";
            message+=switch(action){case "activate"->"Requalify the exact predecessor and successor, migrate the selected real state and atomically make the new native interpreted capability active.";case "rollback"->"Restore the exact saved pre-upgrade state. Changes made after this upgrade will no longer be the active state; the earlier version is requalified.";default->"Execute the current native program with the selected input and retain its actual next state.";};
            message+="\n\nNo compiled kernel replacement, Android installation or external action.";
            track(new AlertDialog.Builder(this).setTitle("Review live capability "+action).setMessage(message).setNegativeButton("Cancel",null).setPositiveButton("Continue",(d,k)->perform(()->new JSONObject().put("id",runtime.submitSelfEvolutionRuntime(scope)),r->toast("Evolving capability Work started."))).create(),sheet);
        }catch(Exception unavailable){showNotice("The live capability changed.");}});
    }
    private void activeProjectReview(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selection.exactResult(pin);if(!owner.current(state))return;perform(()->runtime.reviewActiveProjectStudy(owner.id(),pin),scope->{if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;track(new AlertDialog.Builder(this).setTitle("Let Control investigate this program?").setMessage("Control may make up to 48 local calls to this exact closed program, compare its public responses, and propose another implementation. It will not open the blind observation file, edit the original, install a skill, publish, or access the network.").setNegativeButton("Cancel",null).setNeutralButton("With source libraries…",(d,k)->activeProjectRepositoryReview(owner,pin,sheet)).setPositiveButton("Study locally",(d,k)->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))perform(()->new JSONObject().put("id",runtime.submitActiveProjectStudy(scope)),r->toast("Program study started in Work."));}).create(),sheet);});}catch(Exception changed){showNotice("Reopen the original private project to study it.");}}
    private void activeProjectRepositoryReview(WorkOwner owner,String pin,WorkEvidence sheet){
        if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
        perform(()->new JSONObject().put("choices",runtime.activeProjectRepositoryChoices(owner.id(),pin)),r->{try{
            JSONArray choices=r.getJSONArray("choices");if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
            if(choices.length()==0){showNotice("No independent project source repository document is available.");return;}
            String[] labels=new String[choices.length()];boolean[] selected=new boolean[choices.length()];for(int i=0;i<labels.length;i++)labels[i]=choices.getJSONObject(i).getString("name");
            track(new AlertDialog.Builder(this).setTitle("Select independent Rust repository snapshots").setMultiChoiceItems(labels,selected,(d,i,on)->selected[i]=on).setNegativeButton("Cancel",null).setPositiveButton("Review selected",(d,w)->{
                try{JSONArray sources=new JSONArray();for(int i=0;i<selected.length;i++)if(selected[i])sources.put(choices.getJSONObject(i));if(sources.length()==0||sources.length()>8){showNotice("Select one to eight repository snapshots.");return;}if(!owner.current(state))return;
                    perform(()->runtime.reviewActiveProjectStudy(owner.id(),pin,sources),scope->{if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                        track(new AlertDialog.Builder(this).setTitle("Investigate and invent with original source?").setMessage("Control may inspect these exact independent source snapshots, discover their callable mechanisms, observe the selected program and invent a new implementation. It will compare frozen predictions with novel original responses. No network access, source edit, skill installation or publication is authorized.").setNegativeButton("Cancel",null).setPositiveButton("Run local study",(dd,ww)->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))perform(()->new JSONObject().put("id",runtime.submitActiveProjectStudy(scope)),x->toast("Source composition study started in Work."));}).create(),sheet);});
                }catch(Exception changed){showNotice("Selected repository review changed.");}
            }).create(),sheet);
        }catch(Exception changed){showNotice("Original project source selection changed.");}});
    }
    private void observedProjectSources(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(!owner.current(state))return;perform(()->new JSONObject().put("documents",runtime.observedProjectDocuments(owner.id(),pin)),v->{try{JSONArray a=v.getJSONArray("documents");if(a.length()==0){showNotice("No independent project dataset is retained.");return;}String[] labels=new String[a.length()];for(int i=0;i<a.length();i++)labels[i]=a.getJSONObject(i).getString("name");if(!owner.current(state))return;track(new AlertDialog.Builder(this).setTitle("Choose the independent JSON dataset").setItems(labels,(d,j)->track(new AlertDialog.Builder(this).setTitle("Was this original obtained separately?").setMessage("Control will inspect field shapes without running the project. Its own generated examples do not count as independent observations.").setNegativeButton("Cancel",null).setPositiveButton("Yes, compare fields",(dd,w)->perform(()->runtime.prepareObservedProjectStudy(owner.id(),pin,a.getJSONObject(j)),p->{try{JSONArray z=p.getJSONArray("choices");if(z.length()==0){showNotice("No supported structural mapping was found. No program was run.");return;}String[] fields=new String[z.length()];for(int k=0;k<z.length();k++){JSONObject b=z.getJSONObject(k);fields[k]=b.getString("inputPath")+" → "+b.getString("observedPath")+" vs program output "+b.getString("outputPath");}if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;track(new AlertDialog.Builder(this).setTitle("Choose the mapping to run locally").setItems(fields,(ddd,k)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitObservedProjectStudy(p.getJSONObject("review"),z.getJSONObject(k))),rr->toast("Project comparison started in Work."));}).setNegativeButton("Cancel",null).create(),sheet);}catch(Exception changed){showNotice("The original mapping changed.");}})).create(),sheet)).setNegativeButton("Cancel",null).create(),sheet);}catch(Exception changed){showNotice("Original data unavailable.");}});}catch(Exception changed){showNotice("Reopen the completed project.");}}
    private void chooseProjectExperiment(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(!owner.current(state))return;perform(()->runtime.projectExperimentChoices(owner.id(),pin),v->{try{JSONArray a=v.getJSONArray("choices");if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;if(a.length()==0){showNotice("No independent comparable row supports a bounded experiment.");return;}String[] labels=new String[a.length()];for(int i=0;i<a.length();i++){JSONObject p=a.getJSONObject(i);labels[i]="Rows "+p.getInt("mismatchRow")+" + "+p.getInt("controlRow")+" · "+p.getJSONArray("differingInputPaths")+" · "+p.getInt("plannedExecutions")+" local runs";}track(new AlertDialog.Builder(this).setTitle("Run which controlled model experiment?").setItems(labels,(d,j)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.runProjectExperiment(v.getJSONObject("scope"),a.getJSONObject(j))),res->toast("Local experiment started. Original data is unchanged."));}).setNegativeButton("Cancel",null).create(),sheet);}catch(Exception changed){showNotice("The original evidence changed.");}});}catch(Exception changed){showNotice("Reopen the completed comparison.");}}
    private void retainedContractSource(){
        chooseWorkProject("Retained service definition",project->perform(()->new JSONObject().put("choices",runtime.reviewedParallelDocumentChoices(project)),v->{try{
            if(!alive||!started)return;JSONArray docs=v.getJSONArray("choices");if(docs.length()==0){showNotice("No exact original document is retained in this project. Import its OpenAPI JSON definition first.");return;}
            String[] labels=new String[docs.length()];for(int i=0;i<docs.length();i++){JSONObject source=docs.getJSONObject(i);labels[i]=source.optString("name")+" · "+source.getString("sourceSha256").substring(0,12);}
            track(new AlertDialog.Builder(this).setTitle("Choose the original service definition in "+project).setItems(labels,(d,w)->reviewContractDefinition(project,docs.optJSONObject(w))).setNegativeButton("Cancel",null).create());
        }catch(Exception changed){showNotice("The retained project sources could not be established.");}}));
    }
    private void originalContractDesign(JSONObject doc){if(!alive||!started)return;try{
        String project=doc.getString("hostVerifiedRetainedProject");JSONObject source=doc.getJSONObject("hostReviewedRetainedSource");if(!exactWorkProject(project)||!sameImportedSource(doc,source))throw new SecurityException("Import original scope changed");reviewContractDefinition(project,source);
    }catch(Exception changed){showNotice("Choose the exact retained original service definition again.");}}
    private void reviewContractDefinition(String project,JSONObject selected){if(!alive||!started||!exactWorkProject(project)||selected==null)return;
        perform(()->runtime.reviewRetainedContractDefinition(project,selected),review->{if(!alive||!started)return;try{
            if(!"asterion.control.reviewed-retained-contract-definition/1".equals(review.opt("schema"))||!project.equals(review.opt("project"))||!selected.getString("sourceRoot").equals(review.opt("sourceRoot"))||!selected.getString("sourceRevision").equals(review.opt("sourceRevision"))||!selected.getString("sourceSha256").equals(review.opt("sourceSha256"))||!Boolean.FALSE.equals(review.opt("originalServiceContacted"))||!Boolean.FALSE.equals(review.opt("readAuthorized")))throw new SecurityException("Original contract source changed");
            contractPurpose(review);
        }catch(Exception changed){showNotice("Choose the exact current original OpenAPI JSON definition.");}});
    }
    private void contractPurpose(JSONObject reviewed){
        if(!alive||!started)return;LinearLayout form=form();EditText goal=editor("What should the original service data tell you?",false),args=editor("Public named inputs as JSON, e.g. {}",true);form.addView(goal);form.addView(args);
        track(new AlertDialog.Builder(this).setTitle("Plan from the reviewed service definition").setView(form).setMessage("Project: "+reviewed.optString("project")+"\nOriginal document: "+reviewed.optString("displayName")+"\nOriginal SHA-256: "+reviewed.optString("sourceSha256")+"\nService origin: "+reviewed.optString("reviewedOrigin")+"\nOnly public inputs, never tokens or personal data. Planning is local; review the exact URI separately before every read.").setNegativeButton("Cancel",null).setPositiveButton("Find read plans",(d,w)->{
            if(!alive||!started)return;String objective=goal.getText().toString().strip(),raw=args.getText().toString();try{JSONObject inputs=new JSONObject(raw.isBlank()?"{}":raw);if(objective.isBlank()){showNotice("Enter the objective for this service definition.");return;}
                perform(()->runtime.sourceContractDesigns(reviewed,objective,inputs),v->{if(!alive||!started)return;try{
                    JSONArray a=v.getJSONObject("designs").getJSONArray("choices");if(a.length()==0){showNotice("No supported response-linked plan was found. Nothing was contacted.");return;}
                    String[] labels=new String[a.length()];for(int i=0;i<a.length();i++){JSONObject p=a.getJSONObject(i);JSONArray steps=p.getJSONArray("steps");java.util.List<String> parts=new java.util.ArrayList<>();for(int j=0;j<steps.length();j++){JSONObject step=steps.getJSONObject(j),params=step.getJSONObject("parameters");java.util.Set<Integer> deps=new java.util.TreeSet<>();java.util.Iterator<String> keys=params.keys();while(keys.hasNext()){JSONObject arg=params.getJSONObject(keys.next());if("response".equals(arg.optString("source")))deps.add(arg.getInt("step")+1);}parts.add((j+1)+". "+step.getString("operationId")+(deps.isEmpty()?"":" (uses "+deps+")"));}JSONObject output=p.getJSONObject("output");if("observed-field-bundle".equals(output.optString("kind"))){JSONArray fields=output.getJSONArray("fields");java.util.List<String> names=new java.util.ArrayList<>();for(int k=0;k<fields.length();k++){JSONObject f=fields.getJSONObject(k);names.add(f.getString("name")+" (read "+(f.getInt("step")+1)+")");}labels[i]=String.join("\n",parts)+"\nResults: "+String.join(", ",names);}else labels[i]=String.join("\n",parts)+"\nResult: "+output.getString("pointer");}
                    track(new AlertDialog.Builder(this).setTitle("Choose the source-derived plan").setItems(labels,(dd,j)->{if(alive&&started)perform(()->runtime.nextContractGet(v.getJSONObject("purpose"),a.getJSONObject(j)),r->contractGetApproval(r,null,null));}).setNegativeButton("Cancel",null).create());
                }catch(Exception changed){showNotice("The selected definition changed.");}});
            }catch(Exception invalid){showNotice("Enter a JSON object of explicitly public named inputs, or {} for an operation without public inputs.");}
        }).create());
    }
    private void exportNexusRepairPackage(JSONObject result,WorkEvidence sheet){
        if(pendingExport!=null||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;
            String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selected.exactResult(pin);
            if(!owner.current(state))return;
            perform(()->NexusImprovementInvestigation.repairPackage(this,runtime,owner.id(),pin,null),artifact->{
                if(pendingExport!=null||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                try{
                    if(!"asterion.control.nexus-repair-package/1".equals(artifact.opt("schema")))throw new SecurityException("The exact Nexus approval changed");
                    pendingExport=new PendingExport(pretty(artifact).getBytes(StandardCharsets.UTF_8),owner);
                    startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE)
                        .putExtra(Intent.EXTRA_TITLE,"Nexus-reviewed-repair-package.json").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),EXPORT_RESULT);
                }catch(Exception changed){pendingExport=null;showNotice("The selected candidate or save destination changed.");}
            });
        }catch(Exception changed){showNotice("Reopen the original candidate evidence.");}
    }
    private void exportDocumentedCandidate(JSONObject result,WorkEvidence sheet){
        if(pendingExport!=null||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;
            String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selected.exactResult(pin);
            if(!owner.current(state))return;
            perform(()->runtime.reviewDocumentedCandidateArtifact(owner.id(),pin),artifact->{
                if(pendingExport!=null||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                try{
                    pendingExport=new PendingExport(pretty(artifact).getBytes(StandardCharsets.UTF_8),owner);
                    startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE)
                        .putExtra(Intent.EXTRA_TITLE,"Control-repository-candidate.json").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),EXPORT_RESULT);
                }catch(Exception changed){pendingExport=null;showNotice("The selected candidate or save destination changed.");}
            });
        }catch(Exception changed){showNotice("Reopen the original candidate evidence.");}
    }
    private void reuseOriginalServiceSkill(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;
            String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selected.exactResult(pin);
            if(!owner.current(state))return;
            String project=sheet.row(state).getJSONObject("request").getString("project");
            perform(()->new JSONObject().put("choices",runtime.originalServiceSkillFreshChoices(project,owner.id(),pin)),r->{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                try{
                    JSONArray a=r.getJSONArray("choices");if(a.length()==0){showNotice("No new settled source observations are available for this learned workflow.");return;}
                    String[] labels=new String[a.length()];boolean[] checked=new boolean[a.length()];
                    for(int i=0;i<a.length();i++){JSONObject row=a.getJSONObject(i);labels[i]=row.getString("objective")+" · "+row.getString("origin");}
                    track(new AlertDialog.Builder(this).setTitle("Apply the learned workflow to new evidence").setMultiChoiceItems(labels,checked,(d,j,on)->checked[j]=on)
                        .setNegativeButton("Cancel",null).setPositiveButton("Match new source fields",(d,w)->{
                            try{
                                JSONArray refs=new JSONArray();
                                for(int j=0;j<a.length();j++)if(checked[j])refs.put(new JSONObject().put("taskId",a.getJSONObject(j).getString("taskId")).put("resultPin",a.getJSONObject(j).getString("resultPin")));
                                if(refs.length()==0||refs.length()>8){showNotice("Select one to eight new settled observations.");return;}
                                if(!owner.current(state))return;
                                JSONObject skill=result.optJSONObject("sourceWorkSkill"),body=skill==null?null:skill.optJSONObject("body");
                                if(body==null||!body.has("portableExecutionGraph")){perform(()->runtime.prepareOriginalServiceSkillTransfer(project,owner.id(),pin,refs),scope->mapOriginalServiceSkillRole(scope,0,new JSONArray(),sheet,owner));return;}
                                EditText objectiveInput=new EditText(this);objectiveInput.setText(body.optString("originalObjective"));objectiveInput.setSingleLine(false);
                                track(new AlertDialog.Builder(this).setTitle("Current objective for this learned workflow").setMessage("Use the earlier workflow on the newly selected evidence, or give it a related new objective. The source roles and local operation must be checked again.").setView(objectiveInput).setNegativeButton("Cancel",null).setPositiveButton("Review roles",(dialog,which)->{
                                    String currentObjective=objectiveInput.getText().toString().trim();if(currentObjective.isBlank()){showNotice("Enter the current objective.");return;}
                                    if(owner.current(state))perform(()->runtime.prepareOriginalServiceSkillTransfer(project,owner.id(),pin,refs,currentObjective),scope->mapOriginalServiceSkillRole(scope,0,new JSONArray(),sheet,owner));
                                }).create(),sheet);
                            }catch(Exception invalid){showNotice("The source selection changed.");}
                        }).create(),sheet);
                }catch(Exception changed){showNotice("New evidence could not be selected.");}
            });
        }catch(Exception changed){showNotice("Reopen the learned workflow result.");}
    }
    private void mapOriginalServiceSkillRole(JSONObject scope,int index,JSONArray mappings,WorkEvidence sheet,WorkOwner owner){
        if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
        try{
            JSONArray roles=scope.getJSONArray("roleChoices");
            if(index==roles.length()){
                track(new AlertDialog.Builder(this).setTitle("Apply the original objective")
                    .setMessage(scope.getString("objective")+"\n\nUse the selected fresh evidence mappings to create a new editable report, without reusing historical response values or making network requests.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Run learned workflow",(d,w)->{
                        if(owner.current(state))perform(()->new JSONObject().put("id",runtime.submitOriginalServiceEvidence(scope,mappings)),v->{select("Work");toast("Learned workflow queued");refresh();});
                    }).create(),sheet);return;
            }
            JSONObject role=roles.getJSONObject(index);JSONArray options=role.getJSONArray("compatibleFreshViews");
            java.util.Set<String> used=new java.util.HashSet<>();for(int i=0;i<mappings.length();i++)used.add(mappings.getJSONObject(i).getString("viewDigest"));
            ArrayList<JSONObject> eligible=new ArrayList<>();for(int i=0;i<options.length();i++){JSONObject opt=options.getJSONObject(i);if(!used.contains(opt.getString("viewDigest")))eligible.add(opt);}
            if(eligible.isEmpty()){showNotice("No distinct compatible fresh evidence was established for "+role.getString("logicalFieldName")+".");return;}
            String[] labels=eligible.stream().map(o->o.optString("fieldName")+" · "+o.optString("serviceOrigin")+" · "+o.optInt("observations")+" observation(s)").toArray(String[]::new);
            track(new AlertDialog.Builder(this).setTitle("Match "+role.getString("logicalFieldName")+" to the new source").setItems(labels,(d,j)->{
                try{mappings.put(new JSONObject().put("roleId",role.getString("roleId")).put("viewDigest",eligible.get(j).getString("viewDigest")));mapOriginalServiceSkillRole(scope,index+1,mappings,sheet,owner);}
                catch(Exception changed){showNotice("The exact field mapping changed.");}
            }).setNegativeButton("Cancel",null).create(),sheet);
        }catch(Exception changed){showNotice("The learned workflow scope changed.");}
    }
    private void reviewOriginalRepositoryPurpose(JSONObject report){
        if(!alive||!started)return;
        new AlertDialog.Builder(this).setTitle("Use this original repository")
            .setItems(new String[]{"Investigate behavior against a reference","Construct a new interconnected system"},(d,j)->{
                if(j==0)reviewDifferentialOriginal(report);else selectSourceSystemOriginals(report);
            }).setNegativeButton("Cancel",null).show();
    }
    private void selectSourceSystemOriginals(JSONObject report){
        try{
            String sourceId=report.getString("source_id"),digest=report.getString("sha256"),project=report.optString("project","General");
            perform(()->new JSONObject().put("choices",runtime.sourceSystemInventionChoices(project)),response->{
                try{
                    JSONArray choices=response.getJSONArray("choices");String[] names=new String[choices.length()];boolean[] checked=new boolean[choices.length()];boolean found=false;
                    for(int i=0;i<choices.length();i++){JSONObject row=choices.getJSONObject(i);names[i]=row.getString("name");checked[i]=sourceId.equals(row.optString("sourceRoot"))&&digest.equals(row.optString("sourceSha256"));found|=checked[i];}
                    if(!found){showNotice("The original repository source was withdrawn or changed.");return;}
                    new AlertDialog.Builder(this).setTitle("Which original repositories may Control learn from?").setMultiChoiceItems(names,checked,(d,j,on)->checked[j]=on)
                        .setNegativeButton("Cancel",null).setPositiveButton("Specify objective",(d,w)->{
                            JSONArray selected=new JSONArray();ArrayList<JSONObject> evaluation=new ArrayList<>();
                            for(int j=0;j<choices.length();j++)if(checked[j])selected.put(choices.optJSONObject(j));else evaluation.add(choices.optJSONObject(j));
                            if(selected.length()==0||selected.length()>8){showNotice("Choose one to eight original repositories.");return;}
                            EditText objective=editor("Describe the intended software system and behavior",true);
                            AlertDialog.Builder dialog=new AlertDialog.Builder(this).setTitle("Original system objective").setView(objective)
                                .setMessage("Control derives source interfaces, architecture and candidate software. Describe the intended outcome and any examples you already have. A separate original acceptance source, if available, is used after the architecture is frozen.")
                                .setNegativeButton("Cancel",null).setPositiveButton("Construct candidate",(dd,ww)->submitSourceSystem(project,objective.getText().toString(),selected,null));
                            if(!evaluation.isEmpty())dialog.setNeutralButton("Use acceptance source…",(dd,ww)->{
                                String text=objective.getText().toString();String[] labels=evaluation.stream().map(x->x.optString("name")).toArray(String[]::new);
                                new AlertDialog.Builder(this).setTitle("Choose separately authored acceptance evidence").setItems(labels,(ddd,j)->submitSourceSystem(project,text,selected,evaluation.get(j))).setNegativeButton("Cancel",null).show();
                            });
                            dialog.show();
                        }).show();
                }catch(Exception changed){showNotice("The original source repository choices changed.");}
            });
        }catch(Exception changed){showNotice("Reopen the original repository source.");}
    }
    private void submitSourceSystem(String project,String objective,JSONArray selected,JSONObject evaluation){
        if(objective.isBlank()){showNotice("Describe the original software objective.");return;}
        perform(()->runtime.reviewSourceSystemInvention(project,objective,selected,evaluation),scope->
            perform(()->new JSONObject().put("id",runtime.submitSourceSystemInvention(scope)),v->{select("Work");toast("System invention queued");refresh();}));
    }
    private void reviewDifferentialOriginal(JSONObject report){
        if(!alive||!started)return;
        try{
            String sourceId=report.getString("source_id"),digest=report.getString("sha256");
            String project=report.optString("project","General");
            perform(()->new JSONObject().put("choices",runtime.differentialRepositoryChoices(project)),response->{
                try{
                    JSONArray choices=response.getJSONArray("choices");JSONObject target=null;ArrayList<JSONObject> refs=new ArrayList<>();
                    for(int i=0;i<choices.length();i++){JSONObject row=choices.getJSONObject(i);
                        if(sourceId.equals(row.optString("sourceRoot"))&&digest.equals(row.optString("sourceSha256")))target=row;
                        else if(!digest.equals(row.optString("sourceSha256")))refs.add(row);
                    }
                    if(target==null){showNotice("The selected repository snapshot is no longer available.");return;}
                    if(refs.isEmpty()){showNotice("Import an independently reviewed reference repository snapshot first.");return;}
                    JSONObject original=target;String[] names=refs.stream().map(x->x.optString("name")).toArray(String[]::new);
                    new AlertDialog.Builder(this).setTitle("Choose the independent reference repository").setItems(names,(d,j)->{
                        JSONObject reference=refs.get(j);EditText objective=editor("What should the original repository accomplish?",true);
                        new AlertDialog.Builder(this).setTitle("Original objective").setView(objective)
                            .setMessage("Control will investigate both local source snapshots to propose separate source edits. Confirm that the reference expresses the intended behavior. Originals remain unchanged.")
                            .setNegativeButton("Cancel",null).setPositiveButton("Confirm reference and investigate",(dd,w)->perform(
                                ()->runtime.reviewDifferentialRepository(project,objective.getText().toString(),original,reference,true),
                                scope->perform(()->new JSONObject().put("id",runtime.submitDifferentialRepository(scope)),v->{select("Work");toast("Repository investigation queued");refresh();})
                            )).show();
                    }).setNegativeButton("Cancel",null).show();
                }catch(Exception changed){showNotice("The selected original sources became unavailable.");}
            });
        }catch(Exception invalid){showNotice("Reopen the original repository snapshot.");}
    }
    private void originalServiceReport(JSONObject result,WorkEvidence sheet){
        if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;
            String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selected.exactResult(pin);
            if(!owner.current(state))return;
            JSONObject request=sheet.row(state).getJSONObject("request");
            String project=request.getString("project");
            perform(()->new JSONObject().put("choices",runtime.originalServiceEvidenceChoices(project,owner.id(),pin)),response->{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                try{
                    JSONArray choices=response.getJSONArray("choices");String[] names=new String[choices.length()];boolean[] checked=new boolean[choices.length()];
                    for(int i=0;i<choices.length();i++){JSONObject choice=choices.getJSONObject(i);names[i]=choice.getString("objective")+" · "+choice.getString("origin");}
                    if(choices.length()==0)return;checked[0]=true;
                    track(new AlertDialog.Builder(this).setTitle("Which settled observations matter?").setMultiChoiceItems(names,checked,(d,j,on)->checked[j]=on)
                        .setNegativeButton("Cancel",null).setPositiveButton("Continue",(d,w)->{
                            try{
                                JSONArray refs=new JSONArray();
                                for(int j=0;j<choices.length();j++)if(checked[j]){JSONObject row=choices.getJSONObject(j);refs.put(new JSONObject().put("taskId",row.getString("taskId")).put("resultPin",row.getString("resultPin")));}
                                if(refs.length()==0||refs.length()>8){showNotice("Select one to eight settled observations.");return;}
                                EditText goal=editor("What should the document accomplish?",true);
                                goal.setText("Summarize the selected source observations relevant to "+choices.getJSONObject(0).getString("objective"));
                                track(new AlertDialog.Builder(this).setTitle("Document purpose").setView(goal)
                                    .setNegativeButton("Cancel",null).setPositiveButton("Prepare",(dd,ww)->{
                                        if(owner.current(state)&&evidenceDialogs.containsValue(sheet))
                                            perform(()->runtime.prepareOriginalServiceEvidence(project,refs,goal.getText().toString()),scope->chooseOriginalServiceViews(scope,sheet,owner));
                                    }).create(),sheet);
                            }catch(Exception changed){showNotice("The selected source observations changed.");}
                        }).create(),sheet);
                }catch(Exception changed){showNotice("The original results could not be selected.");}
            });
        }catch(Exception changed){showNotice("Reopen the settled source result.");}
    }
    private void chooseOriginalServiceViews(JSONObject scope,WorkEvidence sheet,WorkOwner owner){
        if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
        try{
            JSONArray views=scope.getJSONArray("views");if(views.length()==0){showNotice("No matching original source fields were established.");return;}
            String[] labels=new String[views.length()];boolean[] checked=new boolean[views.length()];boolean recommended=false;
            for(int j=0;j<views.length();j++){JSONObject v=views.getJSONObject(j);checked[j]=v.optBoolean("recommendedForReview");recommended|=checked[j];labels[j]=v.getString("fieldName")+" · "+v.getString("serviceOrigin")+" · "+v.getInt("observations")+" observation(s)";}
            if(!recommended)java.util.Arrays.fill(checked,true);
            track(new AlertDialog.Builder(this).setTitle("Include source fields").setMultiChoiceItems(labels,checked,(d,j,on)->checked[j]=on)
                .setNegativeButton("Cancel",null).setPositiveButton("Create editable document",(d,w)->{
                    try{
                        JSONArray ids=new JSONArray();for(int j=0;j<views.length();j++)if(checked[j])ids.put(views.getJSONObject(j).getString("viewDigest"));
                        if(ids.length()==0||!owner.current(state))return;
                        perform(()->new JSONObject().put("id",runtime.submitOriginalServiceEvidence(scope,ids)),v->{select("Work");toast("Evidence document queued");refresh();});
                    }catch(Exception changed){showNotice("The selected report scope changed.");}
                }).create(),sheet);
        }catch(Exception changed){showNotice("The report preview is unavailable.");}
    }
    private void askCapturedContract(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner selection=sheet.exportOwner(state);if(selection==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selection.exactResult(pin);if(!owner.current(state))return;
            EditText input=editor("Ask a new question about the captured responses",false);
            AlertDialog question=new AlertDialog.Builder(this).setTitle("Ask about captured connector data").setMessage("Control will use the actual previously captured JSON responses from this exact Work result. The question and answer are transient. No new GET, credentials, connector action or publication is authorized.").setView(input).setNegativeButton("Cancel",null).setPositiveButton("Ask locally",(d,w)->{
                String q=input.getText().toString().trim();if(q.isEmpty()||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                java.util.concurrent.atomic.AtomicBoolean retired=new java.util.concurrent.atomic.AtomicBoolean();
                AlertDialog waiting=new AlertDialog.Builder(this).setTitle("Understanding captured data").setMessage("Reviewing the exact original response chain locally. No new service request.").setNegativeButton("Cancel",(a,b)->retired.set(true)).setOnCancelListener(a->retired.set(true)).create();track(waiting,sheet);
                try{reads.execute(()->{try{JSONObject answer=runtime.answerCapturedContract(owner.id(),pin,q,()->retired.get()||!alive||!started||!owner.current(state));
                    ui.post(()->{if(waiting.isShowing())waiting.dismiss();if(retired.get()||!alive||!started||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                        try{if(!"asterion.control.captured-connector-source-understanding/1".equals(answer.opt("schema"))||!owner.id().equals(answer.opt("workId"))||!pin.equals(answer.opt("resultPin"))||!Boolean.FALSE.equals(answer.opt("newNetworkReadExecuted"))||!Boolean.FALSE.equals(answer.opt("credentialsSent"))||!Boolean.FALSE.equals(answer.opt("separateRetentionAuthorized"))||!Boolean.FALSE.equals(answer.opt("externalEffectsAuthorized")))throw new SecurityException("Captured connector receipt changed.");
                            String text=ControlCognitivePresentation.interaction(answer.getJSONObject("nativeResult")).text();JSONArray receipts=answer.getJSONArray("capturedSourceReceipts");StringBuilder provenance=new StringBuilder("\n\nPreviously captured source evidence (not refreshed):");for(int i=0;i<receipts.length();i++){JSONObject source=receipts.getJSONObject(i);provenance.append("\n").append(source.getString("url")).append("\nResponse SHA-256: ").append(source.getString("sourceSha256"));}provenance.append("\nNo new read or durable retention established.");
                            track(new AlertDialog.Builder(this).setTitle("Captured connector answer").setMessage(text+provenance).setPositiveButton("Done",null).create(),sheet);
                        }catch(Exception changed){showNotice("The exact captured response could not be established.");}});
                }catch(Exception unavailable){ui.post(()->{if(waiting.isShowing())waiting.dismiss();if(!retired.get()&&alive&&started&&owner.current(state))showNotice("The original captured response or its transient native answer is unavailable.");});}});}catch(java.util.concurrent.RejectedExecutionException unavailable){retired.set(true);waiting.dismiss();}
            }).create();track(question,sheet);
        }catch(Exception changed){showNotice("The exact connector Work result changed. Reopen Work before asking.");}}
    private void repeatOriginalContract(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(!owner.current(state))return;EditText inputs=editor("Public named inputs as JSON, or {} for no public inputs",true);JSONArray steps=result.getJSONObject("nativeResult").getJSONObject("sourceBoundReadDefinition").getJSONArray("steps");java.util.Set<String> names=new java.util.TreeSet<>();for(int i=0;i<steps.length();i++){JSONObject params=steps.getJSONObject(i).getJSONObject("parameters");for(var it=params.keys();it.hasNext();){JSONObject x=params.getJSONObject(it.next());if("publicInput".equals(x.opt("source")))names.add(x.getString("key"));}}track(new AlertDialog.Builder(this).setTitle("Reuse the definition, not its approval").setMessage("Public input names: "+names+". Re-enter the values for this separate invocation, or {} when no inputs are required. The same values may be used for a later observation; prior values and approvals are not copied. The next exact URI must be approved before a read.").setView(inputs).setNegativeButton("Cancel",null).setPositiveButton("Prepare new read",(d,w)->{if(!alive||!started||!owner.current(state))return;try{String raw=inputs.getText().toString();JSONObject fresh=new JSONObject(raw.isBlank()?"{}":raw);perform(()->runtime.reuseContractGet(owner.id(),pin,fresh),v->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))contractGetApproval(v,sheet,owner);else runtime.discardContractGet(v);});}catch(Exception invalid){showNotice("Enter a JSON object of explicitly public named inputs.");}}).create(),sheet);}catch(Exception changed){showNotice("Reopen the completed service result.");}}
    private void continueOriginalContract(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(owner.current(state))perform(()->runtime.continueContractGet(owner.id(),pin),r->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))contractGetApproval(r,sheet,owner);else runtime.discardContractGet(r);});}catch(Exception changed){showNotice("Reopen the original source result.");}}
    private void contractGetApproval(JSONObject review,WorkEvidence sheet,WorkOwner owner){if(!alive||!started||owner!=null&&!owner.current(state)){runtime.discardContractGet(review);return;}try{JSONObject x=review.getJSONObject("approvedConcreteRead");track(new AlertDialog.Builder(this).setTitle("Allow this one public GET?").setMessage(x.getString("url")+"\n\nPublic arguments: "+x.getJSONObject("disclosedArguments")+"\nThe paired reader also checks this host’s robots.txt. No credentials, redirects or later reads are authorized.").setNegativeButton("Cancel",(d,w)->runtime.discardContractGet(review)).setOnCancelListener(d->runtime.discardContractGet(review)).setPositiveButton("Allow this GET",(d,w)->{if(alive&&started&&(owner==null||owner.current(state)))perform(()->new JSONObject().put("id",runtime.admitContractGet(review)),r->toast("One reviewed read started in Work."));else runtime.discardContractGet(review);}).create(),sheet);}catch(Exception changed){runtime.discardContractGet(review);showNotice("No exact original read is available.");}}
    private void crossOriginResearchSources(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(!owner.current(state))return;
            perform(()->new JSONObject().put("choices",runtime.crossOriginResearchChoices(owner.id(),pin)),reply->{try{JSONArray choices=reply.getJSONArray("choices");if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;if(choices.length()==0){showNotice("No still-verifiable unfetched link proposals are available.");return;}
                String[] labels=new String[choices.length()];for(int i=0;i<choices.length();i++){JSONObject p=choices.getJSONObject(i).getJSONObject("proposal");String anchor=p.optString("originalAnchor");if(anchor.isBlank())anchor=p.optString("originalLinkTitle");if(anchor.isBlank())anchor=p.optString("url");String boundary=switch(p.optString("continuationReason")){case "reviewed-page-limit"->"Page limit";case "reviewed-depth-limit"->"Depth limit";default->"Different origin";};labels[i]=boundary+" · "+p.getString("origin")+" · "+anchor;}
                track(new AlertDialog.Builder(this).setTitle("Choose an observed unfetched link").setItems(labels,(d,w)->reviewCrossOriginResearch(choices.optJSONObject(w),sheet,owner)).setNegativeButton("Cancel",null).create(),sheet);
            }catch(Exception changed){showNotice("The exact original source links changed.");}});
        }catch(Exception changed){showNotice("The selected research result changed. Reopen Work before continuing.");}
    }
    private void reviewCrossOriginResearch(JSONObject selected,WorkEvidence sheet,WorkOwner owner){if(selected==null||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;try{
        JSONObject proposal=selected.getJSONObject("proposal");LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(20),dp(10),dp(20),dp(10));EditText pages=editor("Maximum pages within this origin (1–16)",false),depth=editor("Maximum link depth (0–4)",false);pages.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);depth.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);pages.setText("6");depth.setText("2");form.addView(pages);form.addView(depth);
        String evidence="Original question: "+selected.getString("originalObjective")+"\n\nObserved link: "+proposal.getString("url")+"\nFrom: "+proposal.getString("sourceUrl")+"\nOriginal link text: "+proposal.optString("originalAnchor")+"\n\nThis destination was proposed from an actual earlier capture. Its contents have not been fetched or verified. The earlier finite approval does not authorize another read. Review the exact additional scope.";
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Review next research scope").setMessage(evidence).setView(form).setNegativeButton("Cancel",null).setPositiveButton("Prepare this exact scope",null).create();dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{try{int max=Integer.parseInt(pages.getText().toString()),links=Integer.parseInt(depth.getText().toString());if(max<1||max>16||links<0||links>4)throw new IllegalArgumentException("Choose 1–16 pages and link depth 0–4");if(!owner.current(state)||!evidenceDialogs.containsValue(sheet)){dialog.dismiss();return;}dialog.dismiss();perform(()->runtime.prepareCrossOriginResearch(selected,max,links),prepared->{try{
            if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;JSONObject scope=prepared.getJSONObject("followup").getJSONObject("scope");String preview="Original question: "+selected.getString("originalObjective")+"\nReviewed origin for additional reads: "+scope.getString("origin")+"\nSeed: "+scope.getJSONArray("seedUrls").getString(0)+"\nMaximum pages: "+scope.getInt("maxPages")+"; link depth: "+scope.getInt("maxDepth")+"\n\nOnly read-only captures within this explicitly reviewed origin. Further outside-origin links remain proposals. Work keeps the exact original captured link and parent result dependency. No private project material or publication authority is sent.";
            track(new AlertDialog.Builder(this).setTitle("Authorize additional source research?").setMessage(preview).setNegativeButton("Cancel",null).setPositiveButton("Queue reviewed research",(d,w)->{if(owner.current(state)&&evidenceDialogs.containsValue(sheet))perform(()->new JSONObject().put("taskId",runtime.submitCrossOriginResearch(prepared)),queued->{toast("Reviewed source research queued. Compare the retained capture sets when it finishes.");refresh();});}).create(),sheet);
        }catch(Exception changed){showNotice("The exact additional source scope changed.");}});}catch(Exception invalid){showNotice(invalid.getMessage()==null?"Enter valid research scope limits.":invalid.getMessage());}}));track(dialog,sheet);
    }catch(Exception changed){showNotice("The originally observed link is no longer available.");}}
    private void earlierResearchSources(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(!owner.current(state))return;perform(()->new JSONObject().put("choices",runtime.archivedResearchChoices(owner.id(),pin)),v->{try{JSONArray a=v.getJSONArray("choices");if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;if(a.length()==0){showNotice("No earlier settled public study is retained in this project.");return;}String[] labels=new String[a.length()];for(int i=0;i<a.length();i++){JSONObject e=a.getJSONObject(i).getJSONObject("earlier");labels[i]=new java.util.Date(e.getLong("settledAt"))+" · "+e.getString("objective");}track(new AlertDialog.Builder(this).setTitle("Compare which earlier capture?").setItems(labels,(d,j)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.compareArchivedResearch(a.getJSONObject(j))),res->toast("Comparing the saved evidence locally. No new fetch."));}).setNegativeButton("Cancel",null).create(),sheet);}catch(Exception changed){showNotice("Earlier captures unavailable.");}});}catch(Exception changed){showNotice("Reopen the original research result.");}}
    private void previousBuildForDraft(JSONObject result,WorkEvidence sheet){if(!alive||!started||!evidenceDialogs.containsValue(sheet))return;try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(!owner.current(state))return;track(new AlertDialog.Builder(this).setTitle("Check previously saved build receipts?").setMessage("The paired worker receives only the selected repository, revision, snapshot and plan identities. No new build, installation or checkout will run.").setNegativeButton("Cancel",null).setPositiveButton("Check",(d,w)->perform(()->new JSONObject().put("choices",runtime.observedBuildChoices(owner.id(),pin)),v->{try{JSONArray a=v.getJSONArray("choices");if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;if(a.length()==0){showNotice("No matching earlier build receipts are available.");return;}String[] labels=new String[a.length()];for(int i=0;i<a.length();i++){JSONObject z=a.getJSONObject(i).getJSONObject("choice");labels[i]="Exit "+z.getInt("exitCode")+" · "+z.getString("receiptSha256").substring(0,12);}track(new AlertDialog.Builder(this).setTitle("Inspect which previous build?").setItems(labels,(dd,j)->{if(owner.current(state))perform(()->new JSONObject().put("id",runtime.observeExistingBuild(a.getJSONObject(j))),res->toast("Matching the previously observed build."));}).setNegativeButton("Cancel",null).create(),sheet);}catch(Exception changed){showNotice("Previous build unavailable.");}})).create(),sheet);}catch(Exception changed){showNotice("Reopen the settled draft.");}}
    private void privateWorkbookChoices(JSONObject result,WorkEvidence sheet){if(pendingExport!=null||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(!owner.current(state))return;perform(()->runtime.privateEvidenceWorkbook(owner.id(),pin,null,null),p->{try{JSONArray a=p.getJSONObject("scope").getJSONArray("sheets");String[] names=new String[a.length()];boolean[] checked=new boolean[a.length()];for(int i=0;i<names.length;i++){JSONObject z=a.getJSONObject(i);names[i]=z.getString("title")+" · "+z.getInt("rowCount")+" rows · "+z.getJSONArray("columns");}
          if(!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;track(new AlertDialog.Builder(this).setTitle("Choose the exact sheets and fields").setMultiChoiceItems(names,checked,(d,j,on)->checked[j]=on).setNegativeButton("Cancel",null).setPositiveButton("Prepare selected sheets",(d,w)->{try{JSONArray ids=new JSONArray();for(int j=0;j<a.length();j++)if(checked[j])ids.put(a.getJSONObject(j).getString("viewDigest"));if(ids.length()==0||!owner.current(state))return;perform(()->runtime.privateEvidenceWorkbook(owner.id(),pin,p.getString("scopeDigest"),ids),v->{try{if(pendingExport!=null||!owner.current(state))return;JSONArray numbers=v.getJSONArray("bytes");byte[] bytes=new byte[numbers.length()];for(int j=0;j<bytes.length;j++){int n=numbers.getInt(j);if(n<0||n>255)throw new SecurityException();bytes[j]=(byte)n;}if(!NexusLibraryProtocol.hash(bytes).equals(v.opt("bytesSha256")))throw new SecurityException();runtime.verifyPrivateWorkbookOrigin(owner.id(),pin);pendingExport=new PendingExport(bytes,owner,true);startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet").addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_TITLE,"selected-evidence.xlsx").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),EXPORT_RESULT);}catch(Exception stale){pendingExport=null;showNotice("The selected source or destination changed.");}});}catch(Exception stale){showNotice("The selected sheet review changed.");}}).create(),sheet);
        }catch(Exception changed){showNotice("The selected private result is unavailable.");}});}catch(Exception changed){showNotice("Reopen the private result.");}}
    private void privateMeasurementPlot(JSONObject result,WorkEvidence sheet){
        if(pendingExport!=null||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{
            WorkOwner selected=sheet.exportOwner(state);if(selected==null)return;
            String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=selected.exactResult(pin);
            if(!owner.current(state))return;
            perform(()->runtime.privateMeasurementPlot(owner.id(),pin),prepared->{try{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet)||
                    !"asterion.control.private-measurement-plot/1".equals(prepared.opt("schema"))||!pin.equals(prepared.opt("resultDigest"))||
                    !Boolean.FALSE.equals(prepared.opt("publicationAuthorized"))||!Boolean.FALSE.equals(prepared.opt("externalEffectsAuthorized")))return;
                String sha=prepared.getString("bytesSha256"),name=prepared.getString("filename");
                if(!NexusLibraryProtocol.sha(sha)||!name.matches("measurement-[0-9a-f]{12}\\.svg")||!"image/svg+xml".equals(prepared.opt("mime")))throw new SecurityException("Exact plot identity changed");
                track(new AlertDialog.Builder(this).setTitle("Save actual measurement plots locally?")
                    .setMessage(prepared.getInt("rows")+" actual blind measurement rows in two editable SVG scatter plots: observed vs predicted, and residual vs observed.\n"+
                        "Blind original SHA-256: "+prepared.getString("blindSourceSha256")+"\nArtifact SHA-256: "+sha+
                        "\n\nIncludes original row identities, exact inputs and measurement/prediction values in SVG point titles, and source/result provenance. No new measurements or fitted curves. Select device-local storage.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Choose local document",(d,w)->{
                        if(pendingExport!=null||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                        try{
                            byte[] bytes=prepared.getString("svg").getBytes(StandardCharsets.UTF_8);
                            if(!sha.equals(NexusLibraryProtocol.hash(bytes)))throw new SecurityException("Exact plot bytes changed");
                            // Reuse both the private source revalidation and the
                            // existing local-only exact renderer-byte/readback guard.
                            pendingExport=new PendingExport(bytes,owner,true,null,sha);
                            startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("image/svg+xml")
                                .addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,name)
                                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),EXPORT_RESULT);
                        }catch(Exception changed){if(pendingExport!=null)pendingExport.wipePrivateCapsule();pendingExport=null;showNotice("The original plot or device-local destination changed.");}
                    }).create(),sheet);
            }catch(Exception invalid){showNotice("The exact measured plot could not be prepared.");}});
        }catch(Exception changed){showNotice("Reopen the original completed measurement Work.");}
    }
    private void privatePortableSkillExport(JSONObject result,WorkEvidence sheet){if(pendingExport!=null||!alive||!started||!evidenceDialogs.containsValue(sheet))return;
        try{WorkOwner s=sheet.exportOwner(state);if(s==null)return;String pin=ControlCognitiveTasks.requestSha256(result);WorkOwner owner=s.exactResult(pin);if(!owner.current(state))return;
            perform(()->runtime.privatePortableSkillExport(owner.id(),pin),prepared->{try{
                if(!owner.current(state)||!evidenceDialogs.containsValue(sheet)||!"asterion.control.private-portable-skill-export/1".equals(prepared.opt("schema"))||!Boolean.TRUE.equals(prepared.opt("nativeCapsuleInspectionEstablished"))||!Boolean.FALSE.equals(prepared.opt("publicationAuthorized"))||!Boolean.FALSE.equals(prepared.opt("externalEffectsAuthorized")))return;
                String artifact=prepared.getString("artifactSha256"),filename=prepared.getString("filename");if(!NexusLibraryProtocol.sha(artifact)||!filename.matches("Control-skill-[0-9a-f]{12}\\.json"))throw new SecurityException("Portable skill export identity changed");
                track(new AlertDialog.Builder(this).setTitle("Save the exact portable skill locally?").setMessage(prepared.optString("title")+"\n\nSHA-256: "+artifact+"\n\nThis JSON contains the learned executable and its embedded construction examples, source identities and typed contract. It is not a full Work report, and is not an approval, installation or activation. Select Internal storage or Downloads; this export does not transfer it to a registry, worker or cloud provider.").setNegativeButton("Cancel",null).setPositiveButton("Choose device storage",(dialog,which)->{
                    if(pendingExport!=null||!owner.current(state)||!evidenceDialogs.containsValue(sheet))return;
                    try{byte[] bytes=ControlPrivateLabSkill.portableBytes(prepared.getString("rawCapsuleJson"),artifact);pendingExport=new PendingExport(bytes,owner,false,artifact);Intent create=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,filename);startActivityForResult(create,EXPORT_RESULT);}
                    catch(Exception changed){if(pendingExport!=null)pendingExport.wipePrivateCapsule();pendingExport=null;showNotice("The exact portable capsule or device-local destination changed.");}
                }).create(),sheet);
            }catch(Exception invalid){showNotice("The exact portable capsule could not be prepared for export.");}});
        }catch(Exception stale){showNotice("The original Lab result changed. Reopen Work before exporting.");}
    }
    private void receiveExport(int resultCode,Intent data){
        final PendingExport staged=pendingExport;pendingExport=null;
        if(resultCode!=RESULT_OK||!alive){if(staged!=null)staged.wipePrivateCapsule();return;}
        if(staged==null||staged==PendingExport.WITHDRAWN){showNotice("The export was interrupted. Open the result and choose Export again.");return;}
        final Uri uri;
        try{uri=data==null?null:data.getData();}
        catch(RuntimeException malformed){staged.wipePrivateCapsule();showNotice("The selected destination is unavailable.");return;}
        if(uri==null){staged.wipePrivateCapsule();showNotice("No export destination was selected.");return;}
        final boolean capsule=staged.privateCapsuleSha256()!=null,preview=staged.localPreviewSha256()!=null;
        if((capsule||preview)&&(!ControlPrivateLabSkill.portableLocalDestination(uri.getScheme(),uri.getAuthority())||!android.provider.DocumentsContract.isDocumentUri(this,uri)||(data.getFlags()&(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION))!=(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION))){staged.wipePrivateCapsule();showNotice("Choose a device-local Internal storage or Downloads document with read and write access. Nothing was written.");return;}
        final boolean readGranted=(data.getFlags()&Intent.FLAG_GRANT_READ_URI_PERMISSION)!=0&&
            checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;
        if((capsule||preview)&&!readGranted){staged.wipePrivateCapsule();showNotice("The selected device-local destination did not grant actual readback. Nothing was written.");return;}
        perform(()->{boolean[] opened={false};try{
            String digest=ControlWorkExportVerification.digest(staged.bytes());
            java.util.function.BooleanSupplier active=()->alive&&runtime==ControlCognitionRuntime.existing()&&!Thread.currentThread().isInterrupted();
            if(!staged.write(runtime::snapshot,active,()->{
                if(staged.privateWorkbook())runtime.verifyPrivateWorkbookOrigin(staged.owner().id(),staged.owner().exactResultDigest());
                if(capsule){runtime.verifyPrivatePortableSkillOrigin(staged.owner().id(),staged.owner().exactResultDigest(),staged.privateCapsuleSha256());if(!staged.privateCapsuleSha256().equals(digest))throw new SecurityException("The exact portable capsule bytes changed before saving");}
                if(preview&&!staged.localPreviewSha256().equals(digest))throw new SecurityException("Actual local derived artifact changed before saving");
                if(!active.getAsBoolean()||staged.owner()!=null&&(capsule||preview||staged.privateWorkbook())&&!staged.owner().exportCurrent(runtime.snapshot()))
                    throw new SecurityException("Original reviewed source changed before saving");
                opened[0]=true;return getContentResolver().openOutputStream(uri,"wt");
            }))throw new IllegalStateException("The selected task could not be confirmed before export.");
            if(!readGranted||checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=android.content.pm.PackageManager.PERMISSION_GRANTED)
                return new JSONObject().put("written",true).put("verified",false).put("notice","The provider accepted the write but did not grant readback. The saved bytes are unverified; inspect the destination before retrying.");
            try(InputStream reopened=getContentResolver().openInputStream(uri)){
                ControlWorkExportVerification.verify(reopened,staged.bytes().length,digest,()->{if(!active.getAsBoolean())throw new InterruptedException("Exact export observation interrupted");});
            }
            if(staged.owner()!=null&&!staged.owner().exportCurrent(runtime.snapshot()))throw new SecurityException("Original reviewed source changed after write");
            if(staged.privateWorkbook())runtime.verifyPrivateWorkbookOrigin(staged.owner().id(),staged.owner().exactResultDigest());
            if(capsule)runtime.verifyPrivatePortableSkillOrigin(staged.owner().id(),staged.owner().exactResultDigest(),staged.privateCapsuleSha256());
            return new JSONObject().put("written",true).put("verified",true).put("sha256",digest);
        }catch(Exception unavailable){
            if(opened[0])throw new java.io.IOException("The selected destination may have been changed, but exact export was not verified. Inspect it before retrying; no automatic retry or deletion was attempted.",unavailable);
            throw unavailable;
        }finally{staged.wipePrivateCapsule();}},result->{
            if(!result.optBoolean("verified")){showNotice(result.optString("notice","The destination accepted a write, but exact bytes remain unverified."));return;}
            toast(capsule?"Saved and reopened exact portable skill ("+staged.bytes().length+" bytes).":preview?"Actual local derived output saved and reopened with exact bytes; quality unqualified.":"Saved and reopened "+staged.bytes().length+" exact bytes.");
        });
    }
    // Picker suggestion only. Distinguish same-title reports without looking up source names or IDs.
    static String suggestedJsonName(String title,byte[] staged){
        String stem=java.text.Normalizer.normalize(title.toLowerCase(Locale.ROOT),java.text.Normalizer.Form.NFC)
            .replaceAll("[^\\p{L}\\p{M}\\p{Nd}]+","-").replaceFirst("^[\\p{M}-]+","");
        // Even four-byte characters leave room for the report tag and extension.
        if(stem.codePointCount(0,stem.length())>48)stem=stem.substring(0,stem.offsetByCodePoints(0,48));
        if(stem.endsWith("-"))stem=stem.substring(0,stem.length()-1);
        if(stem.isEmpty())stem="report";
        StringBuilder name=new StringBuilder(stem).append('-');
        try{
            byte[] digest=java.security.MessageDigest.getInstance("SHA-256").digest(staged);
            for(int i=0;i<6;i++)name.append(String.format(Locale.ROOT,"%02x",digest[i]&255));
        }catch(java.security.NoSuchAlgorithmException unavailable){
            name.append(java.util.UUID.randomUUID().toString(),0,8);
        }
        return name.append(".json").toString();
    }
    private static String pretty(Object value){try{return value instanceof JSONObject?((JSONObject)value).toString(2):value instanceof JSONArray?((JSONArray)value).toString(2):String.valueOf(value);}catch(org.json.JSONException impossible){return String.valueOf(value);}}
    private static String trim(String value,int limit){if(value==null)return "";return value.length()<=limit?value:value.substring(0,limit)+"\n… Open or export complete evidence for the remaining content.";}
    private static String human(String value){if(value==null||value.isBlank())return "Unknown";String result=value.replace('_',' ').replace('-',' ').replaceAll("([a-z])([A-Z])","$1 $2");return Character.toUpperCase(result.charAt(0))+result.substring(1);}
    static String workResultPreview(String operation,JSONObject task,int limit){
        if(!WorkLinks.published(task))return "";
        // A rejected return can outlive the blocked status (for example
        // after owner cancellation). Never descend into its historical data
        // here. Explicit evidence still uses the original, row-scoped value.
        JSONObject result=task.optJSONObject("result");
        String invalid="objective_completion_invalid";
        if(invalid.equals(task.opt("reason"))||invalid.equals(task.opt("blockKind"))
            ||result!=null&&(invalid.equals(result.opt("blockKind"))||result.has("legacyReturn")
                ||result.has("hostRejectedResult")&&!Boolean.FALSE.equals(result.opt("hostRejectedResult")))){
            String text="reconciliation_required".equals(task.opt("reason"))
                ?"Result rejected. The outcome still needs independent verification."
                :"Result rejected. This report does not establish completion.";
            return limit<=0?"":text.length()<=limit?text:"…";
        }
        // A late request is not an acknowledgement. A later owner stop
        // does change the task, but preserves the previous result verbatim.
        if("cancelled".equals(task.opt("status"))||"canceled".equals(task.opt("status"))){
            String text="This objective was cancelled.";
            return limit<=0?"":text.length()<=limit?text:"…";
        }
        // A reviewed effect may be complete while its objective remains
        // blocked. The generic renderer otherwise labels it "Completed: Yes".
        if(ControlRepositoryAcquisition.PRODUCT_DESIGN_OPERATION.equals(operation)&&result!=null&&"workshop-design-proposed".equals(result.opt("state"))){
            String preview=productDesignPreview(result);return limit<=0?"":preview.length()<=limit?preview:preview.substring(0,Math.max(0,limit-1))+"…";
        }
        if(ControlRepositoryAcquisition.PRODUCT_CONSTRUCTION_OPERATION.equals(operation)&&result!=null&&"isolated-interconnected-system-source-constructed".equals(result.opt("state"))){
            JSONArray files=generatedSystemFiles(result);JSONObject plan=result.optJSONObject("assessmentPlan");
            String preview="Interconnected Android source project constructed in isolation.\nSource files: "+(files==null?0:files.length())+"\nProspective workflow scenarios: "+(plan==null||plan.optJSONArray("scenarioSuite")==null?0:plan.optJSONArray("scenarioSuite").length())+"\nExport the complete source ZIP. Independent compile, application execution and Android qualification are not yet established.";
            return limit<=0?"":preview.length()<=limit?preview:preview.substring(0,Math.max(0,limit-1))+"…";
        }
        if(ControlRepositoryAcquisition.PRODUCT_CONSTRUCTION_OPERATION.equals(operation)&&result!=null&&"new-components-independently-assessed".equals(result.opt("state"))){
            JSONArray components=result.optJSONArray("completedComponents");StringBuilder preview=new StringBuilder("New isolated source components passed independent native assessment.");
            if(components!=null)for(int i=0;i<components.length();i++){JSONObject row=components.optJSONObject(i),source=row==null?null:row.optJSONObject("source");if(source!=null)preview.append("\n• ").append(source.optString("path"));}
            preview.append("\nNo original files modified or published. Runtime application qualification is still required.");
            String text=preview.toString();return limit<=0?"":text.length()<=limit?text:text.substring(0,Math.max(0,limit-1))+"…";
        }
        if(ControlRepositoryAcquisition.EXECUTE_OPERATION.equals(operation)){
            String computed=ControlCognitivePresentation.repositoryExecutionPreview(result,limit);
            if(computed!=null)return computed;
        }
        if(ControlRepositoryAcquisition.REPAIR_OPERATION.equals(operation)||ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION.equals(operation)){
            String repair=ControlCognitivePresentation.repositoryRepairPreview(result,limit);
            if(repair!=null)return repair;
        }
        if(ControlScientificTableWork.OP.equals(operation)){
            String scientific=ControlScientificTableWork.preview(result);
            if(scientific!=null)return limit<=0?"":scientific.length()<=limit?scientific:scientific.substring(0,Math.max(0,limit-1))+"…";
        }
        boolean partial="reconciled_objective_incomplete".equals(task.opt("reason"));
        if(partial||result!=null&&Boolean.TRUE.equals(result.opt("completed"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))){
            JSONObject review=task.optJSONObject("reconciliation");
            boolean verified=partial&&"blocked".equals(task.opt("status"))&&Boolean.FALSE.equals(task.opt("objectiveComplete"))
                &&partialObservation(result)&&partialObservation(review);
            String text=verified?"The operation was confirmed. The objective is still incomplete.":
                "This report does not establish completion.";
            return limit<=0?"":text.length()<=limit?text:"…";
        }
        String protocolPreview=ControlCognitivePresentation.learnedProtocolPreview(result);
        if(protocolPreview!=null)return limit<=0?"":protocolPreview.length()<=limit?protocolPreview:protocolPreview.substring(0,Math.max(0,limit-1))+"…";
        String language=ControlLanguageWorkPreview.render(operation,task,limit);
        return language==null?summary(task.opt("result"),limit):language;
    }
    private static boolean partialObservation(JSONObject value){
        return value!=null&&Boolean.TRUE.equals(value.opt("completed"))&&Boolean.FALSE.equals(value.opt("objectiveComplete"))
            &&(!value.has("blocked")||value.opt("blocked") instanceof Boolean);
    }
    private static String operationLabel(String operation){
        switch(operation){case "reasoning.solve_linear":return "Exact linear algebra";case "reasoning.analyze_source":return "Source structure";case "reasoning.deduce":return "Deduction and proof";case "reasoning.counterfactual":return "Counterfactual investigation";case "reasoning.synthesize":return "Program construction";case "competence.construct":return "Reusable mechanism construction";case "source.acquire":return "Knowledge acquisition";case "foundation.inspect":return "Native runtime inspection";case "cognition.engineering.repository.repair_workflow":return "Repository repair";case "cognition.engineering.repository.execute_workflow":return "Original source computation";default:return human(operation);}
    }
    private static String summary(Object value,int limit){String presentation=ControlCognitivePresentation.render(value,limit);if(presentation!=null)return trim(presentation,limit);StringBuilder out=new StringBuilder();describe(value,out,0,limit);return trim(out.toString().strip(),limit);}
    private static int fieldPriority(String key){switch(key){case "status":return 0;case "reason":return 1;case "error":return 2;case "result":return 3;case "source":return 4;case "verification":return 5;default:return 20;}}
    private static void describe(Object value,StringBuilder out,int depth,int budget){
        if(out.length()>budget)return;if(value==null||value==JSONObject.NULL){out.append("Unavailable");return;}
        if(value instanceof JSONObject){
            JSONObject object=(JSONObject)value;ArrayList<String> keys=new ArrayList<>();object.keys().forEachRemaining(keys::add);keys.sort(java.util.Comparator.comparingInt(ControlCognitionActivity::fieldPriority).thenComparing(key->key));
            for(String key:keys){if(out.length()>budget)break;if("schema".equals(key)||"trace".equals(key))continue;if(out.length()>0&&out.charAt(out.length()-1)!='\n')out.append('\n');out.append(human(key)).append(": ");Object item=object.opt(key);if(depth<4)describe(item,out,depth+1,budget);else out.append(item instanceof JSONObject?"Structured evidence":item instanceof JSONArray?((JSONArray)item).length()+" records":String.valueOf(item));out.append('\n');}
        }else if(value instanceof JSONArray){JSONArray array=(JSONArray)value;if(array.length()==0){out.append("None");return;}for(int i=0;i<array.length()&&out.length()<=budget;i++){Object item=array.opt(i);if(i>0)out.append(item instanceof JSONObject?"\n":"; ");if(item instanceof JSONObject)out.append(i+1).append(". ");describe(item,out,depth+1,budget);}}
        else if(value instanceof Boolean)out.append((Boolean)value?"Yes":"No");else out.append(String.valueOf(value));
    }
}
