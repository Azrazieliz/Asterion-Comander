package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.res.Configuration;
import android.graphics.Color;
import android.net.ConnectivityManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.speech.RecognizerIntent;
import android.speech.tts.TextToSpeech;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.Locale;
import java.util.UUID;

/** Local assistant workspace. No changes to the paired agent, signer or specialist engines. */
public final class AssistantActivity extends Activity {
    static final String SHARED_WORK_RESULT="com.asterion.control.SHARED_WORK_RESULT";
    static final String FROM_LAUNCHER="com.asterion.control.CHAT_LANDING";
    /** Reuse a conversation surface in the same Android task for ordinary
     * navigation only. Exact source/result handoffs still use explicit intents. */
    static Intent conversationIntent(android.content.Context owner){
        return new Intent(owner,AssistantActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT|Intent.FLAG_ACTIVITY_SINGLE_TOP);
    }
    private final AssistantSession session=AssistantSession.INSTANCE;
    private final Runnable observer=this::render;
    private final ElysiumCharacterPicker landingCharacter=new ElysiumCharacterPicker(this,this::bindLandingCharacter,this::reportLandingCharacter);
    private ImageView landingCharacterImage;
    private ElysiumPresenceView landingPresence;
    private ElysiumChatPresence landingLivePresence;
    private boolean landingPresenceForeground;
    private TextView landingCharacterChoose,landingCharacterClear,landingCharacterInfo;
    private String landingCharacterIssue="";
    private LinearLayout root,body,landingCharacterRow;
    private ScrollView transcript;
    private TextView title,status,send,model,project,selectedDocument,artifactStatus;
    private final java.util.ArrayList<View> unavailableInPrivateWindows=new java.util.ArrayList<>();
    private boolean ownsPrivateWindowsView;
    private EditText composer;
    private int bg,text,muted,panel,accent,edge;
    private TextToSpeech speech;
    private volatile boolean speechReady=false;
    private final AssistantAnswerSpeech answerSpeech=new AssistantAnswerSpeech();
    private final Handler audioUi=new Handler(Looper.getMainLooper());
    private NativeVoiceRuntime nativeReadback;
    private Runnable unlinkReadbackClip,unlinkLandingReadback;
    private NativeVoiceTurnPanel nativeVoicePanel;
    private AlertDialog nativeReadbackConsent;
    private TextView answerSpeechButton;
    private Runnable answerSpeechTimeout,nativeReadbackSourceCheck;
    private android.speech.SpeechRecognizer dictation;
    private final AssistantDictation dictationAttempt=new AssistantDictation();
    private Runnable dictationDeadline;
    private long dictationFinalBy;
    private LinearLayout dictationControls;
    private TextView finishDictationAction;
    private boolean dictationPermissionPending;
    private AssistantConversation composerOwner;
    private boolean replacingComposer;
    private long drawnRevision=-1;
    private String drawnConversation="";
    private boolean drawnRunning=false;
    private int drawnCount=-1;
    private LinearLayout liveAnswer;
    private String liveText="";
    private boolean alive=true;
    static final String FROM_ELYSIUM_CAMERA="com.asterion.control.FROM_ELYSIUM_CAMERA";
    private final AssistantSourceIntake sourceIntake=new AssistantSourceIntake();
    private AssistantSourceIntake.Attempt cameraAttempt;
    private ElysiumCameraHandoff.Pending elysiumCameraRequest;
    private long elysiumCameraLaunchElapsed=-1,elysiumCameraResultElapsed=-1;
    private android.net.Uri cameraUri;

