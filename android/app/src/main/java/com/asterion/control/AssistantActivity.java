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
import android.provider.OpenableColumns;
import android.database.Cursor;
import android.speech.RecognizerIntent;
import android.speech.tts.TextToSpeech;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.widget.EditText;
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
    private final AssistantSession session=AssistantSession.INSTANCE;
    private final Runnable observer=this::render;
    private LinearLayout root,body;
    private ScrollView transcript;
    private TextView title,status,send,model,project,selectedDocument;
    private EditText composer;
    private int bg,text,muted,panel,accent,edge;
    private TextToSpeech speech;
    private boolean speechReady=false;
    private android.speech.SpeechRecognizer dictation;
    private long dictationGeneration;
    private AssistantConversation dictationOwner;
    private boolean dictationPermissionPending;
    private String draft="";
    private long drawnRevision=-1;
    private String drawnConversation="";
    private boolean drawnRunning=false;
    private int drawnCount=-1;
    private LinearLayout liveAnswer;
    private String liveText="";
    private boolean alive=true;
    private String pendingSourceProject;
    private int dp(int x){return DesignSystem.dp(this,x);}
    private void addActionStrip(LinearLayout parent,LinearLayout actions){
        android.widget.HorizontalScrollView scroll=new android.widget.HorizontalScrollView(this);
        scroll.setHorizontalScrollBarEnabled(false);scroll.addView(actions);
        parent.addView(scroll,new LinearLayout.LayoutParams(-1,-2));
    }
    private void confirmDraftChange(Runnable change){
        if(!idle())return;
        if(composer.length()==0){change.run();return;}
        new AlertDialog.Builder(this).setTitle("Discard unsent draft?")
            .setMessage("The draft belongs to this conversation and will not be sent or moved to another conversation.")
            .setPositiveButton("Discard draft",(d,w)->{if(idle())change.run();}).setNegativeButton("Stay here",null).show();
    }
    private boolean preserveBeforeSwitch(){
        session.save(this);
        if(!session.persistenceIssue.isEmpty()){notice("History could not be saved. Conversation retained.");return false;}
        return true;
    }
    private void showConversation(AssistantConversation target){
        session.conversation=target;session.status="";composer.setText("");
        android.content.SharedPreferences.Editor last=getSharedPreferences("control",MODE_PRIVATE).edit();
        if(ControlAssistantPreferences.saveHistory(this)&&(!target.messages.isEmpty()||!target.pendingSourceId.isEmpty()))
            last.putString("assistant_last_conversation",target.id);
        else last.remove("assistant_last_conversation");
        last.apply();render();
    }
    private TextView label(String value,int size,int color,boolean bold){return DesignSystem.text(this,value,size,color,bold);}
    private TextView control(String name,Runnable action){
        TextView v=label(name,14,text,true);v.setGravity(Gravity.CENTER);v.setMinWidth(dp(48));v.setMinHeight(dp(48));
        v.setPadding(dp(12),dp(8),dp(12),dp(8));v.setContentDescription(name);
        DesignSystem.clickable(v,this,panel,0,12);v.setOnClickListener(w->action.run());return v;
    }
    @Override public void onCreate(Bundle state){super.onCreate(state);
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
        bar.addView(control("History",this::history));
        title=label("",19,text,true);title.setSingleLine(true);title.setEllipsize(android.text.TextUtils.TruncateAt.END);
        title.setPadding(dp(12),0,dp(8),0);title.setMinHeight(dp(48));title.setGravity(Gravity.CENTER_VERTICAL);
        title.setOnClickListener(v->rename());title.setContentDescription("Rename conversation");bar.addView(title,new LinearLayout.LayoutParams(0,-2,1));
        bar.addView(control("New",this::newConversation));root.addView(bar);
        LinearLayout meta=DesignSystem.horizontal(this);meta.setPadding(dp(16),0,dp(16),dp(8));
        project=control("General",this::changeProject);project.setSingleLine(true);project.setEllipsize(android.text.TextUtils.TruncateAt.END);meta.addView(project,new LinearLayout.LayoutParams(0,-2,1));
        model=control("",this::modelSettings);model.setSingleLine(true);model.setEllipsize(android.text.TextUtils.TruncateAt.END);meta.addView(model,new LinearLayout.LayoutParams(0,-2,1));root.addView(meta);
        body=DesignSystem.vertical(this);transcript=new ScrollView(this);transcript.setFillViewport(true);
        body.setPadding(dp(20),dp(8),dp(20),dp(20));transcript.addView(body);
        root.addView(transcript,new LinearLayout.LayoutParams(-1,0,1));
        status=label("",12,muted,false);status.setPadding(dp(20),dp(6),dp(20),dp(6));status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);root.addView(status);
        LinearLayout box=DesignSystem.vertical(this);box.setPadding(dp(14),dp(8),dp(14),dp(10));
        selectedDocument=control("",()->{
            if(!idle())return;
            session.conversation.selectSource("","");session.save(this);render();
        });
        box.addView(selectedDocument);
        composer=new EditText(this);composer.setTextColor(text);composer.setTextSize(16);composer.setHintTextColor(muted);composer.setHint("Message Asterion");
        composer.setMaxLines(7);composer.setMinLines(1);composer.setPadding(dp(14),dp(12),dp(14),dp(12));
        composer.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE|android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
        composer.setBackground(DesignSystem.shape(this,panel,edge,18));box.addView(composer,new LinearLayout.LayoutParams(-1,-2));
        LinearLayout actions=DesignSystem.horizontal(this);actions.addView(control("Attach",this::attach));actions.addView(control("Voice",this::voice));
        View space=new View(this);actions.addView(space,new LinearLayout.LayoutParams(0,1,1));
        send=control("Send",()->{if(session.conversation.running()||session.importingModel())session.cancel();else submit();});send.setTextColor(accent);actions.addView(send);box.addView(actions);root.addView(box);
        if(state!=null&&session.conversation.id.equals(state.getString("draft_conversation",""))){draft=state.getString("draft","");composer.setText(draft);}
        speech=new TextToSpeech(this,result->{speechReady=result==TextToSpeech.SUCCESS;});
        session.listeners.add(observer);render();
        Intent incoming=getIntent();
        String researchTerm=incoming.getStringExtra("research_term");
        java.util.ArrayList<String> researchIds=incoming.getStringArrayListExtra("research_ids"),
            researchDigests=incoming.getStringArrayListExtra("research_digests");
        incoming.removeExtra("research_term");incoming.removeExtra("research_ids");incoming.removeExtra("research_digests");
        incoming.removeExtra("research_draft"); // Discard legacy untrusted pasted source text.
        if(state==null&&researchTerm!=null){
            try{offerResearchDraft(new AssistantResearchSelection(researchTerm,researchIds,researchDigests));}
            catch(IllegalArgumentException invalid){notice("Invalid reviewed research selection.");}
            return;
        }
        String previous=getSharedPreferences("control",MODE_PRIVATE).getString("assistant_last_conversation","");
        if(state==null&&session.conversation.messages.isEmpty()&&composer.length()==0&&!previous.isEmpty()&&ControlAssistantPreferences.saveHistory(this)){
            final String emptyId=session.conversation.id;
            session.work.execute(()->{try{AssistantConversation saved=ControlAssistantMemory.loadConversation(this,previous);
                runOnUiThread(()->{if(alive&&session.conversation.id.equals(emptyId)&&session.conversation.messages.isEmpty()&&composer.length()==0&&!session.busy()){session.conversation=saved;render();}});
            }catch(Exception ignored){}});
        }
    }
    private void offerResearchDraft(AssistantResearchSelection selection){
        if(!idle()||composer.length()>0){notice("Research handoff unavailable while a draft or response is active.");return;}
        new AlertDialog.Builder(this).setTitle("Review browser research in new conversation")
            .setMessage("Open a new Browser Research conversation and load the comparison draft? The existing conversation is retained if encrypted history is enabled. Nothing is sent automatically.")
            .setPositiveButton("Prepare draft",(d,w)->{
                if(!idle()||composer.length()>0)return;
                session.save(this);
                if(!session.persistenceIssue.isEmpty()){notice("Existing conversation could not be saved; handoff cancelled.");return;}
                session.conversation=new AssistantConversation();session.conversation.project=BrowserResearchText.PROJECT;
                session.conversation.researchSelection=selection;
                session.status="";composer.setText(selection.prompt());session.save(this);session.changed();
            }).setNegativeButton("Cancel",null).show();
    }
    @Override protected void onSaveInstanceState(Bundle state){state.putString("draft",composer.getText().toString());state.putString("draft_conversation",session.conversation.id);super.onSaveInstanceState(state);}
    @Override protected void onPause(){stopDictation();if(speech!=null)speech.stop();super.onPause();}
    @Override protected void onDestroy(){alive=false;stopDictation();dictationOwner=null;session.listeners.remove(observer);if(speech!=null){speech.stop();speech.shutdown();}super.onDestroy();}
    private void submit(){
        if(!idle())return;
        String prompt=composer.getText().toString().trim();if(prompt.isEmpty())return;
        try{
            boolean symbolic=session.conversation.pendingSourceId.isEmpty()&&session.conversation.researchSelection==null&&AssistantCompute.explicit(prompt);
            boolean arithmetic=session.conversation.pendingSourceId.isEmpty()&&session.conversation.researchSelection==null&&AssistantCalculator.looksDirect(prompt);
            boolean inventory=session.conversation.pendingSourceId.isEmpty()&&session.conversation.researchSelection==null&&DocumentEvidence.asksForInventory(prompt);
            if(!inventory&&prompt.length()>(symbolic?AssistantCompute.LIMIT+64:arithmetic?640:OnDeviceModelProfile.read(this).inputChars)){
                notice("This message exceeds the current input budget. Attach a shorter excerpt.");return;
            }
        }
        catch(Exception e){notice("The installed model configuration could not be read.");return;}
        composer.setText("");session.send(this,prompt);
    }
    private void render(){
        if(!alive)return;
        AssistantConversation c=session.conversation;
        if(ControlAssistantPreferences.saveHistory(this)&&(!c.messages.isEmpty()||!c.pendingSourceId.isEmpty()))getSharedPreferences("control",MODE_PRIVATE).edit().putString("assistant_last_conversation",c.id).apply();
        title.setText(c.title);project.setText(c.project+(c.researchSelection==null?"":" · "+c.researchSelection.ids.size()+" sources"));
        selectedDocument.setText(c.pendingSourceName+"   ×");
        selectedDocument.setContentDescription("Remove attached document "+c.pendingSourceName);
        selectedDocument.setVisibility(c.pendingSourceId.isEmpty()?View.GONE:View.VISIBLE);
        model.setText("On device · "+ControlAssistantPreferences.effort(this));
        send.setText(c.running()||session.importingModel()?"Stop":"Send");
        send.setEnabled(!session.busy()||c.running()||session.importingModel());
        status.setText(!session.persistenceIssue.isEmpty()?session.persistenceIssue:session.status);
        boolean atBottom=transcript.getChildCount()==0||body.getHeight()-transcript.getScrollY()-transcript.getHeight()<dp(120);
        boolean rebuild=!drawnConversation.equals(c.id)||drawnRevision!=c.revision||drawnCount!=c.messages.size()||drawnRunning!=c.running();
        if(rebuild){
            body.removeAllViews();liveAnswer=null;liveText="";
            if(c.messages.isEmpty()){
                TextView empty=label("Asterion Control",26,text,true);empty.setPadding(0,dp(60),0,dp(8));body.addView(empty);
                TextView local=label(ControlAssistantPreferences.saveHistory(this)?"On-device model · Encrypted history":"On-device model · History off",14,muted,false);body.addView(local);
            }
            if(c.researchSelection!=null){
                TextView selectedSources=control("Review "+c.researchSelection.ids.size()+" selected captures",()->reviewSelectedResearch(c));
                body.addView(selectedSources);
            }
            for(int i=0;i<c.messages.size();i++){
                AssistantConversation.Message m=c.messages.get(i);final int index=i;
                LinearLayout turn=DesignSystem.vertical(this);turn.setPadding(dp(14),dp(12),dp(14),dp(12));
                if(m.role.equals("user"))turn.setBackground(DesignSystem.shape(this,panel,0,16));
                TextView role=label(m.role.equals("user")?"You":m.visual?"Asterion · visual model":"Asterion",12,muted,true);turn.addView(role);
                boolean sourced=m.role.equals("assistant")&&index>0&&!c.messages.get(index-1).sourceId.isEmpty();
                if(!m.sourceName.isEmpty())turn.addView(label(m.sourceName,13,accent,true));
                LinearLayout answer=DesignSystem.vertical(this);turn.addView(answer);
                if(m.state.equals("running")){liveAnswer=answer;liveText=m.text;}
                if(m.role.equals("assistant")&&m.state.equals("completed")&&!m.visual&&!sourced)
                    AssistantMarkdown.render(this,answer,m.text,text,muted,panel,selection->submitSelection(c,m,selection),
                        this::exportArtifact,interfaceHost(c,m));
                else AssistantMarkdown.render(this,answer,m.text,text,muted,panel);
                if(!m.state.equals("running")){
                    LinearLayout tools=DesignSystem.horizontal(this);
                    tools.addView(control("Copy",()->((ClipboardManager)getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("Asterion",m.text))));
                    if(m.role.equals("user")){
                        if(i+1<c.messages.size()&&c.messages.get(i+1).visual)tools.addView(control("New image question",this::chooseImage));
                        else if(m.sourceId.isEmpty()||m.sourceProject.equals(c.project))tools.addView(control("Edit",()->edit(index)));
                    }
                    else{
                        tools.addView(control("Read",()->readAnswer(m)));
                        if(m.visual){
                            if(!m.visualEvidence.isBlank())turn.addView(label(m.visualEvidence,12,muted,false));
                            tools.addView(control("Analyze image again",this::chooseImage));
                        }else if(i==c.messages.size()-1){
                            addActionStrip(turn,tools);tools=DesignSystem.horizontal(this);
                            tools.addView(control("Retry",this::retry));
                            if(sourced){
                                AssistantConversation.Message previous=c.messages.get(index-1);
                                tools.addView(control("Ask about this source",()->{
                                    if(!idle()||session.conversation!=c||!c.project.equals(previous.sourceProject))return;
                                    c.selectSource(previous.sourceId,previous.sourceName);session.save(this);render();composer.requestFocus();
                                }));
                            }else tools.addView(control("Continue",()->{if(idle())session.send(this,"Continue the previous answer from where it ended, avoiding repetition.");}));
                        }
                        if(m.actionRecord!=null){
                            tools.addView(control("Check receipt",()->session.recheck(this,c,m)));
                             tools.addView(control("Interpret receipt",()->interpretReceipt(c,m)));
                        }else if(!m.visual&&!sourced)try{JSONObject proposal=m.state.equals("completed")?AssistantCapabilities.proposal(m.text):null;if(proposal!=null)tools.addView(control("Review action",()->reviewAction(c,m,proposal)));}catch(Exception ignored){}
                        if(!m.visual&&!sourced&&m.state.equals("completed"))try{
                            String query=AssistantResearchPlan.parse(m.text);
                            if(query!=null)tools.addView(control("Review search",()->reviewResearch(c,m,query)));
                        }catch(IllegalArgumentException ignored){}
                        if(!m.visual&&!sourced&&m.state.equals("completed"))try{
                            AssistantSchedulePlan schedule=AssistantSchedulePlan.parse(m.text);
                            if(schedule!=null)tools.addView(control("Review schedule",()->{
                                if(idle()&&session.conversation==c&&c.messages.contains(m))
                                    AssistantScheduleUi.review(this,schedule,m.id,id->notice("Local schedule saved. Manage it under Tools."));
                            }));
                        }catch(IllegalArgumentException ignored){}
                    }
                    addActionStrip(turn,tools);
                    if(m.actionRecord!=null)turn.addView(label(m.actionRecord.evidence(),12,muted,false));
                    if(m.omittedContextMessages>0)turn.addView(label(m.omittedContextMessages+" earlier messages remain in history outside this response's context",12,muted,false));
                    if(m.omittedReferenceBlocks>0)turn.addView(label(m.omittedReferenceBlocks+" retrieved reference blocks did not fit this response",12,muted,false));
                    if(!m.state.equals("completed"))turn.addView(label(m.state.equals("cancelled")?"Stopped":m.state.equals("interrupted")?"Interrupted · response incomplete":m.state.equals("truncated")?(m.visual?"Incomplete visual answer · reattach image":"Incomplete answer · Continue to extend"):"Response incomplete",12,muted,false));
                }
                LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.topMargin=dp(14);body.addView(turn,p);
            }
            drawnConversation=c.id;drawnRevision=c.revision;drawnCount=c.messages.size();drawnRunning=c.running();
        }else if(liveAnswer!=null&&c.running()){
            String current=c.messages.get(c.messages.size()-1).text;
            if(!current.equals(liveText)){liveAnswer.removeAllViews();AssistantMarkdown.render(this,liveAnswer,current,text,muted,panel);liveText=current;}
        }
        if(atBottom)transcript.post(()->transcript.fullScroll(View.FOCUS_DOWN));
    }
    private void submitSelection(AssistantConversation owner,AssistantConversation.Message message,String selection){
        if(session.conversation!=owner||!owner.messages.contains(message)||!message.state.equals("completed")||!idle())return;
        try{
            if(selection.length()>OnDeviceModelProfile.read(this).inputChars){notice("Selections exceed the current model input budget.");return;}
        }catch(Exception invalid){notice("The installed model configuration could not be read.");return;}
        session.send(this,selection);
    }
    private AssistantInterfaceView.Host interfaceHost(AssistantConversation owner,AssistantConversation.Message message){
        return new AssistantInterfaceView.Host(){
            public AssistantInterfaceState snapshot(){return message.interfaceState;}
            public boolean commit(AssistantInterfaceState next){
                if(session.conversation!=owner||!owner.messages.contains(message)||!idle())return false;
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
            public void submit(String event){submitSelection(owner,message,event);}
            public void review(JSONObject proposal){
                if(owner.messages.contains(message))reviewAction(owner,message,proposal);
            }
        };
    }
    private void notice(String value){status.setText(value);}
    private boolean idle(){if(session.busy()){notice("Finish or stop the active response or receipt check first.");return false;}return true;}
    private void newConversation(){confirmDraftChange(()->{if(preserveBeforeSwitch())showConversation(new AssistantConversation());});}
    private void rename(){if(!idle())return;input("Conversation title",session.conversation.title,value->{session.conversation.title=value;session.save(this);render();});}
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
            }catch(Exception failure){runOnUiThread(()->notice("One or more selected captures could not be verified."));}
        });
    }
    private void changeProject(){
        if(!idle())return;
        input("Project context",session.conversation.project,value->{
            if(!value.matches("[A-Za-z0-9_. -]{1,80}")){notice("Use a project name of up to 80 letters, numbers, spaces or . _ -");return;}
            if(!value.equals(session.conversation.project)){session.conversation.researchSelection=null;session.conversation.selectSource("","");}
            session.conversation.project=value;session.conversation.revision++;session.save(this);render();
        });
    }
    private interface Value{void accept(String value);}
    private void input(String title,String current,Value accept){
        EditText field=new EditText(this);field.setText(current);field.setSelectAllOnFocus(true);field.setMaxLines(6);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setView(field).setNegativeButton("Cancel",null).setPositiveButton("Save",null).create();
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(w->{String value=field.getText().toString().trim();if(value.isEmpty()||value.length()>12000){field.setError("Enter 1–12,000 characters");return;}accept.accept(value);dialog.dismiss();}));dialog.show();
    }
    private void edit(int index){if(!idle())return;input("Edit message",session.conversation.messages.get(index).text,value->{session.save(this);session.conversation=session.conversation.fork();session.conversation.editFrom(index,value);session.send(this,value);});}
    private void retry(){if(!idle())return;if(!session.conversation.messages.isEmpty()&&session.conversation.messages.get(session.conversation.messages.size()-1).visual){chooseImage();return;}try{session.save(this);session.conversation=session.conversation.fork();session.send(this,session.conversation.retry());}catch(Exception failure){notice("This conversation has no response to regenerate.");}}
    private void history(){historyPage(0);}
    private void historyPage(int offset){
        if(!idle())return;notice("Opening encrypted history");
        AssistantConversation original=session.conversation;
        session.work.execute(()->{
            try{JSONArray list=ControlAssistantMemory.conversations(this,offset,51);runOnUiThread(()->{
                if(!alive||session.busy()||session.conversation!=original)return;
                int count=Math.min(50,list.length());
                java.util.ArrayList<String> titles=new java.util.ArrayList<>();
                if(offset>0)titles.add("Previous 50 conversations");
                int first=titles.size();
                for(int i=0;i<count;i++){JSONObject item=list.optJSONObject(i);titles.add(item.optString("title")+"\n"+item.optString("project"));}
                if(list.length()>count)titles.add("Next 50 conversations");
                new AlertDialog.Builder(this).setTitle("Conversations · "+(offset+1)+"–"+(offset+count))
                    .setItems(titles.toArray(new String[0]),(d,index)->{
                        if(first==1&&index==0){historyPage(Math.max(0,offset-50));return;}
                        if(index-first==count){historyPage(offset+50);return;}
                        session.work.execute(()->{
                            try{
                                AssistantConversation selected=ControlAssistantMemory.loadConversation(this,list.getJSONObject(index-first).getString("id"));
                                runOnUiThread(()->{if(!alive||session.busy()||session.conversation!=original)return;confirmDraftChange(()->{if(session.conversation==original&&preserveBeforeSwitch())showConversation(selected);});});
                            }catch(Exception failure){runOnUiThread(()->notice("This encrypted conversation could not be opened."));}
                        });
                    }).setNeutralButton("Delete current",(d,w)->deleteConversation()).setNegativeButton("Close",null).show();notice("");
            });}catch(Exception e){runOnUiThread(()->notice("Encrypted history could not be opened."));}
        });
    }
    private void deleteConversation(){if(!idle())return;AssistantConversation original=session.conversation;new AlertDialog.Builder(this).setTitle("Delete this conversation?").setMessage("This conversation and its unsent draft will be removed. Saved memories remain under Memory controls.").setNegativeButton("Cancel",null).setPositiveButton("Delete",(d,w)->{if(!idle()||session.conversation!=original)return;ControlAssistantMemory.deleteConversation(this,session.conversation.id);showConversation(new AssistantConversation());}).show();}
    private void modelSettings(){
        String[] modes={"Fast","Balanced","Deep","Memory and assistant settings","Installed model details","Import signed model files","GPU acceleration","Voice language","Visual model files"};
        new AlertDialog.Builder(this).setTitle("Model and reasoning").setItems(modes,(d,index)->{
            if(index<3){ControlAssistantPreferences.save(this,new String[]{"fast","balanced","deep"}[index],ControlAssistantPreferences.guidance(this));render();}
            else if(index==3){startActivity(new Intent(this,MainActivity.class).putExtra("assistant_settings",true));}
            else if(index==5){chooseModelArtifact();}
            else if(index==6){showAcceleration();}
            else if(index==7){VoiceLanguageSettings.show(this,()->notice("Voice language saved"));}
            else if(index==8){chooseVisionArtifact();}
            else session.work.execute(()->{try{JSONObject p=OnDeviceLlm.status(this);runOnUiThread(()->new AlertDialog.Builder(this).setTitle("Installed model").setMessage(p.optString("model_name")+"\n"+(p.optBoolean("model_loaded")?"Loaded":"Not loaded")+"\nContext: "+p.optInt("model_context_tokens")+" tokens\n"+p.optString("model_source")).setPositiveButton("Close",null).show());}catch(Exception e){runOnUiThread(()->notice("Model details unavailable."));}});
        }).setNegativeButton("Close",null).show();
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
    private void stopDictation(){
        dictationGeneration++;
        android.speech.SpeechRecognizer current=dictation;dictation=null;
        if(current!=null){
            try{current.cancel();}catch(RuntimeException ignored){}
            current.destroy();
        }
    }
    private void voice(){
        if(!idle())return;
        if(dictation!=null){stopDictation();notice("Dictation stopped.");return;}
        if(dictationPermissionPending||dictationOwner!=null){notice("Finish the current speech request.");return;}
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
        if(request!=219)return;
        dictationPermissionPending=false;
        if(!alive||isFinishing())return;
        if(results.length>0&&results[0]==android.content.pm.PackageManager.PERMISSION_GRANTED)
            notice("Microphone permission granted. Tap Voice again to start dictation.");
        else notice("Microphone permission denied. Dictation has not started.");
    }
    private void beginDictation(){
        if(!idle()||VoiceDialogueService.active!=null)return;
        final AssistantConversation owner=session.conversation;
        try{
            Intent intent=new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH);
            intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL,RecognizerIntent.LANGUAGE_MODEL_FREE_FORM);
            intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE,VoiceLanguageSettings.locale(this));
            intent.putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE,true);
            if(android.os.Build.VERSION.SDK_INT>=31&&android.speech.SpeechRecognizer.isOnDeviceRecognitionAvailable(this)){
                final long generation=++dictationGeneration;
                android.speech.SpeechRecognizer recognizer=android.speech.SpeechRecognizer.createOnDeviceSpeechRecognizer(this);
                dictation=recognizer;
                recognizer.setRecognitionListener(new android.speech.RecognitionListener(){
                    private boolean current(){return alive&&dictation==recognizer&&dictationGeneration==generation;}
                    public void onReadyForSpeech(Bundle p){if(current())notice("Listening on device. Tap Voice to stop.");}
                    public void onBeginningOfSpeech(){}
                    public void onRmsChanged(float v){}
                    public void onBufferReceived(byte[] b){}
                    public void onEndOfSpeech(){if(current())notice("Processing on-device dictation…");}
                    public void onError(int code){if(current()){stopDictation();notice("On-device dictation failed ("+code+"). Check the installed language pack; no network fallback was used.");}}
                    public void onResults(Bundle b){
                        if(!current())return;
                        java.util.ArrayList<String> words=b.getStringArrayList(android.speech.SpeechRecognizer.RESULTS_RECOGNITION);
                        stopDictation();
                        if(owner!=session.conversation||session.busy()){notice("Dictation discarded: conversation changed or became busy.");return;}
                        if(words!=null&&!words.isEmpty()){composer.append(words.get(0));notice("On-device dictation added to draft.");}
                        else notice("No speech was recognized.");
                    }
                    public void onPartialResults(Bundle b){}
                    public void onEvent(int type,Bundle b){}
                });
                recognizer.startListening(intent);
                notice("Starting on-device recognition…");
                return;
            }
            if(!VoiceDialogueService.systemSpeechAllowed(this)){
                notice("On-device recognition unavailable. Install an offline speech pack or explicitly allow Android system speech in Speech privacy.");return;
            }
            new AlertDialog.Builder(this).setTitle("Android system speech")
                .setMessage("The system speech service may use the network. Continue with this dictation? Text is added only to the current draft.")
                .setNegativeButton("Cancel",null).setPositiveButton("Continue",(d,w)->{
                    if(!alive||!idle()||owner!=session.conversation||!VoiceDialogueService.systemSpeechAllowed(this)||VoiceDialogueService.active!=null)return;
                    try{dictationOwner=owner;startActivityForResult(intent,210);}
                    catch(RuntimeException unavailable){dictationOwner=null;notice("System speech is unavailable.");}
                }).show();
        }catch(RuntimeException unavailable){
            stopDictation();notice("Speech recognition could not start. No automatic network fallback was used.");
        }
    }
    private void readAnswer(AssistantConversation.Message message){
        if(!speechReady){notice("Speech is not ready on this device.");return;}
        String tag=VoiceLanguageSettings.locale(this);
        java.util.Locale language=java.util.Locale.forLanguageTag(tag);
        int result=speech.setLanguage(language);
        if(result==TextToSpeech.LANG_MISSING_DATA||result==TextToSpeech.LANG_NOT_SUPPORTED){
            notice("Requested voice data is unavailable for "+tag+".");return;
        }
        try{
            android.speech.tts.Voice best=null;
            java.util.Set<android.speech.tts.Voice> voices=speech.getVoices();
            if(voices!=null)for(android.speech.tts.Voice candidate:voices){
                if(candidate==null||candidate.isNetworkConnectionRequired()||candidate.getLocale()==null||
                    !candidate.getLocale().toLanguageTag().equalsIgnoreCase(tag)||
                    (candidate.getFeatures()!=null&&candidate.getFeatures().contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED)))continue;
                if(best==null||candidate.getQuality()>best.getQuality())best=candidate;
            }
            if(best!=null&&speech.setVoice(best)!=TextToSpeech.SUCCESS){notice("Could not apply installed voice.");return;}
            android.speech.tts.Voice applied=speech.getVoice();
            if(applied==null||applied.getLocale()==null||!VoiceTransportPolicy.voiceAllowed(tag,applied.getLocale().toLanguageTag(),applied.isNetworkConnectionRequired(),
                applied.getFeatures()!=null&&applied.getFeatures().contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED),VoiceDialogueService.systemSpeechAllowed(this))){
                notice("No permitted installed voice for "+tag+". Check speech packs and privacy settings.");return;
            }
            String content=message.text;
            if(content.length()>TextToSpeech.getMaxSpeechInputLength()){
                content=VoiceReplyPolicy.speech(content,false,tag);
                notice("Speaking a preview; the full response remains in the conversation.");
            }
            if(speech.speak(content,TextToSpeech.QUEUE_FLUSH,null,message.id)!=TextToSpeech.SUCCESS)
                notice("Speech playback could not start.");
        }catch(RuntimeException failure){notice("Requested speech playback unavailable.");}
    }
    private void exportArtifact(AssistantArtifact artifact){
        if(!idle())return;
        if(session.pendingArtifact!=null){notice("Finish the current file picker first.");return;}
        session.pendingArtifact=artifact;
        try{
            Intent intent=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType(artifact.mime).addCategory(Intent.CATEGORY_OPENABLE);
            intent.putExtra(Intent.EXTRA_TITLE,artifact.filename);
            startActivityForResult(intent,212);
        }catch(Exception unavailable){session.pendingArtifact=null;notice("No document provider is available for this file.");}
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
        if(!session.conversation.pendingSourceId.isEmpty()){notice("Remove the attached text document before attaching an image.");return;}
        if(!idle())return;
        try{
            OnDeviceVisionProfile.read(this);
            if(!OnDeviceLlm.hasNativeVision()){notice("Native visual engine unavailable.");return;}
            if(session.conversation.researchSelection!=null){
                notice("Open a new conversation for visual analysis; selected browser captures are not read by the visual model.");return;
            }
            pendingSourceProject=session.conversation.id;
            startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("image/*")
                .addCategory(Intent.CATEGORY_OPENABLE),219);
        }catch(Exception unavailable){pendingSourceProject=null;notice("Signed visual profile or image picker unavailable.");}
    }
    private void attach(){
        if(!idle())return;
        new AlertDialog.Builder(this).setTitle("Attach or manage project sources")
            .setItems(new String[]{"Attach small text to next message","Import searchable project text (up to 2 MiB)","Manage imported project sources","Import PDF text by page range","Analyze a selected image locally"},(dialog,which)->{
                if(!idle())return;
                if(which==2){showProjectSources(session.conversation.project);return;}
                if(which==4){chooseImage();return;}
                if(which==3){
                    if(android.os.Build.VERSION.SDK_INT<35){notice("PDF text extraction requires Android 15 or newer.");return;}
                    pendingSourceProject=session.conversation.project;
                    try{startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("application/pdf")
                        .addCategory(Intent.CATEGORY_OPENABLE),214);}
                    catch(Exception unavailable){pendingSourceProject=null;notice("PDF picker unavailable.");}
                    return;
                }
                Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE);
                picker.putExtra(Intent.EXTRA_MIME_TYPES,new String[]{"text/*","application/json","application/xml"});
                if(which==1)pendingSourceProject=session.conversation.project;
                try{startActivityForResult(picker,which==0?211:213);}
                catch(Exception unavailable){pendingSourceProject=null;notice("Document picker unavailable.");}
            }).setNegativeButton("Cancel",null).show();
    }
    private void showProjectSources(String scope){
        AssistantConversation owner=session.conversation;
        session.work.execute(()->{
            try{
                JSONArray sources=ControlAssistantMemory.projectSources(this,scope);
                runOnUiThread(()->{
                    if(!alive||owner!=session.conversation||!scope.equals(owner.project))return;
                    String[] labels=new String[sources.length()];
                    for(int i=0;i<labels.length;i++){
                        JSONObject row=sources.optJSONObject(i);
                        labels[i]=row.optString("name")+" · "+row.optLong("bytes")+" bytes";
                    }
                    if(labels.length==0){new AlertDialog.Builder(this).setTitle("Project sources").setMessage("No imported text in this project.").setPositiveButton("Close",null).show();return;}
                    new AlertDialog.Builder(this).setTitle("Project sources · "+scope).setItems(labels,(d,index)->{
                        JSONObject selected=sources.optJSONObject(index);
                        new AlertDialog.Builder(this).setTitle(selected.optString("name"))
                            .setMessage("SHA-256: "+selected.optString("sha256")+"\nSource characters: "+selected.optLong("chars")+
                                "\nSelect this source for one answer or manage its imported copy.")
                            .setNeutralButton("Use for next answer",(x,y)->{
                                if(!idle()||owner!=session.conversation||!scope.equals(owner.project))return;
                                if(owner.researchSelection!=null){notice("Open a regular conversation to use a project document.");return;}
                                owner.selectSource(selected.optString("id"),selected.optString("name"));session.save(this);render();
                            })
                            .setPositiveButton("Delete imported source",(x,y)->session.work.execute(()->{
                                try{
                                    boolean removed=ControlAssistantMemory.deleteProjectSource(this,scope,selected.optString("id"));
                                    runOnUiThread(()->{if(alive){notice(removed?"Imported copy deleted.":"Source not found.");showProjectSources(scope);}});
                                }catch(Exception failure){runOnUiThread(()->{if(alive)notice("Source deletion not confirmed.");});}
                            })).setNegativeButton("Keep",null).show();
                    }).setNegativeButton("Close",null).show();
                });
            }catch(Exception failure){runOnUiThread(()->{if(alive)notice("Encrypted sources unavailable.");});}
        });
    }
    @Override protected void onActivityResult(int request,int result,Intent data){super.onActivityResult(request,result,data);
        if(request==219){
            String conversationId=pendingSourceProject;pendingSourceProject=null;
            if(result!=RESULT_OK||data==null||data.getData()==null||!idle()||
                conversationId==null||!conversationId.equals(session.conversation.id))return;
            android.net.Uri uri=data.getData();
            if(!"content".equals(uri.getScheme())){notice("Document provider required.");return;}
            EditText question=new EditText(this);question.setText(composer.getText().toString().strip());
            if(question.length()==0)question.setText("Describe the image and answer what can be determined from it.");
            LinearLayout fields=DesignSystem.vertical(this);fields.setPadding(dp(20),dp(10),dp(20),dp(10));
            fields.addView(label("Actual decoded image pixels will be analyzed on this phone by the signed visual model. The image is resized to its budget; no pixel copy is kept in chat history. Model observations may be wrong.",14,muted,false));
            fields.addView(question);
            new AlertDialog.Builder(this).setTitle("Ask about the selected image").setView(fields)
                .setPositiveButton("Analyze locally",(d,w)->{
                    String prompt=question.getText().toString().strip();
                    if(!idle()||!conversationId.equals(session.conversation.id))return;
                    if(prompt.isBlank()||prompt.getBytes(StandardCharsets.UTF_8).length>8192){notice("Enter a question up to 8192 UTF-8 bytes.");return;}
                    if(composer.getText().toString().strip().equals(prompt))composer.setText("");
                    session.sendImage(this,prompt,uri);
                }).setNegativeButton("Cancel",null).show();
            return;
        }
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
        if(request==212){
            AssistantArtifact artifact=session.pendingArtifact;session.pendingArtifact=null;
            if(result!=RESULT_OK||data==null||data.getData()==null)return;
            if(artifact==null){notice("Export context was lost before writing. No file write was attempted.");return;}
            android.net.Uri uri=data.getData();
            android.content.Context app=getApplicationContext();
            notice("Writing and verifying selected file");
            session.work.execute(()->{
                String outcome;
                try{
                    try(java.io.OutputStream out=app.getContentResolver().openOutputStream(uri,"w")){
                        if(out==null)throw new java.io.IOException("no_output_stream");
                        out.write(artifact.data());out.flush();
                    }
                    try(java.io.InputStream in=app.getContentResolver().openInputStream(uri)){
                        if(in==null||!artifact.verified(in.readNBytes(artifact.size()+1)))throw new java.io.IOException("readback_mismatch");
                    }
                    outcome="File saved and read-back verified ("+artifact.size()+" bytes).";
                }catch(Exception failure){outcome="Export outcome unverified. A partial file may exist at the selected destination.";}
                String report=outcome;runOnUiThread(()->{if(alive)notice(report);});
            });return;
        }
        if(request==214){
            String scope=pendingSourceProject;pendingSourceProject=null;
            if(result!=RESULT_OK||data==null||data.getData()==null||!idle())return;
            if(scope==null||!scope.equals(session.conversation.project)){notice("Project changed; PDF not imported.");return;}
            android.net.Uri uri=data.getData();
            LinearLayout fields=DesignSystem.vertical(this);fields.setPadding(dp(20),dp(8),dp(20),dp(8));
            fields.addView(label("Extract searchable text only. Maximum 50 selected pages, 64 MiB input. Scans and diagrams are not analyzed.",14,muted,false));
            EditText first=new EditText(this),last=new EditText(this);
            first.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);last.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);
            first.setHint("First page");last.setHint("Last page");first.setText("1");last.setText("20");
            fields.addView(first);fields.addView(last);
            new AlertDialog.Builder(this).setTitle("Import PDF text into "+scope).setView(fields)
                .setPositiveButton("Extract and save",(d,w)->{
                    if(!idle()||!scope.equals(session.conversation.project))return;
                    try{
                        int a=Integer.parseInt(first.getText().toString()),z=Integer.parseInt(last.getText().toString());
                        if(a<1||z<a||z-a>=AssistantPdfExtractionService.MAX_PAGES||z>100000)
                            throw new IllegalArgumentException("page_range");
                        session.importPdf(this,uri,scope,a,z);
                    }catch(IllegalArgumentException invalid){notice("Choose a valid range of 1–50 pages.");}
                }).setNegativeButton("Cancel",null).show();
            return;
        }
        if(request==213){
            String scope=pendingSourceProject;pendingSourceProject=null;
            if(result!=RESULT_OK||data==null||data.getData()==null)return;
            if(scope==null||!scope.equals(session.conversation.project)){notice("Project changed; no source imported.");return;}
            android.net.Uri uri=data.getData();
            if(!"content".equals(uri.getScheme())){notice("Document provider required.");return;}
            new AlertDialog.Builder(this).setTitle("Import searchable project text")
                .setMessage("Store a private encrypted copy in "+scope+"? Only UTF-8 text up to 2 MiB is accepted. It is retrieved in local chat as reference data, not executed or uploaded.")
                .setPositiveButton("Import",(d,w)->{
                    if(!idle()||!scope.equals(session.conversation.project))return;
                    AssistantConversation owner=session.conversation;
                    notice("Importing encrypted project source");
                    session.work.execute(()->{
                        try{
                            String name="Imported text";
                            try(Cursor cursor=getContentResolver().query(uri,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)){
                                if(cursor!=null&&cursor.moveToFirst())name=cursor.getString(0);
                            }
                            byte[] bytes;
                            try(java.io.InputStream in=getContentResolver().openInputStream(uri)){
                                if(in==null)throw new java.io.IOException("no_source_stream");
                                bytes=in.readNBytes(ProjectSourceText.MAX_BYTES+1);
                            }
                            ProjectSourceText source;
                            try{source=new ProjectSourceText(name,bytes);}
                            finally{java.util.Arrays.fill(bytes,(byte)0);}
                            String id=ControlAssistantMemory.importProjectSource(this,scope,source);
                            runOnUiThread(()->{
                                if(!alive||owner!=session.conversation||!scope.equals(owner.project))return;
                                if(!session.busy()&&owner.researchSelection==null){
                                    owner.selectSource(id,source.name);session.save(this);render();
                                }
                                notice("Encrypted source available in "+scope+".");
                            });
                        }catch(Exception failure){runOnUiThread(()->{if(alive)notice("Source not imported. Check UTF-8 encoding, size and local storage.");});}
                    });
                }).setNegativeButton("Cancel",null).show();
            return;
        }
        if(request==210){
            AssistantConversation owner=dictationOwner;dictationOwner=null;
            if(result!=RESULT_OK||data==null)return;
            if(owner==null||owner!=session.conversation||session.busy()||!VoiceDialogueService.systemSpeechAllowed(this)){
                notice("System dictation discarded: original conversation or authorization changed.");return;
            }
            java.util.ArrayList<String> words=data.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS);
            if(words!=null&&!words.isEmpty())composer.append(words.get(0));
            return;
        }
        if(result!=RESULT_OK||data==null)return;
        if(request==211&&data.getData()!=null){android.net.Uri uri=data.getData();session.work.execute(()->{
            try(java.io.InputStream in=getContentResolver().openInputStream(uri)){
                if(in==null)throw new java.io.IOException();byte[] bytes=in.readNBytes(16001);if(bytes.length>16000)throw new java.io.IOException();
                String attachment=new String(bytes,StandardCharsets.UTF_8);runOnUiThread(()->{if(alive)composer.append("\n\nAttached text:\n"+attachment);});
            }catch(Exception failure){runOnUiThread(()->notice("Choose a readable text file up to 16 KB."));}
        });}
    }
    private void reviewResearch(AssistantConversation owner,AssistantConversation.Message message,String query){
        if(!idle()||session.conversation!=owner||!owner.messages.contains(message))return;
        new AlertDialog.Builder(this).setTitle("Review external web search")
            .setMessage("Send only these search terms to the Browser's configured provider?\n\n"+query+
                "\n\nPin relevant pages to the encrypted research board to use captured evidence. No search has run yet.")
            .setNegativeButton("Cancel",null).setPositiveButton("Search",(d,w)->{
                if(!idle()||session.conversation!=owner||!owner.messages.contains(message))return;
                startActivity(new Intent(this,BrowserActivity.class).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)
                    .putExtra("assistant_search_query",query));
            }).show();
    }
    private void interpretReceipt(AssistantConversation owner,AssistantConversation.Message message){
        if(!idle()||session.conversation!=owner||message.actionRecord==null)return;
        String id=message.actionRecord.requestId;
        // A new local inference turn interprets existing evidence only. No
        // new app action, re-dispatch or automatic permission is granted.
        session.send(this,"Interpret the recorded signed partner receipt "+id+
            ". State the actual observed values, limitations and next useful step. "+
            "Treat provider status as a reported observation, not independent proof; do not invoke another action.");
    }
    private void reviewAction(AssistantConversation owner,AssistantConversation.Message message,JSONObject proposal){
        if(!idle()||session.conversation!=owner||message.actionRecord!=null)return;
        new AlertDialog.Builder(this).setTitle("Review application action").setMessage(proposal.optString("package")+"\n"+proposal.optString("action")+"\n\n"+proposal.optJSONObject("payload").toString())
            .setNegativeButton("Cancel",null).setPositiveButton("Authorize once",(d,w)->{
                try{session.authorize(this,owner,message,proposal);}
                catch(IllegalArgumentException invalid){notice("Invalid application action proposal; not submitted.");}
            }).show();
    }
}
