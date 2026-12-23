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
    private TextView status,compareButton,attachButton;
    private volatile boolean alive=true;
    private JSONArray sources=new JSONArray();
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
        LinearLayout root=DesignSystem.vertical(this);root.setBackgroundColor(DesignSystem.BG);
        root.setPadding(dp(16),dp(12),dp(16),dp(12));
        if(android.os.Build.VERSION.SDK_INT>=30){
            getWindow().setDecorFitsSystemWindows(false);
            root.setOnApplyWindowInsetsListener((v,insets)->{
                android.graphics.Insets bars=insets.getInsets(android.view.WindowInsets.Type.systemBars()|android.view.WindowInsets.Type.displayCutout());
                root.setPadding(bars.left+dp(16),bars.top+dp(12),bars.right+dp(16),bars.bottom+dp(12));return insets;
            });
        }
        root.addView(label("Research board",24,DesignSystem.TEXT,true));
        root.addView(label("Saved browser sources · exact captures and local comparisons",13,DesignSystem.MUTED,false));
        LinearLayout bar=DesignSystem.horizontal(this);
        compareButton=action("Compare sources",this::compare);compareButton.setEnabled(false);
        bar.addView(compareButton,new LinearLayout.LayoutParams(0,-2,1));
        attachButton=action("Use in Chat",this::attachToChat);attachButton.setEnabled(false);bar.addView(attachButton,new LinearLayout.LayoutParams(0,-2,1));
        bar.addView(action("Back",this::finish),new LinearLayout.LayoutParams(0,-2,1));root.addView(bar);
        status=label("",13,DesignSystem.MUTED,false);root.addView(status);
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
    private void refresh(String message){
        if(!alive||io.isShutdown())return;
        io.execute(()->{
            try{
                JSONArray rows=ControlAssistantMemory.projectSources(this,BrowserResearchText.PROJECT);
                runOnUiThread(()->{
                    if(!alive||isFinishing())return;
                    sources=rows;body.removeAllViews();compareButton.setEnabled(true);attachButton.setEnabled(rows.length()>0);
                    status.setText(message.isEmpty()?rows.length()+" saved sources":message+" "+rows.length()+" saved sources.");
                    if(rows.length()==0)body.addView(label("Pin a committed non-private page from Browser → Pin page to research board.",15,DesignSystem.MUTED,false));
                    for(int i=0;i<rows.length();i++){
                        JSONObject r=rows.optJSONObject(i);String citation="S"+(i+1);
                        LinearLayout card=DesignSystem.vertical(this);card.setPadding(dp(12),dp(12),dp(12),dp(12));
                        card.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,DesignSystem.EDGE,14));
                        card.addView(label(citation+" · "+r.optString("name"),16,DesignSystem.TEXT,true));
                        card.addView(label(r.optLong("chars")+" characters · "+r.optString("sha256").substring(0,12),12,DesignSystem.MUTED,false));
                        card.addView(action("View source",()->show(r,citation)));
                        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=dp(8);body.addView(card,lp);
                    }
                });
            }catch(Exception failure){runOnUiThread(()->{
                if(!alive||isFinishing())return;
                // The preceding pin or deletion may already have completed.
                // Discard the old list and retry only the listing on request.
                sources=new JSONArray();body.removeAllViews();compareButton.setEnabled(false);
                status.setText((message.isEmpty()?"":message+" ")+"Encrypted research sources unavailable.");
                body.addView(action("Reload sources",()->{
                    if(!alive||isFinishing())return;
                    body.removeAllViews();status.setText("Reloading saved sources…");
                    refresh(message);
                }));
            });}
        });
    }
    private void show(JSONObject row,String citation){
        io.execute(()->{
            try{
                String content=ControlAssistantMemory.readProjectSource(this,BrowserResearchText.PROJECT,row.getString("id"));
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
    @Override public void onDestroy(){alive=false;io.shutdown();super.onDestroy();}
}