    private boolean artifactOutcomeLost;
    private AssistantArtifactEdit activeArtifactEdit;
    private AlertDialog artifactEditor;
    private boolean reopenArtifactEditor;
    private AlertDialog sourceReviewDialog;
    private java.util.concurrent.Future<?> sourceReviewRead;
    private final AssistantTextAttachment textAttachment=new AssistantTextAttachment();
    private final java.util.concurrent.ThreadPoolExecutor attachmentReader=new java.util.concurrent.ThreadPoolExecutor(
        1,1,0L,java.util.concurrent.TimeUnit.SECONDS,new java.util.concurrent.ArrayBlockingQueue<>(1));
    private android.os.CancellationSignal attachmentSignal;
    private java.util.concurrent.Future<?> attachmentTask;
    private int dp(int x){return DesignSystem.dp(this,x);}
    private static final class TurnAction{
        final String label;
        final Runnable run;
        TurnAction(String label,Runnable run){this.label=label;this.run=run;}
    }
    private void addMessageOverflow(LinearLayout tools,AssistantConversation owner,
                                    AssistantConversation.Message message,java.util.List<TurnAction> actions){
        if(actions.isEmpty())return;
        View more=iconControl("menu","More message actions",()->{});
        more.setOnClickListener(anchor->{
            if(!alive||session.conversation!=owner||!owner.messages.contains(message))return;
            android.widget.PopupMenu menu=new android.widget.PopupMenu(this,anchor,Gravity.END);
            for(int i=0;i<actions.size();i++)menu.getMenu().add(0,i,i,actions.get(i).label);
            menu.setOnMenuItemClickListener(item->{
                int index=item.getItemId();
                if(alive&&session.conversation==owner&&owner.messages.contains(message)&&index>=0&&index<actions.size())
                    actions.get(index).run.run();
                return true;
            });
            menu.show();
        });
        tools.addView(more);
    }
    private void copyMessage(AssistantConversation owner,AssistantConversation.Message message){
        if(owner.privateWindows())return;
        if(session.conversation!=owner||!owner.messages.contains(message)||message.text.isBlank())return;
        ClipboardManager clipboard=getSystemService(ClipboardManager.class);
        if(clipboard==null){notice("Clipboard unavailable.");return;}
        ClipData clip=ClipData.newPlainText("Asterion",message.text);
        android.os.PersistableBundle metadata=new android.os.PersistableBundle();
        metadata.putBoolean("android.content.extra.IS_SENSITIVE",true);
        clip.getDescription().setExtras(metadata);
        try{clipboard.setPrimaryClip(clip);notice("Message copied.");}
        catch(RuntimeException unavailable){notice("Clipboard unavailable.");}
    }
    private void confirmDraftChange(Runnable change){
        if(!idle())return;
        AssistantArtifactEdit edit=activeArtifactEdit;
        if(edit!=null&&edit.current(session.conversation)&&edit.unsaved()){
            new AlertDialog.Builder(this).setTitle("Discard unsaved artifact edits?")
                .setMessage("Save the edited copy or use it in your message before leaving this conversation if you want to keep it. The original answer is unchanged.")
                .setPositiveButton("Discard edits",(d,w)->{
                    if(activeArtifactEdit!=edit||!edit.current(session.conversation)||!idle())return;
                    activeArtifactEdit=null;closeArtifactEditor();confirmDraftChange(change);
                }).setNegativeButton("Stay here",null).show();
            return;
        }
        if(ControlAssistantPreferences.saveHistory(this)||composer.length()==0){change.run();return;}
        AssistantConversation.Review review=session.conversation.review();
        new AlertDialog.Builder(this).setTitle("Discard unsent draft?")
            .setMessage("Encrypted history is off. This draft cannot be retained when you leave this conversation.")
            .setPositiveButton("Discard draft",(d,w)->{if(managementCurrent(review))change.run();})
            .setNegativeButton("Stay here",null).show();
    }
    private void rememberConversation(AssistantConversation current){
        if(current.privateWindows())return;
        android.content.SharedPreferences.Editor last=getSharedPreferences("control",MODE_PRIVATE).edit();
        if(ControlAssistantPreferences.saveHistory(this)&&current.recoverable())last.putString("assistant_last_conversation",current.id);
        else last.remove("assistant_last_conversation");
        last.apply();
    }
    private boolean preserveBeforeSwitch(){
        if(session.conversation.recoverable()||session.conversation.unsavedDraftChange())session.save(this);
        if(!session.persistenceIssue.isEmpty()){notice("Conversation or draft could not be saved. Kept here.");return false;}
        return true;
    }
    private void showConversation(AssistantConversation target){
        cancelTextAttachment();
        if(session.conversation!=target&&session.conversation.privateWindows())session.leavePrivateWindows(session.conversation);
        session.conversation=target;session.status="";session.persistenceIssue="";
        if(chatStartup.ready()&&!target.privateWindows())session.recoverNativeWork(this);
        rememberConversation(target);render();
    }
    private void syncComposer(AssistantConversation owner){
        if(composerOwner==owner)return;
        composerOwner=owner;replacingComposer=true;
        try{composer.setText(owner.draft());composer.setSelection(composer.length());}
        finally{replacingComposer=false;}
    }
    private TextView label(String value,int size,int color,boolean bold){return DesignSystem.text(this,value,size,color,bold);}
    private TextView control(String name,Runnable action){
        TextView v=label(name,14,text,true);v.setGravity(Gravity.CENTER);v.setMinWidth(dp(48));v.setMinHeight(dp(48));
        v.setPadding(dp(12),dp(8),dp(12),dp(8));v.setContentDescription(name);
        DesignSystem.clickable(v,this,panel,0,12);v.setOnClickListener(w->action.run());return v;
    }
    private View iconControl(String kind,String description,Runnable run){
        android.widget.FrameLayout button=new android.widget.FrameLayout(this);
        button.setMinimumHeight(dp(48));button.setMinimumWidth(dp(48));
        DesignSystem.clickable(button,this,panel,0,14);
        DesignSystem.Icon glyph=new DesignSystem.Icon(this,kind,accent);
        button.addView(glyph,new android.widget.FrameLayout.LayoutParams(dp(21),dp(21),Gravity.CENTER));
        button.setLayoutParams(new LinearLayout.LayoutParams(dp(48),dp(48)));
        button.setContentDescription(description);button.setTooltipText(description);button.setFocusable(true);
        button.setOnClickListener(v->run.run());return button;
    }
    private void refreshSendAction(){
        if(send==null||composer==null)return;
        boolean stopping=session.conversation.running()||session.importingModel();
        boolean ready=chatStartup.ready()&&!session.busy()&&composerOwner==session.conversation&&!textAttachment.pending()&&
            dictationAttempt.active()==null&&!composer.getText().toString().isBlank();
        send.setText(stopping?"■":"↑");
        send.setContentDescription(session.importingModel()?"Stop import":stopping?"Stop response":"Send message");
        send.setEnabled(stopping||ready);
        send.setAlpha(stopping||ready?1f:.48f);
    }
    private void updateStatus(String value){status.setText(value);status.setVisibility(value==null||value.isBlank()?View.GONE:View.VISIBLE);}
    @Override public void onCreate(Bundle state){super.onCreate(state);ControlCameraCaptureProvider.clearOrphans(this);
        ownsPrivateWindowsView=state!=null&&session.processInstance.equals(state.getString("assistant_process",""))&&state.getBoolean("private_windows_view",false);
        artifactOutcomeLost=state!=null&&state.getBoolean("artifact_export_in_progress",false)&&
            !session.processInstance.equals(state.getString("assistant_process",""));
        if(state!=null){
            AssistantTextAttachment.restoreRequestFloor(state.getInt("draft_attachment_request_floor",0));
            AssistantDictation.restoreRequestFloor(state.getInt("dictation_request_floor",0));
            AssistantArtifactExport.restoreRequestFloor(state.getInt("artifact_request_floor",0));
            AssistantSourceIntake.restoreRequestFloor(state.getInt("source_intake_request_floor",0));
            int officeFloor=state.getInt("generated_office_request_floor",0);if(officeFloor>=GENERATED_OFFICE_FIRST&&officeFloor<=GENERATED_OFFICE_LAST+1)GENERATED_OFFICE_NEXT.accumulateAndGet(officeFloor,Math::max);
        }
        boolean dark=(getResources().getConfiguration().uiMode&Configuration.UI_MODE_NIGHT_MASK)==Configuration.UI_MODE_NIGHT_YES;
        bg=dark?0xFF0D1015:0xFFF7F8FA;panel=dark?0xFF191D25:Color.WHITE;
        text=dark?0xFFF1F2F5:0xFF181D26;muted=dark?0xFFA7AFBD:0xFF566174;
        accent=dark?0xFFC5B5FF:0xFF6546C7;edge=dark?0xFF343B48:0xFFDADEE6;
        getWindow().setStatusBarColor(bg);getWindow().setNavigationBarColor(bg);
        getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        root=DesignSystem.vertical(this);root.setBackgroundColor(bg);
        root.setOnApplyWindowInsetsListener((v,insets)->{
            if(android.os.Build.VERSION.SDK_INT<30){root.setPadding(insets.getSystemWindowInsetLeft(),insets.getSystemWindowInsetTop(),insets.getSystemWindowInsetRight(),insets.getSystemWindowInsetBottom());return insets;}
            android.graphics.Insets bars=insets.getInsets(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout());
            android.graphics.Insets keyboard=insets.getInsets(WindowInsets.Type.ime());
            root.setPadding(bars.left,bars.top,bars.right,Math.max(bars.bottom,keyboard.bottom));return insets;
        });
        setContentView(root);root.requestApplyInsets();
        if(!dark)root.setSystemUiVisibility(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        LinearLayout bar=DesignSystem.horizontal(this);bar.setPadding(dp(12),dp(8),dp(12),dp(8));
        View devices=iconControl("settings","Control devices and tools",()->{
            if(!alive||session.conversation.privateWindows())return;
            startActivity(new Intent(this,MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT|Intent.FLAG_ACTIVITY_SINGLE_TOP));
        });
        bar.addView(devices);unavailableInPrivateWindows.add(devices);
        bar.addView(iconControl("menu","Conversation history",this::history));
        title=label("",19,text,true);title.setSingleLine(true);title.setEllipsize(android.text.TextUtils.TruncateAt.END);
        title.setPadding(dp(12),0,dp(8),0);title.setMinHeight(dp(48));title.setGravity(Gravity.CENTER_VERTICAL);
        title.setOnClickListener(v->rename());title.setContentDescription("Rename conversation");bar.addView(title,new LinearLayout.LayoutParams(0,-2,1));
        bar.addView(iconControl("edit","New conversation",this::newConversation));root.addView(bar);
        LinearLayout meta=DesignSystem.horizontal(this);meta.setPadding(dp(16),0,dp(16),dp(8));
        project=control("General",this::changeProject);project.setSingleLine(true);project.setEllipsize(android.text.TextUtils.TruncateAt.END);meta.addView(project,new LinearLayout.LayoutParams(0,-2,1));
        View workSettings=iconControl("activity","Work and assistant settings",this::showChatWorkspace);meta.addView(workSettings);unavailableInPrivateWindows.add(workSettings);
        root.addView(meta);
        model=control("",this::openNativeWork);model.setSingleLine(true);model.setEllipsize(android.text.TextUtils.TruncateAt.END);root.addView(model);
        addLandingCharacter();unavailableInPrivateWindows.add(landingCharacterRow);
        body=DesignSystem.vertical(this);transcript=new ScrollView(this);transcript.setFillViewport(true);
        body.setPadding(dp(20),dp(8),dp(20),dp(20));transcript.addView(body);
        root.addView(transcript,new LinearLayout.LayoutParams(-1,0,1));
        status=label("",12,muted,false);status.setPadding(dp(20),dp(6),dp(20),dp(6));status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);root.addView(status);
        artifactStatus=label("",12,muted,false);artifactStatus.setPadding(dp(20),dp(6),dp(20),dp(6));
        artifactStatus.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);root.addView(artifactStatus);
        LinearLayout box=DesignSystem.vertical(this);box.setPadding(dp(12),dp(6),dp(12),dp(10));
        selectedDocument=control("",()->{}); // Bound to the displayed source during render.
        selectedDocument.setSingleLine(true);
        selectedDocument.setEllipsize(android.text.TextUtils.TruncateAt.END);
        box.addView(selectedDocument);
        composer=new EditText(this);composer.setTextColor(text);composer.setTextSize(16);composer.setHintTextColor(muted);composer.setHint("Message Asterion");
        composer.setMaxLines(7);composer.setMinLines(1);composer.setPadding(dp(14),dp(12),dp(14),dp(12));
        composer.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE|android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
        composer.setBackgroundColor(Color.TRANSPARENT);composer.setMinHeight(dp(48));
        composer.setSaveEnabled(false); // Android instance state must not contain plaintext draft text.
        composer.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence value,int start,int count,int after){}
            public void onTextChanged(CharSequence value,int start,int before,int count){
                if(!replacingComposer&&!session.deletingConversation()&&composerOwner!=null&&composerOwner==session.conversation)
                    composerOwner.replaceDraft(value.toString());
                refreshSendAction();
            }
            public void afterTextChanged(android.text.Editable value){}
        });
        LinearLayout actions=DesignSystem.horizontal(this);actions.setGravity(Gravity.BOTTOM);
        actions.setBackground(DesignSystem.shape(this,panel,edge,24));actions.setPadding(dp(3),dp(3),dp(3),dp(3));
        View attachAction=iconControl("plus","Attach or manage sources",this::attach);actions.addView(attachAction);unavailableInPrivateWindows.add(attachAction);
        actions.addView(composer,new LinearLayout.LayoutParams(0,-2,1));
        View voiceAction=iconControl("mic","Native conversation",this::openNativeConversation);actions.addView(voiceAction);unavailableInPrivateWindows.add(voiceAction);
        send=control("↑",()->{if(session.conversation.running()||session.importingModel())session.cancel();else submit();});
        send.setTextColor(Color.WHITE);send.setTextSize(24);send.setPadding(0,0,0,0);send.setGravity(Gravity.CENTER);
        DesignSystem.clickable(send,this,0xFF6546C7,0,22);actions.addView(send,new LinearLayout.LayoutParams(dp(48),dp(48)));
        box.addView(actions);
        dictationControls=DesignSystem.horizontal(this);
        finishDictationAction=control("Finish dictation",this::finishDictation);
        dictationControls.addView(finishDictationAction);
        dictationControls.addView(control("Cancel dictation",()->{stopDictation();notice("Dictation cancelled. Draft unchanged.");}));
        dictationControls.setVisibility(View.GONE);box.addView(dictationControls);root.addView(box);
        // Elysium owns the new vocal surface; no hidden system speech fallback.
        session.listeners.add(observer);render();
        Intent incoming=getIntent();
        String privateWindowsId=incoming.getStringExtra(WindowsTransientObservation.EXTRA);incoming.removeExtra(WindowsTransientObservation.EXTRA);
        if(state==null&&privateWindowsId!=null){
            WindowsTransientObservation source=WindowsTransientObservation.claim(privateWindowsId);
            if(source==null){notice("Original private Windows observation unavailable.");return;}
            if(!idle()||session.conversation.privateWindows()||!session.conversation.draft().isBlank()||textAttachment.pending()||
                activeArtifactEdit!=null&&activeArtifactEdit.unsaved()||!preserveBeforeSwitch()){source.close();notice("Finish the active conversation or draft before opening this private observation.");return;}
            AssistantConversation privateConversation=session.newPrivateWindows(source);
            if(privateConversation==null){source.close();notice("Original private Windows observation unavailable.");return;}
            ownsPrivateWindowsView=true;showConversation(privateConversation);notice("Private historical Windows observation ready. Ask a question; nothing will be retained or executed.");return;
        }
        String researchTerm=incoming.getStringExtra("research_term");
        java.util.ArrayList<String> researchIds=incoming.getStringArrayListExtra("research_ids"),
            researchDigests=incoming.getStringArrayListExtra("research_digests");
        incoming.removeExtra("research_term");incoming.removeExtra("research_ids");incoming.removeExtra("research_digests");
        incoming.removeExtra("research_draft"); // Discard legacy untrusted pasted source text.
        boolean cameraObservation=state==null&&incoming.getBooleanExtra(FROM_ELYSIUM_CAMERA,false);
        String cameraHandoff=incoming.getStringExtra(ElysiumCameraHandoff.EXTRA);incoming.removeExtra(ElysiumCameraHandoff.EXTRA);
        if(cameraObservation&&cameraHandoff!=null)elysiumCameraRequest=ElysiumCameraHandoff.claim(cameraHandoff);
        incoming.removeExtra(FROM_ELYSIUM_CAMERA); // A restored Activity cannot replay an old camera request.
        if(state==null&&researchTerm!=null){
            try{offerResearchDraft(new AssistantResearchSelection(researchTerm,researchIds,researchDigests));}
            catch(IllegalArgumentException invalid){notice("Invalid reviewed research selection.");}
            return;
        }
        String sharedWork=incoming.getStringExtra("shared_work_task"),sharedResult=incoming.getStringExtra(SHARED_WORK_RESULT);
        incoming.removeExtra("shared_work_task");incoming.removeExtra(SHARED_WORK_RESULT);
        if(state==null&&sharedWork!=null&&!sharedWork.isBlank()){
            openSharedWorkConversation(sharedWork,sharedResult);return;
        }
        if(cameraObservation&&cameraHandoff!=null&&elysiumCameraRequest==null){notice("The original Elysium camera request is no longer current.");finish();return;}
        if(elysiumCameraRequest==null)restoreSavedConversation(state);
        if(cameraObservation)root.post(this::offerElysiumCamera);
    }
    private void offerElysiumCamera(){
        if(!alive||isFinishing())return;
        ElysiumCameraHandoff.Pending request=elysiumCameraRequest;if(request!=null&&!request.current()){finish();return;}
        AlertDialog confirmation=new AlertDialog.Builder(this).setTitle("Observe one photo with Elysium?")
            .setMessage(request!=null?"Open Android’s camera only if you choose. After reviewing the one photo and confirming your question, use it in the same live Elysium conversation. The private encoded output is discarded after local analysis. A bounded decoded working image may remain only in this open foreground conversation for follow-up questions; remove the photo or close the dialogue to discard it. No background stream, exact shutter time or action authority is established.":"Open Android’s camera only if you choose. Review the photo here before local image measurements. The photo is discarded after use; no ongoing camera recording, object recognition or action is authorized.")
            .setNegativeButton("Cancel",(d,w)->cancelElysiumCamera(true)).setPositiveButton("Open camera",(d,w)->chooseCameraImage()).create();
        confirmation.setOnCancelListener(d->cancelElysiumCamera(true));confirmation.show();
    }
    private void cancelElysiumCamera(boolean closeActivity){
        ElysiumCameraHandoff.Pending pending=elysiumCameraRequest;elysiumCameraRequest=null;
        if(pending!=null){pending.cancel();if(closeActivity&&!isFinishing())finish();}
    }
    private boolean sharedWorkCurrent(AssistantConversation.Review review){return chatStartup.attached()&&managementCurrent(review);}
    private void openSharedWorkConversation(String taskId,String resultDigest){
        // Intent metadata is not evidence or authority. Resolve the original
        // Work scope and, when selected, the exact settled receipt again.
        AssistantConversation original=session.conversation;
        if(!idle())return;
        AssistantConversation.Review origin=original.review();
        session.work.execute(()->{
            try{
                ControlCognitionRuntime runtime=ControlCognitionRuntime.get(getApplicationContext());
                var scope=resultDigest==null?runtime.workConversationScope(taskId):runtime.reviewedSharedWorkResult(taskId,resultDigest).scope();
                runOnUiThread(()->{
                    if(!sharedWorkCurrent(origin))return;
                    Runnable open=()->finishSharedWorkNavigation(origin,taskId,resultDigest,scope);
                    if(scope.conversation().equals(original.id))open.run();else confirmDraftChange(open);
                });
            }catch(Exception failure){runOnUiThread(()->{if(alive&&chatStartup.attached()&&origin.matches(session.conversation))notice("The original conversation or selected Work result is unavailable. Nothing was replaced.");});}
        });
    }
    private void finishSharedWorkNavigation(AssistantConversation.Review origin,String taskId,String resultDigest,ControlCognitionRuntime.WorkConversationScope expected){
        if(!sharedWorkCurrent(origin))return;
        AssistantConversation original=origin.owner();
        session.work.execute(()->{
            try{
                ControlCognitionRuntime runtime=ControlCognitionRuntime.get(getApplicationContext());
                var attachment=resultDigest==null?null:runtime.reviewedSharedWorkResult(taskId,resultDigest);
                var current=attachment==null?runtime.workConversationScope(taskId):attachment.scope();
                if(!current.equals(expected))throw new SecurityException("work_chat_scope_changed");
                AssistantConversation selected;
                if(current.conversation().equals(original.id))selected=original;
                else{
                    if(!ControlAssistantPreferences.saveHistory(this))throw new SecurityException("saved_history_disabled");
                    selected=ControlAssistantMemory.loadConversation(this,current.conversation());
                }
                if(!current.conversation().equals(selected.id)||!current.project().equals(selected.project)||!current.equals(runtime.workConversationScope(taskId)))throw new SecurityException("work_chat_scope_changed");
                runOnUiThread(()->{
                    if(!sharedWorkCurrent(origin)||selected!=original&&!ControlAssistantPreferences.saveHistory(this))return;
                    if(selected!=original){if(!preserveBeforeSwitch())return;showConversation(selected);}
                    if(attachment==null){notice("Opened the original shared conversation.");return;}
                    if(!idle()){notice("Opened the original shared conversation. Finish the active response before selecting the result from Context.");return;}
                    offerSharedWorkAttachment(selected,attachment);
                });
            }catch(Exception failure){runOnUiThread(()->{if(alive&&chatStartup.attached()&&origin.matches(session.conversation))notice("The original conversation or selected Work result changed. Nothing was replaced.");});}
        });
    }
    private void offerSharedWorkAttachment(AssistantConversation owner,ControlCognitionRuntime.SharedWorkAttachment attachment){
        if(owner.privateWindows()||!attachment.scope().conversation().equals(owner.id)||!attachment.scope().project().equals(owner.project))return;
        AssistantConversation.Review review=owner.review();
        new AlertDialog.Builder(this).setTitle("Discuss this exact Work result?")
            .setMessage(attachment.ref().name()+"\n\nAttach the original reviewed result to your next question in this conversation. Your unsent draft and other reviewed sources stay unchanged. No tools will run and nothing will be sent until you send a message.")
            .setPositiveButton("Attach result",(d,w)->attachSharedWorkResult(review,attachment)).setNegativeButton("Keep conversation only",null).show();
    }
    private void attachSharedWorkResult(AssistantConversation.Review review,ControlCognitionRuntime.SharedWorkAttachment offered){
        if(!sharedWorkCurrent(review))return;
        AssistantConversation owner=review.owner();String project=owner.project,pendingId=owner.pendingSourceId;
        AssistantProjectSelection prior=owner.pendingReviewedSources;String pendingName=owner.pendingSourceName;var priorContinuation=owner.savedReviewedContinuation;
        session.work.execute(()->{
            try{
                ControlCognitionRuntime runtime=ControlCognitionRuntime.get(getApplicationContext());
                var exact=runtime.reviewedSharedWorkResult(offered.ref().taskId(),offered.ref().resultDigest());
                if(!offered.equals(exact)||!exact.scope().conversation().equals(owner.id)||!project.equals(exact.scope().project()))throw new SecurityException("selected_work_result_changed");
                java.util.List<AssistantProjectSelection.Ref> documents=java.util.List.of();
                if(!pendingId.isEmpty()){
                    JSONArray available=ControlAssistantMemory.projectSources(this,project);AssistantProjectSelection.Ref found=null;
                    for(int i=0;i<available.length();i++){JSONObject row=available.getJSONObject(i);if(pendingId.equals(row.opt("id"))){found=new AssistantProjectSelection.Ref(pendingId,row.getString("name"),row.getString("sha256"),row.getLong("bytes"));break;}}
                    if(found==null)throw new SecurityException("selected_document_unavailable");documents=java.util.List.of(found);
                }
                AssistantProjectSelection merged=AssistantProjectSelection.combine(prior,new AssistantProjectSelection(project,documents,java.util.List.of(),java.util.List.of(exact.ref())));
                if(!exact.equals(runtime.reviewedSharedWorkResult(exact.ref().taskId(),exact.ref().resultDigest())))throw new SecurityException("selected_work_result_changed");
                runOnUiThread(()->{
                    if(!sharedWorkCurrent(review)||!project.equals(owner.project)||owner.pendingReviewedSources!=prior||!pendingId.equals(owner.pendingSourceId))return;
                    owner.selectReviewedSources(merged);session.save(this);
                    boolean saved=session.persistenceIssue.isEmpty();
                    if(!saved){
                        owner.pendingReviewedSources=prior;owner.pendingSourceId=pendingId;owner.pendingSourceName=pendingName;owner.savedReviewedContinuation=priorContinuation;
                    }else session.clearReviewedContext(owner);
                    render();composer.requestFocus();notice(saved?"Original Work result attached. Ask your next question when ready.":"Could not save your selection. Previous attachments were kept.");
                });
            }catch(Exception failure){runOnUiThread(()->{if(alive&&chatStartup.attached()&&review.matches(session.conversation))notice("The exact result or another selected source changed. No attachments were replaced.");});}
        });
    }
    private void addLandingCharacter(){
        LinearLayout row=DesignSystem.horizontal(this);landingCharacterRow=row;row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(dp(12),dp(6),dp(6),dp(6));
        row.setBackground(DesignSystem.shape(this,panel,edge,18));
        landingCharacterImage=new ImageView(this);
        landingCharacterImage.setScaleType(ImageView.ScaleType.FIT_CENTER);
        landingCharacterImage.setSaveEnabled(false);
        row.addView(landingCharacterImage,new LinearLayout.LayoutParams(dp(54),dp(64)));
        landingLivePresence=new ElysiumChatPresence(audioUi,this::bindLandingPresenceFrame);
        landingPresence=new ElysiumPresenceView(this,ElysiumPresenceView.Surface.CHAT);
        landingPresence.setOnClickListener(v->openNativeConversation());
        landingPresence.setContentDescription("Elysium, shared native presence. Tap for native conversation.");
        row.addView(landingPresence,new LinearLayout.LayoutParams(dp(54),dp(64)));
        LinearLayout identity=DesignSystem.vertical(this);identity.setPadding(dp(6),0,dp(6),0);
        identity.addView(label("Elysium",17,text,true));
        landingCharacterInfo=label("",12,muted,false);
        landingCharacterInfo.setMaxLines(3);
        landingCharacterInfo.setEllipsize(android.text.TextUtils.TruncateAt.END);
        landingCharacterInfo.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        identity.addView(landingCharacterInfo);row.addView(identity,new LinearLayout.LayoutParams(0,-2,1));
        landingCharacterChoose=control("Choose Character",landingCharacter::choose);
        landingCharacterClear=control("Clear",()->{reportLandingCharacter("");landingCharacter.clear();});
        landingCharacterClear.setContentDescription("Clear Elysium character preview");
        row.addView(landingCharacterChoose);row.addView(landingCharacterClear);
        LinearLayout.LayoutParams inset=new LinearLayout.LayoutParams(-1,-2);inset.setMargins(dp(12),0,dp(12),dp(6));
        root.addView(row,inset);bindLandingCharacter();
    }
    private void reportLandingCharacter(String issue){landingCharacterIssue=issue;bindLandingCharacter();}
    private void bindLandingCharacter(){
        if(landingCharacterImage==null)return;
        ElysiumRoomPanel.Resident current=landingCharacter.roomResident();
        ElysiumCharacter.Selected selected=current==null?null:current.selected();
        android.graphics.Bitmap image=current==null?null:current.pixels();
        boolean shown=selected!=null&&image!=null,busy=landingCharacter.busy();
        landingCharacterRow.setVisibility(session.conversation.privateWindows()?View.GONE:View.VISIBLE);
        landingPresence.setVisibility(shown?View.GONE:View.VISIBLE);
        landingCharacterImage.setImageBitmap(shown?image:null);
        landingCharacterImage.setVisibility(shown?View.VISIBLE:View.GONE);
        landingCharacterImage.setContentDescription(shown?"Elysium: "+selected.displayName():null);
        landingCharacterChoose.setText(shown?"Change":"Choose Character");
        landingCharacterChoose.setContentDescription(shown?"Change Elysium Character file":"Choose Elysium Character file");
        landingCharacterChoose.setEnabled(!busy);
        landingCharacterClear.setVisibility(shown||busy?View.VISIBLE:View.GONE);
        landingCharacterInfo.setText(!landingCharacterIssue.isBlank()?landingCharacterIssue:
            busy?"Opening the selected Character file…":shown?selected.displayName():"Shared native presence");
        syncLandingPresence();
    }
    private void syncLandingPresence(){
        if(landingLivePresence==null)return;
        AssistantConversation owner=session.conversation;
        if(!alive||!landingPresenceForeground||owner.privateWindows()||session.deletingConversation()||!chatStartup.attached()){
            landingLivePresence.stop();return;
        }
        ControlCognitionRuntime runtime=chatStartup.attachedRuntime();String project=owner.project,conversation=owner.id;boolean reuse=ControlAssistantPreferences.reuseHistory(this);
        landingLivePresence.bind(runtime,owner,project,conversation,reuse,
            ()->alive&&landingPresenceForeground&&session.conversation==owner&&project.equals(owner.project)&&conversation.equals(owner.id)&&
                !owner.privateWindows()&&!session.deletingConversation()&&runtime==chatStartup.attachedRuntime()&&reuse==ControlAssistantPreferences.reuseHistory(this));
    }
    private void bindLandingPresenceFrame(ElysiumPresenceView.Frame frame){
        if(landingPresence!=null)landingPresence.bindFrame(frame,getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).getBoolean("quiet",false));
    }
    // Independent from session.work: a retained reply can be awaiting this
    // foreground host on that queue. Opening Android Keystore and disk is not UI work.
    private static final java.util.concurrent.ExecutorService CHAT_STARTUP_IO=
        java.util.concurrent.Executors.newSingleThreadExecutor(job->{
            Thread worker=new Thread(job,"assistant-chat-startup");worker.setDaemon(true);return worker;
        });
    private final AssistantChatStartup<ControlCognitionRuntime> chatStartup=new AssistantChatStartup<>(
        CHAT_STARTUP_IO,audioUi::post,new AssistantChatStartup.Host<>(){
            public ControlCognitionRuntime open(){return ControlCognitionRuntime.get(getApplicationContext());}
            public boolean nativeLoaded(){
                if(!NativeControlKernel.available())return false;
                try{
                    // Linking is not enough: verify the same JNI call used by Chat accepts our ABI.
                    JSONObject report=NativeControlKernel.call(new JSONObject().put("operation","foundation.inspect"));
                    return NativeControlKernel.compatible(report.opt("schema"),report.opt("nativeAbi"));
                }catch(Exception|LinkageError unavailable){return false;}
            }
            public void attach(ControlCognitionRuntime runtime){runtime.attach();}
            public void detach(ControlCognitionRuntime runtime){runtime.detach();}
        },this::bindChatStartup);

    private void bindChatStartup(){
        if(!alive||model==null)return;
        render();
        if(chatStartup.ready())session.recoverNativeWork(this);
        if(chatStartup.attached())for(AssistantConversation.Message m:session.conversation.messages)
            if(m.actionRecord!=null)watchPartner(session.conversation,m);
    }
    private void openNativeWork(){
        if(chatStartup.state()==AssistantChatStartup.State.STORAGE_UNAVAILABLE||
            chatStartup.state()==AssistantChatStartup.State.NATIVE_UNAVAILABLE)chatStartup.start();
    }
    private void showChatWorkspace(){
        if(session.conversation.privateWindows()){notice("This private discussion does not expose saved Work, sources or actions.");return;}
        AssistantConversation owner=session.conversation;
        OwnerWorkspace page=new OwnerWorkspace(this,"Work and assistant settings");
        page.row("activity","Work","Open projects, work and intelligence tools",()->{
            if(!alive||session.conversation!=owner)return;
            page.dialog.dismiss();startActivity(ControlCognitionActivity.overviewIntent(this));
        });
        page.row("speaker","Elysium character","Choose or change the Character file",()->{
            if(!alive||session.conversation!=owner)return;
            page.dialog.dismiss();landingCharacter.choose();
        });
        page.row("settings","Assistant settings","Reasoning, voice, privacy and advanced configuration",()->{
            if(!alive||session.conversation!=owner)return;
            page.dialog.dismiss();modelSettings();
        });
        page.show();
    }
    @Override protected void onStart(){
        super.onStart();landingCharacter.start();
        // Chat can be the only visible owner of the durable native queue.
        chatStartup.start();
        if(reopenArtifactEditor&&activeArtifactEdit!=null){
            reopenArtifactEditor=false;AssistantArtifactEdit edit=activeArtifactEdit;
            audioUi.post(()->{if(alive&&activeArtifactEdit==edit&&edit.current(session.conversation))showArtifactEditor(edit);});
        }
    }
    private final java.util.Set<String> watchingPartners=new java.util.HashSet<>();
    private void watchPartner(AssistantConversation owner,AssistantConversation.Message message){
        AssistantActionRecord record=message.actionRecord;
        if(!chatStartup.attached()||record==null||!owner.messages.contains(message)||session.conversation!=owner)return;
        if(!record.shouldCheckAgain())return;
        if(!watchingPartners.add(record.requestId))return;
        audioUi.postDelayed(()->{
            watchingPartners.remove(record.requestId);
            if(!alive||!chatStartup.attached()||session.conversation!=owner||!owner.messages.contains(message))return;
            if(record==message.actionRecord&&!session.busy()&&dictationAttempt.active()==null&&!textAttachment.pending()&&!answerSpeech.active())
                session.observePending(this,owner,message);
            watchPartner(owner,message);
        },3000);
    }
    private NativeVisualDocumentPreview visualDocumentPreview;
    private ControlOfficeRevisionPanel generatedOfficeRevision;
    private ControlArtifactLabPanel generatedSkillReview;
    private static final int GENERATED_OFFICE_FIRST=0x8000,GENERATED_OFFICE_LAST=0x8fff;
    private static final java.util.concurrent.atomic.AtomicInteger GENERATED_OFFICE_NEXT=new java.util.concurrent.atomic.AtomicInteger(GENERATED_OFFICE_FIRST);
    private static int allocateGeneratedOfficeRequest(){int code=GENERATED_OFFICE_NEXT.getAndUpdate(v->v<=GENERATED_OFFICE_LAST?v+1:v);if(code>GENERATED_OFFICE_LAST)throw new IllegalStateException("Office review picker exhausted; reopen Control");return code;}
    @Override protected void onStop(){
        if(landingLivePresence!=null)landingLivePresence.stop();
        if(visualDocumentPreview!=null)visualDocumentPreview.suspend();
        if(generatedOfficeRevision!=null)generatedOfficeRevision.suspendActive();
        if(generatedSkillReview!=null)generatedSkillReview.suspendActive();
        closeSourceReview();chatStartup.stop();
        landingCharacter.stop();reportLandingCharacter("");super.onStop();
    }
    private void restoreSavedConversation(Bundle state){
        if(session.conversation.privateWindows())return;
        if(getLastNonConfigurationInstance() instanceof HistoryHandoff handoff){
            landingCharacter.resumeLocalPickerAfterRecreation(handoff.characterPicker);
            DeferredHistory read=handoff.pending;handoff.pending=null;
            if(canRestore(read))observeHistory(read);
            if(handoff.edit!=null&&handoff.edit.current(session.conversation)){
                activeArtifactEdit=handoff.edit;reopenArtifactEditor=handoff.reopenEdit;
            }
            return;
        }
        if(!ControlAssistantPreferences.saveHistory(this))return;
        if(state!=null&&session.processInstance.equals(state.getString("assistant_process","")))return;
        String previous=state==null?getSharedPreferences("control",MODE_PRIVATE).getString("assistant_last_conversation",""):
            state.getString("assistant_conversation_id",state.getString("draft_conversation",""));
        AssistantConversation empty=session.conversation;
        if(previous.isEmpty()||previous.equals(empty.id)||empty.recoverable()||session.busy())return;
        var app=getApplicationContext();
        // A legacy draft may only be imported into its exact authenticated
        // conversation. Never copy plaintext into a new instance-state bundle.
        String legacy=state!=null&&previous.equals(state.getString("draft_conversation",""))?state.getString("draft",""):"";
        observeHistory(new DeferredHistory(previous,empty.review(),new java.util.concurrent.FutureTask<>(()->{
            if(!ControlAssistantPreferences.saveHistory(app))return null;
            AssistantConversation saved=ControlAssistantMemory.loadConversation(app,previous);
            if(saved.draft().isEmpty()&&!legacy.isEmpty()&&legacy.length()<=AssistantConversation.MAX_DRAFT_CHARS)
                saved.replaceDraft(legacy);
            return saved;
        })));
    }

    // The in-flight read can cross a configuration change. FutureTask.run()
    // is idempotent: the replacement Activity observes the same read even if
    // the original worker finished before its UI callback could be delivered.
    private record DeferredHistory(String id,AssistantConversation.Review owner,
                                   java.util.concurrent.FutureTask<AssistantConversation> lookup){}
    private static final class HistoryHandoff {
        DeferredHistory pending;
        final ElysiumCharacterPicker.LocalPickerHandoff characterPicker;
        final AssistantArtifactEdit edit;
        final boolean reopenEdit;
        HistoryHandoff(DeferredHistory pending,ElysiumCharacterPicker.LocalPickerHandoff characterPicker,AssistantArtifactEdit edit,boolean reopenEdit){
            this.pending=pending;this.characterPicker=characterPicker;this.edit=edit;this.reopenEdit=reopenEdit;
        }
    }
    private DeferredHistory pendingHistory;
    private boolean canRestore(DeferredHistory read){
        return read!=null&&alive&&read.owner().matches(session.conversation)&&!session.conversation.privateWindows()&&!session.conversation.recoverable()
            &&!session.busy()&&!textAttachment.pending()&&ControlAssistantPreferences.saveHistory(this);
    }
    @Override public Object onRetainNonConfigurationInstance(){
        DeferredHistory history=canRestore(pendingHistory)?pendingHistory:null;
        ElysiumCharacterPicker.LocalPickerHandoff characterPicker=landingCharacter.detachLocalPickerForRecreation();
        AssistantArtifactEdit edit=activeArtifactEdit!=null&&activeArtifactEdit.current(session.conversation)?activeArtifactEdit:null;
        if(history==null&&characterPicker==null&&edit==null)return null;
        pendingHistory=null;
        return new HistoryHandoff(history,characterPicker,edit,edit!=null&&artifactEditor!=null&&artifactEditor.isShowing());
    }
    private void observeHistory(DeferredHistory read){
        pendingHistory=read;
        session.work.execute(()->{
            read.lookup().run();
            AssistantConversation result=null;
            try{result=read.lookup().get();}
            catch(InterruptedException interrupted){Thread.currentThread().interrupt();}
            catch(java.util.concurrent.ExecutionException|java.util.concurrent.CancellationException unavailable){/* report to the current owner only */}
            AssistantConversation saved=result;
            runOnUiThread(()->{
                if(pendingHistory!=read)return;
                pendingHistory=null;
                if(!canRestore(read))return;
                if(saved!=null)showConversation(saved);
                else notice("Saved conversation could not be reopened. Existing history was not changed.");
            });
        });
    }
    private void offerResearchDraft(AssistantResearchSelection selection){
        if(!idle()||composer.length()>0||textAttachment.pending()||activeArtifactEdit!=null&&activeArtifactEdit.unsaved()){notice("Research handoff unavailable while a draft, artifact edit, attachment or response is active.");return;}
        new AlertDialog.Builder(this).setTitle("Review browser research in new conversation")
            .setMessage("Open a new Browser Research conversation and load the comparison draft? The existing conversation is retained if encrypted history is enabled. Nothing is sent automatically.")
            .setPositiveButton("Prepare draft",(d,w)->{
                if(!idle()||composer.length()>0||textAttachment.pending()||activeArtifactEdit!=null&&activeArtifactEdit.unsaved())return;
                session.save(this);
                if(!session.persistenceIssue.isEmpty()){notice("Existing conversation could not be saved; handoff cancelled.");return;}
                session.conversation=new AssistantConversation();session.conversation.project=BrowserResearchText.PROJECT;
                session.conversation.researchSelection=selection;
                session.status="";session.conversation.replaceDraft(selection.prompt());session.save(this);session.changed();
            }).setNegativeButton("Cancel",null).show();
    }
    @Override protected void onSaveInstanceState(Bundle state){
        persistDraftOnLeave();
        state.putString("assistant_process",session.processInstance);
        if(ownsPrivateWindowsView&&session.conversation.privateWindows())state.putBoolean("private_windows_view",true);
        if(!session.conversation.privateWindows()&&ControlAssistantPreferences.saveHistory(this)&&session.conversation.recoverable())
            state.putString("assistant_conversation_id",session.conversation.id);
        else if(canRestore(pendingHistory))state.putString("assistant_conversation_id",pendingHistory.id());
        state.putInt("draft_attachment_request_floor",AssistantTextAttachment.requestFloor());
        state.putInt("dictation_request_floor",AssistantDictation.requestFloor());
        state.putInt("artifact_request_floor",AssistantArtifactExport.requestFloor());
        state.putInt("source_intake_request_floor",AssistantSourceIntake.requestFloor());
        state.putInt("generated_office_request_floor",GENERATED_OFFICE_NEXT.get());
        state.putBoolean("artifact_export_in_progress",artifactOutcomeLost||session.artifactExport.active());
        super.onSaveInstanceState(state);
    }
    private void persistDraftOnLeave(){
        AssistantConversation current=session.conversation;
        if(session.deletingConversation()||!ControlAssistantPreferences.saveHistory(this)||!current.unsavedDraftChange())return;
        session.save(this);
        if(session.persistenceIssue.isEmpty())rememberConversation(current);
    }
    private void closeNativeConversation(){
        NativeVoiceTurnPanel old=nativeVoicePanel;nativeVoicePanel=null;
        try{if(old!=null)old.close();}catch(RuntimeException|LinkageError unavailable){/* readback and Activity teardown must still run */}
    }
    private void openNativeConversation(){
        if(session.conversation.privateWindows()){notice("This private discussion does not expose saved Work, sources or actions.");return;}
        if(!alive||!idle())return;
        if(dictationAttempt.active()!=null||dictationPermissionPending||VoiceDialogueService.active!=null){
            notice("Stop the current voice or dictation session first.");return;
        }
        stopAnswerSpeech();closeNativeConversation();
        // The visible Chat projection uses the same canonical speech/runtime.
        // A selected local Character does not acquire another Character's voice.
        nativeVoicePanel=landingCharacter.roomResident()==null?new NativeVoiceTurnPanel(this,landingPresence):
            new NativeVoiceTurnPanel(this,landingPresence,landingCharacter::roomResident,false);
    }
    private volatile boolean rounderHandoffResumed;
    private volatile long rounderHandoffEpoch;
    private AlertDialog rounderHandoffOffer;
    private record SavedRounderDocument(AssistantArtifactExport.Attempt attempt,android.net.Uri uri){}
    private SavedRounderDocument pendingRounderDocument;
    @Override protected void onResume(){
        super.onResume();landingPresenceForeground=true;syncLandingPresence();rounderHandoffResumed=true;
        SavedRounderDocument pending=pendingRounderDocument;pendingRounderDocument=null;
        if(pending!=null)offerRounderDocument(pending.attempt(),pending.uri());
    }
    private void retireRounderHandoff(){
        rounderHandoffResumed=false;rounderHandoffEpoch++;pendingRounderDocument=null;
        if(rounderHandoffOffer!=null){AlertDialog old=rounderHandoffOffer;rounderHandoffOffer=null;old.dismiss();}
    }
    @Override protected void onPause(){
        retireRounderHandoff();landingPresenceForeground=false;if(landingLivePresence!=null)landingLivePresence.stop();closeNativeConversation();stopAnswerSpeech();
        if(dictationAttempt.active()==null||!dictationAttempt.active().system())stopDictation();
        persistDraftOnLeave();super.onPause();
    }
    @Override protected void onDestroy(){
        retireRounderHandoff();landingPresenceForeground=false;if(landingLivePresence!=null)landingLivePresence.stop();closeNativeConversation();chatStartup.stop();alive=false;if(generatedSkillReview!=null){generatedSkillReview.close();generatedSkillReview=null;}if(generatedOfficeRevision!=null){generatedOfficeRevision.close();generatedOfficeRevision=null;}if(visualDocumentPreview!=null){visualDocumentPreview.close();visualDocumentPreview=null;}closeArtifactEditor();activeArtifactEdit=null;landingCharacter.destroy();cancelElysiumCamera(false);discardPendingCamera();sourceIntake.close();cancelTextAttachment();attachmentReader.shutdownNow();
        stopDictation();session.listeners.remove(observer);
        stopAnswerSpeech();if(speech!=null)speech.shutdown();
        if(ownsPrivateWindowsView&&isFinishing()&&!isChangingConfigurations()&&session.conversation.privateWindows())session.closePrivateWindowsView(session.conversation);super.onDestroy();
    }
    private void submit(){
        if(!chatStartup.ready()||!idle())return;
        if(textAttachment.pending()){notice("Wait for the text attachment, or cancel it using Attach.");return;}
        if(dictationAttempt.active()!=null){notice("Finish or cancel dictation before sending.");return;}
        String exactDraft=composer.getText().toString();String prompt=exactDraft.trim();if(prompt.isEmpty())return;
        AssistantConversation owner=session.conversation;
        if(composerOwner!=owner)return;
        if(session.sendDraft(this,owner,exactDraft)&&composerOwner==owner&&composer.getText().toString().equals(exactDraft))composer.setText("");
    }
    private void render(){
        if(!alive)return;
        AssistantConversation c=session.conversation;
        if(c.privateWindows())getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);else getWindow().clearFlags(WindowManager.LayoutParams.FLAG_SECURE);
        for(View control:unavailableInPrivateWindows)control.setVisibility(c.privateWindows()?View.GONE:View.VISIBLE);
        if(activeArtifactEdit!=null&&!activeArtifactEdit.current(c)){activeArtifactEdit=null;closeArtifactEditor();}
        if(cameraAttempt!=null&&!cameraAttempt.belongsTo(c))discardPendingCamera();
        sourceIntake.retireIfMoved(c);
        if(textAttachment.pending()&&!textAttachment.owns(c,c.revision,c.project))cancelTextAttachment();
        if(answerSpeech.active()&&!answerSpeech.belongsTo(c,c.revision))stopAnswerSpeech();
        AssistantDictation.Attempt capture=dictationAttempt.active();
        if(capture!=null&&(!capture.belongsTo(c,c.revision,c.draftVersion(),VoiceLanguageSettings.locale(this))||session.busy()))stopDictation();
        syncComposer(c);
        composer.setEnabled(!session.deletingConversation()&&(!c.privateWindows()||c.windowsObservation!=null&&c.windowsObservation.current()));
        int normalInput=android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE|android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES;
        int wantedInput=normalInput|(c.privateWindows()?android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS:0);
        if(composer.getInputType()!=wantedInput)composer.setInputType(wantedInput);
        composer.setImeOptions(c.privateWindows()?android.view.inputmethod.EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING:0);
        composer.setImportantForAutofill(c.privateWindows()?View.IMPORTANT_FOR_AUTOFILL_NO:View.IMPORTANT_FOR_AUTOFILL_AUTO);
        if(!session.deletingConversation()&&ControlAssistantPreferences.saveHistory(this)&&c.recoverable()&&!c.unsavedDraftChange())rememberConversation(c);
        title.setText(c.privateWindows()?"Private Windows discussion":c.title);project.setText(c.privateWindows()?"Historical observation · not saved":c.project+(c.researchSelection==null?"":" · "+c.researchSelection.ids.size()+" sources"));
        bindLandingCharacter();if(c.privateWindows())landingCharacterRow.setVisibility(View.GONE);
        bindDraftSource(c);
        AssistantChatStartup.State startup=chatStartup.state();
        model.setText(startup.label);model.setContentDescription(startup.label);
        model.setVisibility(!c.privateWindows()&&(startup==AssistantChatStartup.State.STORAGE_UNAVAILABLE||
            startup==AssistantChatStartup.State.NATIVE_UNAVAILABLE)?View.VISIBLE:View.GONE);
        refreshSendAction();
        updateStatus(!startup.notice.isEmpty()?startup.notice:
            !session.persistenceIssue.isEmpty()?session.persistenceIssue:session.status);
        session.artifactExport.abandonPickerIfMoved(c);
        renderArtifactStatus(c);
        boolean atBottom=transcript.getChildCount()==0||body.getHeight()-transcript.getScrollY()-transcript.getHeight()<dp(120);
        boolean conversationChanged=!drawnConversation.equals(c.id);
        boolean rebuild=conversationChanged||drawnRevision!=c.revision||drawnCount!=c.messages.size()||drawnRunning!=c.running();
        if(rebuild){
            body.removeAllViews();liveAnswer=null;liveText="";
            if(c.messages.isEmpty()){
                TextView empty=label("Asterion Control",26,text,true);empty.setPadding(0,dp(60),0,dp(8));body.addView(empty);
                body.addView(label("Start a conversation or ask for help with a task.",14,muted,false));
            }
            for(int i=0;i<c.messages.size();i++){
                AssistantConversation.Message m=c.messages.get(i);final int index=i;
                boolean user=m.role.equals("user");
                LinearLayout turn=DesignSystem.vertical(this);turn.setPadding(dp(user?14:3),dp(10),dp(user?14:3),dp(10));
                if(user)turn.setBackground(DesignSystem.shape(this,panel,0,18));
                if(!user){TextView role=label(m.visual?"Asterion · image":"Asterion",12,muted,true);role.setPadding(0,0,0,dp(6));turn.addView(role);}
                if(m.retainedElysiumVoiceText)turn.addView(label(user?"Owner-confirmed voice transcript · text only":"Retained Elysium voice-origin response · text only",12,muted,false));
                boolean sourced=m.role.equals("assistant")&&index>0&&!c.messages.get(index-1).sourceId.isEmpty();
                if(!m.sourceName.isEmpty())turn.addView(label(m.sourceName,13,accent,true));
                if(m.reviewedSources!=null)turn.addView(label(m.reviewedSources.summary(),13,accent,true));
                LinearLayout answer=DesignSystem.vertical(this);turn.addView(answer);
                if(m.state.equals("running")){liveAnswer=answer;liveText=m.displayText();}
                if(c.privateWindows()){TextView privateText=label(m.displayText(),15,text,false);privateText.setTextIsSelectable(false);answer.addView(privateText);}
                else if(m.captureComparison){
                    TextView comparison=label(m.text,15,text,false);
                    comparison.setTextIsSelectable(true);answer.addView(comparison);
                }else if(m.role.equals("assistant")&&m.state.equals("completed")&&!m.visual&&!sourced&&!m.retainedElysiumVoiceText)
                    AssistantMarkdown.render(this,answer,m.text,text,muted,panel,selection->submitSelection(c,m,selection),
                        artifact->exportArtifact(c,m,artifact),artifact->editArtifact(c,m,artifact),interfaceHost(c,m));
                else AssistantMarkdown.render(this,answer,m.displayText(),text,muted,panel);
                if(!user&&m.nativeVisual!=null&&(m.state.equals("completed")||m.state.equals("unresolved"))){
                    answer.addView(AssistantNativeVisualView.render(this,m.nativeVisual,text,muted,panel,
                        m.state.equals("completed")?artifact->exportArtifact(c,m,artifact):null));
                }
                if(!user&&(m.state.equals("completed")||m.state.equals("unresolved"))&&m.nativePublication!=null){
                    if(AssistantNativeVisualDocumentPublication.supports(m.nativePublication)||m.nativePublication.optJSONObject("candidate")!=null&&!AssistantNativeOfficePublication.supports(m.nativePublication)&&!AssistantNativeSkillPublication.supports(m.nativePublication)){android.widget.Button preview=new android.widget.Button(this);preview.setText("Open native visual locally…");preview.setOnClickListener(v->previewNativeVisualDocument(c,m));answer.addView(preview);}
                    for(AssistantNativePublication.Choice choice:AssistantNativePublication.choices(m)){
                        android.widget.Button export=new android.widget.Button(this);export.setText(AssistantNativeSkillPublication.supports(m.nativePublication)?"Save exact native skill capsule…":choice.label(!m.state.equals("completed")||AssistantNativeOfficePublication.supports(m.nativePublication)||AssistantNativeVisualDocumentPublication.supports(m.nativePublication)));
                        export.setOnClickListener(v->exportNativePublication(c,m,choice));answer.addView(export);
                        if(AssistantNativeSkillPublication.supports(m.nativePublication)&&!c.privateWindows()&&!c.project.isBlank()){android.widget.Button useSkill=new android.widget.Button(this);useSkill.setText("Keep as an inactive Work skill…");useSkill.setOnClickListener(v->reviewGeneratedSkill(c,m,choice));answer.addView(useSkill);}
                        if(AssistantNativeOfficePublication.supports(m.nativePublication)&&ControlOfficeSourceProjection.ordinaryDocumentSupports(choice.mime())){android.widget.Button reviseOffice=new android.widget.Button(this);reviseOffice.setText((ControlOfficeSourceProjection.DOCX.equals(choice.mime())?"Revise ":"Analyze or revise ")+choice.filename()+" locally…");reviseOffice.setOnClickListener(v->reviewGeneratedOffice(c,m,choice));answer.addView(reviseOffice);}
                    }
                }
                if(!c.privateWindows()&&!m.state.equals("running")){
                    LinearLayout tools=DesignSystem.horizontal(this);
                    java.util.List<TurnAction> secondary=new java.util.ArrayList<>();
                    if(!m.text.isBlank())tools.addView(iconControl("copy","Copy message",()->copyMessage(c,m)));
                    if(m.role.equals("user")){
                        if(!m.text.isBlank()&&m.sourceId.isEmpty()&&!m.visual)secondary.add(new TurnAction("Develop project from objective",()->developOriginalProject(c,m)));
                        if(ControlAssistantPreferences.saveHistory(this)&&!m.text.isBlank()&&m.sourceId.isEmpty()&&m.reviewedSources==null&&!m.visual)
                            secondary.add(new TurnAction("Keep statement in project understanding",()->reviewProjectStatement(c,m)));
                        if(!m.text.isBlank()&&!m.visual&&((m.reviewedSources!=null&&m.reviewedSources.project.equals(c.project))||(m.reviewedSources==null&&m.sourceId.isEmpty()&&!"General".equals(c.project))))
                            secondary.add(new TurnAction("Develop original-source study",()->studyOriginalProjectSources(c,m)));
                        if(i+1<c.messages.size()&&c.messages.get(i+1).visual)secondary.add(new TurnAction("New image question",this::chooseImage));
                        else if((m.sourceId.isEmpty()||m.sourceProject.equals(c.project))&&(m.reviewedSources==null||m.reviewedSources.project.equals(c.project)))tools.addView(iconControl("edit","Edit message",()->edit(index)));
                    }
                    else{
                        if(index>0&&m.retainedGeneratedSource!=null&&ControlAssistantPreferences.saveHistory(this)&&
                                AssistantRetainedGeneratedSource.current(m.retainedGeneratedSource,c,c.messages.get(index-1),m)){
                            AssistantConversation.Message original=c.messages.get(index-1);
                            turn.addView(control("Review saved generated source",()->chooseChatGeneratedSource(c,original,m)));
                            if(m.nativeWholeProjectProposal!=null){String notice=m.nativeWholeProjectProposal.optString("generatedSourceReviewNotice","");if(!notice.isBlank())turn.addView(label(notice,12,muted,false));}
                        }else if(index>0&&m.retainedGeneratedSource==null&&m.nativeWholeProjectProposal!=null&&("completed".equals(m.state)||"unresolved".equals(m.state))&&"user".equals(c.messages.get(index-1).role)){
                            AssistantConversation.Message original=c.messages.get(index-1);
                            try{String pin=NexusLibraryProtocol.hash(original.text.getBytes(java.nio.charset.StandardCharsets.UTF_8));
                                if(pin.equals(m.nativeWholeProjectProposal.optString("originalObjectiveSha256"))||NexusLibraryProtocol.hash(original.text.strip().getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(m.nativeWholeProjectProposal.optString("originalObjectiveSha256")))
                                    {JSONArray alternatives=m.nativeWholeProjectProposal.optJSONArray("reviewedGeneratedSourceAlternatives");JSONObject learned=m.nativeWholeProjectProposal.optJSONObject("reviewedLearnedSourceArtifact");
                                     String notice=m.nativeWholeProjectProposal.optString("generatedSourceReviewNotice","");if(!notice.isBlank())turn.addView(label(notice,12,muted,false));
                                     if(alternatives!=null&&alternatives.length()>0)turn.addView(control("Review generated source",()->chooseChatGeneratedSource(c,original,m)));
                                     else if(learned==null)turn.addView(control("Develop original software",()->developOriginalProject(c,original)));
                                     else turn.addView(control("Continue exact generated source",()->reviewLearnedSourceArtifact(c,original,m,learned)));}
                            }catch(Exception invalid){}
                        }
                        if(m.readableResponse())tools.addView(answerAudioControl(c,m));
                        if(!m.nativeDeliveryWarning.isBlank())turn.addView(label("Host delivery notice: "+m.nativeDeliveryWarning,12,muted,false));
                        if(m.reviewedEvidence&&!m.nativeReviewedEvidenceNote.isBlank()){
                            String details=m.nativeReviewedEvidenceNote;
                            TextView sourceNote=control("Review source evidence",()->{
                                if(alive&&session.conversation==c&&c.messages.contains(m)&&m.reviewedEvidence&&details.equals(m.nativeReviewedEvidenceNote))
                                    new AlertDialog.Builder(this).setTitle("Source evidence recorded for this response")
                                        .setMessage(details+"\n\nHistorical host observations, not the native answer, current source authorization or independent truth.")
                                        .setPositiveButton("Close",null).show();
                            });
                            turn.addView(sourceNote);
                        }
                        if(!m.nativeReferenceHypothesis.isBlank()){
                            String hypothesis=m.nativeReferenceHypothesis;
                            secondary.add(new TurnAction("Review possible earlier references",()->{
                                if(alive&&session.conversation==c&&c.messages.contains(m)&&hypothesis.equals(m.nativeReferenceHypothesis))
                                    new AlertDialog.Builder(this).setTitle("Host reference hypotheses — not applied")
                                        .setMessage(hypothesis).setPositiveButton("Close",null).show();
                            }));
                        }
                        if(m.visual){
                            if(!m.visualEvidence.isBlank()){
                                String exactEvidence=m.visualEvidence;
                                TextView evidence=label(ControlImageMeasurements.displayEvidence(exactEvidence),12,muted,false);
                                evidence.setOnClickListener(v->new AlertDialog.Builder(this).setTitle("Exact image measurement evidence")
                                    .setMessage(exactEvidence+"\n\nThe photograph itself is not retained in conversation history.")
                                    .setPositiveButton("Close",null).show());
                                turn.addView(evidence);
                            }
                            secondary.add(new TurnAction("Analyze image again",this::chooseImage));
                        }else if(i==c.messages.size()-1){
                            boolean reopen=ControlAssistantPreferences.saveHistory(this)&&AssistantSession.canRecoverNativeWork(c,m);
                            if(reopen)turn.addView(control("Check saved response",()->{
                                if(session.conversation==c&&readyForConversationTurn()&&AssistantSession.canRecoverNativeWork(c,m))
                                    session.recoverNativeWork(this);
                            }));
                            if(!m.captureComparison||c.researchSelection!=null)
                                secondary.add(new TurnAction(m.state.equals("completed")?"Regenerate response":reopen?"Start new response":"Try again",this::retry));
                            if(sourced){
                                AssistantConversation.Message previous=c.messages.get(index-1);
                                secondary.add(new TurnAction("Ask about this source",()->{
                                    if(!idle()||session.conversation!=c||!c.project.equals(previous.sourceProject))return;
                                    c.selectSource(previous.sourceId,previous.sourceName);session.save(this);render();composer.requestFocus();
                                }));
                            }else if(!m.captureComparison&&(m.state.equals("completed")||m.state.equals("truncated")))secondary.add(new TurnAction("Continue",()->{if(readyForConversationTurn())session.send(this,"Continue the previous answer from where it ended, avoiding repetition.");}));
                        }
                        if(sourced&&m.state.equals("completed")&&!m.sourceId.isEmpty()&&m.sourceProject.equals(c.project)){
                            AssistantConversation.Message before=c.messages.get(index-1);
                            if(c.project.equals(before.sourceProject)&&!before.sourceId.equals(m.sourceId))
                                secondary.add(new TurnAction("Review changes",()->reviewSourceChanges(c,before,m)));
                            secondary.add(new TurnAction("Edit saved revision",()->{
                                if(!idle()||session.conversation!=c||!c.project.equals(m.sourceProject)||!c.pendingSourceId.isEmpty())return;
                                c.selectSource(m.sourceId,m.sourceName);session.save(this);render();composer.requestFocus();
                            }));
                            secondary.add(new TurnAction("Export saved revision",()->exportProjectRevision(c,m)));
                        }
                        if(m.actionRecord!=null){
                            watchPartner(c,m);
                            secondary.add(new TurnAction("Check receipt",()->session.recheck(this,c,m)));
                            if(m.actionRecord.canRequestCancellation()&&!AppBridge.cancellationClaimed(this,m.actionRecord.requestId))
                                secondary.add(new TurnAction("Cancel app action",()->reviewPartnerCancellation(c,m)));
                            secondary.add(new TurnAction("Interpret receipt",()->interpretReceipt(c,m)));
                        }else if(!m.visual&&(!sourced||m.reviewedEvidence))try{
                            JSONObject proposal=m.state.equals("completed")||!m.nativeActionProposalDigest.isEmpty()?AssistantCapabilities.proposal(m.text):null;
                            if(proposal!=null&&session.nativeActionProposalCurrent(m,proposal)&&(!m.reviewedEvidence||session.reviewedActionLease(c,m,proposal)!=null))
                                turn.addView(control("Review proposed action",()->reviewAction(c,m,proposal)));
                        }catch(Exception ignored){}
                        if(!m.visual&&!sourced&&m.reviewedSources==null&&m.actionRecord==null&&index>0&&java.util.Set.of("completed","failed","unresolved").contains(m.state)&&"user".equals(c.messages.get(index-1).role))
                            secondary.add(new TurnAction("unresolved".equals(m.state)?"Investigate unresolved objective":"Investigate incorrect answer",()->reviewOrdinaryFailure(c,m)));
                        if(m.state.equals("completed")||m.state.equals("unresolved"))try{
                            // Source and image prose never gains authority by
                            // containing a fence. A sourced turn may nevertheless
                            // present an actual native, live evidence-gap receipt.
                            var workOffer=session.reviewedAcquisitionLease(c,m);
                            if(workOffer!=null)
                                secondary.add(new TurnAction(workOffer.localWork()?"Queue local engineering Work":"Acquire source mechanisms",()->reviewMechanismAcquisition(c,m)));
                            if(!m.reviewedLocalWorkRoot.isBlank())
                                secondary.add(new TurnAction("Review engineering progress",()->reviewLocalWorkProgress(c,m)));
                            if(session.reviewedResearchLease(c,m)!=null){
                                String query=m.reviewedResearchQuery;secondary.add(new TurnAction("Review search",()->reviewResearch(c,m,query)));
                            }else if(!m.visual&&!sourced){
                                String query=AssistantResearchPlan.parse(m.text);
                                if(query!=null)secondary.add(new TurnAction("Review search",()->reviewResearch(c,m,query)));
                            }
                        }catch(IllegalArgumentException ignored){}
                        if(!m.visual&&!sourced&&m.state.equals("completed"))try{
                            AssistantSchedulePlan schedule=AssistantSchedulePlan.parse(m.text);
                            if(schedule!=null)turn.addView(control("Review schedule",()->{
                                if(idle()&&session.conversation==c&&c.messages.contains(m))
                                    AssistantScheduleUi.review(this,schedule,m.id,id->notice("Local schedule saved. Manage it under Tools."));
                            }));
                        }catch(IllegalArgumentException ignored){}
                    }
                    addMessageOverflow(tools,c,m,secondary);
                    if(tools.getChildCount()>0)turn.addView(tools,new LinearLayout.LayoutParams(-1,-2));
                    if(m.actionRecord!=null){
                        AssistantActionRecord receipt=m.actionRecord;
                        String summary="Partner action · "+receipt.observation.replace('_',' ')+" · output not independently verified";
                        if(!receipt.ownerStep().isEmpty())summary+="\n"+receipt.ownerStep();
                        TextView details=label(summary+"\nView exact receipt",12,muted,false);
                        details.setContentDescription(summary+". View exact receipt");
                        details.setOnClickListener(v->{
                            if(!alive||session.conversation!=c||!c.messages.contains(m)||m.actionRecord!=receipt)return;
                            new AlertDialog.Builder(this).setTitle("Exact partner receipt")
                                .setMessage(receipt.evidence()).setPositiveButton("Close",null).show();
                        });
                        turn.addView(details);
                    }
                    else if(!m.nativeOutcomeLabel().isBlank()&&!m.state.equals("completed"))turn.addView(label(m.nativeOutcomeLabel(),12,muted,false));
                    if(m.omittedContextMessages>0)turn.addView(label(m.omittedContextMessages+" earlier messages remain in history outside this response's context",12,muted,false));
                    if(m.omittedReferenceBlocks>0)turn.addView(label(m.omittedReferenceBlocks+" retrieved reference blocks did not fit this response",12,muted,false));
                    if(!m.state.equals("completed")&&!m.state.equals("unresolved"))turn.addView(label(m.state.equals("cancelled")?"Stopped":m.state.equals("interrupted")?"Interrupted · response incomplete":m.state.equals("truncated")?(m.visual?"Incomplete visual answer · reattach image":"Incomplete answer · Continue to extend"):"Response incomplete",12,muted,false));
                }
                LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.topMargin=dp(12);
                if(user)p.leftMargin=dp(34);body.addView(turn,p);
            }
            drawnConversation=c.id;drawnRevision=c.revision;drawnCount=c.messages.size();drawnRunning=c.running();
        }else if(liveAnswer!=null&&c.running()){
            String current=c.messages.get(c.messages.size()-1).displayText();
            if(!current.equals(liveText)){liveAnswer.removeAllViews();if(c.privateWindows())liveAnswer.addView(label(current,15,text,false));else AssistantMarkdown.render(this,liveAnswer,current,text,muted,panel);liveText=current;}
        }
        if(conversationChanged||atBottom)transcript.post(()->{
            if(alive&&session.conversation==c)
                transcript.scrollTo(0,Math.max(0,body.getHeight()-transcript.getHeight()));
        });
    }
    private boolean submitSelection(AssistantConversation owner,AssistantConversation.Message message,String selection){
        if(owner.privateWindows())return false;
        if(session.conversation!=owner||!owner.messages.contains(message)||!message.state.equals("completed")||!readyForConversationTurn())return false;
        return session.send(this,selection);
    }
    private AssistantInterfaceView.Host interfaceHost(AssistantConversation owner,AssistantConversation.Message message){
        return new AssistantInterfaceView.Host(){
            public AssistantInterfaceState snapshot(){return message.interfaceState;}
            private boolean current(AssistantInterfaceState expected){
                return alive&&session.conversation==owner&&owner.messages.contains(message)&&message.state.equals("completed")&&
                    java.util.Objects.equals(message.interfaceState,expected);
            }
            public boolean commit(AssistantInterfaceState expected,AssistantInterfaceState next){
                if(!current(expected)||!idle())return false;
                AssistantInterfaceState previous=message.interfaceState;
                message.interfaceState=next;
                try{
                    ControlAssistantMemory.saveConversation(AssistantActivity.this,owner);
                    return true;
                }catch(Exception failure){
                    message.interfaceState=previous;
                    return false;
                }
            }
            public boolean submit(AssistantInterfaceState expected,String event){
                return current(expected)&&submitSelection(owner,message,event);
            }
            public boolean review(AssistantInterfaceState expected,JSONObject proposal){
                return current(expected)&&reviewAction(owner,message,proposal,()->current(expected));
            }
        };
    }
    private void notice(String value){updateStatus(value);}
    private boolean idle(){if(session.busy()){notice("Finish or stop the active response or receipt check first.");return false;}return true;}
    /** The top-level New conversation action shares the exact visible project.
     * The history drawer remains the explicit way to choose another project. */
    private void newConversation(){
        AssistantConversation owner=session.conversation;
        if(owner.privateWindows()){if(idle())session.closePrivateWindowsView(owner);return;}
        newConversation(AssistantHistoryScope.validProject(owner.project)?AssistantHistoryScope.exact(owner.project):AssistantHistoryScope.all(),owner.review());
    }
    private void newConversation(AssistantHistoryScope scope,AssistantConversation.Review current){
        if(session.conversation.privateWindows()){if(idle())session.closePrivateWindowsView(session.conversation);return;}
        if(!managementCurrent(current))return;
        String selected=scope.newProject();
        if(!AssistantHistoryScope.validProject(selected))return;
        // A project is chosen before the first turn. Do not copy any existing
        // conversation, attachment, reviewed source, draft or permission.
        confirmDraftChange(()->{
            if(!managementCurrent(current)||!preserveBeforeSwitch())return;
            AssistantConversation fresh=new AssistantConversation();fresh.project=selected;
            // General's original empty conversation remains transient. For a
            // named project, commit its empty scoped record before presenting
            // it as recoverable. History-off remains purely in-memory.
            if(!"General".equals(selected)&&ControlAssistantPreferences.saveHistory(this))try{
                ControlAssistantMemory.saveConversation(this,fresh);
            }catch(Exception failure){notice("The project conversation could not be saved. Kept the current conversation.");return;}
            showConversation(fresh);
        });
    }
    private boolean managementCurrent(AssistantConversation.Review review){
        if(!alive||!idle())return false;
        if(review.matches(session.conversation))return true;
        notice("The conversation changed. Open this control again.");
        return false;
    }
    private void rename(){
        if(session.conversation.privateWindows()){notice("This private discussion does not expose saved Work, sources or actions.");return;}
        if(!idle())return;
        AssistantConversation.Review review=session.conversation.review();
        input("Conversation title",review.owner().title,value->{
            if(!managementCurrent(review))return;
            if(!session.updateConversationMetadata(this,review,value,null))
                notice("The title could not be saved. The original title was kept.");
        });
    }
    private void reviewSelectedResearch(AssistantConversation owner){
        if(!idle()||session.conversation!=owner||owner.researchSelection==null)return;
        AssistantResearchSelection selection=owner.researchSelection;
        session.work.execute(()->{
            try{
                AssistantResearchSelection.Evidence evidence=selection.resolve(
                    id->ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,id),null);
                runOnUiThread(()->{
                    if(!alive||session.conversation!=owner||owner.researchSelection!=selection)return;
                    new AlertDialog.Builder(this).setTitle("Selected research captures").setMessage(evidence.preview)
                        .setPositiveButton("Close",null).show();
                });
            }catch(Exception failure){runOnUiThread(()->{
                if(alive&&session.conversation==owner&&owner.researchSelection==selection)
                    notice("One or more selected captures could not be verified.");
            });}
        });
    }
    private void bindDraftSource(AssistantConversation owner){
        AssistantResearchSelection captures=owner.researchSelection;
        String id=owner.pendingSourceId,name=owner.pendingSourceName;
        AssistantProjectSelection reviewed=owner.pendingReviewedSources,pinned=owner.pinnedReviewedSources;
        AssistantProjectSelection.WorkRef model=owner.selectedNativeModel;
        long revision=owner.revision;
        boolean documents=!id.isEmpty()||reviewed!=null||pinned!=null||model!=null;
        boolean attached=captures!=null||documents;
        String documentLabel=reviewed!=null?(name.isEmpty()?reviewed.summary():name+" + "+reviewed.summary()):name;
        if(pinned!=null)documentLabel+=(documentLabel.isEmpty()?"":" + ")+"Pinned: "+pinned.summary();
        if(model!=null&&(reviewed==null||reviewed.work.stream().noneMatch(AssistantProjectSelection.WorkRef::modelSelected)))
            documentLabel+=(documentLabel.isEmpty()?"":" + ")+"Reviewed model: "+model.name();
        String label=captures==null?documentLabel:captures.ids.size()+" browser captures"+(documents?" + "+documentLabel:"");
        selectedDocument.setVisibility(attached?View.VISIBLE:View.GONE);
        String compact=documents&&captures!=null?"Project context + "+captures.ids.size()+" browser captures":
            captures!=null?captures.ids.size()+" browser captures":documentLabel;
        selectedDocument.setText(attached?"Context · "+compact+"  ›":"");
        selectedDocument.setContentDescription(!attached?"":"Review attached context: "+label);
        String exactDocumentLabel=documentLabel;
        selectedDocument.setOnClickListener(!attached?null:v->{
            if(!alive||session.conversation!=owner||owner.revision!=revision||owner.researchSelection!=captures||owner.pendingReviewedSources!=reviewed||
                owner.pinnedReviewedSources!=pinned||owner.selectedNativeModel!=model||!owner.pendingSourceId.equals(id)||!idle())return;
            // Editing the draft since render is normal. Once a dialog opens,
            // however, its confirmation must still refer to that exact draft.
            AssistantConversation.Review review=owner.review();
            java.util.function.BooleanSupplier current=()->managementCurrent(review)&&!sourceIntake.active()&&
                owner.researchSelection==captures&&owner.pendingReviewedSources==reviewed&&owner.pinnedReviewedSources==pinned&&
                owner.selectedNativeModel==model&&owner.pendingSourceId.equals(id);
            java.util.function.Consumer<Boolean> detach=browserOnly->{
                if(!current.getAsBoolean())return;
                var priorContinuation=owner.savedReviewedContinuation;
                if(browserOnly)owner.researchSelection=null;
                else{owner.pendingSourceId="";owner.pendingSourceName="";owner.pendingReviewedSources=null;owner.pinnedReviewedSources=null;owner.selectedNativeModel=null;}
                owner.savedReviewedContinuation=null;
                session.save(this);
                if(!session.persistenceIssue.isEmpty()){
                    owner.researchSelection=captures;owner.pendingSourceId=id;owner.pendingSourceName=name;owner.pendingReviewedSources=reviewed;owner.pinnedReviewedSources=pinned;owner.selectedNativeModel=model;owner.savedReviewedContinuation=priorContinuation;
                    notice("Could not save this change. Your source and draft were kept.");return;
                }
                owner.revision++;session.clearReviewedContext(owner);
                session.status=browserOnly?"Browser captures detached. Other attached context and draft are unchanged.":
                    "Project context detached. Other attached context and draft are unchanged.";
                session.changed();
            };
            // The chip opens a context-specific review, never a detachment.
            // Separate browser capture and project context withdrawals even
            // when both are attached. Neither operation resubmits the draft.
            java.util.List<TurnAction> actions=new java.util.ArrayList<>();
            actions.add(new TurnAction(documents?"Review project context · "+exactDocumentLabel:"Choose project context",()->{
                if(current.getAsBoolean())showUnifiedObjectiveContext(owner.project);
            }));
            if(captures!=null)actions.add(new TurnAction("Review "+captures.ids.size()+" selected browser captures",()->{
                if(current.getAsBoolean())reviewSelectedResearch(owner);
            }));
            if(reviewed!=null&&reviewed.withoutNativeModel()!=null)actions.add(new TurnAction("Keep reviewed sources attached to future turns",()->{
                if(!current.getAsBoolean())return;
                new AlertDialog.Builder(this).setTitle("Keep these reviewed sources attached?")
                    .setMessage("Future turns will reacquire live evidence from the exact selected project and Work references. This does not pin a model or send a message.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Keep attached",(d,w)->{
                        if(!current.getAsBoolean())return;
                        try{owner.pinReviewedSources();session.save(this);}
                        catch(Exception invalid){owner.pinnedReviewedSources=pinned;notice("Could not pin these exact sources. Review the existing selection.");return;}
                        if(!session.persistenceIssue.isEmpty()){owner.pinnedReviewedSources=pinned;notice("Could not save the pinned source references.");return;}
                        owner.revision++;session.status="Exact reviewed sources will remain attached to this conversation.";session.changed();
                    }).show();
            }));
            if(documents)actions.add(new TurnAction("Detach project context…",()->{
                if(!current.getAsBoolean())return;
                new AlertDialog.Builder(this).setTitle("Detach project context?")
                    .setMessage("Remove the currently attached individual document, reviewed sources, pinned context and selected model from this conversation only. Browser research captures, saved sources and draft stay intact. Nothing will be sent.")
                    .setNegativeButton("Keep attached",null).setPositiveButton("Detach",(d,w)->detach.accept(false)).show();
            }));
            if(captures!=null)actions.add(new TurnAction("Detach browser captures…",()->{
                if(!current.getAsBoolean())return;
                new AlertDialog.Builder(this).setTitle("Detach browser captures?")
                    .setMessage("Remove the browser references from this conversation only. Any attached document, saved captures and draft stay intact. Nothing will be sent.")
                    .setNegativeButton("Keep attached",null).setPositiveButton("Detach",(d,w)->detach.accept(true)).show();
            }));
            String[] labels=actions.stream().map(action->action.label).toArray(String[]::new);
            new AlertDialog.Builder(this).setTitle("Attached context").setItems(labels,(d,i)->{
                if(i>=0&&i<actions.size()&&current.getAsBoolean())actions.get(i).run.run();
            }).setNegativeButton("Cancel",null).show();
        });
    }
    private void changeProject(){
        if(session.conversation.privateWindows()){notice("This private discussion does not expose saved Work, sources or actions.");return;}
        if(!idle())return;
        AssistantConversation.Review review=session.conversation.review();
        AssistantConversation owner=review.owner();
        input("Project context",owner.project,value->{
            if(!managementCurrent(review)||value.equals(owner.project))return;
            if(!value.matches("[A-Za-z0-9_. -]{1,80}")){notice("Use a project name of up to 80 letters, numbers, spaces or . _ -");return;}
            Runnable move=()->{
                if(!managementCurrent(review))return;
                if(!session.updateConversationMetadata(this,review,null,value))
                    notice("The project could not be saved. The conversation stayed in its original project.");
            };
            if(owner.pendingSourceId.isEmpty()&&owner.researchSelection==null&&owner.pendingReviewedSources==null&&owner.pinnedReviewedSources==null&&owner.selectedNativeModel==null){move.run();return;}
            new AlertDialog.Builder(this).setTitle("Move conversation to "+value+"?")
                .setMessage("Attachments, pinned sources and the reviewed model selected for this conversation will be cleared. Imported files and past source references stay in their original project.")
                .setNegativeButton("Stay here",null).setPositiveButton("Move",(d,w)->move.run()).show();
        });
    }
    private interface Value{void accept(String value);}
    private void input(String title,String current,Value accept){
        EditText field=new EditText(this);field.setText(current);field.setSelectAllOnFocus(true);field.setMaxLines(6);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setView(field).setNegativeButton("Cancel",null).setPositiveButton("Save",null).create();
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(w->{String value=field.getText().toString().trim();if(value.isEmpty()){field.setError("Enter a value");return;}accept.accept(value);dialog.dismiss();}));dialog.show();
    }
    private boolean readyForConversationTurn(){
        if(!idle())return false;
        if(chatStartup.ready())return true;
        notice("Native Chat is not ready. Retry native Chat before sending or revising a response.");
        return false;
    }
    private void edit(int index){
        if(!readyForConversationTurn())return;
        AssistantConversation original=session.conversation;
        AssistantConversation.Message selected=original.messages.get(index);
        input("Edit message",selected.text,value->confirmDraftChange(()->{
            if(session.conversation!=original||index>=original.messages.size()||original.messages.get(index)!=selected||
                !readyForConversationTurn()||!preserveBeforeSwitch())return;
            try{
                AssistantConversation revised=original.fork();revised.editFrom(index,value);
                revised.replaceDraft(value);showConversation(revised);submit();
            }catch(RuntimeException invalid){notice("This message could not be edited. The original conversation was retained.");}
        }));
    }
    private void retry(){
        if(!readyForConversationTurn())return;
        AssistantConversation original=session.conversation;
        if(!original.messages.isEmpty()&&original.messages.get(original.messages.size()-1).visual){chooseImage();return;}
        confirmDraftChange(()->{
            if(session.conversation!=original||!readyForConversationTurn()||!preserveBeforeSwitch())return;
            try{
                AssistantConversation revised=original.fork();String prompt=revised.retry();
                revised.replaceDraft(prompt);showConversation(revised);submit();
            }catch(RuntimeException failure){notice("This conversation has no response to regenerate.");}
        });
    }
    private void history(){
        if(session.conversation.privateWindows()){if(idle())session.closePrivateWindowsView(session.conversation);return;}
        historyPage("",null,java.util.List.of(),AssistantHistoryScope.initial(session.conversation.project));
    }
    private void historyPage(String query,ControlAssistantMemory.HistoryCursor after,
                             java.util.List<ControlAssistantMemory.HistoryCursor> previous,AssistantHistoryScope scope){
        if(!idle())return;
        AssistantConversation original=session.conversation;
        boolean dark=(getResources().getConfiguration().uiMode&Configuration.UI_MODE_NIGHT_MASK)==Configuration.UI_MODE_NIGHT_YES;
        android.app.Dialog drawer=new android.app.Dialog(this,dark?android.R.style.Theme_Material_NoActionBar:android.R.style.Theme_Material_Light_NoActionBar);
        LinearLayout shell=DesignSystem.vertical(this);shell.setBackgroundColor(bg);shell.setPadding(dp(14),dp(10),dp(14),dp(12));
        shell.setOnApplyWindowInsetsListener((view,insets)->{
            if(android.os.Build.VERSION.SDK_INT>=30){
                android.graphics.Insets bars=insets.getInsets(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout());
                android.graphics.Insets keyboard=insets.getInsets(WindowInsets.Type.ime());
                shell.setPadding(dp(14)+bars.left,dp(10)+bars.top,dp(14)+bars.right,dp(12)+Math.max(bars.bottom,keyboard.bottom));
            }return insets;
        });
        LinearLayout top=DesignSystem.horizontal(this);TextView heading=label("Conversations",23,text,true);
        top.addView(heading,new LinearLayout.LayoutParams(0,-2,1));top.addView(control("Close",drawer::dismiss));shell.addView(top);
        AssistantConversation.Review viewOwner=original.review();
        java.util.LinkedHashSet<String> visibleProjects=new java.util.LinkedHashSet<>();
        TextView projectScope=control("Project: "+scope.label()+"  ▾",()->{
            if(!managementCurrent(viewOwner)||!drawer.isShowing())return;
            java.util.LinkedHashSet<String> options=new java.util.LinkedHashSet<>();
            if(AssistantHistoryScope.validProject(original.project))options.add(original.project);
            if(scope.exact())options.add(scope.project());options.addAll(visibleProjects);
            java.util.ArrayList<String> projects=new java.util.ArrayList<>(options);
            java.util.ArrayList<String> labels=new java.util.ArrayList<>();labels.add("All saved projects");for(String name:projects)labels.add("Project · "+name);labels.add("Another project…");
            java.util.function.Consumer<AssistantHistoryScope> open=nextScope->{
                if(!managementCurrent(viewOwner)||!drawer.isShowing())return;
                drawer.dismiss();historyPage(query,null,java.util.List.of(),nextScope);
            };
            new AlertDialog.Builder(this).setTitle("Conversation project").setItems(labels.toArray(String[]::new),(d,index)->{
                if(!managementCurrent(viewOwner)||!drawer.isShowing())return;
                if(index==0)open.accept(AssistantHistoryScope.all());
                else if(index<=projects.size())open.accept(AssistantHistoryScope.exact(projects.get(index-1)));
                else input("Exact project name",scope.exact()?scope.project():original.project,value->{
                    if(!AssistantHistoryScope.validProject(value)){notice("Use a project name of up to 80 letters, numbers, spaces or . _ -");return;}
                    open.accept(AssistantHistoryScope.exact(value));
                });
            }).setNegativeButton("Cancel",null).show();
        });
        projectScope.setSingleLine(true);projectScope.setEllipsize(android.text.TextUtils.TruncateAt.END);shell.addView(projectScope);
        TextView create=control(scope.exact()?"+ New conversation in "+scope.project():"+ New conversation in General",()->{
            if(!managementCurrent(viewOwner))return;drawer.dismiss();newConversation(scope,viewOwner);
        });create.setTextColor(accent);create.setMaxLines(2);create.setEllipsize(android.text.TextUtils.TruncateAt.END);shell.addView(create);
        LinearLayout searchRow=DesignSystem.horizontal(this);
        EditText search=new EditText(this);search.setSingleLine(true);search.setTextSize(14);search.setTextColor(text);search.setHintTextColor(muted);search.setHint("Search titles and projects");
        search.setFilters(new android.text.InputFilter[]{new android.text.InputFilter.LengthFilter(256)});
        search.setText(query);search.setImeOptions(android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH);
        search.setPadding(dp(12),dp(10),dp(12),dp(10));search.setBackground(DesignSystem.shape(this,panel,edge,14));
        searchRow.addView(search,new LinearLayout.LayoutParams(0,-2,1));
        Runnable submitSearch=()->{
            String term=search.getText().toString().strip();
            drawer.dismiss();historyPage(term,null,java.util.List.of(),scope);
        };
        searchRow.addView(control("Search",submitSearch));
        search.setOnEditorActionListener((view,action,event)->{
            if(action!=android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH)return false;
            submitSearch.run();return true;
        });shell.addView(searchRow);
        TextView result=label("Opening encrypted history…",12,muted,false);result.setPadding(0,dp(10),0,dp(10));shell.addView(result);
        ScrollView scroll=new ScrollView(this);LinearLayout listView=DesignSystem.vertical(this);scroll.addView(listView);
        shell.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        LinearLayout bottom=DesignSystem.horizontal(this);
        ControlAssistantMemory.HistoryCursor[] nextCursor={null};
        TextView prev=control("Previous",()->{
            if(previous.isEmpty())return;
            int last=previous.size()-1;
            drawer.dismiss();historyPage(query,previous.get(last),previous.subList(0,last),scope);
        });
        TextView next=control("Older",()->{
            if(nextCursor[0]==null)return;
            java.util.ArrayList<ControlAssistantMemory.HistoryCursor> visited=new java.util.ArrayList<>(previous);
            visited.add(after);drawer.dismiss();historyPage(query,nextCursor[0],
                java.util.Collections.unmodifiableList(visited),scope);
        });
        prev.setEnabled(!previous.isEmpty());next.setEnabled(false);bottom.addView(prev,new LinearLayout.LayoutParams(0,-2,1));bottom.addView(next,new LinearLayout.LayoutParams(0,-2,1));shell.addView(bottom);
        shell.addView(control("Manage current conversation",()->{
            drawer.dismiss();if(!alive||!idle()||session.conversation!=original)return;
            AssistantConversation.Review review=original.review();
            OwnerWorkspace options=new OwnerWorkspace(this,"Conversation settings");
            options.row("edit","Rename",session.conversation.title,()->{options.dialog.dismiss();if(managementCurrent(review))rename();});
            options.row("storage","Project",session.conversation.project,()->{options.dialog.dismiss();if(managementCurrent(review))changeProject();});
            options.row("settings","Delete conversation","Remove this chat and dependent work",()->{options.dialog.dismiss();if(managementCurrent(review))deleteConversation();});options.show();
        }));
        drawer.setContentView(shell);shell.setFocusableInTouchMode(true);shell.requestFocus();drawer.show();
        if(drawer.getWindow()!=null){android.view.Window window=drawer.getWindow();window.setGravity(Gravity.START|Gravity.TOP);
            window.setLayout(Math.min(getResources().getDisplayMetrics().widthPixels-dp(30),dp(460)),-1);
            window.setStatusBarColor(bg);window.setNavigationBarColor(bg);window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND);window.setDimAmount(.28f);
            window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
        }
        shell.requestApplyInsets();
        java.util.concurrent.Future<?> historyLoad=session.work.submit(()->{
            try{
                ControlAssistantMemory.HistoryPage matches=ControlAssistantMemory.searchHistory(this,query,after,scope);
                runOnUiThread(()->{
                    if(!alive||session.busy()||session.conversation!=original||!drawer.isShowing())return;
                    JSONArray list=matches.rows();
                    nextCursor[0]=matches.nextCursor();next.setEnabled(nextCursor[0]!=null);
                    java.text.DateFormat dates=android.text.format.DateFormat.getMediumDateFormat(this);
                    for(int i=0;i<list.length();i++){
                        JSONObject item=list.optJSONObject(i);if(item==null)continue;
                        String id=item.optString("id"),name=item.optString("title"),category=item.optString("project");
                        if(!scope.includes(category))continue;
                        if(AssistantHistoryScope.validProject(category))visibleProjects.add(category);
                        long updated=item.optLong("updated_ms");
                        String description=category+(updated>0?" · "+dates.format(new java.util.Date(updated)):"")+
                            (item.optBoolean("has_draft")?" · Draft":"");
                        LinearLayout row=DesignSystem.vertical(this);row.setPadding(dp(12),dp(12),dp(10),dp(12));row.setMinimumHeight(dp(58));
                        DesignSystem.clickable(row,this,id.equals(original.id)?panel:bg,id.equals(original.id)?edge:0,12);
                        TextView label=label(name,15,text,true);label.setMaxLines(2);label.setEllipsize(android.text.TextUtils.TruncateAt.END);row.addView(label);
                        TextView projectLabel=label(description,12,muted,false);projectLabel.setPadding(0,dp(4),0,0);row.addView(projectLabel);
                        row.setContentDescription(name+", "+description);row.setFocusable(true);
                        row.setOnClickListener(view->{
                            drawer.dismiss();if(id.equals(original.id)||!idle())return;
                            session.work.execute(()->{
                                try{AssistantConversation selected=ControlAssistantMemory.loadConversation(this,id);
                                    if(!id.equals(selected.id)||!category.equals(selected.project)||!scope.includes(selected.project))throw new SecurityException("conversation_project_changed");
                                    runOnUiThread(()->{if(!alive||session.busy()||!viewOwner.matches(session.conversation))return;confirmDraftChange(()->{if(managementCurrent(viewOwner)&&preserveBeforeSwitch())showConversation(selected);});});
                                }catch(Exception failure){runOnUiThread(()->notice("This encrypted conversation could not be opened."));}
                            });
                        });listView.addView(row,new LinearLayout.LayoutParams(-1,-2));
                    }
                    String summary=list.length()==0?(nextCursor[0]!=null?"No matches here. Older conversations are available.":
                        after==null&&query.isEmpty()&&matches.unreadable()==0?(scope.exact()?"No saved conversations in this project. Start one above.":"No saved conversations"):"No further readable matching conversations"):
                        list.length()+(query.isEmpty()?" conversations":" matches")+(nextCursor[0]!=null?" · Older available":"");
                    if(matches.unreadable()>0)summary+=" · Unreadable: "+matches.unreadable();
                    result.setText(summary);
                });
            }catch(InterruptedException cancelled){Thread.currentThread().interrupt();}
            catch(Exception e){runOnUiThread(()->{if(alive&&drawer.isShowing())result.setText("Encrypted history could not be opened.");});}
        });
        drawer.setOnDismissListener(dialog->historyLoad.cancel(true));
    }
    private void deleteConversation(){
        if(!idle())return;
        AssistantConversation.Review review=session.conversation.review();
        new AlertDialog.Builder(this).setTitle("Delete this conversation?")
            .setMessage("This removes the chat, its unsent draft and tasks that rely on it. Memories supported only by this chat are removed too. Separately saved memories and imported project files stay.")
            .setNegativeButton("Cancel",null).setPositiveButton("Delete",(d,w)->{
                if(!managementCurrent(review))return;
                if(session.deleteReviewedConversation(this,review)){
                    cancelTextAttachment();discardPendingCamera();sourceIntake.close();stopDictation();stopAnswerSpeech();
                }
            }).show();
    }
    private void modelSettings(){
        OwnerWorkspace page=new OwnerWorkspace(this,"Assistant settings");
        AssistantConversation owner=session.conversation;String project=owner.project;
        AssistantPreferencesWorkspace common=new AssistantPreferencesWorkspace(this,session.work,
            ()->alive&&chatStartup.attached()&&session.conversation==owner&&project.equals(owner.project),this::idle,this::render,project);
        common.addPreferences(page);
        page.heading("Conversation");
        page.row("storage","Project",owner.project,()->{page.dialog.dismiss();changeProject();});
        page.row("speaker","Voice language",VoiceLanguageSettings.locale(this),()->{page.dialog.dismiss();VoiceLanguageSettings.show(this,()->notice("Voice language saved"));});
        common.addMemory(page);
        page.heading("Intelligence");
        page.row("activity","Native runtime","Check the local kernel and device qualification",()->{page.dialog.dismiss();ModelStatusWorkspace.show(this,session.work);});
        page.row("info","Language sources","Native dictionary attribution and licences",()->{page.dialog.dismiss();LanguageSourceCredits.show(this);});
        page.gap(12);
        LinearLayout advanced=DesignSystem.vertical(this);advanced.setVisibility(View.GONE);
        page.add(page.body,page.action("Advanced model configuration",()->advanced.setVisibility(advanced.getVisibility()==View.VISIBLE?View.GONE:View.VISIBLE)));
        TextView importPack=control("Import signed model files",()->{page.dialog.dismiss();chooseModelArtifact();});
        TextView gpu=control("GPU configuration",()->{page.dialog.dismiss();showAcceleration();});
        TextView vision=control("Visual model files",()->{page.dialog.dismiss();chooseVisionArtifact();});
        page.add(advanced,importPack);page.add(advanced,gpu);page.add(advanced,vision);page.add(page.body,advanced);
        page.show();
    }
    private void showAcceleration(){
        if(!idle())return;
        notice("Inspecting native inference backends");
        session.work.execute(()->{
            try{
                JSONObject state=OnDeviceLlm.status(this);
                OnDeviceModelProfile profile=OnDeviceLlm.displayProfile(this);
                JSONObject nativeReport=state.getJSONObject("native_backend_report");
                org.json.JSONArray devices=nativeReport.optJSONArray("devices");
                StringBuilder info=new StringBuilder("Current selection: "+state.optString("configured_backend")+
                    " · "+state.optInt("configured_offload_layers")+" layers\n");
                boolean available=nativeReport.optBoolean("vulkan_gpu_registered");
                if(devices!=null)for(int i=0;i<devices.length();i++){
                    JSONObject device=devices.optJSONObject(i);
                    if(device!=null&&"Vulkan".equals(device.optString("backend")))
                        info.append(device.optString("description")).append(" · ")
                            .append(device.optLong("reported_free_bytes")/(1024*1024)).append(" MiB reported free\n");
                }
                info.append(available?"Vulkan registered; model acceleration requires measured generation.":
                    "No Vulkan GPU registered by this native library.");
                info.append("\nGPU shares device memory. No reduction of the signed memory estimate.");
                runOnUiThread(()->{
                    if(!alive||!idle())return;
                    if(profile.maxVulkanLayers==0||!profile.backendDevice.isEmpty()){
                        new AlertDialog.Builder(this).setTitle("GPU acceleration").setMessage(info.toString()+
                            "\nThis signed profile does not permit a new Vulkan selection, or the backend is unavailable.")
                            .setPositiveButton("Close",null).show();return;
                    }
                    java.util.ArrayList<Integer> layers=new java.util.ArrayList<>();layers.add(0);
                    for(int n:new int[]{4,8,16,24,32,64,128,256})
                        if(available&&n<=profile.maxVulkanLayers)layers.add(n);
                    if(available&&!layers.contains(profile.maxVulkanLayers))layers.add(profile.maxVulkanLayers);
                    java.util.Collections.sort(layers);
                    String[] choices=new String[layers.size()];
                    for(int i=0;i<layers.size();i++)choices[i]=layers.get(i)==0?"CPU only":"Vulkan · "+layers.get(i)+" layers";
                    int selected=Math.max(0,layers.indexOf(state.optInt("configured_offload_layers")));
                    new AlertDialog.Builder(this).setTitle("GPU acceleration").setMessage(info.toString())
                        .setNeutralButton("Select backend",(d,w)->{
                            if(!idle())return;
                            new AlertDialog.Builder(this).setTitle("Signed model acceleration budget")
                                .setSingleChoiceItems(choices,selected,(dialog,index)->{
                                    dialog.dismiss();applyAcceleration(layers.get(index));
                                }).setNegativeButton("Cancel",null).show();
                        }).setPositiveButton("Close",null).show();
                });
            }catch(Exception|LinkageError failure){runOnUiThread(()->notice("Native acceleration information unavailable."));}
        });
    }
    private void applyAcceleration(int layers){
        if(!idle())return;
        new AlertDialog.Builder(this).setTitle(layers==0?"Switch to CPU":"Run Vulkan compute probe")
            .setMessage(layers==0?"Unload the current model and reload on CPU for the next answer.":
                "Execute a small real Vulkan matrix calculation and verify the readback before selecting "+layers+
                " layers. Model performance will still require real generation. The current model will be reloaded.")
            .setNegativeButton("Cancel",null).setPositiveButton("Apply",(d,w)->{
                if(!idle())return;
                notice("Checking native backend");
                session.work.execute(()->{
                    try{
                        JSONObject report=OnDeviceLlm.configureVulkan(this,layers);
                        runOnUiThread(()->{
                            if(!alive)return;
                            String detail=report.optBoolean("selection_saved")?
                                (layers==0?"CPU selected.":"Vulkan compute probe passed on "+report.optString("device")+
                                    ". "+layers+" layers selected; actual model speed not yet verified."):
                                "Vulkan not selected: "+report.optString("reason","probe failed");
                            notice(detail);
                            render();
                        });
                    }catch(Exception|LinkageError failure){
                        runOnUiThread(()->notice("Acceleration was not changed: "+failure.getMessage()));
                    }
                });
            }).show();
    }
    private void chooseModelArtifact(){
        if(!idle())return;
        try{
            java.util.List<OnDeviceModelProfile> tiers=OnDeviceModelProfile.readProfiles(this);
            java.util.ArrayList<String> options=new java.util.ArrayList<>();
            java.util.ArrayList<Integer> codes=new java.util.ArrayList<>();
            for(int i=0;i<tiers.size();i++){
                OnDeviceModelProfile tier=tiers.get(i);
                if(!tier.externalModelPack)continue;
                options.add(tier.precision+" · "+tier.file);codes.add(i==0?215:230+i);
            }
            OnDeviceModelProfile primary=tiers.get(0);
            if(tiers.stream().anyMatch(t->t.externalModelPack)&&!primary.adapterFile.isEmpty()){
                options.add("Shared adapter · "+primary.adapterFile);
                int adapterTier=0;
                for(int i=0;i<tiers.size();i++)if(tiers.get(i).externalModelPack){adapterTier=i;break;}
                codes.add(adapterTier==0?216:240+adapterTier);
            }
            if(options.isEmpty()){notice("This signed release uses bundled models; no separate model import is required.");return;}
            new AlertDialog.Builder(this).setTitle("Install signed model pack")
                .setItems(options.toArray(new String[0]),(dialog,index)->{
                    if(!idle())return;
                    Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE);
                    picker.putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true);
                    try{startActivityForResult(picker,codes.get(index));}
                    catch(Exception unavailable){notice("Model document picker unavailable.");}
                }).setNegativeButton("Cancel",null).show();
        }catch(Exception invalid){notice("Signed model profile unavailable.");}
    }
    private void closeDictationRecognizer(boolean cancelEngine){
        android.speech.SpeechRecognizer current=dictation;dictation=null;
        if(current!=null){
            try{if(cancelEngine)current.cancel();}catch(RuntimeException ignored){}
            try{current.destroy();}catch(RuntimeException ignored){}
        }
    }
    private void clearDictationDeadline(){
        if(dictationDeadline!=null)audioUi.removeCallbacks(dictationDeadline);
        dictationDeadline=null;dictationFinalBy=0L;
    }
    private void refreshDictationControls(){
        AssistantDictation.Attempt active=dictationAttempt.active();
        if(dictationControls==null)return;
        dictationControls.setVisibility(active!=null&&!active.system()?View.VISIBLE:View.GONE);
        finishDictationAction.setEnabled(!dictationAttempt.finishing());
        finishDictationAction.setText(dictationAttempt.finishing()?"Finalizing speech…":"Finish dictation");
        finishDictationAction.setContentDescription(dictationAttempt.finishing()?"Finalizing speech":"Finish dictation and use recognized text");
        refreshSendAction();
    }
    private void stopDictation(){
        dictationAttempt.cancel();clearDictationDeadline();closeDictationRecognizer(true);refreshDictationControls();
    }
    private void deferDictationDeadline(AssistantDictation.Attempt capture,long delay){
        clearDictationDeadline();dictationFinalBy=android.os.SystemClock.elapsedRealtime()+delay;
        dictationDeadline=()->{
            if(!alive||!dictationAttempt.current(capture))return;
            stopDictation();notice("Dictation timed out. Draft unchanged.");
        };
        audioUi.postDelayed(dictationDeadline,delay);
    }
    private void finishDictation(){
        android.speech.SpeechRecognizer current=dictation;
        AssistantDictation.Attempt capture=dictationAttempt.active();
        if(current==null||!dictationAttempt.requestFinal(capture))return;
        refreshDictationControls();deferDictationDeadline(capture,15_000L);notice("Finalizing on-device speech…");
        try{current.stopListening();}
        catch(RuntimeException failure){stopDictation();notice("Android could not finish dictation. Draft unchanged.");}
    }
    private void voice(){
        if(!idle())return;
        if(dictation!=null){finishDictation();return;}
        if(dictationPermissionPending||dictationAttempt.active()!=null){notice("Finish the current speech request.");return;}
        if(VoiceDialogueService.active!=null){notice("Stop the active voice session before dictating.");return;}
        if(checkSelfPermission(android.Manifest.permission.RECORD_AUDIO)!=android.content.pm.PackageManager.PERMISSION_GRANTED){
            dictationPermissionPending=true;
            requestPermissions(new String[]{android.Manifest.permission.RECORD_AUDIO},219);
            return;
        }
        beginDictation();
    }
    @Override public void onRequestPermissionsResult(int request,String[] permissions,int[] results){
        super.onRequestPermissionsResult(request,permissions,results);
        if(request==220){
            boolean granted=results.length>0&&results[0]==android.content.pm.PackageManager.PERMISSION_GRANTED;
            if(elysiumCameraRequest!=null){if(granted&&alive&&!isFinishing())offerElysiumCamera();else cancelElysiumCamera(true);return;}
            if(alive&&!isFinishing())notice(granted?"Camera permission granted. Tap Take a photo again to open the camera.":"Camera permission denied. No photo was taken.");
            return;
        }
        if(request!=219)return;
        dictationPermissionPending=false;
        if(!alive||isFinishing())return;
        if(results.length>0&&results[0]==android.content.pm.PackageManager.PERMISSION_GRANTED)
            notice("Microphone permission granted. Tap Voice again to start dictation.");
        else notice("Microphone permission denied. Dictation has not started.");
    }
    private void insertFinalDictation(AssistantDictation.Attempt capture,java.util.ArrayList<String> words){
        AssistantConversation current=session.conversation;
        boolean allowed=alive&&!session.busy()&&composerOwner==current&&VoiceDialogueService.active==null&&
            android.os.SystemClock.elapsedRealtime()<=dictationFinalBy&&
            checkSelfPermission(android.Manifest.permission.RECORD_AUDIO)==android.content.pm.PackageManager.PERMISSION_GRANTED&&
            (!capture.system()||VoiceDialogueService.systemSpeechAllowed(this));
        AssistantDictation.Outcome outcome=dictationAttempt.takeFinal(capture,current,current.revision,current.draftVersion(),
            VoiceLanguageSettings.locale(this),allowed);
        if(outcome==AssistantDictation.Outcome.STALE)return;
        clearDictationDeadline();closeDictationRecognizer(false);refreshDictationControls();
        if(outcome==AssistantDictation.Outcome.DISCARD){notice("Dictation discarded: the draft, language or authorization changed.");return;}
        String raw=words==null||words.isEmpty()?null:words.get(0);
        if(raw==null||raw.isBlank()){notice("No speech was recognized. Draft unchanged.");return;}
        String separator=composer.length()!=0&&!Character.isWhitespace(composer.getText().charAt(composer.length()-1))?" ":"";
        if((long)composer.length()+separator.length()+raw.length()>AssistantConversation.MAX_DRAFT_CHARS){
            notice("The complete dictation does not fit in this draft. Draft unchanged.");return;
        }
        composer.append(separator+raw);notice("Dictation added to this draft. Nothing sent.");
    }
    private void beginDictation(){
        if(!idle()||VoiceDialogueService.active!=null||dictationAttempt.active()!=null)return;
        stopAnswerSpeech();
        final AssistantConversation owner=session.conversation;
        final long revision=owner.revision,draftVersion=owner.draftVersion();
        final String language=VoiceLanguageSettings.locale(this);
        try{
            Intent intent=new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH);
            intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL,RecognizerIntent.LANGUAGE_MODEL_FREE_FORM);
            intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE,language);
            intent.putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE,true);
            if(android.os.Build.VERSION.SDK_INT>=31&&android.speech.SpeechRecognizer.isOnDeviceRecognitionAvailable(this)){
                final AssistantDictation.Attempt capture=dictationAttempt.open(owner,revision,draftVersion,language,false);
                android.speech.SpeechRecognizer recognizer=android.speech.SpeechRecognizer.createOnDeviceSpeechRecognizer(this);
                dictation=recognizer;
                recognizer.setRecognitionListener(new android.speech.RecognitionListener(){
                    private boolean current(){return alive&&dictation==recognizer&&dictationAttempt.current(capture);}
                    public void onReadyForSpeech(Bundle p){if(current()&&!dictationAttempt.finishing())notice("Listening on device. Finish to use the recognized text.");}
                    public void onBeginningOfSpeech(){}
                    public void onRmsChanged(float v){}
                    public void onBufferReceived(byte[] b){}
                    public void onEndOfSpeech(){
                        if(current()&&dictationAttempt.requestFinal(capture)){
                            refreshDictationControls();deferDictationDeadline(capture,15_000L);notice("Finalizing on-device speech…");
                        }
                    }
                    public void onError(int code){
                        if(current()){stopDictation();notice("On-device dictation failed ("+code+"). Draft unchanged; no network fallback was used.");}
                    }
                    public void onResults(Bundle b){
                        if(current())insertFinalDictation(capture,b==null?null:
                            b.getStringArrayList(android.speech.SpeechRecognizer.RESULTS_RECOGNITION));
                    }
                    public void onPartialResults(Bundle b){}
                    public void onEvent(int type,Bundle b){}
                });
                refreshDictationControls();deferDictationDeadline(capture,60_000L);
                notice("Starting on-device recognition…");
                recognizer.startListening(intent);
                return;
            }
            if(!VoiceDialogueService.systemSpeechAllowed(this)){
                notice("On-device recognition unavailable. Install an offline speech pack or explicitly allow Android system speech in Speech privacy.");return;
            }
            new AlertDialog.Builder(this).setTitle("Android system speech")
                .setMessage("The system speech service may use the network. Continue with this dictation? Text is added only to the current draft.")
                .setNegativeButton("Cancel",null).setPositiveButton("Continue",(d,w)->{
                    if(!alive||!idle()||owner!=session.conversation||owner.revision!=revision||owner.draftVersion()!=draftVersion||
                       !language.equals(VoiceLanguageSettings.locale(this))||!VoiceDialogueService.systemSpeechAllowed(this)||
                       VoiceDialogueService.active!=null||dictationAttempt.active()!=null)return;
                    try{
                        AssistantDictation.Attempt capture=dictationAttempt.open(owner,revision,draftVersion,language,true);
                        deferDictationDeadline(capture,120_000L);
                        startActivityForResult(intent,capture.requestCode);
                    }catch(RuntimeException unavailable){stopDictation();notice("System speech is unavailable.");}
                }).show();
        }catch(RuntimeException unavailable){
            stopDictation();notice("Speech recognition could not start. No automatic network fallback was used.");
        }
    }
    private View answerAudioControl(AssistantConversation owner,AssistantConversation.Message message){
        TextView button=control("Read aloud",()->{});
        button.setOnClickListener(view->readAnswer(owner,message,button));
        if(answerSpeech.isFor(owner,message)){answerSpeechButton=button;answerAudioLabel(button,true);}
        else answerAudioLabel(button,false);
        return button;
    }
    private void answerAudioLabel(TextView button,boolean active){
        if(button==null)return;
        button.setText(active?"Stop reading":"Read aloud");
        button.setContentDescription(active?"Stop reading this answer aloud":"Read this answer aloud");
    }
    private void releaseAnswerSpeechUi(){
        if(answerSpeechTimeout!=null){audioUi.removeCallbacks(answerSpeechTimeout);answerSpeechTimeout=null;}
        if(nativeReadbackSourceCheck!=null){audioUi.removeCallbacks(nativeReadbackSourceCheck);nativeReadbackSourceCheck=null;}
        answerAudioLabel(answerSpeechButton,false);answerSpeechButton=null;
    }
    private void stopAnswerSpeech(){
        boolean active=answerSpeech.active();
        answerSpeech.stop();releaseAnswerSpeechUi();
        AlertDialog consent=nativeReadbackConsent;nativeReadbackConsent=null;
        if(consent!=null)consent.dismiss();
        Runnable resident=unlinkLandingReadback;unlinkLandingReadback=null;
        if(resident!=null)try{resident.run();}catch(RuntimeException|LinkageError unavailable){}
        Runnable unlink=unlinkReadbackClip;unlinkReadbackClip=null;
        // The lifetime of the optional view cannot prevent real audio teardown.
        if(unlink!=null)try{unlink.run();}catch(RuntimeException|LinkageError unavailable){}
        NativeVoiceRuntime retired=nativeReadback;nativeReadback=null;
        if(retired!=null)retired.close();
        if(active&&speech!=null){try{speech.stop();}catch(RuntimeException ignored){}}
    }
    private void answerSpeechEnded(String token,VoiceTransportPolicy.Playback.Event event){
        VoiceTransportPolicy.Playback.End result=answerSpeech.finish(token,event);
        if(result==VoiceTransportPolicy.Playback.End.STALE)return;
        releaseAnswerSpeechUi();
        if(!alive)return;
        switch(result){
            case COMPLETED: notice("Finished reading the answer.");break;
            case STOPPED: notice("Android stopped reading the answer.");break;
            default: notice("Answer playback could not be verified.");break;
        }
    }
    /** Explicit synthesis-only native speech. A current reviewed canonical
     * source can be selected for this answer; no microphone/system TTS,
     * character speaker qualification, network or recognition admission. */
    private void requestNativeReadback(AssistantConversation owner,AssistantConversation.Message message,TextView button){
        if(!message.readableResponse()){
            notice("A settled readable response is required.");return;
        }
        if(dictationAttempt.active()!=null||dictationPermissionPending||VoiceDialogueService.active!=null){
            notice("Stop the current voice or dictation session first.");return;
        }
        final String tag=VoiceLanguageSettings.locale(this);
        final String language;
        try{language=VoiceReplyPolicy.language(tag);}catch(IllegalArgumentException invalid){notice("Invalid speech language.");return;}
        if(!java.util.Set.of("en","fr","de","ja").contains(language)){notice("Experimental native speech currently admits English, French, German and Japanese kana.");return;}
        final long revision=owner.revision;
        final String originalProject=owner.project,originalConversation=owner.id;
        final String original=message.text;
        // Never speak structured action payloads or code. Keep the actual
        // human-readable text, without inventing a summary or changing content.
        final String content=NativeReadbackText.prose(original);
        if(!VoiceReplyPolicy.hasSpeechText(content)){notice("No speakable prose in this answer.");return;}
        if(content.getBytes(StandardCharsets.UTF_8).length>16384){notice("This answer exceeds the experimental native speech turn extent. Nothing was truncated.");return;}
        stopAnswerSpeech();
        Object clip=ElysiumOverlayService.selectedReadbackClip();
        ElysiumVoiceCandidate selectedSource=NativeConversationVoiceSource.current(owner);
        ElysiumRoomPanel.Resident visibleResident=landingCharacter.roomResident();
        ElysiumCharacter.Selected localResident=visibleResident==null?null:visibleResident.selected();
        boolean sourceWithdrawn=NativeConversationVoiceSource.requiresReview(owner);
        ControlCognitionRuntime.ReadingPin readingPin="ja".equals(language)?ControlCognitionRuntime.selectedReadingPin(this):null;
        android.widget.CheckBox readingChoice=readingPin==null?null:new android.widget.CheckBox(this);
        if(readingChoice!=null){
            readingChoice.setText("Use selected source-bound lexeme readings (unaccepted)");
            readingChoice.setChecked(false);
        }
        android.widget.CheckBox sourceChoice=selectedSource==null?null:new android.widget.CheckBox(this);
        if(sourceChoice!=null){sourceChoice.setText("Use reviewed source: "+selectedSource.label());sourceChoice.setChecked(true);}
        var builder=new AlertDialog.Builder(this).setTitle("Experimental native readback")
            .setMessage((sourceChoice!=null?"Read using the exact current reviewed source, or uncheck it to explicitly use generic synthesis. ":sourceWithdrawn?"The earlier selected source was withdrawn. Reading now explicitly uses generic synthesis only. ":"Use the local generic synthesizer for this answer? ")+"Character voice fidelity and intelligibility are not independently qualified. Unfamiliar words may sound wrong. Code and structured action payloads are omitted. No microphone or system speech service is used."+
                ("ja".equals(language)?" Japanese uses explicit kana pronunciation; unacquired kanji readings are refused, not guessed.":
                    "de".equals(language)?" German uses unqualified spelling-to-sound approximation.":"")+
                (clip==null?"":" Read with clip also plays the selected authored motion once against delivered speech frames. It does not infer lip movements."))
            .setNegativeButton("Cancel",null);
        if(readingChoice!=null||sourceChoice!=null){
            LinearLayout options=DesignSystem.vertical(this);
            if(sourceChoice!=null)options.addView(sourceChoice);if(readingChoice!=null)options.addView(readingChoice);builder.setView(options);
        }
        java.util.function.BiConsumer<android.content.DialogInterface,Object> approved=(dialog,chosen)->{
            if(nativeReadbackConsent!=dialog)return;
            nativeReadbackConsent=null;
            if(!alive||session.conversation!=owner||owner.revision!=revision||!originalProject.equals(owner.project)||!originalConversation.equals(owner.id)||!owner.messages.contains(message)
                ||!original.equals(message.text)||!message.readableResponse()||!tag.equals(VoiceLanguageSettings.locale(this))
                ||dictationAttempt.active()!=null||dictationPermissionPending||VoiceDialogueService.active!=null)return;
            if(chosen!=null&&ElysiumOverlayService.selectedReadbackClip()!=chosen){
                notice("Selected clip changed or became unavailable. Nothing was played.");return;
            }
            ElysiumVoiceCandidate approvedSource=sourceChoice!=null&&sourceChoice.isChecked()?selectedSource:null;
            if(approvedSource!=null&&(!NativeConversationVoiceSource.matchesSelection(owner,approvedSource)||
                !chatReadbackCharacterCurrent(localResident,approvedSource))){
                notice("Selected voice source changed or was withdrawn. Nothing was played.");return;
            }
            beginNativeReadback(owner,message,button,revision,content,language,chosen,
                readingChoice!=null&&readingChoice.isChecked()?readingPin:null,approvedSource,localResident);
        };
        builder.setPositiveButton("Read aloud",(d,w)->approved.accept(d,null));
        if(clip!=null)builder.setNeutralButton("Read with clip",(d,w)->approved.accept(d,clip));
        AlertDialog prompt=builder.create();
        nativeReadbackConsent=prompt;
        prompt.setOnDismissListener(d->{if(nativeReadbackConsent==prompt)nativeReadbackConsent=null;});
        prompt.show();
    }
    private boolean chatReadbackCharacterCurrent(ElysiumCharacter.Selected selected,ElysiumVoiceCandidate source){
        if(selected==null||source.characterScope()==null)return true;
        ElysiumRoomPanel.Resident current=landingCharacter.roomResident();
        return current!=null&&current.selected().equals(selected)&&NativeVoiceTurnPanel.characterPresentationMatches(current.selected(),source.characterScope());
    }
    private void beginNativeReadback(AssistantConversation owner,AssistantConversation.Message message,TextView button,
            long revision,String content,String language,Object clip,ControlCognitionRuntime.ReadingPin readingPin,ElysiumVoiceCandidate approvedSource,ElysiumCharacter.Selected localResident){
        String token=answerSpeech.begin(owner,message,revision);
        String originalProject=owner.project,originalConversation=owner.id;
        try{
            if(approvedSource!=null&&(!NativeConversationVoiceSource.matchesSelection(owner,approvedSource)||!chatReadbackCharacterCurrent(localResident,approvedSource)))throw new SecurityException("selected source withdrawn or Character mismatch");
            NativeVoiceRuntime created=NativeVoiceControl.readback(this,readingPin,approvedSource,new NativeVoiceRuntime.Listener(){
                @Override public void recognized(long epoch,NativeVoiceRuntime.Recognition result){/* No input path. */}
                @Override public void changed(NativeVoiceRuntime.Status status){
                    if(!alive||!answerSpeech.current(token)||!answerSpeech.belongsTo(session.conversation,session.conversation.revision))return;
                    switch(status.state()){
                        case SPEAKING -> {if(answerSpeech.started(token))notice("Experimental native PCM presentation started.");}
                        case FAILED,INTERRUPTED,STOPPED -> {
                            if(status.epoch()==0)return;
                            boolean completed=status.state()==NativeVoiceRuntime.State.STOPPED&&"completed".equals(status.reason());
                            boolean failed=status.state()==NativeVoiceRuntime.State.FAILED;
                            stopAnswerSpeech();
                            notice(completed?"Device-reported playback drained. Speech fidelity remains unqualified.":
                                failed?"Native readback failed: "+status.reason():"Native readback stopped.");
                        }
                        default -> {}
                    }
                }
            });
            nativeReadback=created;
            created.selectVoice(approvedSource==null?"asterion.experimental.formant":approvedSource.voice(),true);
            long turn=created.speak(content,language);
            if(landingPresence!=null&&!owner.privateWindows())unlinkLandingReadback=landingPresence.bindSpeechPresentation(()->created.presentation(turn));
            if(clip!=null){
                unlinkReadbackClip=ElysiumOverlayService.linkReadback(clip,created,turn);
                if(unlinkReadbackClip==null){stopAnswerSpeech();notice("The selected clip could not start. Readback stopped.");return;}
            }
            answerSpeechButton=button;answerAudioLabel(button,true);
            if(approvedSource!=null){
                // Even if PCM were already buffered, withdrawal of the exact
                // source or presentation stops this readback rather than
                // leaving a generic or obsolete Character speaking.
                nativeReadbackSourceCheck=new Runnable(){public void run(){
                    if(!answerSpeech.current(token))return;
                    if(!alive||session.conversation!=owner||owner.revision!=revision||!originalProject.equals(owner.project)||!originalConversation.equals(owner.id)||
                        !NativeConversationVoiceSource.matchesSelection(owner,approvedSource)||!chatReadbackCharacterCurrent(localResident,approvedSource)){stopAnswerSpeech();notice("Reviewed voice source changed. Readback stopped.");return;}
                    if(!audioUi.postDelayed(this,500)){stopAnswerSpeech();notice("Readback source monitoring unavailable.");}
                }};
                if(!audioUi.post(nativeReadbackSourceCheck)){stopAnswerSpeech();notice("Readback source monitoring unavailable.");return;}
            }
            answerSpeechTimeout=()->{if(answerSpeech.current(token)){stopAnswerSpeech();notice("Experimental readback timed out.");}};
            if(!audioUi.postDelayed(answerSpeechTimeout,420_000L)){stopAnswerSpeech();notice("Readback monitoring unavailable.");return;}
            notice("Generating local experimental speech.");
        }catch(RuntimeException failure){
            stopAnswerSpeech();notice("Native readback unavailable. No fallback was used.");
        }
    }
    private void readAnswer(AssistantConversation owner,AssistantConversation.Message message,TextView button){
        if(!alive||session.conversation!=owner||!owner.messages.contains(message)||!message.readableResponse())return;
        if(answerSpeech.isFor(owner,message)){stopAnswerSpeech();notice("Playback stop requested.");return;}
        if(speech==null||NativeConversationVoiceSource.current(owner)!=null||NativeConversationVoiceSource.requiresReview(owner)){requestNativeReadback(owner,message,button);return;}
        if(!speechReady){notice("Speech is not ready on this device.");return;}
        if(dictationAttempt.active()!=null||dictationPermissionPending){notice("Finish dictating before reading an answer.");return;}
        if(VoiceDialogueService.active!=null){notice("Stop the live voice session before reading this answer aloud.");return;}
        TextToSpeech engine=speech;
        long revision=owner.revision;
        String original=message.text;
        stopAnswerSpeech();
        if(answerSpeech.active()||!alive||session.conversation!=owner||owner.revision!=revision)return;
        // Own setup too: a Stop or replacement during a provider call must win
        // even before there is an utterance, button or watchdog to retire.
        String token=answerSpeech.begin(owner,message,revision);
        boolean submitted=false,watching=false;
        java.util.function.BooleanSupplier owns=()->alive&&answerSpeech.current(token)&&session.conversation==owner
                &&owner.revision==revision&&owner.messages.contains(message)&&original.equals(message.text);
        try{
            String tag=VoiceLanguageSettings.locale(this);
            java.util.Locale language=java.util.Locale.forLanguageTag(tag);
            java.util.function.BooleanSupplier ready=()->owns.getAsBoolean()
                    &&speechReady&&speech==engine&&dictationAttempt.active()==null&&!dictationPermissionPending&&VoiceDialogueService.active==null;
            if(!ready.getAsBoolean())return;
            int result=engine.setLanguage(language);
            if(!ready.getAsBoolean())return;
            if(result==TextToSpeech.LANG_MISSING_DATA||result==TextToSpeech.LANG_NOT_SUPPORTED){
                notice("Requested voice data is unavailable for "+tag+".");return;
            }
            android.speech.tts.Voice best=null;
            java.util.Set<android.speech.tts.Voice> voices=engine.getVoices();
            if(voices!=null)for(android.speech.tts.Voice candidate:voices){
                if(candidate==null||candidate.isNetworkConnectionRequired()||candidate.getLocale()==null||
                    !candidate.getLocale().toLanguageTag().equalsIgnoreCase(tag)||
                    (candidate.getFeatures()!=null&&candidate.getFeatures().contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED)))continue;
                if(best==null||candidate.getQuality()>best.getQuality())best=candidate;
            }
            if(!ready.getAsBoolean())return;
            if(best!=null){
                int appliedStatus=engine.setVoice(best);
                if(!ready.getAsBoolean())return;
                if(appliedStatus!=TextToSpeech.SUCCESS){notice("Could not apply installed voice.");return;}
            }
            // Do not retain a mutable provider object as proof of the voice
            // that will receive the text after callback installation.
            record Selection(String name,boolean network){}
            java.util.function.Supplier<Selection> selection=()->{
                android.speech.tts.Voice applied=engine.getVoice();
                if(applied==null)return null;
                String name=applied.getName();
                java.util.Locale locale=applied.getLocale();
                boolean network=applied.isNetworkConnectionRequired();
                java.util.Set<String> features=applied.getFeatures();
                if(name==null||name.isBlank()||locale==null||!VoiceTransportPolicy.voiceAllowed(tag,locale.toLanguageTag(),network,
                    features!=null&&features.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED),VoiceDialogueService.systemSpeechAllowed(this)))return null;
                return new Selection(name,network);
            };
            Selection selected=selection.get();
            if(!ready.getAsBoolean())return;
            if(selected==null){
                notice("No permitted installed voice for "+tag+". Check speech packs and privacy settings.");return;
            }
            String content="completed".equals(message.state)?original:NativeReadbackText.prose(original);
            boolean preview=content.length()>TextToSpeech.getMaxSpeechInputLength();
            if(preview)content=VoiceReplyPolicy.speech(content,false,tag);
            if(content.isBlank()){notice("No localized spoken preview is available. The full answer remains visible.");return;}
            int callbackResult=engine.setOnUtteranceProgressListener(new android.speech.tts.UtteranceProgressListener(){
                @Override public void onStart(String id){
                    if(token.equals(id))audioUi.post(()->{
                        if(alive&&answerSpeech.belongsTo(session.conversation,session.conversation.revision)&&answerSpeech.started(token))
                            notice(preview?"Reading a preview. The full answer remains in the conversation.":"Reading the answer aloud.");
                    });
                }
                @Override public void onDone(String id){postEnd(id,VoiceTransportPolicy.Playback.Event.DONE);}
                @Override public void onStop(String id,boolean interrupted){postEnd(id,VoiceTransportPolicy.Playback.Event.STOP);}
                @Override public void onError(String id){postEnd(id,VoiceTransportPolicy.Playback.Event.ERROR);}
                @Override public void onError(String id,int code){onError(id);}
                private void postEnd(String id,VoiceTransportPolicy.Playback.Event event){
                    if(token.equals(id))audioUi.post(()->answerSpeechEnded(token,event));
                }
            });
            if(!ready.getAsBoolean())return;
            if(callbackResult!=TextToSpeech.SUCCESS){notice("Speech playback could not start.");return;}
            Selection current=selection.get();
            if(!tag.equals(VoiceLanguageSettings.locale(this))||!ready.getAsBoolean())return;
            if(!selected.equals(current)){notice("The selected voice changed or is no longer available.");return;}
            submitted=true;
            int queued=engine.speak(content,TextToSpeech.QUEUE_FLUSH,null,token);
            if(!tag.equals(VoiceLanguageSettings.locale(this))||!ready.getAsBoolean())return;
            if(queued!=TextToSpeech.SUCCESS){notice("Speech playback could not start.");return;}
            answerSpeechButton=button;answerAudioLabel(button,true);
            if(!ready.getAsBoolean())return;
            answerSpeechTimeout=()->{
                if(!answerSpeech.current(token))return;
                stopAnswerSpeech();notice("Answer playback timed out. A stop was requested.");
            };
            watching=audioUi.postDelayed(answerSpeechTimeout,420_000L);
            notice(watching?"Starting answer playback.":"Speech playback could not be monitored.");
        }catch(RuntimeException failure){
            if(owns.getAsBoolean())notice("Requested speech playback unavailable.");
        }finally{
            // An obsolete provider failure must not stop a newer readback.
            if(!watching&&answerSpeech.current(token)){
                answerSpeech.stop();releaseAnswerSpeechUi();
                if(submitted)try{engine.stop();}catch(RuntimeException ignored){}
            }
        }
    }
    private void renderArtifactStatus(AssistantConversation current){
        String receipt=session.artifactExport.receiptFor(current);
        if(receipt.isEmpty()&&artifactOutcomeLost)
            receipt="An earlier export was interrupted. Check the selected file before exporting again; no retry was attempted.";
        if(!receipt.contentEquals(artifactStatus.getText()))artifactStatus.setText(receipt);
        artifactStatus.setVisibility(receipt.isEmpty()?View.GONE:View.VISIBLE);
    }
    private record SourceReview(AssistantConversation.Review conversation,AssistantConversation.Message before,
                                AssistantConversation.Message after,String project,String originalId,String revisionId){
        boolean matches(AssistantConversation owner){
            if(!conversation.matches(owner)||!project.equals(owner.project)||
                    !"user".equals(before.role)||!"assistant".equals(after.role)||!"completed".equals(after.state)||
                    !project.equals(before.sourceProject)||!project.equals(after.sourceProject)||
                    !originalId.equals(before.sourceId)||!revisionId.equals(after.sourceId))return false;
            int index=owner.messages.indexOf(after);
            return index>0&&owner.messages.get(index-1)==before;
        }
    }
    private void closeSourceReview(){
        java.util.concurrent.Future<?> pending=sourceReviewRead;sourceReviewRead=null;
        AlertDialog dialog=sourceReviewDialog;sourceReviewDialog=null;
        if(pending!=null)pending.cancel(true);
        if(dialog!=null)dialog.dismiss();
    }
    private void reviewSourceChanges(AssistantConversation owner,AssistantConversation.Message before,
                                     AssistantConversation.Message after){
        if(!alive||!idle()||session.conversation!=owner||before.sourceId.isBlank()||after.sourceId.isBlank()||
                before.sourceId.equals(after.sourceId))return;
        SourceReview review=new SourceReview(owner.review(),before,after,owner.project,before.sourceId,after.sourceId);
        if(!review.matches(owner))return;
        closeSourceReview();
        AlertDialog loading=new AlertDialog.Builder(this).setTitle("Review changes")
            .setMessage("Reading the original and saved revision…").setNegativeButton("Close",null).create();
        sourceReviewDialog=loading;
        loading.setOnDismissListener(dialog->{if(sourceReviewDialog==loading)closeSourceReview();});
        loading.show();
        android.content.Context app=getApplicationContext();
        sourceReviewRead=session.artifactExportWork.submit(()->{
            SourceDelta delta=null;
            try{
                // Read by the exact, project-scoped IDs from this saved pair.
                // Storage independently verifies the authenticated source bytes.
                String original=ControlAssistantMemory.readProjectSource(app,review.project(),review.originalId());
                String revised=ControlAssistantMemory.readProjectSource(app,review.project(),review.revisionId());
                delta=SourceDelta.compare(original,revised);
            }catch(InterruptedException stopped){Thread.currentThread().interrupt();return;}
            catch(Exception unavailable){/* No partial or cross-project preview. */}
            SourceDelta result=delta;
            runOnUiThread(()->{
                if(!alive||sourceReviewDialog!=loading||!loading.isShowing())return;
                sourceReviewDialog=null;sourceReviewRead=null;loading.dismiss();
                if(session.busy()||!review.matches(session.conversation))return;
                if(result==null){notice("I couldn’t read both saved revisions. No files were changed.");return;}
                showSourceReview(review.after().sourceName,result);
            });
        });
    }
    private void showSourceReview(String name,SourceDelta delta){
        if(delta.rowCount()==0){notice("These revisions contain the same source.");return;}
        android.widget.ListView lines=new android.widget.ListView(this);
        lines.setSaveEnabled(false);
        TextView key=label("− Original     + Saved revision",14,muted,false);
        key.setPadding(dp(14),dp(10),dp(14),dp(10));
        lines.addHeaderView(key,null,false);
        lines.setAdapter(new android.widget.BaseAdapter(){
            @Override public int getCount(){return delta.rowCount();}
            @Override public Object getItem(int index){return delta.row(index);}
            @Override public long getItemId(int index){return index;}
            @Override public boolean isEnabled(int index){return false;}
            @Override public View getView(int index,View converted,android.view.ViewGroup parent){
                TextView line=converted instanceof TextView existing?existing:label("",13,text,false);
                line.setText(delta.row(index));
                line.setTypeface(android.graphics.Typeface.MONOSPACE);
                line.setPadding(dp(10),dp(4),dp(10),dp(4));line.setSaveEnabled(false);
                // Raw file text never passes through action or Markdown rendering.
                return line;
            }
        });
        String title=name.isBlank()?"Review changes":"Changes in "+name;
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setView(lines)
            .setNegativeButton("Close",null).create();
        sourceReviewDialog=dialog;
        dialog.setOnDismissListener(d->{
            lines.setAdapter(null);
            if(sourceReviewDialog==dialog)sourceReviewDialog=null;
        });
        dialog.show();
    }

    private record ReviewAnchor(int before,int after){}
    private record ReviewHunk(int originalStart,int originalEnd,int revisedStart,int revisedEnd,int row){}
    /** Line anchors preserve order and avoid quadratic comparison. Only the
     * visible rows are formatted; source text is never added to reply history. */
    private record SourceDelta(String[] original,String[] revised,java.util.List<ReviewHunk> hunks,int rowCount){
        static SourceDelta compare(String before,String after)throws InterruptedException{
            String[] original=before.split("\\n",-1),revised=after.split("\\n",-1);
            int start=0,originalEnd=original.length,revisedEnd=revised.length;
            while(start<originalEnd&&start<revisedEnd&&original[start].equals(revised[start]))start++;
            while(originalEnd>start&&revisedEnd>start&&original[originalEnd-1].equals(revised[revisedEnd-1])){
                originalEnd--;revisedEnd--;
            }
            java.util.Map<String,Integer> oldAt=uniqueLines(original,start,originalEnd),
                newAt=uniqueLines(revised,start,revisedEnd);
            java.util.ArrayList<ReviewAnchor> candidates=new java.util.ArrayList<>();
            for(int i=start;i<originalEnd;i++){
                checkReview();
                int dest=newAt.getOrDefault(original[i],-1);
                if(dest>=0&&oldAt.get(original[i])==i)candidates.add(new ReviewAnchor(i,dest));
            }
            int[] ends=new int[candidates.size()],previous=new int[candidates.size()];
            int length=0;
            for(int i=0;i<candidates.size();i++){
                checkReview();
                int lo=0,hi=length,dest=candidates.get(i).after();
                while(lo<hi){
                    int mid=(lo+hi)>>>1;
                    if(candidates.get(ends[mid]).after()<dest)lo=mid+1;else hi=mid;
                }
                previous[i]=lo==0?-1:ends[lo-1];ends[lo]=i;
                if(lo==length)length++;
            }
            java.util.ArrayList<ReviewAnchor> anchors=new java.util.ArrayList<>();
            for(int i=length==0?-1:ends[length-1];i>=0;i=previous[i])anchors.add(candidates.get(i));
            java.util.Collections.reverse(anchors);
            anchors.add(new ReviewAnchor(originalEnd,revisedEnd));
            java.util.ArrayList<ReviewHunk> hunks=new java.util.ArrayList<>();
            int old=start,next=start,rows=0;
            for(ReviewAnchor anchor:anchors){
                checkReview();
                int oldLimit=anchor.before(),nextLimit=anchor.after();
                while(old<oldLimit&&next<nextLimit&&original[old].equals(revised[next])){old++;next++;}
                while(oldLimit>old&&nextLimit>next&&original[oldLimit-1].equals(revised[nextLimit-1])){oldLimit--;nextLimit--;}
                if(old<oldLimit||next<nextLimit){
                    hunks.add(new ReviewHunk(old,oldLimit,next,nextLimit,rows));
                    rows+=1+oldLimit-old+nextLimit-next;
                }
                old=anchor.before()+1;next=anchor.after()+1;
            }
            return new SourceDelta(original,revised,hunks,rows);
        }
        private static java.util.Map<String,Integer> uniqueLines(String[] text,int start,int end)throws InterruptedException{
            java.util.Map<String,Integer> indices=new java.util.HashMap<>();
            for(int i=start;i<end;i++){
                checkReview();
                if(indices.putIfAbsent(text[i],i)!=null)indices.put(text[i],-1);
            }
            return indices;
        }
        private static void checkReview()throws InterruptedException{
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("source_review_stopped");
        }
        String row(int index){
            int lo=0,hi=hunks.size();
            while(lo+1<hi){
                int mid=(lo+hi)>>>1;
                if(hunks.get(mid).row()<=index)lo=mid;else hi=mid;
            }
            ReviewHunk h=hunks.get(lo);int offset=index-h.row();
            if(offset==0)return extent("Original",h.originalStart(),h.originalEnd())+
                "  →  "+extent("Saved",h.revisedStart(),h.revisedEnd());
            int oldCount=h.originalEnd()-h.originalStart();
            if(offset<=oldCount){
                int line=h.originalStart()+offset-1;
                return "− "+(line+1)+"  "+original[line].replace('\r','␍');
            }
            int line=h.revisedStart()+offset-oldCount-1;
            return "+ "+(line+1)+"  "+revised[line].replace('\r','␍');
        }
        private static String extent(String label,int start,int end){
            if(start==end)return start==0?label+" start":label+" after line "+start;
            return label+" "+(start+1)+(end==start+1?"":"–"+end);
        }
    }
    private void exportProjectRevision(AssistantConversation owner,AssistantConversation.Message message){
        if(!idle()||session.conversation!=owner||!owner.project.equals(message.sourceProject))return;
        session.artifactExportWork.execute(()->{
            try{
                String content=ControlAssistantMemory.readProjectSource(getApplicationContext(),message.sourceProject,message.sourceId);
                AssistantArtifact artifact=AssistantArtifact.projectFile(message.sourceName,content);
                runOnUiThread(()->{
                    if(owner.project.equals(message.sourceProject)&&owner.messages.contains(message))exportArtifact(owner,message,artifact);
                });
            }catch(Exception unavailable){runOnUiThread(()->notice("The selected revision is no longer available."));}
        });
    }
    private void previewNativeVisualDocument(AssistantConversation owner,AssistantConversation.Message source){
        if(!alive||!idle()||session.conversation!=owner||visualDocumentPreview!=null&&visualDocumentPreview.pendingPicker())return;
        JSONObject candidate=AssistantNativePublication.currentVisualCandidate(source);if(candidate==null){notice("The exact native visual source is no longer available.");return;}
        JSONObject binding=source.nativePublication;String text=source.text,state=source.state,project=owner.project;
        java.util.function.BooleanSupplier current=()->alive&&session.conversation==owner&&owner.project.equals(project)&&owner.messages.contains(source)&&source.nativePublication==binding&&source.text.equals(text)&&source.state.equals(state);
        new AlertDialog.Builder(this).setTitle("Open the exact local native renderer?").setMessage("This runs only the fixed verified Control visual program from the selected answer, with network, external links, file and content access disabled. New local inputs and output saves will require a separate explicit selection. The result is not independently qualified.")
            .setNegativeButton("Cancel",null).setPositiveButton("Open locally",(d,w)->{if(!current.getAsBoolean())return;try{session.artifactExportWork.execute(()->{try{
                JSONObject receipt=AssistantNativeVisualDocumentPublication.verifyPreview(candidate);runOnUiThread(()->{if(!current.getAsBoolean()||!idle())return;try{if(visualDocumentPreview!=null)visualDocumentPreview.close();visualDocumentPreview=NativeVisualDocumentPreview.show(this,session.artifactExportWork,current,this::notice,null,true,candidate,receipt);}catch(Exception unavailable){notice("The verified local visual preview could not be opened.");}});
            }catch(Exception|OutOfMemoryError unavailable){runOnUiThread(()->{if(current.getAsBoolean())notice("The current compiled native renderer could not be verified. The exact visual source remains exportable; regenerate it if the renderer revision changed.");});}});}catch(java.util.concurrent.RejectedExecutionException unavailable){notice("Native visual preview unavailable.");}}).show();
    }
    private void reviewGeneratedSkill(AssistantConversation owner,AssistantConversation.Message source,AssistantNativePublication.Choice choice){
        if(!idle()||session.conversation!=owner||session.artifactExport.active()||!AssistantNativeSkillPublication.supports(source.nativePublication)||owner.project.isBlank()||owner.privateWindows())return;
        JSONObject binding=source.nativePublication;String text=source.text,state=source.state,project=owner.project;
        java.util.function.BooleanSupplier current=()->alive&&chatStartup.attached()&&session.conversation==owner&&project.equals(owner.project)&&owner.messages.contains(source)&&source.nativePublication==binding&&source.text.equals(text)&&source.state.equals(state);
        try{session.artifactExportWork.execute(()->{try{if(!current.getAsBoolean())return;AssistantArtifact exact=AssistantNativePublication.selectedArtifact(source,choice);if(exact==null||!choice.sha256().equals(exact.digest()))throw new SecurityException("Generated capsule identity changed");
            runOnUiThread(()->{if(!current.getAsBoolean()||!idle())return;try{if(generatedSkillReview!=null)generatedSkillReview.close();generatedSkillReview=new ControlArtifactLabPanel(this,session.artifactExportWork,()->{throw new IllegalStateException("No file picker is admitted for this exact generated capsule");},current,this::notice,ControlCognitionRuntime.get(this));generatedSkillReview.reviewGeneratedCapsule(project,exact,choice.sha256());}
                catch(Exception|OutOfMemoryError unavailable){if(generatedSkillReview!=null){generatedSkillReview.close();generatedSkillReview=null;}notice("The exact generated capsule could not reach the private Work review.");}});
        }catch(Exception|OutOfMemoryError unavailable){runOnUiThread(()->{if(current.getAsBoolean())notice("The exact generated native capsule could not be verified.");});}});}catch(java.util.concurrent.RejectedExecutionException unavailable){notice("Local skill review unavailable.");}
    }
    private void reviewGeneratedOffice(AssistantConversation owner,AssistantConversation.Message source,AssistantNativePublication.Choice choice){
        if(!idle()||session.conversation!=owner||session.artifactExport.active()||generatedOfficeRevision!=null&&generatedOfficeRevision.pending()||!ControlOfficeSourceProjection.ordinaryDocumentSupports(choice.mime()))return;
        JSONObject binding=source.nativePublication;String text=source.text,state=source.state,project=owner.project;
        java.util.function.BooleanSupplier current=()->alive&&session.conversation==owner&&owner.project.equals(project)&&owner.messages.contains(source)&&source.nativePublication==binding&&source.text.equals(text)&&source.state.equals(state);
        try{session.artifactExportWork.execute(()->{try{
            if(!current.getAsBoolean())return;AssistantArtifact exact=AssistantNativePublication.selectedArtifact(source,choice);
            if(exact==null||!choice.sha256().equals(exact.digest())||!choice.mime().equals(exact.mime))throw new SecurityException("Generated Office source identity changed");
            runOnUiThread(()->{if(!current.getAsBoolean()||!idle()||generatedOfficeRevision!=null&&generatedOfficeRevision.pending())return;try{
                if(generatedOfficeRevision!=null)generatedOfficeRevision.close();generatedOfficeRevision=new ControlOfficeRevisionPanel(this,session.artifactExportWork,AssistantActivity::allocateGeneratedOfficeRequest,current,this::notice,ControlCognitionRuntime.get(this));
                generatedOfficeRevision.startGenerated(exact,choice.sha256(),current);
            }catch(Exception|OutOfMemoryError unavailable){if(generatedOfficeRevision!=null){generatedOfficeRevision.close();generatedOfficeRevision=null;}notice("The exact generated Office original could not be opened for isolated revision.");}});
        }catch(Exception|OutOfMemoryError unavailable){runOnUiThread(()->{if(current.getAsBoolean())notice("The exact generated Office source could not be verified.");});}});}catch(java.util.concurrent.RejectedExecutionException unavailable){notice("Office review is unavailable.");}
    }
    private void exportNativePublication(AssistantConversation owner,AssistantConversation.Message source,AssistantNativePublication.Choice choice){
        if(!idle()||session.conversation!=owner||session.artifactExport.active())return;
        try{session.artifactExportWork.execute(()->{
            try{
                AssistantArtifact exact=AssistantNativePublication.selectedArtifact(source,choice);
                runOnUiThread(()->{
                    if(!alive||session.conversation!=owner||!owner.messages.contains(source)||!AssistantNativePublication.choices(source).contains(choice))return;
                    if(exact==null){notice("The selected editable publication draft could not be verified.");return;}
                    exportArtifact(owner,source,exact,true);
                });
            }catch(Exception|OutOfMemoryError unavailable){runOnUiThread(()->notice("The exact selected publication artifact could not be admitted."));}
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){notice("The local artifact selection is unavailable.");}
    }
    private void closeArtifactEditor(){
        AlertDialog dialog=artifactEditor;artifactEditor=null;
        if(dialog!=null)dialog.dismiss();
    }
    private void editArtifact(AssistantConversation owner,AssistantConversation.Message source,AssistantArtifact artifact){
        if(!alive||!idle()||owner!=session.conversation||session.artifactExport.active())return;
        AssistantArtifactEdit existing=activeArtifactEdit;
        if(existing!=null&&existing.sameOriginal(owner,source,artifact)){showArtifactEditor(existing);return;}
        Runnable open=()->{
            if(!alive||!idle()||owner!=session.conversation)return;
            try{activeArtifactEdit=new AssistantArtifactEdit(owner,source,artifact);showArtifactEditor(activeArtifactEdit);}
            catch(RuntimeException changed){notice("The original answer or editable file changed.");}
        };
        if(existing!=null&&existing.current(owner)&&existing.unsaved()){
            new AlertDialog.Builder(this).setTitle("Discard the other artifact draft?")
                .setMessage("Your previous edits are not saved or in the composer. Opening this different artifact would replace that editing draft.")
                .setPositiveButton("Discard and open",(d,w)->{if(activeArtifactEdit==existing)open.run();})
                .setNegativeButton("Keep draft",null).show();
        }else open.run();
    }
    private boolean currentArtifactEdit(AssistantArtifactEdit edit){
        return alive&&activeArtifactEdit==edit&&edit.current(session.conversation);
    }
    private void showArtifactEditor(AssistantArtifactEdit edit){
        if(!currentArtifactEdit(edit)||!idle())return;
        closeArtifactEditor();
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(18),dp(8),dp(18),dp(4));
        form.addView(label("Your edited copy · "+edit.original.filename,15,text,true));
        form.addView(label("The original answer is unchanged. Nothing is executed or sent. Save a separate document, or put your copy in the unsent message draft.",13,muted,false));
        EditText field=new EditText(this);field.setTextColor(text);field.setTextSize(15);field.setTypeface(android.graphics.Typeface.MONOSPACE);
        field.setText(edit.text());field.setMinLines(6);field.setMaxLines(12);
        field.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE|android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        field.setGravity(Gravity.TOP|Gravity.START);field.setSaveEnabled(false);
        field.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        field.setContentDescription("Edit a separate copy of the generated text");
        field.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence value,int start,int count,int after){}
            public void onTextChanged(CharSequence value,int start,int before,int count){if(currentArtifactEdit(edit))edit.replace(value.toString());}
            public void afterTextChanged(android.text.Editable value){}
        });
        form.addView(field);
        form.addView(control("Reset to original",()->{
            if(!currentArtifactEdit(edit))return;
            new AlertDialog.Builder(this).setTitle("Replace edited text with the original?")
                .setPositiveButton("Reset",(d,w)->{if(currentArtifactEdit(edit)){edit.reset();field.setText(edit.text());}})
                .setNegativeButton("Cancel",null).show();
        }));
        ScrollView scrolling=new ScrollView(this);scrolling.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Edit artifact copy").setView(scrolling)
            .setPositiveButton("Save copy",null).setNeutralButton("Use in draft",null).setNegativeButton("Close",null).create();
        artifactEditor=dialog;
        dialog.setOnDismissListener(d->{if(artifactEditor==dialog)artifactEditor=null;});
        dialog.setOnShowListener(v->{
            dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(w->{
                if(!currentArtifactEdit(edit)||!idle())return;
                try{
                    AssistantArtifact copy=edit.copy();
                    if(exportArtifact(edit.owner,edit.source,copy,false))dialog.dismiss();
                }catch(IllegalArgumentException invalid){field.setError("Save the entire edited copy as valid UTF-8, up to 256 KiB.");}
            });
            dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(w->{
                if(!currentArtifactEdit(edit)||!idle()||composerOwner!=edit.owner||textAttachment.pending()||dictationAttempt.active()!=null){
                    notice("Finish the current draft or speech operation before adding this copy.");return;
                }
                try{
                    AssistantArtifact copy=edit.copy();String previous=composer.getText().toString();
                    String next=edit.appendTo(previous,copy);
                    composer.setText(next);composer.setSelection(composer.length());
                    edit.markPreserved(copy);dialog.dismiss();composer.requestFocus();
                    notice("Owner-edited copy added to the draft. Nothing was sent.");
                }catch(IllegalArgumentException invalid){field.setError("The complete edited copy must be valid UTF-8, up to 256 KiB.");}
            });
            dialog.getButton(AlertDialog.BUTTON_NEGATIVE).setOnClickListener(w->{
                dialog.dismiss();
                if(currentArtifactEdit(edit)&&edit.unsaved())notice("Edits kept in this Chat session. Reopen Edit copy to continue or save.");
            });
        });
        dialog.show();
        if(dialog.getWindow()!=null)dialog.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
    }
    private void exportArtifact(AssistantConversation owner,AssistantConversation.Message source,AssistantArtifact artifact){exportArtifact(owner,source,artifact,false);}
    private boolean exportArtifact(AssistantConversation owner,AssistantConversation.Message source,AssistantArtifact artifact,boolean publication){
        if(!idle()||session.conversation!=owner)return false;
        if(session.artifactExport.active()){notice("Finish the current file selection or export first.");return false;}
        AssistantArtifactExport.Attempt attempt=null;
        try{
            attempt=session.artifactExport.open(owner,source,artifact,publication);
            Intent intent=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(artifact.mime).addCategory(Intent.CATEGORY_OPENABLE);
            if(attempt.localOffice||attempt.localVisual||attempt.localSkill)intent.putExtra(Intent.EXTRA_LOCAL_ONLY,true).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            intent.putExtra(Intent.EXTRA_TITLE,artifact.filename);
            artifactOutcomeLost=false;renderArtifactStatus(owner);
            startActivityForResult(intent,attempt.requestCode);return true;
        }catch(RuntimeException unavailable){
            if(attempt!=null){session.artifactExport.confirmOutcome(attempt,AssistantArtifactExport.Outcome.REFUSED);renderArtifactStatus(owner);}
            notice("The answer changed or no document provider is available for this file.");return false;
        }
    }
    private static boolean artifactUriPermission(android.content.Context app,android.net.Uri uri,int flags){
        try{return app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),flags)==android.content.pm.PackageManager.PERMISSION_GRANTED;}
        catch(RuntimeException denied){return false;}
    }
    private void onExportDestination(int request,int result,Intent data){
        AssistantArtifactExport.Attempt attempt=session.artifactExport.pendingPicker(request);
        if(attempt==null){
            if(result==RESULT_OK)notice("Export selection expired. Control did not write any contents for it.");
            return;
        }
        if(result!=RESULT_OK||data==null||data.getData()==null){
            session.artifactExport.confirmOutcome(attempt,AssistantArtifactExport.Outcome.CANCELLED);
            renderArtifactStatus(session.conversation);return;
        }
        final android.net.Uri destination=data.getData();
        final android.content.Context app=getApplicationContext();
        boolean valid;
        try{
            valid="content".equals(destination.getScheme())&&android.provider.DocumentsContract.isDocumentUri(app,destination)&&
                app.checkUriPermission(destination,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_WRITE_URI_PERMISSION)==
                    android.content.pm.PackageManager.PERMISSION_GRANTED;
            if(attempt.localOffice||attempt.localVisual||attempt.localSkill)valid=valid&&ControlPrivateLabSkill.portableLocalDestination(destination.getScheme(),destination.getAuthority())&&
                (data.getFlags()&(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION))==(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION)&&
                artifactUriPermission(app,destination,Intent.FLAG_GRANT_READ_URI_PERMISSION);
        }catch(RuntimeException invalid){valid=false;}
        if(!session.artifactExport.selectDestination(attempt,session.conversation,valid)){
            renderArtifactStatus(session.conversation);return;
        }
        renderArtifactStatus(session.conversation);
        AssistantSession ownerSession=session;
        final AssistantArtifactEdit edited=attempt.artifact.ownerEdited?activeArtifactEdit:null;
        final Handler main=audioUi;
        try{
            ownerSession.artifactExportWork.execute(()->{
                AssistantArtifactExport.Outcome outcome=AssistantArtifactExport.Outcome.UNVERIFIED;
                byte[] source=null;
                try{
                    // The explicit chosen destination applies only to the
                    // same current artifact/source. A revoked draft never
                    // silently writes an older candidate before I/O starts.
                    boolean privateLocal=attempt.localOffice||attempt.localVisual||attempt.localSkill;
                    if(!attempt.belongsTo(ownerSession.conversation)||!artifactUriPermission(app,destination,Intent.FLAG_GRANT_WRITE_URI_PERMISSION)||privateLocal&&!artifactUriPermission(app,destination,Intent.FLAG_GRANT_READ_URI_PERMISSION)){
                        main.post(()->{if(ownerSession.artifactExport.confirmOutcome(attempt,AssistantArtifactExport.Outcome.REFUSED))ownerSession.changed();});return;
                    }
                    source=attempt.artifact.data();android.content.ContentResolver provider=app.getContentResolver();
                    try(java.io.OutputStream out=provider.openOutputStream(destination,"wt")){
                        if(out==null)throw new java.io.IOException("no_output_stream");
                        out.write(source);out.flush();
                    }
                    boolean matches=false;
                    if(attempt.belongsTo(ownerSession.conversation)&&artifactUriPermission(app,destination,Intent.FLAG_GRANT_READ_URI_PERMISSION))try(java.io.InputStream in=provider.openInputStream(destination)){
                        if(in==null)throw new java.io.IOException("no_readback_stream");
                        byte[] readback=in.readNBytes(source.length+1);
                        try{matches=attempt.artifact.verified(readback);}
                        finally{java.util.Arrays.fill(readback,(byte)0);}
                    }
                    if(matches)outcome=AssistantArtifactExport.Outcome.VERIFIED;
                }catch(Exception unavailable){/* A provider may have written some bytes; never claim success. */}
                finally{if(source!=null)java.util.Arrays.fill(source,(byte)0);}
                AssistantArtifactExport.Outcome observed=outcome;
                main.post(()->{
                    if(ownerSession.artifactExport.confirmOutcome(attempt,observed)){
                        if(observed==AssistantArtifactExport.Outcome.VERIFIED&&edited!=null&&edited.current(ownerSession.conversation))
                            edited.markPreserved(attempt.artifact);
                        ownerSession.changed();
                        if(observed==AssistantArtifactExport.Outcome.VERIFIED&&!attempt.localSkill)
                            offerRounderDocument(attempt,destination);
                    }
                });
            });
        }catch(java.util.concurrent.RejectedExecutionException closed){
            session.artifactExport.confirmOutcome(attempt,AssistantArtifactExport.Outcome.REFUSED);
            renderArtifactStatus(session.conversation);
        }
    }
    private void offerRounderDocument(AssistantArtifactExport.Attempt attempt,android.net.Uri uri){
        if(!alive||isFinishing()||session.conversation.privateWindows()||!attempt.belongsTo(session.conversation)||
            !RounderDocumentHandoff.supported(attempt.artifact.filename,attempt.artifact.mime))return;
        if(!rounderHandoffResumed){pendingRounderDocument=new SavedRounderDocument(attempt,uri);return;}
        if(!chatStartup.attached()||session.busy())return;
        final RounderDocumentHandoff.Review review;
        try{review=RounderDocumentHandoff.inspect(this,uri,attempt.artifact.filename,attempt.artifact.mime,attempt.artifact.size(),attempt.artifact.digest());}
        catch(Exception unavailable){return;} // Export succeeded independently; no fallback viewer.
        long epoch=++rounderHandoffEpoch;
        java.util.function.BooleanSupplier current=()->alive&&rounderHandoffResumed&&epoch==rounderHandoffEpoch&&chatStartup.attached()&&
            !session.busy()&&!session.conversation.privateWindows()&&attempt.belongsTo(session.conversation);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Open saved document in Rounder?")
            .setMessage(review.filename()+" · "+review.bytes()+" verified saved bytes\nSHA-256: "+review.sha256()+
                "\n\nRounder will receive read access to this one locally saved document, not your conversation or other files. Its own reader/editor controls any further action. Control does not grant write or persistent access.")
            .setNegativeButton("Keep saved file",(d,w)->{if(epoch==rounderHandoffEpoch)rounderHandoffEpoch++;})
            .setPositiveButton("Open in approved Rounder",(d,w)->{
                if(!current.getAsBoolean())return;
                try{session.artifactExportWork.execute(()->{
                    try{RounderDocumentHandoff.verify(getApplicationContext(),review,current);
                        runOnUiThread(()->{
                            if(!current.getAsBoolean())return;
                            try{Intent view=RounderDocumentHandoff.launchIntent(this,review,current);rounderHandoffEpoch++;startActivity(view);}
                            catch(Exception changed){notice("Rounder handoff did not start. The saved document remains unchanged by Control.");}
                        });
                    }catch(Exception changed){runOnUiThread(()->{if(current.getAsBoolean())notice("Saved document or approved Rounder changed. No document was handed off.");});}
                });}catch(java.util.concurrent.RejectedExecutionException unavailable){notice("The saved document handoff could not start.");}
            }).create();
        rounderHandoffOffer=dialog;
        dialog.setOnCancelListener(d->{if(epoch==rounderHandoffEpoch)rounderHandoffEpoch++;});
        dialog.setOnDismissListener(d->{if(rounderHandoffOffer==dialog)rounderHandoffOffer=null;});
        dialog.show();if(dialog.getWindow()!=null)dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
    }
    private void chooseVisionArtifact(){
        if(!idle())return;
        try{
            OnDeviceVisionProfile profile=OnDeviceVisionProfile.read(this);
            if(!OnDeviceLlm.hasNativeVision()){notice("Native visual engine unavailable in this build.");return;}
            if(!profile.external){notice("Visual model and projector are supplied by the signed APK.");return;}
            new AlertDialog.Builder(this).setTitle("Import signed visual model files")
                .setItems(new String[]{"Visual model · "+profile.base.file,"Visual projector · "+profile.projector.file},(d,i)->{
                    if(!idle())return;
                    try{
                        Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*")
                            .addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true);
                        startActivityForResult(picker,217+i);
                    }catch(Exception unavailable){notice("Document provider unavailable.");}
                }).setNegativeButton("Cancel",null).show();
        }catch(Exception missing){notice("No signed visual model profile in this release.");}
    }
    private void chooseImage(){
        if(!idle())return;
        try{
            openSourcePicker(AssistantSourceIntake.Kind.IMAGE,new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").putExtra(Intent.EXTRA_MIME_TYPES,new String[]{"image/*","video/*","application/pdf",ControlOfficeSourceProjection.PPTX,ControlOfficeSourceProjection.DOCX,ControlOfficeSourceProjection.XLSX}).putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true)
                .addCategory(Intent.CATEGORY_OPENABLE));
        }catch(Exception unavailable){notice("Image picker unavailable.");}
    }
    private void chooseCameraImage(){
        if(elysiumCameraRequest!=null&&!elysiumCameraRequest.current()){cancelElysiumCamera(true);return;}
        if(!idle()){cancelElysiumCamera(true);return;}
        if(sourceIntake.active()){notice("Finish or close the current source selection first.");cancelElysiumCamera(true);return;}
        if(checkSelfPermission(android.Manifest.permission.CAMERA)!=android.content.pm.PackageManager.PERMISSION_GRANTED){
            requestPermissions(new String[]{android.Manifest.permission.CAMERA},220);return;
        }
        AssistantSourceIntake.Attempt attempt=null;
        try{
            attempt=sourceIntake.open(session.conversation,AssistantSourceIntake.Kind.IMAGE);
            cameraAttempt=attempt;cameraUri=ControlCameraCaptureProvider.allocate(this);
            Intent capture=new Intent(android.provider.MediaStore.ACTION_IMAGE_CAPTURE)
                .putExtra(android.provider.MediaStore.EXTRA_OUTPUT,cameraUri)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            capture.setClipData(ClipData.newRawUri("Control camera output",cameraUri));
            if(elysiumCameraRequest!=null){elysiumCameraLaunchElapsed=android.os.SystemClock.elapsedRealtime();elysiumCameraResultElapsed=-1;}
            startActivityForResult(capture,attempt.requestCode);
        }catch(Exception unavailable){
            if(attempt!=null)sourceIntake.cancel(attempt);
            discardPendingCamera();notice("The camera could not be opened. No photo was used.");
        }
    }
    private void discardPendingCamera(){
        if(cameraAttempt!=null)sourceIntake.cancel(cameraAttempt);
        android.net.Uri uri=cameraUri;cameraAttempt=null;cameraUri=null;
        ControlCameraCaptureProvider.discard(this,uri);cancelElysiumCamera(true);
    }
    private boolean cameraOwns(AssistantSourceIntake.Attempt attempt,android.net.Uri uri){
        return cameraAttempt==attempt&&cameraUri!=null&&cameraUri.equals(uri);
    }
    private boolean readyCamera(AssistantSourceIntake.Attempt attempt,android.net.Uri uri){
        return cameraOwns(attempt,uri)&&(elysiumCameraRequest==null||elysiumCameraRequest.current())&&checkSelfPermission(android.Manifest.permission.CAMERA)==
            android.content.pm.PackageManager.PERMISSION_GRANTED&&(ControlCameraCaptureProvider.ready(this,uri)||elysiumCameraRequest!=null&&ControlCameraCaptureProvider.sealedReady(this,uri));
    }
    private void acceptCameraPhoto(int code,int result){
        AssistantSourceIntake.Attempt attempt=sourceIntake.pendingPicker(code);
        android.net.Uri uri=cameraUri;
        ControlCameraCaptureProvider.revoke(this,uri);
        if(result!=RESULT_OK||attempt==null||attempt!=cameraAttempt||!sourceIntake.enterReview(attempt,session.conversation,
            alive&&!session.busy()&&readyCamera(attempt,uri))){
            discardPendingCamera();
            if(result==RESULT_OK)notice("Photo unavailable, expired, too large, or camera permission changed. Nothing was sent.");
            return;
        }
        if(elysiumCameraRequest!=null)elysiumCameraResultElapsed=android.os.SystemClock.elapsedRealtime();
        reviewImageSource(attempt,uri);
    }
    private void openSourcePicker(AssistantSourceIntake.Kind kind,Intent picker){
        if(sourceIntake.active()){notice("Finish or close the current source selection first.");return;}
        AssistantSourceIntake.Attempt attempt=null;
        try{
            attempt=sourceIntake.open(session.conversation,kind);
            startActivityForResult(picker,attempt.requestCode);
        }catch(RuntimeException unavailable){
            if(attempt!=null)sourceIntake.cancel(attempt);
            notice("No document provider available for this source.");
        }
    }
    private void attach(){
        if(session.conversation.privateWindows()){notice("This private discussion does not expose saved Work, sources or actions.");return;}
        if(textAttachment.pending()){
            new AlertDialog.Builder(this).setTitle("Text attachment in progress")
                .setMessage("Keep waiting, or cancel without changing the draft.")
                .setNegativeButton("Keep waiting",null)
                .setPositiveButton("Cancel attachment",(d,w)->{cancelTextAttachment();notice("Attachment cancelled. Draft unchanged.");}).show();
            return;
        }
        if(!idle())return;
        if(sourceIntake.active()){notice("Finish or close the current source selection first.");return;}
        AssistantConversation original=session.conversation;
        new AlertDialog.Builder(this).setTitle("Add to conversation")
            .setItems(new String[]{"Text file for this message","Image or video","Take a photo","Import document or software source","Import PDF pages","Project context and sources"},(dialog,choice)->{
                if(!idle()||original!=session.conversation)return;
                switch(choice){
                    case 0 -> attachTextOrProject(original,true);
                    case 1 -> chooseImage();
                    case 2 -> chooseCameraImage();
                    case 3 -> attachTextOrProject(original,false);
                    case 4 -> {
                        if(android.os.Build.VERSION.SDK_INT<35){notice("PDF text extraction requires Android 15 or newer.");return;}
                        openSourcePicker(AssistantSourceIntake.Kind.PDF,new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("application/pdf")
                            .addCategory(Intent.CATEGORY_OPENABLE));
                    }
                    case 5 -> showProjectAttachmentChoices(original);
                }
            }).setNegativeButton("Cancel",null).show();
    }
    private void showProjectAttachmentChoices(AssistantConversation owner){
        if(!idle()||owner!=session.conversation||sourceIntake.active())return;
        new AlertDialog.Builder(this).setTitle("Project context and sources")
            .setItems(new String[]{"Review and choose context","Manage imported sources"},(dialog,choice)->{
                if(!idle()||owner!=session.conversation||sourceIntake.active())return;
                if(choice==0)showUnifiedObjectiveContext(owner.project);else showProjectSources(owner.project);
            }).setNegativeButton("Back",(d,w)->{if(idle()&&owner==session.conversation)attach();}).show();
    }
    private void attachTextOrProject(AssistantConversation owner,boolean draftOnly){
        if(!idle()||owner!=session.conversation||sourceIntake.active())return;
        Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE);
        if(draftOnly){
            if(textAttachment.pending())return;
            picker.putExtra(Intent.EXTRA_MIME_TYPES,new String[]{"text/*","application/json","application/xml"});
            try{
                int request=textAttachment.open(owner,owner.revision,owner.project);
                refreshSendAction();startActivityForResult(picker,request);
            }catch(RuntimeException failure){cancelTextAttachment();notice("Document picker unavailable.");}
            return;
        }
        picker.putExtra(Intent.EXTRA_MIME_TYPES,new String[]{"text/*","application/json","application/xml","application/vnd.openxmlformats-officedocument.wordprocessingml.document","application/octet-stream","application/zip","application/vnd.android.package-archive","application/x-executable","application/wasm","application/x-msdownload"});
        openSourcePicker(AssistantSourceIntake.Kind.TEXT,picker);
    }
    private static String contextIdentity(AssistantProjectSelection.Ref ref){return ref.id()+"|"+ref.sha256()+"|"+ref.bytes();}
    private static String contextIdentity(AssistantProjectSelection.RepositoryRef ref){return ref.taskId()+"|"+ref.snapshotDigest();}
    private static String contextIdentity(AssistantProjectSelection.WorkRef ref){return ref.taskId()+"|"+ref.resultDigest()+"|"+ref.modelRevision();}
    private static boolean contextDocumentValid(AssistantProjectSelection.Ref ref){return ref.id().matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")&&!ref.name().isBlank()&&NexusLibraryProtocol.sha(ref.sha256())&&ref.bytes()>=0;}
    private static boolean contextWorkValid(AssistantProjectSelection.WorkRef ref){return ControlTaskIdentity.valid(ref.taskId())&&!ref.name().isBlank()&&NexusLibraryProtocol.sha(ref.resultDigest());}
    private static JSONArray contextRead(java.util.concurrent.Callable<JSONArray> read){try{return read.call();}catch(Exception|LinkageError unavailable){return null;}}
    /** One exact review replaces the four earlier independent attachment
     * selectors. Separate acquisition failure never loses another category. */
    private void showUnifiedObjectiveContext(String scope){
        AssistantConversation owner=session.conversation;AssistantConversation.Review review=owner.review();
        AssistantProjectSelection prior=owner.pendingReviewedSources,pinned=owner.pinnedReviewedSources;
        AssistantProjectSelection.WorkRef priorModel=owner.selectedNativeModel;
        String individual=owner.pendingSourceId;
        session.work.execute(()->{
            try{
                JSONArray documents=contextRead(()->ControlAssistantMemory.projectSources(this,scope));
                ControlCognitionRuntime opened=null;try{opened=ControlCognitionRuntime.get(this);}catch(Exception|LinkageError unavailable){}
                final ControlCognitionRuntime runtime=opened;
                JSONArray repositories=runtime==null?null:contextRead(()->runtime.reviewedRepositoryChoices(scope));
                JSONArray work=runtime==null?null:contextRead(()->runtime.reviewedWorkChoices(scope,owner.id));
                JSONArray models=runtime==null?null:contextRead(()->runtime.reviewedNativeModelChoices(scope,owner.id));
                JSONArray browser=prior==null||prior.captures.isEmpty()?new JSONArray():contextRead(()->ControlAssistantMemory.projectSources(this,BrowserResearchText.PROJECT));
                java.util.ArrayList<AssistantContextReview.Choice> rows=new java.util.ArrayList<>();
                java.util.HashSet<String> selectedDocs=new java.util.HashSet<>(),selectedRepos=new java.util.HashSet<>(),selectedWork=new java.util.HashSet<>();
                java.util.HashSet<String> foundDocs=new java.util.HashSet<>(),foundRepos=new java.util.HashSet<>(),foundWork=new java.util.HashSet<>();
                if(prior!=null){
                    for(var ref:prior.refs)selectedDocs.add(contextIdentity(ref));
                    for(var ref:prior.repositories)selectedRepos.add(contextIdentity(ref));
                    for(var ref:prior.work)if(!ref.modelSelected())selectedWork.add(contextIdentity(ref));
                }
                if(pinned!=null)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.NOTE,"Pinned context kept · "+pinned.summary(),null,false,false));
                if(documents==null)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.DOCUMENT,"Document inventory unavailable · retry to discover more",null,false,false));
                if(repositories==null)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.REPOSITORY,"Repository inventory unavailable · retry to discover more",null,false,false));
                if(work==null)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.WORK,"Work inventory unavailable · retry to discover more",null,false,false));
                if(models==null)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.MODEL,"Acquired model inventory unavailable · retry to discover more",null,false,false));
                boolean individualFound=individual.isEmpty();
                boolean invalidDocument=false,invalidRepository=false,invalidWork=false,invalidModel=false;
                for(int i=0;documents!=null&&i<documents.length();i++)try{
                    JSONObject row=documents.getJSONObject(i);var ref=new AssistantProjectSelection.Ref(row.getString("id"),row.getString("name"),row.getString("sha256"),row.getLong("bytes"));
                    if(!contextDocumentValid(ref))throw new SecurityException("invalid source identity");
                    String key=contextIdentity(ref);if(!foundDocs.add(key))continue;individualFound|=individual.equals(ref.id());
                    rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.DOCUMENT,"Document · "+ref.name()+" · "+ref.bytes()+" bytes",ref,selectedDocs.contains(key)||individual.equals(ref.id()),true));
                }catch(Exception invalid){invalidDocument=true;}
                for(int i=0;repositories!=null&&i<repositories.length();i++)try{
                    JSONObject row=repositories.getJSONObject(i);var ref=new AssistantProjectSelection.RepositoryRef(row.getString("taskId"),row.getString("name"),row.getString("snapshotDigest"));
                    if(!ControlTaskIdentity.valid(ref.taskId())||ref.name().isBlank()||!NexusLibraryProtocol.sha(ref.snapshotDigest()))throw new SecurityException("invalid repository identity");
                    String key=contextIdentity(ref);if(!foundRepos.add(key))continue;
                    rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.REPOSITORY,"Repository · "+ref.name(),ref,selectedRepos.contains(key),true));
                }catch(Exception invalid){invalidRepository=true;}
                for(int i=0;work!=null&&i<work.length();i++)try{
                    JSONObject row=work.getJSONObject(i);var ref=new AssistantProjectSelection.WorkRef(row.getString("taskId"),row.getString("name"),row.getString("resultDigest"));
                    if(!contextWorkValid(ref))throw new SecurityException("invalid Work identity");String key=contextIdentity(ref);if(!foundWork.add(key))continue;
                    rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.WORK,"Work · "+ref.name()+" · "+row.optString("state"),ref,selectedWork.contains(key),true));
                }catch(Exception invalid){invalidWork=true;}
                java.util.HashSet<String> captures=new java.util.HashSet<>();
                for(int i=0;browser!=null&&i<browser.length();i++)try{JSONObject row=browser.getJSONObject(i);var ref=new AssistantProjectSelection.Ref(row.getString("id"),row.getString("name"),row.getString("sha256"),row.getLong("bytes"));if(contextDocumentValid(ref))captures.add(contextIdentity(ref));}catch(Exception invalid){/* original captured selection remains explicitly withdrawable */}
                if(prior!=null){
                    for(var ref:prior.captures){boolean live=captures.contains(contextIdentity(ref));rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.CAPTURE,(live?"Browser · ":"Unavailable browser · uncheck to detach · ")+ref.name(),ref,true,live));}
                    for(var ref:prior.refs)if(!foundDocs.contains(contextIdentity(ref)))rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.DOCUMENT,"Unavailable document · uncheck to detach · "+ref.name(),ref,true,false));
                    for(var ref:prior.repositories)if(!foundRepos.contains(contextIdentity(ref)))rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.REPOSITORY,"Unavailable repository · uncheck to detach · "+ref.name(),ref,true,false));
                    for(var ref:prior.work)if(!ref.modelSelected()&&!foundWork.contains(contextIdentity(ref)))rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.WORK,"Unavailable Work · uncheck to detach · "+ref.name(),ref,true,false));
                }
                if(!individualFound)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.DOCUMENT,"Original individual document unavailable · review or detach it in Chat first",null,false,false));
                AssistantProjectSelection.WorkRef chosenModel=priorModel;
                if(chosenModel==null&&prior!=null)for(var ref:prior.work)if(ref.modelSelected()){chosenModel=ref;break;}
                rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.DEFAULT_MODEL,"Model · Default native intelligence",null,chosenModel==null,true));
                boolean modelFound=chosenModel==null;
                java.util.HashSet<String> foundModels=new java.util.HashSet<>();
                for(int i=0;models!=null&&i<models.length();i++)try{
                    JSONObject row=models.getJSONObject(i);var ref=new AssistantProjectSelection.WorkRef(row.getString("taskId"),row.getString("name"),row.getString("resultDigest"),row.getString("revision"));
                    if(!contextWorkValid(ref)||!NexusLibraryProtocol.sha(ref.modelRevision()))throw new SecurityException("invalid model identity");if(!foundModels.add(contextIdentity(ref)))continue;
                    boolean selected=chosenModel!=null&&contextIdentity(chosenModel).equals(contextIdentity(ref));modelFound|=selected;
                    rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.MODEL,"Model · "+ref.name()+" (reviewed, not activated)",ref,selected,true));
                }catch(Exception invalid){invalidModel=true;}
                if(invalidDocument)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.DOCUMENT,"Some document identities unavailable",null,false,false));
                if(invalidRepository)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.REPOSITORY,"Some repository identities unavailable",null,false,false));
                if(invalidWork)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.WORK,"Some Work identities unavailable",null,false,false));
                if(invalidModel)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.MODEL,"Some model identities unavailable",null,false,false));
                if(!modelFound)rows.add(new AssistantContextReview.Choice(AssistantContextReview.Kind.MODEL,"Previous model unavailable · kept until you choose another · "+chosenModel.name(),chosenModel,true,false));
                final boolean originalIndividualAvailable=individualFound;
                runOnUiThread(()->{
                    if(!alive||session.busy()||!review.matches(session.conversation)||!scope.equals(owner.project))return;
                    showContextReview(scope,owner,review,pinned,new AssistantContextReview(rows),originalIndividualAvailable);
                });
            }catch(Exception unavailable){runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice("Shared source context unavailable. Earlier selections remain unchanged.");});}
        });
    }
    private void showContextReview(String scope,AssistantConversation owner,AssistantConversation.Review review,AssistantProjectSelection pinned,AssistantContextReview selection,boolean originalIndividualAvailable){
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(16),dp(10),dp(16),0);
        android.widget.Spinner category=new android.widget.Spinner(this);
        String[] names={"All sources","Documents","Repositories","Work results","Browser captures","Model"};
        AssistantContextReview.Kind[] kinds={null,AssistantContextReview.Kind.DOCUMENT,AssistantContextReview.Kind.REPOSITORY,AssistantContextReview.Kind.WORK,AssistantContextReview.Kind.CAPTURE,AssistantContextReview.Kind.MODEL};
        android.widget.ArrayAdapter<String> categories=new android.widget.ArrayAdapter<>(this,android.R.layout.simple_spinner_item,names);categories.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);category.setAdapter(categories);category.setSaveEnabled(false);form.addView(category);
        TextView summary=label("",12,muted,false);summary.setPadding(0,dp(8),0,dp(8));form.addView(summary);
        android.widget.ListView list=new android.widget.ListView(this);list.setChoiceMode(android.widget.ListView.CHOICE_MODE_MULTIPLE);list.setSaveEnabled(false);
        int height=Math.max(dp(120),Math.min(dp(460),getResources().getDisplayMetrics().heightPixels/2));form.addView(list,new LinearLayout.LayoutParams(-1,height));
        java.util.ArrayList<Integer> visible=new java.util.ArrayList<>();
        Runnable bindChecks=()->{for(int i=0;i<visible.size();i++)list.setItemChecked(i,selection.checked(visible.get(i)));summary.setText(selection.sourcesSelected()+" source(s) selected across categories · one model choice");};
        Runnable rebuild=()->{
            int index=Math.max(0,category.getSelectedItemPosition());visible.clear();visible.addAll(selection.visible(kinds[index]));
            java.util.ArrayList<String> labels=new java.util.ArrayList<>();for(int row:visible)labels.add(selection.row(row).label());
            if(labels.isEmpty()){labels.add("No matching current or retained source in this category");}
            list.clearChoices();list.setAdapter(new android.widget.ArrayAdapter<>(this,android.R.layout.simple_list_item_multiple_choice,labels));bindChecks.run();
        };
        category.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener(){public void onItemSelected(android.widget.AdapterView<?> a,View v,int pos,long id){rebuild.run();}public void onNothingSelected(android.widget.AdapterView<?> a){}});
        list.setOnItemClickListener((parent,view,index,id)->{if(index>=0&&index<visible.size())selection.toggle(visible.get(index));else list.setItemChecked(index,false);bindChecks.run();});
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Shared objective context · "+scope).setView(form).setNegativeButton("Cancel",null).setPositiveButton("Use context",null).create();
        dialog.setOnShowListener(ignored->{rebuild.run();dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!managementCurrent(review)||!scope.equals(owner.project)){dialog.dismiss();return;}
            if(!originalIndividualAvailable){notice("The original individual document could not be revalidated. Review or detach it from the composer first.");return;}
            try{
                AssistantContextReview.Selection chosen=selection.selection(scope);AssistantProjectSelection selected=chosen.context();var model=chosen.model();
                AssistantProjectSelection.combine(pinned,selected);
                String oldId=owner.pendingSourceId,oldName=owner.pendingSourceName;var oldContext=owner.savedReviewedContinuation;
                AssistantProjectSelection before=owner.pendingReviewedSources;var beforeModel=owner.selectedNativeModel;
                boolean sameOrdinaryContext=oldId.isEmpty()&&AssistantContextReview.sameContext(before==null?null:before.withoutNativeModel(),selected==null?null:selected.withoutNativeModel());
                if(sameOrdinaryContext&&java.util.Objects.equals(beforeModel,model)){dialog.dismiss();return;}
                boolean onlyModelChanged=sameOrdinaryContext&&!java.util.Objects.equals(beforeModel,model);
                owner.selectReviewedSources(selected);owner.selectNativeModel(model);session.save(this);
                if(!session.persistenceIssue.isEmpty()){
                    owner.pendingReviewedSources=before;owner.pendingSourceId=oldId;owner.pendingSourceName=oldName;owner.selectedNativeModel=beforeModel;owner.savedReviewedContinuation=oldContext;
                    dialog.dismiss();render();notice("Could not save your context. The previous selection was kept.");return;
                }
                if(onlyModelChanged&&model!=null)session.clearReviewedAction(owner);else session.clearReviewedContext(owner);
                dialog.dismiss();render();composer.requestFocus();
                if(onlyModelChanged&&model!=null)notice("Reviewed model selected for this conversation. Sources are rechecked every turn; no default activation.");
            }catch(Exception invalid){notice("The selected source identities changed. Review the current context again.");}
        });});
        dialog.show();
    }
    private void showProjectSources(String scope){
        AssistantConversation owner=session.conversation;
        AssistantConversation.Review review=owner.review();
        session.work.execute(()->{
            try{
                JSONArray sources=ControlAssistantMemory.projectSources(this,scope);
                runOnUiThread(()->{
                    if(!alive||session.busy()||!review.matches(session.conversation)||!scope.equals(owner.project))return;
                    String[] labels=new String[sources.length()];
                    for(int i=0;i<labels.length;i++){
                        JSONObject row=sources.optJSONObject(i);
                        labels[i]=row.optString("name")+" · "+row.optLong("bytes")+" bytes";
                    }
                    if(labels.length==0){new AlertDialog.Builder(this).setTitle("Project sources").setMessage("No imported text in this project.").setPositiveButton("Close",null).show();return;}
                    new AlertDialog.Builder(this).setTitle("Project sources · "+scope).setItems(labels,(d,index)->{
                        if(!managementCurrent(review)||!scope.equals(owner.project))return;
                        JSONObject selected=sources.optJSONObject(index);
                        if(selected==null)return;
                        new AlertDialog.Builder(this).setTitle(selected.optString("name"))
                            .setMessage("SHA-256: "+selected.optString("sha256")+"\nSource characters: "+selected.optLong("chars")+
                                "\nSelect this source for one answer or manage its imported copy.")
                            .setNeutralButton("Use for next answer",(x,y)->{
                                if(!managementCurrent(review)||!scope.equals(owner.project))return;
                                owner.selectSource(selected.optString("id"),selected.optString("name"));session.save(this);render();
                            })
                            .setPositiveButton("Delete imported source",(x,y)->{
                                if(!managementCurrent(review)||!scope.equals(owner.project))return;
                                deleteReviewedProjectSource(review,scope,selected.optString("id"),selected.optString("sha256"));
                            }).setNegativeButton("Keep",null).show();
                    }).setNegativeButton("Close",null).show();
                });
            }catch(Exception failure){runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice("Encrypted sources unavailable.");});}
        });
    }
    private void deleteReviewedProjectSource(AssistantConversation.Review review,String scope,String id,String digest){
        if(id.isBlank()||!digest.matches("[0-9a-f]{64}"))return;
        android.content.Context app=getApplicationContext();
        session.work.execute(()->{
            try{
                boolean removed=ControlAssistantMemory.deleteProjectSource(app,scope,id,digest);
                runOnUiThread(()->{
                    AssistantConversation current=session.conversation;
                    if(!alive||session.busy()||current!=review.owner()||!scope.equals(current.project))return;
                    if(removed&&(current.pendingReviewedSources!=null&&current.pendingReviewedSources.contains(id)||current.pinnedReviewedSources!=null&&current.pinnedReviewedSources.contains(id))){
                        session.clearReviewedContext(current);
                        notice("A selected source was deleted. Review or detach the selection before sending.");
                    }
                    if(removed&&id.equals(current.pendingSourceId)){
                        current.selectSource("","");session.save(app);render();
                    }
                    boolean selectedRemoved=removed&&(current.pendingReviewedSources!=null&&current.pendingReviewedSources.contains(id)||current.pinnedReviewedSources!=null&&current.pinnedReviewedSources.contains(id));
                    notice(selectedRemoved?"Imported copy deleted. Review or detach the stale source selection.":
                        removed?"Imported copy deleted.":"That reviewed copy no longer exists. Nothing else was deleted.");
                    showProjectSources(scope);
                });
            }catch(Exception failure){
                runOnUiThread(()->{
                    if(alive&&review.matches(session.conversation))notice("Source deletion not confirmed.");
                });
            }
        });
    }
    private void cancelTextAttachment(){
        textAttachment.cancel();refreshSendAction();
        if(attachmentSignal!=null){attachmentSignal.cancel();attachmentSignal=null;}
        if(attachmentTask!=null){attachmentTask.cancel(true);attachmentTask=null;attachmentReader.purge();}
    }
    private void onDraftTextSelection(int code,int result,Intent data){
        if(!textAttachment.awaiting(code))return;
        if(result!=RESULT_OK||data==null||data.getData()==null){cancelTextAttachment();return;}
        AssistantConversation owner=session.conversation;
        AssistantTextAttachment.Ticket ticket=textAttachment.selection(code,owner,owner.revision,owner.project,session.busy());
        refreshSendAction();
        if(ticket==null){notice("Attachment selection no longer belongs to this draft. Select the file again.");return;}
        android.net.Uri uri=data.getData();
        if(!"content".equals(uri.getScheme())){cancelTextAttachment();notice("Document provider required.");return;}
        android.os.CancellationSignal signal=new android.os.CancellationSignal();attachmentSignal=signal;
        android.content.ContentResolver resolver=getApplicationContext().getContentResolver();
        notice("Reading selected text");
        try{
            attachmentTask=attachmentReader.submit(()->{
                String selected=null;
                try(android.content.res.AssetFileDescriptor asset=resolver.openAssetFileDescriptor(uri,"r",signal)){
                    if(asset==null||asset.getLength()>AssistantTextAttachment.MAX_BYTES)throw new java.io.IOException("attachment_size");
                    try(java.io.InputStream input=asset.createInputStream()){selected=AssistantTextAttachment.read(input);}
                }catch(Exception failure){selected=null;}
                if(signal.isCanceled())return;
                String decoded=selected;runOnUiThread(()->completeDraftText(ticket,decoded));
            });
        }catch(java.util.concurrent.RejectedExecutionException busy){
            cancelTextAttachment();notice("Cannot open the attachment yet. Try again after the previous file provider responds.");
        }
    }
    private void completeDraftText(AssistantTextAttachment.Ticket ticket,String decoded){
        if(!alive)return;
        AssistantConversation current=session.conversation;
        AssistantTextAttachment.Finish result=textAttachment.complete(ticket,current,current.revision,current.project,session.busy());
        if(result==AssistantTextAttachment.Finish.STALE)return;
        attachmentTask=null;attachmentSignal=null;refreshSendAction();
        if(result==AssistantTextAttachment.Finish.DISCARDED){notice("Attachment not added because the draft context changed.");return;}
        if(decoded==null){notice("Choose a readable UTF-8 text file up to 16 KB.");return;}
        String addition="\n\nAttached text:\n"+decoded;
        if((long)composer.length()+addition.length()>AssistantConversation.MAX_DRAFT_CHARS){
            notice("The complete attachment does not fit in this draft. Shorten it or select a smaller file.");return;
        }
        composer.append(addition);
        notice("Text attached to this draft. Nothing sent.");
    }
    private boolean hasSourceDocumentGrant(android.net.Uri uri){
        try{
            return uri!=null&&"content".equals(uri.getScheme())&&android.provider.DocumentsContract.isDocumentUri(this,uri)&&
                checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)==
                    android.content.pm.PackageManager.PERMISSION_GRANTED;
        }catch(RuntimeException unavailable){return false;}
    }
    private void acceptSelectedSource(int code,int result,Intent data){
        AssistantSourceIntake.Attempt attempt=sourceIntake.pendingPicker(code);
        if(attempt==null){if(result==RESULT_OK)notice("Source selection expired. Nothing was imported or sent.");return;}
        if(result!=RESULT_OK||data==null){sourceIntake.cancel(attempt);return;}
        java.util.LinkedHashSet<android.net.Uri> selected=new java.util.LinkedHashSet<>();android.content.ClipData clip=data.getClipData();
        if(clip!=null)for(int i=0;i<clip.getItemCount();i++){android.net.Uri item=clip.getItemAt(i).getUri();if(item!=null)selected.add(item);}
        if(data.getData()!=null)selected.add(data.getData());if(selected.isEmpty()){sourceIntake.cancel(attempt);return;}
        if(attempt.kind==AssistantSourceIntake.Kind.IMAGE&&selected.size()>1){
            if(selected.size()>8){sourceIntake.cancel(attempt);notice("Select a smaller set for this on-device comparison, then add another set if needed.");return;}
            for(android.net.Uri item:selected){String mime=getContentResolver().getType(item);if(mime==null||!(mime.startsWith("image/")||mime.startsWith("video/")||"application/pdf".equals(mime)||ControlOfficeSourceProjection.ordinaryDocumentSupports(mime))||!hasSourceDocumentGrant(item)){sourceIntake.cancel(attempt);notice("Select readable images, recordings, PDF, Word, Excel or PowerPoint originals for the same source comparison.");return;}}
            if(!sourceIntake.enterReview(attempt,session.conversation,alive&&!session.busy())){notice("Source selection expired. Nothing was sent.");return;}
            reviewMultipleVisualSources(attempt,java.util.List.copyOf(selected));return;
        }
        if(selected.size()!=1){sourceIntake.cancel(attempt);notice("Choose one file for this source selection.");return;}
        android.net.Uri uri=selected.iterator().next();
        if(!sourceIntake.enterReview(attempt,session.conversation,alive&&!session.busy()&&hasSourceDocumentGrant(uri))){
            notice("Source not opened. The original conversation or document grant changed.");return;
        }
        switch(attempt.kind){
            case IMAGE: String mime=getContentResolver().getType(uri);if(mime!=null&&mime.startsWith("video/"))reviewRecordingSource(attempt,uri);else if("application/pdf".equals(mime)||ControlOfficeSourceProjection.ordinaryDocumentSupports(mime))reviewVisualPdfSource(attempt,uri);else reviewImageSource(attempt,uri);break;
            case PDF: reviewPdfSource(attempt,uri);break;
            case TEXT: reviewProjectTextSource(attempt,uri);break;
        }
    }
    private boolean admitSource(AssistantSourceIntake.Attempt attempt,android.net.Uri uri){
        if(sourceIntake.admit(attempt,session.conversation,alive&&!session.busy()&&
            (cameraOwns(attempt,uri)?readyCamera(attempt,uri):hasSourceDocumentGrant(uri))))return true;
        notice("Source was not used. Reopen it from the intended conversation.");return false;
    }
    private void reviewRecordingSource(AssistantSourceIntake.Attempt attempt,android.net.Uri uri){
        EditText question=new EditText(this);question.setText(attempt.owner.draft().strip());
        if(question.length()==0)question.setText("What visual movement trajectories are relevant across this recording?");
        LinearLayout fields=DesignSystem.vertical(this);fields.setPadding(dp(20),dp(10),dp(20),dp(10));
        fields.addView(label("Control analyzes the selected recording locally, including all decoded-frame temporal measurements and higher-detail source windows guided by actual appearance changes and explicit time requests. Only this file is authorized; no camera or microphone is opened. When relevant, a bounded portion of its actual audio can be compared with visual events; speech, music identity and causes are not established.",14,DesignSystem.MUTED,false));fields.addView(question);
        AlertDialog review=new AlertDialog.Builder(this).setTitle("Ask about the selected recording").setView(fields).setPositiveButton("Analyze locally",null).setNegativeButton("Cancel",null).create();
        review.setOnDismissListener(d->sourceIntake.cancel(attempt));
        review.setOnShowListener(d->review.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String prompt=question.getText().toString().strip();if(prompt.isBlank()||prompt.getBytes(StandardCharsets.UTF_8).length>8192){question.setError("Enter a question up to 8192 UTF-8 bytes");return;}
            String originalDraft=attempt.owner.draft();if(admitSource(attempt,uri)){
                boolean sent=false;try{sent=session.sendRecording(this,attempt,prompt,uri);}catch(RuntimeException unavailable){notice("Recording analysis could not start.");}
                if(!sent)notice("Recording analysis was not admitted. No draft was cleared.");
                else if(composerOwner==attempt.owner&&attempt.owner.draft().isEmpty()&&composer.getText().toString().equals(originalDraft))composer.setText("");
            }review.dismiss();
        }));review.show();
    }
    private void reviewMultipleVisualSources(AssistantSourceIntake.Attempt attempt,java.util.List<android.net.Uri> images){
        EditText question=new EditText(this);question.setText(attempt.owner.draft().strip());
        if(question.length()==0)question.setText("Compare these selected original sources and explain their important visual, textual and temporal relationships.");
        LinearLayout fields=DesignSystem.vertical(this);fields.setPadding(dp(20),dp(10),dp(20),dp(10));
        fields.addView(label("Analyze "+images.size()+" explicitly selected original images, recordings, PDFs or Office documents using the same local intelligence. Each source is measured independently before comparison. Only these selected files are authorized; original media is not retained. Bounded source coverage and unresolved sources are reported.",14,DesignSystem.MUTED,false));fields.addView(question);
        AlertDialog review=new AlertDialog.Builder(this).setTitle("Ask about selected visual sources").setView(fields).setPositiveButton("Analyze locally",null).setNegativeButton("Cancel",null).create();
        review.setOnDismissListener(d->sourceIntake.cancel(attempt));
        review.setOnShowListener(d->review.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String prompt=question.getText().toString().strip();if(prompt.isBlank()||prompt.getBytes(StandardCharsets.UTF_8).length>8192){question.setError("Enter a question up to 8192 UTF-8 bytes");return;}
            String originalDraft=attempt.owner.draft();boolean current=alive&&!session.busy();for(android.net.Uri item:images)current&=hasSourceDocumentGrant(item);
            if(sourceIntake.admit(attempt,session.conversation,current)){boolean sent=false;try{sent=session.sendMultipleVisualSources(this,attempt,prompt,images);}catch(RuntimeException unavailable){notice("Visual source comparison could not start.");}
                if(!sent)notice("Selected visual source comparison was not admitted. No draft was cleared.");
                else if(composerOwner==attempt.owner&&attempt.owner.draft().isEmpty()&&composer.getText().toString().equals(originalDraft))composer.setText("");
            }else notice("Selected source permission or conversation changed. Nothing was sent.");review.dismiss();
        }));review.show();
    }
    private void reviewVisualPdfSource(AssistantSourceIntake.Attempt attempt,android.net.Uri uri){
        String mime=getContentResolver().getType(uri);boolean office=ControlOfficeSourceProjection.ordinaryDocumentSupports(mime),docx=ControlOfficeSourceProjection.DOCX.equals(mime),xlsx=ControlOfficeSourceProjection.XLSX.equals(mime);
        EditText question=new EditText(this);question.setText(attempt.owner.draft().strip());
        if(question.length()==0)question.setText(xlsx?"What do the original worksheet records and formulas tell us?":"What do the important figures, text and visual relationships in this document mean?");
        LinearLayout fields=DesignSystem.vertical(this);fields.setPadding(dp(20),dp(10),dp(20),dp(10));
        fields.addView(label(xlsx?"Control reads the selected Excel workbook’s exact worksheet cells and original formula text. Saved caches and independently derived pure native formula results are distinct; no sheet rendering, macro execution or external link retrieval. Ask about the relevant records or formulas.":docx?"Control reads the selected Word document’s actual main-body text and internal embedded pictures, with exact original XML drawing and paragraph identities. It does not render full pages or claim page layout, external linked images or every unsupported object. Ask about the figures and their source context.":office?"Control reads the selected PowerPoint’s actual ordered slide element composition, declared shape transforms and internal raster pictures. Ask about a slide or figure to focus analysis. Exact picture relationships are preserved; full-slide rendering, animation and unsupported media are not established. Only this selected file is used; history can retain derived answer/evidence, not the original archive.":"Control renders relevant pages in the local isolated PDF worker and analyzes their actual grayscale visuals and original text geometry when available. Ask about a figure or page to focus the analysis. Only this selected file is used; history can retain derived answer/evidence, not the original PDF.",14,DesignSystem.MUTED,false));fields.addView(question);
        AlertDialog review=new AlertDialog.Builder(this).setTitle(xlsx?"Ask about the selected Excel workbook":docx?"Ask about the selected Word document":office?"Ask about the selected PowerPoint":"Ask about the selected PDF").setView(fields).setPositiveButton("Analyze locally",null).setNegativeButton("Cancel",null).create();
        review.setOnDismissListener(d->sourceIntake.cancel(attempt));
        review.setOnShowListener(d->review.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String prompt=question.getText().toString().strip();if(prompt.isBlank()||prompt.getBytes(StandardCharsets.UTF_8).length>8192){question.setError("Enter a question up to 8192 UTF-8 bytes");return;}
            String originalDraft=attempt.owner.draft();if(admitSource(attempt,uri)){boolean sent=false;try{sent=session.sendVisualPdf(this,attempt,prompt,uri);}catch(RuntimeException unavailable){notice("Selected document visual analysis could not start.");}
                if(!sent)notice("Selected document visual analysis was not admitted. No draft was cleared.");
                else if(composerOwner==attempt.owner&&attempt.owner.draft().isEmpty()&&composer.getText().toString().equals(originalDraft))composer.setText("");
            }review.dismiss();
        }));review.show();
    }
    private void reviewImageSource(AssistantSourceIntake.Attempt attempt,android.net.Uri uri){
        ElysiumCameraHandoff.Pending foreground=cameraOwns(attempt,uri)?elysiumCameraRequest:null;
        EditText question=new EditText(this);question.setText(foreground==null?attempt.owner.draft().strip():foreground.draft().strip());
        if(question.length()==0)question.setText(ControlImageMeasurements.DEFAULT_QUESTION);
        LinearLayout fields=DesignSystem.vertical(this);fields.setPadding(dp(20),dp(10),dp(20),dp(10));
        fields.addView(label(foreground!=null?"Inspect this exact sealed photo preview before confirming your question. Its encoded output is discarded after local analysis; a bounded decoded working image may remain only in the open foreground dialogue for follow-up questions. No photo or transcript is saved durably. Capture/result timestamps are not exact shutter time or proof of scene truth.":"Control analyzes the selected image locally, including measured visual regions, source text candidates and conditional native scene interpretation. Ask about what matters in the image; exact pixel color is also available on the sampled raster. History can keep your question and derived evidence, not the original image.",14,muted,false));
        android.widget.ImageView photoPreview=foreground==null?null:new android.widget.ImageView(this);
        android.widget.TextView photoStatus=foreground==null?null:label("Preparing the exact private photo preview…",14,muted,false);
        if(photoPreview!=null){photoPreview.setAdjustViewBounds(true);photoPreview.setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);photoPreview.setContentDescription("Owner-selected sealed camera photo preview");fields.addView(photoStatus);fields.addView(photoPreview,new LinearLayout.LayoutParams(-1,dp(250)));}
        fields.addView(question);android.view.View content=fields;
        if(foreground!=null){android.widget.ScrollView scroll=new android.widget.ScrollView(this);scroll.addView(fields);content=scroll;}
        java.util.concurrent.atomic.AtomicBoolean previewCancelled=new java.util.concurrent.atomic.AtomicBoolean();
        java.util.concurrent.atomic.AtomicReference<ElysiumCameraPreview> previewOwner=new java.util.concurrent.atomic.AtomicReference<>();
        java.util.concurrent.atomic.AtomicReference<ElysiumCameraHandoff.PreviewProof> previewProof=new java.util.concurrent.atomic.AtomicReference<>();
        java.util.concurrent.atomic.AtomicReference<java.util.concurrent.Future<?>> previewTask=new java.util.concurrent.atomic.AtomicReference<>();
        AlertDialog review=new AlertDialog.Builder(this).setTitle(foreground==null?"Ask about the selected image":"Review this camera photo").setView(content)
            .setPositiveButton("Analyze locally",null).setNegativeButton("Cancel",null).create();
        if(foreground!=null)review.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        review.setOnDismissListener(d->{
            previewCancelled.set(true);java.util.concurrent.Future<?> future=previewTask.getAndSet(null);if(future!=null)future.cancel(true);
            if(photoPreview!=null)photoPreview.setImageDrawable(null);ElysiumCameraPreview preview=previewOwner.getAndSet(null);if(preview!=null)preview.close();
            previewProof.set(null);sourceIntake.cancel(attempt);if(cameraOwns(attempt,uri))discardPendingCamera();
        });
        review.setOnShowListener(d->{
            android.widget.Button approve=review.getButton(AlertDialog.BUTTON_POSITIVE);
            if(foreground!=null){
                approve.setEnabled(false);java.util.function.BooleanSupplier retired=()->previewCancelled.get()||!alive||!foreground.current()||!cameraOwns(attempt,uri)||!ElysiumCameraSource.permission(this);
                try{previewTask.set(attachmentReader.submit(()->{
                    ElysiumCameraPreview prepared=null;try{prepared=ElysiumCameraPreview.open(getApplicationContext(),uri,retired);}catch(Exception|OutOfMemoryError unavailable){}
                    final ElysiumCameraPreview exact=prepared;
                    if(exact!=null){if(retired.getAsBoolean()){exact.close();return;}previewOwner.set(exact);if(retired.getAsBoolean()){if(previewOwner.compareAndSet(exact,null))exact.close();return;}}
                    runOnUiThread(()->{
                        if(retired.getAsBoolean()||!review.isShowing()||exact!=null&&previewOwner.get()!=exact){if(exact!=null&&previewOwner.compareAndSet(exact,null))exact.close();return;}
                        if(exact==null){photoStatus.setText("The exact photo preview is unavailable. Cancel and select a new photo; nothing will be analyzed.");return;}
                        photoPreview.setImageBitmap(exact.bitmap);
                        android.view.ViewTreeObserver.OnDrawListener actualDraw=new android.view.ViewTreeObserver.OnDrawListener(){
                            boolean queued;
                            public void onDraw(){android.graphics.Rect visibleRect=new android.graphics.Rect();if(queued||retired.getAsBoolean()||!photoPreview.isShown()||!photoPreview.getGlobalVisibleRect(visibleRect)||visibleRect.width()<photoPreview.getWidth()||visibleRect.height()<photoPreview.getHeight())return;queued=true;photoPreview.post(()->{
                                if(retired.getAsBoolean()||!review.isShowing()||previewOwner.get()!=exact||!ControlCameraCaptureProvider.sealedReady(AssistantActivity.this,uri)){if(photoPreview.getViewTreeObserver().isAlive())photoPreview.getViewTreeObserver().removeOnDrawListener(this);return;}
                                if(!photoPreview.hasWindowFocus()||!photoPreview.isShown()){queued=false;return;}
                                if(photoPreview.getViewTreeObserver().isAlive())photoPreview.getViewTreeObserver().removeOnDrawListener(this);
                                ElysiumCameraHandoff.PreviewProof observed=exact.presented(android.os.SystemClock.elapsedRealtime());if(observed==null)return;
                                previewProof.set(observed);photoStatus.setText("Exact sealed photo preview ready. Review it and confirm your question.");approve.setEnabled(true);
                            });}
                        };
                        photoPreview.getViewTreeObserver().addOnDrawListener(actualDraw);photoPreview.invalidate();
                    });
                }));}catch(java.util.concurrent.RejectedExecutionException destroyed){photoStatus.setText("Photo preview worker unavailable. Cancel; nothing will be analyzed.");}
            }
            approve.setOnClickListener(v->{
            String prompt=question.getText().toString().strip();
            if(prompt.isBlank()||prompt.getBytes(StandardCharsets.UTF_8).length>8192){question.setError("Enter a question up to 8192 UTF-8 bytes");return;}
            String originalDraft=attempt.owner.draft();
            if(admitSource(attempt,uri)){
                boolean captured=cameraOwns(attempt,uri);
                if(foreground!=null){
                    ElysiumCameraHandoff.PreviewProof selectedPreview=previewProof.get();
                    if(selectedPreview==null||!captured||elysiumCameraRequest!=foreground||!attempt.takeAdmission(AssistantSourceIntake.Kind.IMAGE,session.conversation)||!foreground.current()){
                        discardPendingCamera();review.dismiss();return;
                    }
                    boolean accepted=foreground.complete(uri,prompt,elysiumCameraLaunchElapsed,elysiumCameraResultElapsed,android.os.SystemClock.elapsedRealtime(),selectedPreview);
                    cameraAttempt=null;cameraUri=null;elysiumCameraRequest=null;
                    if(!accepted){foreground.cancel();ControlCameraCaptureProvider.discard(this,uri);}
                    review.dismiss();if(!isFinishing())finish();return;
                }
                // Hand off before send changes the conversation revision.
                // The worker owns disposal after a successful admission.
                if(captured){cameraAttempt=null;cameraUri=null;}
                boolean sent=false;
                try{sent=session.sendImage(this,attempt,prompt,uri);}
                catch(RuntimeException unavailable){notice("Image analysis could not start.");}
                finally{if(captured&&!sent)ControlCameraCaptureProvider.discard(this,uri);}
                if(!sent)notice("Image analysis was not admitted. No draft was cleared.");
                else if(composerOwner==attempt.owner&&attempt.owner.draft().isEmpty()&&
                        composer.getText().toString().equals(originalDraft))composer.setText("");
            }
            review.dismiss();
        });});
        review.show();
    }
    private void reviewPdfSource(AssistantSourceIntake.Attempt attempt,android.net.Uri uri){
        LinearLayout fields=DesignSystem.vertical(this);fields.setPadding(dp(20),dp(10),dp(20),dp(10));
        fields.addView(label("Extract searchable text from your selected range or the entire PDF. Up to 64 MiB input and 2 MiB text per extraction range. Scans and diagrams are not analyzed.",14,muted,false));
        EditText first=new EditText(this),last=new EditText(this);
        first.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);last.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);
        first.setHint("First page");last.setHint("Last page (blank = through end)");first.setText("1");fields.addView(first);fields.addView(last);
        AlertDialog review=new AlertDialog.Builder(this).setTitle("Import PDF text into "+attempt.project).setView(fields)
            .setPositiveButton("Extract and save",null).setNegativeButton("Cancel",null).create();
        review.setOnDismissListener(d->sourceIntake.cancel(attempt));
        review.setOnShowListener(d->review.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            int a,z;
            try{
                a=Integer.parseInt(first.getText().toString());String lastText=last.getText().toString().strip();
                z=lastText.isEmpty()?0:Integer.parseInt(lastText);
                if(a<1||(z!=0&&z<a)||(!lastText.isEmpty()&&z==0))throw new IllegalArgumentException("page_range");
            }catch(IllegalArgumentException invalid){last.setError("Enter a last page at or after the first page, or leave blank.");return;}
            if(admitSource(attempt,uri)&&!session.importPdf(this,attempt,uri,a,z))notice("PDF import was not admitted.");
            review.dismiss();
        }));
        review.show();
    }
    private void reviewProjectTextSource(AssistantSourceIntake.Attempt attempt,android.net.Uri uri){
        AlertDialog review=new AlertDialog.Builder(this).setTitle("Import searchable project source")
            .setMessage("Store a private encrypted source in "+attempt.project+"? UTF-8 text, Office main-body projections and supported software artifacts are reviewed locally within available memory. Software import stores only an authenticated static-analysis receipt bound to the exact original bytes; the original is not executed, uploaded or retained as conversational text.")
            .setPositiveButton("Import",(d,w)->{
                if(admitSource(attempt,uri)&&!session.importProjectText(this,attempt,uri))notice("Text import was not admitted.");
            })
            .setNegativeButton("Cancel",null).create();
        review.setOnDismissListener(d->sourceIntake.cancel(attempt));review.show();
    }
    @Override protected void onActivityResult(int request,int result,Intent data){super.onActivityResult(request,result,data);
        if(request>=GENERATED_OFFICE_FIRST&&request<=GENERATED_OFFICE_LAST){if(generatedOfficeRevision!=null)generatedOfficeRevision.receive(request,result,data);return;}
        if(visualDocumentPreview!=null&&visualDocumentPreview.receive(request,result,data))return;
        if(request==ElysiumCharacterPicker.REQUEST){landingCharacter.receive(result,data);return;}
        if(AssistantTextAttachment.isPickerRequest(request)){onDraftTextSelection(request,result,data);return;}
        if(AssistantArtifactExport.isPickerRequest(request)){onExportDestination(request,result,data);return;}
        if(cameraAttempt!=null&&cameraAttempt.requestCode==request){acceptCameraPhoto(request,result);return;}
        if(AssistantSourceIntake.isPickerRequest(request)){acceptSelectedSource(request,result,data);return;}
        if(request==215||request==216||request==217||request==218||
                request>=231&&request<=233||request>=241&&request<=243){
            if(result!=RESULT_OK||data==null||!idle())return;
            java.util.ArrayList<android.net.Uri> documents=new java.util.ArrayList<>();
            ClipData clips=data.getClipData();
            if(clips!=null){
                if(clips.getItemCount()>32){notice("Select at most 32 model parts.");return;}
                for(int i=0;i<clips.getItemCount();i++)documents.add(clips.getItemAt(i).getUri());
            }else if(data.getData()!=null)documents.add(data.getData());
            if(documents.isEmpty())return;
            boolean vision=request==217||request==218,adapter=request==216||request==218||request>=241;
            int tierIndex=request>=241?request-240:request>=231?request-230:0;
            new AlertDialog.Builder(this).setTitle(vision?(adapter?"Import verified visual projector":"Import verified visual model"):(adapter?"Import verified adapter":"Import verified base model"))
                .setMessage("Import "+documents.size()+" selected document(s) and verify the assembled bytes against the signed profile? The originals are not changed.")
                .setPositiveButton("Import",(d,w)->{if(idle()){
                    if(vision)session.importVisionModel(this,documents,adapter);
                    else session.importModel(this,documents,adapter,tierIndex);
                }})
                .setNegativeButton("Cancel",null).show();
            return;
        }
        if(AssistantDictation.isPickerRequest(request)){
            AssistantDictation.Attempt capture=dictationAttempt.forPicker(request);
            if(capture==null)return;
            if(result!=RESULT_OK||data==null){stopDictation();return;}
            try{insertFinalDictation(capture,data.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS));}
            catch(RuntimeException invalid){stopDictation();notice("Android returned invalid speech data. Draft unchanged.");}
        }

    }
    /** Direct ordinary objective→software Work, without requiring the user
     * to retype a spec, select a predefined domain generator or import a repo
     * when they explicitly intend to create a new project from scratch. */
    private void reviewProjectStatement(AssistantConversation owner,AssistantConversation.Message message){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(message)||!"user".equals(message.role)||!ControlAssistantPreferences.saveHistory(this))return;
        try{
            AssistantConversation.Review review=owner.review();String digest=NexusLibraryProtocol.hash(message.text.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            new AlertDialog.Builder(this).setTitle("Keep this original statement or correction in "+owner.project+"?")
                .setMessage("Control will retain only your selected wording as an original project source and derive its meaning locally. It may inform future conversations and Elysium in this project. The rest of the conversation is not shared. Older conflicting sources remain distinguishable; no external action is authorized.")
                .setNegativeButton("Cancel",null).setPositiveButton("Retain in project",(d,k)->{
                    if(!idle()||!review.matches(session.conversation))return;
                    session.work.execute(()->{
                        JSONObject retained=null;try{retained=ControlCognitionRuntime.get(this).retainOriginalProjectStatement(owner.project,owner.id,message.id,digest);}catch(Exception unavailable){}
                        final JSONObject exact=retained;runOnUiThread(()->{
                            if(!alive||!review.matches(session.conversation))return;
                            if(exact==null){notice("The exact retained owner statement changed or is unavailable.");return;}
                            notice("native_document_acquisition".equals(exact.optString("analysis_status"))?"Original statement retained; local project understanding is being acquired.":"Original statement retained. Native meaning acquisition remains unresolved.");
                        });
                    });
                }).show();
        }catch(Exception changed){notice("Original statement changed.");}
    }
    private void studyOriginalProjectSources(AssistantConversation owner,AssistantConversation.Message message){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(message))return;AssistantConversation.Review review=owner.review();String objective=message.text;
        session.work.execute(()->{
            JSONArray docs=null;try{docs=ControlCognitionRuntime.get(this).originalSourceStudyChoices(owner.project,owner.id);}catch(Exception unavailable){}
            final JSONArray ready=docs;runOnUiThread(()->{
                if(!alive||!idle()||!review.matches(session.conversation))return;
                if(ready==null||ready.length()==0){notice("Retain original project documents or complete original execution observations first.");return;}
                try{
                    String[] labels=new String[ready.length()];boolean[] checked=new boolean[ready.length()];
                    java.util.Set<String> originalPins=new java.util.HashSet<>();AssistantProjectSelection selection=message.reviewedSources;
                    if(selection!=null)for(var ref:selection.refs)originalPins.add(ref.sha256());
                    for(int i=0;i<labels.length;i++){JSONObject row=ready.getJSONObject(i);labels[i]=row.getString("name");checked[i]=originalPins.contains(row.optString("sourceSha256"));}
                    new AlertDialog.Builder(this).setTitle("Study the exact original project sources").setMultiChoiceItems(labels,checked,(d,j,on)->checked[j]=on)
                        .setNegativeButton("Cancel",null).setNeutralButton("Learn & solve",(d,k)->{
                            if(!idle()||!review.matches(session.conversation))return;try{
                                JSONArray refs=selectedStudyReferences(ready,checked);if(refs.length()==0||refs.length()>16){notice("Choose distinct original goal, learning and evaluation sources.");return;}
                                reviewGoalLearningSourceRoles(owner,review,objective,refs);
                            }catch(Exception changed){notice("Original source selection changed.");}
                        }).setPositiveButton("Synthesize evidence",(d,k)->{
                            if(!idle()||!review.matches(session.conversation))return;try{
                                JSONArray refs=selectedStudyReferences(ready,checked);
                                if(refs.length()==0||refs.length()>16){notice("Choose one to sixteen distinct original sources.");return;}
                                session.work.execute(()->{
                                    String id=null;try{ControlCognitionRuntime runtime=ControlCognitionRuntime.get(this);id=runtime.submitOriginalSourceSynthesis(runtime.reviewOriginalSourceSynthesis(owner.project,owner.id,objective,refs));}catch(Exception unavailable){}
                                    final String queued=id;runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice(queued==null?"The exact original study sources are unavailable.":"Original source synthesis queued in Work. Retain the derived method separately if useful.");});
                                });
                            }catch(Exception changed){notice("Original source selection changed.");}
                        }).show();
                }catch(Exception changed){notice("Original source choices are unavailable.");}
            });
        });
    }
    private static JSONArray selectedStudyReferences(JSONArray ready,boolean[] checked)throws Exception{
        JSONArray refs=new JSONArray();for(int i=0;i<checked.length;i++)if(checked[i]){JSONObject row=ready.getJSONObject(i);if("source-experience".equals(row.optString("kind"))||ControlProjectCompilerContinuation.REVISION_STUDY_KIND.equals(row.optString("kind"))||ControlOriginalRelationStudySources.KIND.equals(row.optString("kind"))||ControlFailedCompetenceOperatorSource.KIND.equals(row.optString("kind"))||"public-research-document".equals(row.optString("kind"))){JSONObject ref=new JSONObject().put("kind",row.getString("kind")).put("taskId",row.getString("taskId")).put("resultPin",row.getString("resultPin"));if(row.has("originalPointer"))ref.put("originalPointer",row.getString("originalPointer"));if(row.has("originalSourceRoot"))ref.put("originalSourceRoot",row.getString("originalSourceRoot"));refs.put(ref);}else refs.put(new JSONObject().put("kind","document").put("source",row));}return refs;
    }
    private static final String[] STUDY_ROLES={"goalSourceIds","fitSourceIds","competenceEvaluationSourceIds","wholeGoalEvaluationSourceIds","operatorSourceIds"};
    private static String studyRoleLabel(String key){return switch(key){case "goalSourceIds"->"Original goal / reference";case "fitSourceIds"->"Original learning examples";case "competenceEvaluationSourceIds"->"Independent skill evaluation";case "wholeGoalEvaluationSourceIds"->"Independent whole-goal outcomes";case "operatorSourceIds"->"Original operator / implementation";default->"Unknown role";};}
    /** Contextual end-to-end learning and solving, using the exact native
     * goal-learning path. The owner chooses source scope once; subsequent
     * discovery, candidate acquisition, replanning and independent outcome
     * comparison are internal Work, not five manually invoked operations. */
    private void reviewGoalLearningSourceRoles(AssistantConversation owner,AssistantConversation.Review review,String objective,JSONArray refs){
        session.work.execute(()->{
            JSONObject choices=null;try{choices=ControlCognitionRuntime.get(this).originalGoalLearningStudySourceChoices(owner.project,owner.id,objective,refs);}catch(Exception unavailable){}
            final JSONObject exact=choices;runOnUiThread(()->{
                if(!alive||!idle()||!review.matches(session.conversation))return;
                if(exact==null){notice("The original learning sources or retained competence changed.");return;}
                try{
                    JSONArray rows=exact.getJSONArray("actualOriginalStudySources");if(rows.length()==0){notice("Select actual original learning and independent evaluation sources.");return;}
                    ScrollView scroll=new ScrollView(this);LinearLayout content=DesignSystem.vertical(this);content.setPadding(dp(20),dp(12),dp(20),dp(12));scroll.addView(content);
                    TextView intro=new TextView(this);intro.setText("Control will independently plan your original objective, learn missing local competence, reconstruct the plan and compare it with separately selected original outcomes. The suggested source roles are proposals only. No external actions or automatic skill activation.");content.addView(intro);
                    android.widget.Spinner[] selectors=new android.widget.Spinner[rows.length()];java.util.ArrayList<java.util.List<String>> allowedRoles=new java.util.ArrayList<>();
                    for(int i=0;i<rows.length();i++){
                        JSONObject row=rows.getJSONObject(i);TextView label=new TextView(this);label.setText(row.getString("label"));label.setPadding(0,dp(14),0,dp(2));content.addView(label);
                        JSONArray allowed=row.getJSONArray("allowedStudyRoles");java.util.List<String> roleKeys=new java.util.ArrayList<>(),roleLabels=new java.util.ArrayList<>();
                        for(int j=0;j<allowed.length();j++){String key=allowed.getString(j);roleKeys.add(key);roleLabels.add(studyRoleLabel(key));}
                        allowedRoles.add(roleKeys);android.widget.Spinner selector=new android.widget.Spinner(this);android.widget.ArrayAdapter<String> adapter=new android.widget.ArrayAdapter<>(this,android.R.layout.simple_spinner_item,roleLabels);adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);selector.setAdapter(adapter);
                        int suggested=roleKeys.indexOf(row.optString("suggestedStudyRole"));selector.setSelection(Math.max(0,suggested));selectors[i]=selector;content.addView(selector);
                    }
                    AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Learn missing competence & solve").setView(scroll).setNegativeButton("Cancel",null)
                        .setNeutralButton("Repair observed error",null).setPositiveButton("Review & start",null).create();
                    dialog.setOnShowListener(ignored->{
                        dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(v->{
                            if(!idle()||!review.matches(session.conversation)){dialog.dismiss();return;}
                            try{
                                JSONObject partition=new JSONObject();for(String key:STUDY_ROLES)partition.put(key,new JSONArray());
                                for(int i=0;i<rows.length();i++)partition.getJSONArray(allowedRoles.get(i).get(selectors[i].getSelectedItemPosition())).put(rows.getJSONObject(i).getString("sourceId"));
                                JSONArray fit=partition.getJSONArray("fitSourceIds"),evaluation=partition.getJSONArray("competenceEvaluationSourceIds"),operators=partition.getJSONArray("operatorSourceIds");
                                if(fit.length()==0||evaluation.length()==0){notice("Select the original observed error as learning evidence and separate fresh independent skill outcomes.");return;}
                                dialog.dismiss();reviewOrdinaryErrorCurriculum(owner,review,objective,refs,fit,evaluation,operators);
                            }catch(Exception changed){notice("The selected source roles changed.");}
                        });
                        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
                        if(!idle()||!review.matches(session.conversation)){dialog.dismiss();return;}
                        try{
                            JSONObject partition=new JSONObject();for(String key:STUDY_ROLES)partition.put(key,new JSONArray());
                            for(int i=0;i<rows.length();i++)partition.getJSONArray(allowedRoles.get(i).get(selectors[i].getSelectedItemPosition())).put(rows.getJSONObject(i).getString("sourceId"));
                            if(partition.getJSONArray("wholeGoalEvaluationSourceIds").length()==0){notice("Choose separate independently authored whole-goal outcome evidence.");return;}
                            if((partition.getJSONArray("fitSourceIds").length()==0)!=(partition.getJSONArray("competenceEvaluationSourceIds").length()==0)){notice("Select both original learning examples and separate skill-evaluation evidence, or neither.");return;}
                            dialog.dismiss();session.work.execute(()->{
                                String id=null;try{ControlCognitionRuntime runtime=ControlCognitionRuntime.get(this);JSONObject reviewed=runtime.reviewOriginalGoalLearningStudy(owner.project,owner.id,objective,refs,partition);id=runtime.submitOriginalGoalLearningStudy(reviewed);}catch(Exception unavailable){}
                                final String queued=id;runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice(queued==null?"The exact learning and evaluation source scope changed or does not qualify.":"Original goal learning and solving is underway in Work. A competent result must pass the separate evidence review.");});
                            });
                        }catch(Exception changed){notice("The selected source roles changed.");}
                    });});dialog.show();
                }catch(Exception changed){notice("Original learning source roles are unavailable.");}
            });
        });
    }
    private void reviewOrdinaryErrorCurriculum(AssistantConversation owner,AssistantConversation.Review review,String objective,JSONArray refs,JSONArray fit,JSONArray evaluation,JSONArray operators){
        session.work.execute(()->{
            JSONObject found=null;try{found=ControlCognitionRuntime.get(this).ordinaryProjectCompetenceRevisionChoices(owner.project,owner.id,objective,refs,fit,evaluation,operators);}catch(Exception unavailable){}
            final JSONObject exact=found;runOnUiThread(()->{
                if(!alive||!idle()||!review.matches(session.conversation))return;
                try{
                    JSONArray candidates=exact==null?null:exact.optJSONArray("choices");
                    if(candidates==null||candidates.length()==0){notice("No exact ordinary error and fresh independent outcome scope could be reopened. Select the actual original error source and disjoint new outcomes.");return;}
                    String[] labels=new String[candidates.length()];
                    for(int i=0;i<labels.length;i++){JSONObject b=candidates.getJSONObject(i).getJSONObject("body"),prior=b.getJSONObject("actualPriorOriginalErrorCase");labels[i]=b.getString("actualRequiredOutputRole")+" · "+prior.getString("actualOriginalRecordPointer")+" · "+prior.getString("sourceSha256").substring(0,12);}
                    new AlertDialog.Builder(this).setTitle("Choose the actual observed computation error").setItems(labels,(d,i)->{
                        if(!idle()||!review.matches(session.conversation))return;
                        try{reviewOrdinaryErrorMappings(owner,review,refs,fit,evaluation,operators,exact.getJSONObject("originalGoalDraft"),candidates.getJSONObject(i));}catch(Exception changed){notice("Original error changed.");}
                    }).setNegativeButton("Cancel",null).show();
                }catch(Exception changed){notice("Original observed error is unavailable.");}
            });
        });
    }
    private void reviewOrdinaryErrorMappings(AssistantConversation owner,AssistantConversation.Review review,JSONArray refs,JSONArray fit,JSONArray evaluation,JSONArray operators,JSONObject goal,JSONObject curriculum){
        session.work.execute(()->{
            JSONObject found=null;try{found=ControlCognitionRuntime.get(this).previewOrdinaryProjectCompetenceRevision(owner.project,owner.id,goal,curriculum,refs,fit,evaluation,operators);}catch(Exception unavailable){}
            final JSONObject preview=found;runOnUiThread(()->{
                if(!alive||!idle()||!review.matches(session.conversation))return;
                try{
                    JSONArray choices=preview==null?null:preview.optJSONArray("choices");
                    if(choices==null||choices.length()==0){notice("No exact typed original error-to-independent-outcome mapping was established.");return;}
                    String[] labels=new String[choices.length()];
                    for(int i=0;i<labels.length;i++){JSONObject m=choices.getJSONObject(i);JSONArray roles=m.getJSONArray("inputRoles");java.util.ArrayList<String> names=new java.util.ArrayList<>();for(int j=0;j<roles.length();j++){JSONObject r=roles.getJSONObject(j);names.add(r.getString("fitField")+" → "+r.getString("evaluationField"));}labels[i]=String.join(", ",names)+" → "+m.getString("fieldRole");}
                    new AlertDialog.Builder(this).setTitle("Review the original typed repair mapping").setItems(labels,(d,i)->{
                        if(!idle()||!review.matches(session.conversation))return;
                        try{
                            String scope=preview.getString("scopeDigest"),mapping=choices.getJSONObject(i).getString("mappingDigest");
                            new AlertDialog.Builder(this).setTitle("Start isolated competence repair?")
                                .setMessage("The actual ordinary error is construction evidence only. Control will derive a revised executable and freeze it before separately assessing it on the newly selected original outcomes. The result remains separate from retained competence and cannot activate or replace it without the existing independent review.")
                                .setNegativeButton("Cancel",null).setPositiveButton("Start Work",(dd,k)->{
                                    if(!idle()||!review.matches(session.conversation))return;
                                    session.work.execute(()->{
                                        String id=null;try{ControlCognitionRuntime runtime=ControlCognitionRuntime.get(this);JSONObject reviewed=runtime.reviewOrdinaryProjectCompetenceRevision(owner.project,owner.id,goal,curriculum,refs,fit,evaluation,operators,scope,mapping);id=runtime.submitProjectCompetenceAcquisition(reviewed);}catch(Exception unavailable){}
                                        final String queued=id;runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice(queued==null?"The exact original failure or independent source review changed.":"Isolated ordinary-error competence acquisition queued in Work. No activation or replacement was authorized.");});
                                    });
                                }).show();
                        }catch(Exception changed){notice("Exact original repair mapping changed.");}
                    }).setNegativeButton("Cancel",null).show();
                }catch(Exception changed){notice("The exact original repair mapping is unavailable.");}
            });
        });
    }
    private static java.util.List<ControlGeneratedSourcePortfolio.Choice> chatGeneratedChoices(AssistantConversation.Message original,JSONObject proposal)throws Exception{
        if(proposal==null)return java.util.List.of();JSONArray alternatives=proposal.optJSONArray("reviewedGeneratedSourceAlternatives");
        if(alternatives==null)return java.util.List.of();
        java.util.ArrayList<ControlGeneratedSourcePortfolio.Choice> choices=new java.util.ArrayList<>();
        for(int i=0;i<alternatives.length();i++){
            JSONObject candidate=alternatives.getJSONObject(i);String objective=candidate.getString("originalObjective");
            if(!objective.equals(original.text)&&!objective.equals(original.text.strip()))throw new SecurityException("Original construction objective changed");
            choices.add(ControlGeneratedSourcePortfolio.preview(candidate,objective,proposal.getString("sourceRoot"),
                Boolean.TRUE.equals(candidate.opt("actualOriginalSourceOriginatedByNativeGeneration"))?"native learned source":"native structured source"));
        }
        return java.util.List.copyOf(choices);
    }
    /** Reopen exact retained task evidence on every owner source review. No
     * historical text is interpreted as generated code or a new task. */
    private JSONObject currentChatGeneratedProposal(AssistantConversation owner,AssistantConversation.Message original,AssistantConversation.Message reply)throws Exception{
        if(reply.retainedGeneratedSource==null)return reply.nativeWholeProjectProposal;
        if(!ControlAssistantPreferences.saveHistory(this)||!AssistantRetainedGeneratedSource.current(reply.retainedGeneratedSource,owner,original,reply))
            throw new SecurityException("Original generated source review changed");
        return ControlCognitionRuntime.get(this).reopenRetainedGeneratedSource(reply.retainedGeneratedSource,reply.nativeTaskId,owner.id,owner.project,original.text.strip());
    }
    private void chooseChatGeneratedSource(AssistantConversation owner,AssistantConversation.Message original,AssistantConversation.Message reply){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(original)||!owner.messages.contains(reply))return;
        AssistantConversation.Review review=owner.review();session.work.execute(()->{
            java.util.List<ControlGeneratedSourcePortfolio.Choice> choices;JSONObject observed=null;
            try{observed=currentChatGeneratedProposal(owner,original,reply);choices=chatGeneratedChoices(original,observed);}catch(Exception changed){choices=java.util.List.of();}
            final JSONObject exactProposal=observed;final var ready=choices;runOnUiThread(()->{
                if(!alive||!idle()||!review.matches(session.conversation))return;
                if(reply.retainedGeneratedSource!=null&&AssistantRetainedGeneratedSource.current(reply.retainedGeneratedSource,owner,original,reply))
                    reply.nativeWholeProjectProposal=exactProposal;
                String unavailable=exactProposal==null?"":exactProposal.optString("generatedSourceReviewNotice","");
                if(ready.isEmpty()){notice(unavailable.isBlank()?"Original generated source alternatives unavailable.":unavailable);return;}
                if(!unavailable.isBlank())notice(unavailable);
                String[] labels=ready.stream().map(ControlGeneratedSourcePortfolio.Choice::label).toArray(String[]::new);
                new AlertDialog.Builder(this).setTitle("Choose the exact generated source").setItems(labels,(d,i)->{
                    if(idle()&&review.matches(session.conversation)&&i>=0&&i<ready.size())reviewChatGeneratedSource(owner,original,reply,ready.get(i),review);
                }).setNegativeButton("Cancel",null).show();
            });
        });
    }
    /** Never select by route order, reconstruct from prose or bypass withdrawn
     * retained task evidence. Process-local transient proposals stay transient. */
    private ControlGeneratedSourcePortfolio.Choice currentChatGeneratedChoice(AssistantConversation owner,AssistantConversation.Message original,AssistantConversation.Message reply,String pin)throws Exception{
        JSONObject proposal=currentChatGeneratedProposal(owner,original,reply);JSONArray alternatives=proposal==null?null:proposal.optJSONArray("reviewedGeneratedSourceAlternatives");JSONObject selected=null;
        for(int i=0;alternatives!=null&&i<alternatives.length();i++){
            JSONObject row=alternatives.getJSONObject(i);
            if(pin.equals(row.opt("actualSourceArtifactDigest"))){if(selected!=null)throw new SecurityException("Ambiguous generated source identity");selected=row;}
        }
        if(selected==null)throw new SecurityException("Original generated alternative changed");
        String objective=selected.getString("originalObjective");
        if(!objective.equals(original.text)&&!objective.equals(original.text.strip()))throw new SecurityException("Original construction objective changed");
        return ControlGeneratedSourcePortfolio.preview(selected,objective,proposal.getString("sourceRoot"),
            Boolean.TRUE.equals(selected.opt("actualOriginalSourceOriginatedByNativeGeneration"))?"native learned source":"native structured source");
    }
    private void reviewChatGeneratedSource(AssistantConversation owner,AssistantConversation.Message original,AssistantConversation.Message reply,ControlGeneratedSourcePortfolio.Choice choice,AssistantConversation.Review review){
        if(!idle()||!review.matches(session.conversation))return;
        session.work.execute(()->{
            try{
                String pin=choice.pin();var candidate=currentChatGeneratedChoice(owner,original,reply,pin);
                java.util.List<GeneratedWorkFiles.Entry> entries=GeneratedWorkFiles.manifest(candidate.files());
                String[] labels=entries.stream().map(GeneratedWorkFiles.Entry::label).toArray(String[]::new);
                runOnUiThread(()->{
                    if(!alive||!idle()||!review.matches(session.conversation))return;
                    AlertDialog.Builder dialog=new AlertDialog.Builder(this).setTitle("Exact generated source · "+pin.substring(0,12))
                        .setItems(labels,(d,i)->{
                            if(!idle()||!review.matches(session.conversation)||i<0||i>=entries.size())return;
                            session.work.execute(()->{
                                try{
                                    var current=currentChatGeneratedChoice(owner,original,reply,pin);
                                    var file=GeneratedWorkFiles.manifest(current.files()).get(i);
                                    byte[] bytes=GeneratedWorkFiles.checkedBytes(file);String source=GeneratedWorkFiles.previewText(file,bytes);
                                    java.util.Arrays.fill(bytes,(byte)0);if(source==null)throw new SecurityException("Exact text preview unavailable");
                                    runOnUiThread(()->{if(alive&&idle()&&review.matches(session.conversation))showChatGeneratedFile(owner,original,reply,choice,review,file.path(),source);});
                                }catch(Exception changed){runOnUiThread(()->{if(alive)notice("Original generated file changed.");});}
                            });
                        }).setNegativeButton("Close",null);
                    if(Boolean.TRUE.equals(candidate.preview().opt("actualOriginalSourceOriginatedByNativeGeneration")))
                        dialog.setPositiveButton("Keep exact candidate in Work",(d,k)->reviewLearnedSourceArtifact(owner,original,reply,candidate.preview()));
                    else dialog.setPositiveButton("Continue in project",(d,k)->reviewChatGeneratedRepository(owner,original,reply,pin,review));
                    dialog.show();
                });
            }catch(Exception changed){runOnUiThread(()->{if(alive)notice("Original generated file inventory changed.");});}
        });
    }
    private void showChatGeneratedFile(AssistantConversation owner,AssistantConversation.Message original,AssistantConversation.Message reply,ControlGeneratedSourcePortfolio.Choice choice,AssistantConversation.Review review,String path,String source){
        if(!idle()||!review.matches(session.conversation))return;
        android.widget.LinearLayout body=DesignSystem.vertical(this);
        android.widget.TextView position=label("",12,muted,false),detail=label("",14,text,false);detail.setTextIsSelectable(true);detail.setTypeface(android.graphics.Typeface.MONOSPACE);
        body.addView(position);android.widget.LinearLayout paging=DesignSystem.horizontal(this);
        android.widget.Button previous=new android.widget.Button(this),next=new android.widget.Button(this);previous.setText("Previous");next.setText("Next");
        paging.addView(previous,new android.widget.LinearLayout.LayoutParams(0,-2,1));paging.addView(next,new android.widget.LinearLayout.LayoutParams(0,-2,1));body.addView(paging);body.addView(detail);
        java.util.ArrayList<Integer> offsets=new java.util.ArrayList<>();int[] start={0},end={0};
        Runnable refresh=()->{
            end[0]=GeneratedWorkFiles.pageEnd(source,start[0],32000);detail.setText(source.substring(start[0],end[0]));
            position.setText(source.isEmpty()?"Empty text file":"Source characters "+(start[0]+1)+"–"+end[0]+" of "+source.length());
            previous.setEnabled(!offsets.isEmpty());next.setEnabled(end[0]<source.length());
        };
        previous.setOnClickListener(v->{if(review.matches(session.conversation)&&!offsets.isEmpty()){start[0]=offsets.remove(offsets.size()-1);refresh.run();}});
        next.setOnClickListener(v->{if(review.matches(session.conversation)&&end[0]<source.length()){offsets.add(start[0]);start[0]=end[0];refresh.run();}});
        refresh.run();android.widget.ScrollView scroll=new android.widget.ScrollView(this);scroll.addView(body);
        new AlertDialog.Builder(this).setTitle(path).setView(scroll).setPositiveButton("Back to source",(x,k)->reviewChatGeneratedSource(owner,original,reply,choice,review)).setNegativeButton("Close",null).show();
    }
    private void reviewChatGeneratedRepository(AssistantConversation owner,AssistantConversation.Message original,AssistantConversation.Message reply,String pin,AssistantConversation.Review review){
        if(!idle()||!review.matches(session.conversation)||owner.project.isBlank()||"*".equals(owner.project))return;
        String project=owner.project;session.work.execute(()->{
            GeneratedRepositorySnapshot.Inventory inventory=null;
            try{var choice=currentChatGeneratedChoice(owner,original,reply,pin);inventory=GeneratedRepositorySnapshot.inspectConversation(choice.files(),owner.id,reply.id,pin);}catch(Exception changed){}
            final var ready=inventory;runOnUiThread(()->{
                if(!alive||!idle()||!review.matches(session.conversation)||!project.equals(owner.project))return;
                if(ready==null||ready.included()==0){notice("No eligible generated repository source remains.");return;}
                android.widget.LinearLayout form=DesignSystem.vertical(this);
                form.addView(label("Original project: "+project+"\n"+ready.included()+" exact textual files · "+(ready.rows().size()-ready.included())+" omitted",15,text,true));
                form.addView(label("Retain the selected generated source as a new candidate snapshot, then queue native repository indexing. No source executes, no Git revision or qualification claimed.",13,muted,false));
                android.widget.EditText moduleRoot=new android.widget.EditText(this);moduleRoot.setHint("Python import root (optional)");moduleRoot.setSingleLine(true);form.addView(moduleRoot);
                for(var row:ready.rows())form.addView(label(row.label(),12,row.included()?text:muted,false));
                android.widget.ScrollView scroll=new android.widget.ScrollView(this);scroll.addView(form);
                AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Retain exactly this source candidate?").setView(scroll)
                    .setNegativeButton("Cancel",null).setPositiveButton("Retain and index",null).create();
                dialog.setOnShowListener(d->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
                    if(!idle()||!review.matches(session.conversation)||!project.equals(owner.project))return;
                    try{
                        var modules=GeneratedRepositorySnapshot.modules(ready,moduleRoot.getText().toString().strip());
                        if(ready.largest()>RepositoryFolderIntake.currentStagingAllowance()||ready.bytes()>getNoBackupFilesDir().getUsableSpace()/2)throw new IllegalStateException("Insufficient source staging resources");
                        dialog.dismiss();retainChatGeneratedRepository(owner,original,reply,pin,project,review,ready,modules);
                    }catch(Exception invalid){moduleRoot.setError("Invalid import root or insufficient source staging resources");}
                }));dialog.show();
            });
        });
    }
    private void retainChatGeneratedRepository(AssistantConversation owner,AssistantConversation.Message original,AssistantConversation.Message reply,String pin,String project,AssistantConversation.Review review,GeneratedRepositorySnapshot.Inventory inventory,java.util.List<String> modules){
        if(!idle()||!review.matches(session.conversation)||!project.equals(owner.project))return;
        notice("Retaining exact generated source in the original project.");session.work.execute(()->{
            java.util.ArrayList<ControlRepositoryAcquisition.Selection> sources=new java.util.ArrayList<>();String submitted=null;boolean submissionStarted=false;
            try{
                if(!review.matches(session.conversation)||!project.equals(owner.project))throw new SecurityException("Original project changed");
                var choice=currentChatGeneratedChoice(owner,original,reply,pin);
                var actual=GeneratedRepositorySnapshot.inspectConversation(choice.files(),owner.id,reply.id,pin);
                if(!inventory.equals(actual))throw new SecurityException("Original generated source changed");
                var files=GeneratedWorkFiles.manifest(choice.files());ControlCognitionRuntime runtime=ControlCognitionRuntime.get(this);
                for(int i=0;i<inventory.rows().size();i++){
                    var row=inventory.rows().get(i);if(!row.included())continue;
                    if(!review.matches(session.conversation)||!project.equals(owner.project)||Thread.currentThread().isInterrupted())throw new InterruptedException("Original source review changed");
                    String source=GeneratedRepositorySnapshot.read(files.get(i),row);
                    JSONObject receipt=runtime.retainRepositoryFile(project,inventory.repository(),inventory.revision(),row.path(),source,row.sha256()),retained=receipt.optJSONObject("receipt");
                    if(!row.sha256().equals(receipt.opt("sha256"))||!"project".equals(receipt.opt("retention"))||retained==null||!Boolean.TRUE.equals(retained.opt("committed")))throw new SecurityException("Generated source retention not confirmed");
                    sources.add(new ControlRepositoryAcquisition.Selection(receipt.getString("source_id"),inventory.revision(),row.sha256(),row.path(),modules.get(i)));
                }
                if(sources.size()!=inventory.included()||!review.matches(session.conversation)||!project.equals(owner.project))throw new SecurityException("Incomplete reviewed source");
                if(reply.retainedGeneratedSource!=null){
                    var current=currentChatGeneratedChoice(owner,original,reply,pin);
                    if(!inventory.equals(GeneratedRepositorySnapshot.inspectConversation(current.files(),owner.id,reply.id,pin)))
                        throw new SecurityException("Original generated source withdrawn");
                }
                submissionStarted=true;submitted=runtime.submitRetainedRepository(project,inventory.repository(),inventory.revision(),java.util.List.copyOf(sources));
            }catch(Exception changed){}
            final String task=submitted;final boolean uncertain=submissionStarted;final int retained=sources.size();
            runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice(task!=null?"Exact generated candidate retained: "+retained+" files. Native repository indexing queued in Work.":uncertain?"Index submission unconfirmed. Inspect Work before retrying. Confirmed source files: "+retained:"Source continuation stopped. Confirmed individual files remain; no partial repository index queued. Confirmed: "+retained);});
        });
    }
    /** Use the very source bytes supplied by the ordinary native intelligence
     * in existing whole-project Work. The owner sees the exact artifact review
     * before it is retained; isolated compiler/acceptance is a separate review. */
    private void reviewLearnedSourceArtifact(AssistantConversation owner,AssistantConversation.Message original,AssistantConversation.Message reply,JSONObject candidate){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(original)||!owner.messages.contains(reply)||reply.nativeWholeProjectProposal==null)return;AssistantConversation.Review review=owner.review();
        try{String objective=candidate.getString("originalObjective");if(!objective.equals(original.text)&&!objective.equals(original.text.strip()))return;JSONObject exact=ControlWholeProjectGoal.exactLearnedSourceArtifact(candidate,objective);String candidatePin=ControlCognitiveTasks.requestSha256(exact);int files=exact.getJSONArray("generatedFiles").length();
            new AlertDialog.Builder(this).setTitle("Continue the exact generated source?").setMessage("Keep the "+files+" source files already generated by Control as the reviewed project candidate. This does not claim that they work or run a compiler, publish, or install anything. The existing independent compiler and behavior review remains separate.").setNegativeButton("Cancel",null).setPositiveButton("Keep exact candidate in Work",(d,k)->{
                if(!idle()||!review.matches(session.conversation))return;
                String project=owner.project;session.work.execute(()->{String id=null;try{
                    if(!review.matches(session.conversation)||!project.equals(owner.project))throw new SecurityException("Original project changed");
                    JSONObject proposal=currentChatGeneratedProposal(owner,original,reply),current=proposal==null?null:proposal.optJSONObject("reviewedLearnedSourceArtifact");
                    if(current==null||!candidatePin.equals(ControlCognitiveTasks.requestSha256(current)))
                        current=currentChatGeneratedChoice(owner,original,reply,exact.getString("actualSourceArtifactDigest")).preview();
                    if(!candidatePin.equals(ControlCognitiveTasks.requestSha256(current))||!review.matches(session.conversation)||!project.equals(owner.project))
                        throw new SecurityException("Original generated source changed");
                    ControlCognitionRuntime runtime=ControlCognitionRuntime.get(this);JSONObject selected=new JSONObject().put("reviewedLearnedSourceArtifact",exact);JSONObject scope=runtime.reviewWholeProjectGoal(project,objective,new JSONArray(),selected);id=runtime.submitWholeProjectGoal(scope);
                }catch(Exception unavailable){}final String queued=id;runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice(queued==null?"Exact generated source could not be admitted.":"Exact native-generated source retained in reviewed Work.");});});
            }).show();
        }catch(Exception invalid){notice("Exact original native source candidate unavailable.");}
    }
    private void developOriginalProject(AssistantConversation owner,AssistantConversation.Message message){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(message)||message.text.isBlank())return;AssistantConversation.Review review=owner.review();String objective=message.text;
        AssistantProjectSelection selection=message.reviewedSources;java.util.List<AssistantProjectSelection.RepositoryRef> repos=selection!=null&&selection.project.equals(owner.project)?selection.repositories:java.util.List.of();
        String[] options=repos.isEmpty()?new String[]{"Construct from the original objective","Use an independently authored assessment document","Use original service contracts"}:new String[]{"Construct with the exact selected repository sources","Construct from objective alone","Use an independently authored assessment document","Use original service contracts"};
        new AlertDialog.Builder(this).setTitle("Develop original software project").setItems(options,(dialog,index)->{
            if(!idle()||!review.matches(session.conversation))return;
            if(index==options.length-1){reviewOriginalProjectServices(owner,review,objective);return;}
            boolean selectedRepos=!repos.isEmpty()&&index==0,assessment=index==options.length-2;
            if(selectedRepos){new AlertDialog.Builder(this).setTitle("Use the original reviewed sources?").setMessage("The local native intelligence derives the architecture and source candidate from the original objective and these exact repository snapshots. Originals stay unchanged; no app is installed or published.").setNegativeButton("Cancel",null).setPositiveButton("Develop project",(d,k)->{
                if(!idle()||!review.matches(session.conversation))return;session.work.execute(()->{String id=null;try{JSONArray selected=new JSONArray();for(AssistantProjectSelection.RepositoryRef repo:repos)selected.put(new JSONObject().put("taskId",repo.taskId()).put("snapshotDigest",repo.snapshotDigest()));id=ControlCognitionRuntime.get(this).submitIndexedWholeProjectGoal(owner.project,owner.id,objective,selected);}catch(Exception unavailable){}final String queued=id;runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice(queued==null?"Original reviewed project sources are unavailable.":"Whole-project software development queued in Work.");});});
                }).show();return;}
            if(!assessment){startOriginalProject(owner,review,objective,null);return;}
            session.work.execute(()->{JSONArray docs=null;try{docs=ControlCognitionRuntime.get(this).sourceSystemInventionChoices(owner.project);}catch(Exception unavailable){}final JSONArray ready=docs;runOnUiThread(()->{if(!alive||!idle()||!review.matches(session.conversation))return;if(ready==null||ready.length()==0){notice("No separately retained original assessment document is available.");return;}try{String[] names=new String[ready.length()];for(int j=0;j<names.length;j++)names[j]=ready.getJSONObject(j).getString("name");new AlertDialog.Builder(this).setTitle("Choose the separate original expected behavior").setItems(names,(d,j)->{try{startOriginalProject(owner,review,objective,ready.getJSONObject(j));}catch(Exception changed){notice("Original assessment document changed.");}}).setNegativeButton("Cancel",null).show();}catch(Exception unavailable){notice("Original assessment choices unavailable.");}});});
        }).setNegativeButton("Cancel",null).show();
    }
    private void reviewOriginalProjectServices(AssistantConversation owner,AssistantConversation.Review review,String objective){
        if(!idle()||!review.matches(session.conversation))return;
        session.work.execute(()->{
            JSONArray docs=null;try{docs=ControlCognitionRuntime.get(this).sourceSystemInventionChoices(owner.project);}catch(Exception unavailable){}
            final JSONArray ready=docs;runOnUiThread(()->{
                if(!alive||!idle()||!review.matches(session.conversation))return;
                if(ready==null||ready.length()==0){notice("Retain the original OpenAPI or service definitions in this project first.");return;}
                try{
                    String[] names=new String[ready.length()];boolean[] checked=new boolean[ready.length()];
                    for(int i=0;i<names.length;i++)names[i]=ready.getJSONObject(i).getString("name");
                    new AlertDialog.Builder(this).setTitle("Choose the exact original service definitions").setMultiChoiceItems(names,checked,(d,j,on)->checked[j]=on)
                        .setNegativeButton("Cancel",null).setPositiveButton("Review project",(d,j)->{
                            if(!idle()||!review.matches(session.conversation))return;
                            try{
                                JSONArray selected=new JSONArray(),remaining=new JSONArray();
                                for(int k=0;k<checked.length;k++)if(checked[k])selected.put(ready.getJSONObject(k));else remaining.put(ready.getJSONObject(k));
                                if(selected.length()==0||selected.length()>8){notice("Choose one to eight distinct original service definitions.");return;}
                                JSONObject reviewDocs=new JSONObject();
                                if(selected.length()==1)reviewDocs.put("reviewedServiceContractDocument",selected.getJSONObject(0));
                                else reviewDocs.put("reviewedServiceContractDocuments",selected);
                                if(selected.length()>1&&remaining.length()==0){startOriginalProjectWithDocs(owner,review,objective,reviewDocs);return;}
                                if(remaining.length()==0){notice("A single-service workflow needs a separate original independently authored effect assessment.");return;}
                                String[] labels=new String[remaining.length()];for(int k=0;k<labels.length;k++)labels[k]=remaining.getJSONObject(k).getString("name");
                                AlertDialog.Builder acceptance=new AlertDialog.Builder(this).setTitle("Select independent original workflow evidence").setItems(labels,(d2,k)->{
                                    try{reviewDocs.put(selected.length()==1?"independentEffectWorkflowDocument":"independentMultiResourceWorkflowDocument",remaining.getJSONObject(k));startOriginalProjectWithDocs(owner,review,objective,reviewDocs);}
                                    catch(Exception changed){notice("The original service assessment changed.");}
                                }).setNegativeButton("Cancel",null);
                                if(selected.length()>1)acceptance.setNeutralButton("Construct without assessment",(d2,k)->startOriginalProjectWithDocs(owner,review,objective,reviewDocs));
                                acceptance.show();
                            }catch(Exception changed){notice("Original service source choices changed.");}
                        }).show();
                }catch(Exception changed){notice("Original service source choices are unavailable.");}
            });
        });
    }
    private void startOriginalProject(AssistantConversation owner,AssistantConversation.Review review,String objective,JSONObject independent){
        try{JSONObject docs=new JSONObject();if(independent!=null)docs.put("independentEvaluationDocument",independent);startOriginalProjectWithDocs(owner,review,objective,docs);}
        catch(Exception changed){notice("Original assessment document changed.");}
    }
    private void startOriginalProjectWithDocs(AssistantConversation owner,AssistantConversation.Review review,String objective,JSONObject docs){
        if(!idle()||!review.matches(session.conversation))return;
        new AlertDialog.Builder(this).setTitle("Construct original software?").setMessage("Control will derive requirements and construct source from your original objective. It will keep unsupported or unclear requirements unresolved rather than invent a successful result. No publication or installation.").setNegativeButton("Cancel",null).setPositiveButton("Construct",(d,k)->{
            if(!idle()||!review.matches(session.conversation))return;session.work.execute(()->{String id=null;try{ControlCognitionRuntime runtime=ControlCognitionRuntime.get(this);JSONObject scope=runtime.reviewWholeProjectGoal(owner.project,objective,new JSONArray(),docs);id=runtime.submitWholeProjectGoal(scope);}catch(Exception unavailable){}final String queued=id;runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice(queued==null?"Whole-project objective could not be admitted.":"Whole-project software development queued in Work.");});});
        }).show();
    }
    private void reviewOrdinaryFailure(AssistantConversation owner,AssistantConversation.Message reply){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(reply))return;int index=owner.messages.indexOf(reply);if(index<1||!"user".equals(owner.messages.get(index-1).role))return;
        AssistantConversation.Message original=owner.messages.get(index-1);AssistantConversation.Review review=owner.review();java.util.ArrayList<AssistantConversation.Message> corrections=new java.util.ArrayList<>();java.util.ArrayList<String> labels=new java.util.ArrayList<>();
        if(java.util.Set.of("failed","unresolved").contains(reply.state)){corrections.add(null);labels.add("unresolved".equals(reply.state)?"The actual unresolved objective (no assumed expected answer)":"The actual failed reply");}
        for(int i=index+1;i<owner.messages.size();i++){AssistantConversation.Message m=owner.messages.get(i);if(!"user".equals(m.role)||m.text.isBlank())continue;corrections.add(m);String t=m.text;labels.add(t.length()>160?t.substring(0,157)+"…":t);}
        if(corrections.isEmpty()){notice("Send your correction in this conversation, then review the original reply to investigate its cause.");return;}
        new AlertDialog.Builder(this).setTitle("Select the actual correction or failure").setItems(labels.toArray(new String[0]),(d,i)->{
            if(!idle()||!review.matches(session.conversation))return;try{
                JSONObject selection=new JSONObject().put("originalRequestId",original.id).put("actualReplyId",reply.id).put("selectedCorrectionId",corrections.get(i)==null?"":corrections.get(i).id).put("reviewActualControlBuiltSource",true);
                // Replay contiguous exact prior ordinary text turns when
                // available. Do not reconstruct withdrawn visual/tool sources.
                int start=index-1;for(int at=index-3;at>=0&&index-1-at<=16;at-=2){AssistantConversation.Message u=owner.messages.get(at),r=owner.messages.get(at+1);if(!"user".equals(u.role)||!"assistant".equals(r.role)||!"completed".equals(r.state)||r.visual||r.actionRecord!=null||r.reviewedEvidence||!u.sourceId.isEmpty()||u.reviewedSources!=null)break;start=at;}
                if(start<index-1)selection.put("selectedReplayPrefixStartId",owner.messages.get(start).id);
                new AlertDialog.Builder(this).setTitle("Investigate Control's unresolved objective or failure?").setMessage("Replay the exact original text and retained prior context locally, then investigate Control’s actual built implementation. If one exact source repair scope is identified, Control will prepare an isolated source candidate; if there are competing scopes it will ask. No message bodies are retained in the repair basis. No build, installation or activation is authorized.").setNegativeButton("Cancel",null).setPositiveButton("Investigate & prepare",(dd,k)->{
                    if(!idle()||!review.matches(session.conversation))return;if(corrections.get(i)!=null&&ControlAssistantPreferences.saveHistory(this))try{owner.retainExplicitReplyCorrection(reply,corrections.get(i));session.save(this);}catch(Exception invalid){notice("The original correction or reply changed.");return;}notice("Investigating the original reply and Control's source.");session.work.execute(()->{JSONObject outcome=null;try{outcome=ControlCognitionRuntime.get(this).reviewOrdinaryCognitionFailure(owner.project,owner.id,selection);}catch(Exception unavailable){}final JSONObject ready=outcome;
                        runOnUiThread(()->{if(!alive||!idle()||!review.matches(session.conversation))return;if(ready==null){notice("The original conversation or self-source investigation is unavailable.");return;}try{JSONObject agenda=ready.getJSONObject("originalSourceDiagnosis");JSONArray candidates=agenda.getJSONObject("body").getJSONArray("candidateCrossComponentRepairObjectives");if(candidates.length()==0){notice("The original failure is retained, but no source repair objective has been independently located yet.");return;}if(candidates.length()==1){queueOrdinaryFailureRepair(owner,review,selection,ready,agenda,candidates.getJSONObject(0));return;}String[] choices=new String[candidates.length()];for(int c=0;c<candidates.length();c++)choices[c]=candidates.getJSONObject(c).getString("repairObjective");
                            String replayState=ready.getJSONObject("actualIsolatedReplay").optString("state");new AlertDialog.Builder(this).setTitle("Review source repair objectives · "+replayState.replace('_',' ')).setItems(choices,(picker,choice)->{
                                if(!idle()||!review.matches(session.conversation))return;try{queueOrdinaryFailureRepair(owner,review,selection,ready,agenda,candidates.getJSONObject(choice));}catch(Exception changed){notice("Original repair proposal changed.");}
                            }).setNegativeButton("Close",null).show();}catch(Exception changed){notice("The native failure diagnosis is unavailable.");}});});
                }).show();
            }catch(Exception changed){notice("Select the exact original correction again.");}
        }).setNegativeButton("Cancel",null).show();
    }
    private void queueOrdinaryFailureRepair(AssistantConversation owner,AssistantConversation.Review review,JSONObject selection,JSONObject replay,JSONObject agenda,JSONObject candidate)throws Exception{
        String selected=candidate.getString("repairProposalDigest"),failure=replay.getString("reviewedFailureDigest"),diagnosis=agenda.getString("digest");
        if(!idle()||!review.matches(session.conversation)||!NexusLibraryProtocol.sha(selected)||!NexusLibraryProtocol.sha(failure)||!NexusLibraryProtocol.sha(diagnosis))return;
        session.work.execute(()->{String id=null;try{id=ControlCognitionRuntime.get(this).submitOrdinaryFailureSourceRepair(owner.project,owner.id,selection,failure,diagnosis,selected);}catch(Exception changed){}final String queued=id;runOnUiThread(()->{if(alive&&review.matches(session.conversation))notice(queued==null?"The exact repair basis is no longer available.":"Self-evolution is deriving an isolated source candidate from the original failure in Work.");});});
    }

    private void reviewLocalWorkProgress(AssistantConversation owner,AssistantConversation.Message message){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(message)||message.reviewedLocalWorkRoot.isBlank())return;
        AssistantConversation.Review review=owner.review();String root=message.reviewedLocalWorkRoot,project=owner.project;
        session.work.execute(()->{
            JSONArray rows=null;
            try{rows=ControlCognitionRuntime.get(this).reviewedLocalWorkProgress(project,owner.id,root);}
            catch(Exception unavailable){/* exact original Work is unavailable */}
            final JSONArray observed=rows;
            runOnUiThread(()->{
                if(!alive||!idle()||!review.matches(session.conversation)||!root.equals(message.reviewedLocalWorkRoot))return;
                if(observed==null){notice("Engineering Work status could not be checked.");return;}
                if(observed.length()==0){notice("No current engineering Work for that objective. The original source may have been withdrawn.");return;}
                StringBuilder details=new StringBuilder();int ready=0;JSONObject learning=null;java.util.ArrayList<JSONObject> isolated=new java.util.ArrayList<>();
                for(int i=0;i<observed.length();i++){
                    JSONObject row=observed.optJSONObject(i);if(row==null)continue;if(details.length()>0)details.append("\n\n");
                    details.append(row.optString("name")).append(": ").append(row.optString("status").replace('_',' '));
                    if(row.optBoolean("reviewable")){ready++;details.append(" · ").append(row.optString("reportedState"));}
                    JSONObject focus=row.optJSONObject("objectiveFocus");if(focus!=null)details.append(" · ").append(focus.optInt("directEntryCount")).append(" source matches / ").append(focus.optInt("affectedEntryCount")).append(" affected entries");
                    if(row.optJSONObject("workflowLearning")!=null)learning=row.optJSONObject("workflowLearning");
                    JSONObject draft=row.optJSONObject("isolatedDraft");
                    if(draft!=null){
                        details.append("\nIsolated draft: ").append(draft.optString("status").replace('_',' '));
                        if(draft.optBoolean("reviewable"))isolated.add(draft);
                    }
                }
                final JSONObject learned=learning;
                if(learned!=null)details.append("\n\nWorkflow learning: ").append(learned.optString("status").replace('_',' '))
                    .append(learned.optBoolean("reviewable")?" · assessed hypothesis available":"");
                AlertDialog.Builder dialog=new AlertDialog.Builder(this).setTitle("Engineering Work progress").setMessage(details.toString()).setNegativeButton("Close",null);
                if(ready>0)dialog.setPositiveButton("Use reviewed results",(d,w)->{
                    if(isolated.isEmpty()){
                        if(idle()&&session.attachLocalWorkResults(this,review,message,observed)){render();composer.requestFocus();}
                        else notice("The conversation or Work selection changed. Review it again.");
                        return;
                    }
                    String[] choices=new String[isolated.size()+1];choices[0]="Original Work results";
                    for(int i=0;i<isolated.size();i++)choices[i+1]="Compare isolated draft: "+isolated.get(i).optJSONObject("candidate").optString("name");
                    new AlertDialog.Builder(this).setTitle("Continue engineering in Chat").setItems(choices,(picker,choice)->{
                        if(!idle())return;
                        boolean attached=choice==0?session.attachLocalWorkResults(this,review,message,observed):
                            session.attachIsolatedDraft(this,review,message,isolated.get(choice-1));
                        if(attached){render();composer.requestFocus();}else notice("The conversation or original source selection changed. Review it again.");
                    }).setNegativeButton("Cancel",null).show();
                });
                if(learned!=null&&learned.optBoolean("reviewable"))dialog.setNeutralButton("Use learned workflow",(d,w)->{
                    if(idle()&&session.attachLearnedWorkflow(this,review,message,learned)){render();composer.requestFocus();}
                    else notice("The workflow candidate changed. Review it again.");
                });
                else if(learned==null&&ready>=3)dialog.setNeutralButton("Learn workflow",(d,w)->{
                    if(!idle()||!review.matches(session.conversation))return;
                    new AlertDialog.Builder(this).setTitle("Learn from actual Work results?")
                        .setMessage("Use independent original repository receipts to acquire a reusable workflow hypothesis. Hold one exact source-disjoint result out of learning for assessment. No files are modified, no model is activated, and no action is authorized by the candidate.")
                        .setNegativeButton("Cancel",null).setPositiveButton("Learn locally",(confirm,which)->{
                            if(!session.learnReviewedWorkflow(this,review,message,observed))notice("Exact current Work results are required.");
                        }).show();
                });
                dialog.show();
            });
        });
    }
    private void reviewMechanismAcquisition(AssistantConversation owner,AssistantConversation.Message message){
        if(!idle())return;
        AssistantSession.ReviewedAcquisitionLease lease=session.reviewedAcquisitionLease(owner,message);
        if(lease==null||lease.repositories().isEmpty())return;
        ControlReviewedLocalWork.Capability local=lease.localWork()?ControlReviewedLocalWork.capability(lease.localWorkPlan()):null;
        if(lease.localWork()&&local==null)return;
        boolean multiple=lease.repositories().size()>1;
        String[] names=new String[lease.repositories().size()+(multiple?1:0)];
        if(multiple)names[0]=lease.localWork()?"All reviewed repositories":"All reviewed repositories, as needed";
        for(int i=0;i<lease.repositories().size();i++)names[i+(multiple?1:0)]=lease.repositories().get(i).name();
        int[] selected={0};
        new AlertDialog.Builder(this).setTitle(lease.localWork()?local.title():"Acquire additional native mechanisms")
            .setSingleChoiceItems(names,0,(d,i)->selected[0]=i)
            .setNegativeButton("Cancel",null).setPositiveButton(lease.localWork()?"Review local Work":"Review acquisition",(d,w)->{
                if(!idle()||lease!=session.reviewedAcquisitionLease(owner,message))return;
                java.util.List<AssistantProjectSelection.RepositoryRef> chosen=multiple&&selected[0]==0?lease.repositories():
                    java.util.List.of(lease.repositories().get(selected[0]-(multiple?1:0)));
                String label=chosen.size()==1?chosen.get(0).name():chosen.size()+" exact reviewed repository snapshots";
                String details=lease.localWork()?local.description()+"\n\nTyped arguments: "+lease.localWorkPlan().optJSONObject("inputs")+"\n\nOnly the chosen exact snapshots are used. No files are modified or published.":
                    "Search original source contracts, extend the reviewed model candidate, and retry the original typed objective locally. "+
                    (chosen.size()>1?"If the goal remains unresolved, continue automatically through the remaining approved snapshots. ":"")+
                    "Its typed inputs and criteria are retained in encrypted Native work. No files are modified, no external service is contacted, and no model is automatically activated.";
                java.util.function.Consumer<Boolean> enqueue=learnWhenReady->{
                        if(!idle()||!session.beginReviewedAcquisition(owner,message,lease))return;
                        session.work.execute(()->{
                            int queued=0,blocked=0;boolean learningAuthorized=false;
                            try{
                                JSONArray approved=new JSONArray();
                                for(AssistantProjectSelection.RepositoryRef repository:chosen)
                                    approved.put(new JSONObject().put("taskId",repository.taskId()).put("snapshotDigest",repository.snapshotDigest()));
                                if(lease.current(getApplicationContext())){
                                    ControlCognitionRuntime runtime=ControlCognitionRuntime.get(this);
                                    if(lease.localWork()){
                                        JSONObject receipt=runtime.submitReviewedLocalWork(lease.project(),lease.conversation(),approved,lease.nativeContext(),
                                            lease.validation().durableProjectPins(),lease.validation().durableWorkPins(),lease.localWorkPlan(),Boolean.TRUE.equals(learnWhenReady));
                                        queued=receipt.getJSONArray("queued").length();blocked=receipt.getJSONArray("blocked").length();learningAuthorized=receipt.optBoolean("workflowLearningAuthorized");
                                    }else{
                                        String id=runtime.submitReviewedMechanismAcquisitionSequence(lease.project(),lease.conversation(),approved,lease.nativeContext(),
                                            lease.validation().durableProjectPins(),lease.validation().durableWorkPins());
                                        queued=id.isEmpty()?0:1;
                                    }
                                }
                            }catch(Exception unavailable){/* No stale candidate or source is substituted. */}
                            int completedQueue=queued,notQueued=blocked;boolean learning=learningAuthorized;
                            runOnUiThread(()->{
                                session.finishReviewedAcquisition(lease,completedQueue>0);
                                if(!alive||session.conversation!=owner)return;
                                if(completedQueue==0){notice(lease.localWork()?"No local Work was queued. Review the capability and exact snapshots again.":"Source acquisition was not started. Review the current repository and model again.");return;}
                                notice(lease.localWork()?completedQueue+" local Work objective(s) queued"+(notQueued>0?"; "+notQueued+" could not be queued.":".")+
                                    (learning&&notQueued==0?" Independent workflow learning will begin when the exact Work set settles.":""):
                                    "Source acquisition queued in Native work. Review the resulting candidate before use.");
                                startActivity(ControlCognitionActivity.overviewIntent(this));
                            });
                        });
                };
                boolean canLearn=lease.localWork()&&chosen.size()>=3;
                AlertDialog.Builder confirmation=new AlertDialog.Builder(this).setTitle(lease.localWork()?"Start local engineering Work?":"Start local acquisition?")
                    .setMessage(label+"\n\n"+details+(canLearn?"\n\nYou can also authorize one local workflow learning candidate after the approved source-disjoint results settle. One original result is held out; no model is activated.":""))
                    .setNegativeButton("Cancel",null).setPositiveButton(lease.localWork()?"Queue Work":"Start acquisition",(confirm,which)->enqueue.accept(false));
                if(canLearn)confirmation.setNeutralButton("Queue & learn",(confirm,which)->enqueue.accept(true));
                confirmation.show();
            }).show();
    }
    private void reviewResearch(AssistantConversation owner,AssistantConversation.Message message,String query){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(message))return;
        AssistantSession.ReviewedResearchLease lease=session.reviewedResearchLease(owner,message);
        if(message.reviewedEvidence&&(lease==null||!query.equals(lease.query())))return;
        new AlertDialog.Builder(this).setTitle("Review external web search")
            .setMessage("Send only these search terms to the Browser's configured provider?\n\n"+query+
                "\n\nPin relevant pages to the encrypted research board to use captured evidence. No search has run yet.")
            .setNegativeButton("Cancel",null).setPositiveButton("Search",(d,w)->{
                if(!idle()||session.conversation!=owner||!owner.messages.contains(message))return;
                if(lease==null){startActivity(new Intent(this,BrowserActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)
                    .putExtra("assistant_search_query",query));return;}
                // Recheck the same reviewed source and model revision after
                // owner approval, before handing these exact terms to Browser.
                if(!lease.equals(session.reviewedResearchLease(owner,message)))return;
                session.work.execute(()->{
                    boolean current=lease.current(getApplicationContext());
                    runOnUiThread(()->{
                        if(!alive||!idle()||session.conversation!=owner||!owner.messages.contains(message)||
                            !lease.equals(session.reviewedResearchLease(owner,message)))return;
                        if(!current){notice("Reviewed evidence changed. No search was started.");return;}
                        startActivity(new Intent(this,BrowserActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)
                            .putExtra("assistant_search_query",query));
                    });
                });
            }).show();
    }
    private void interpretReceipt(AssistantConversation owner,AssistantConversation.Message message){
        if(!readyForConversationTurn()||session.conversation!=owner||message.actionRecord==null)return;
        String id=message.actionRecord.requestId;
        // A new local inference turn interprets existing evidence only. No
        // new app action, re-dispatch or automatic permission is granted.
        session.send(this,"Review plugin receipt "+id);
    }
    private void reviewPartnerCancellation(AssistantConversation owner,AssistantConversation.Message message){
        AssistantActionRecord reviewed=message.actionRecord;
        if(!idle()||session.conversation!=owner||!owner.messages.contains(message)||reviewed==null||
                !reviewed.canRequestCancellation()||AppBridge.cancellationClaimed(this,reviewed.requestId))return;
        new AlertDialog.Builder(this).setTitle("Request cancellation?")
            .setMessage(reviewed.appPackage+" / "+reviewed.action+"\n"+reviewed.requestId+
                "\n\nThe owning app decides whether this operation can still be stopped.")
            .setNegativeButton("Keep running",null).setPositiveButton("Request cancellation",(d,w)->{
                if(idle())session.cancelPartner(this,owner,message,reviewed.requestId);
            }).show();
    }
    private void reviewAction(AssistantConversation owner,AssistantConversation.Message message,JSONObject proposal){
        reviewAction(owner,message,proposal,()->alive&&session.conversation==owner&&owner.messages.contains(message));
    }
    private boolean reviewAction(AssistantConversation owner,AssistantConversation.Message message,JSONObject proposal,java.util.function.BooleanSupplier current){
        if(!current.getAsBoolean()||!idle()||session.conversation!=owner||message.actionRecord!=null||!session.nativeActionProposalCurrent(message,proposal)||
            message.reviewedEvidence&&session.reviewedActionLease(owner,message,proposal)==null)return false;
        new AlertDialog.Builder(this).setTitle("Review application action").setMessage(proposal.optString("package")+"\n"+proposal.optString("action")+"\n\n"+proposal.optJSONObject("payload").toString())
            .setNegativeButton("Cancel",null).setPositiveButton("Authorize once",(d,w)->{
                if(!current.getAsBoolean()){notice("The response or interface values changed. Nothing was submitted.");return;}
                try{session.authorize(this,owner,message,proposal);}
                catch(IllegalArgumentException invalid){notice("Invalid application action proposal; not submitted.");}
            }).show();
        return true;
    }
}
