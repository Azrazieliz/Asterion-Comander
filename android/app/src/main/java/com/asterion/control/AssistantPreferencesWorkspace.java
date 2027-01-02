package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.text.InputType;
import android.widget.ArrayAdapter;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Spinner;
import android.widget.Toast;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** The same owner-local preferences and explicit memory operations in Chat and
 * Tools. Never launch another dashboard or grant operational authority. */
final class AssistantPreferencesWorkspace {
    private final Activity owner;
    private final Executor worker;
    private final BooleanSupplier active,mayEdit;
    private final Runnable saved;
    private final String defaultProject;
    AssistantPreferencesWorkspace(Activity owner,Executor worker,BooleanSupplier active,
                                  BooleanSupplier mayEdit,Runnable saved,String defaultProject){
        this.owner=owner;this.worker=worker;this.active=active;this.mayEdit=mayEdit;this.saved=saved;
        this.defaultProject=defaultProject;
    }
    void addPreferences(OwnerWorkspace page){
        page.heading("Preferences");
        page.row("settings","Reasoning, guidance and history","Current effort: "+ControlAssistantPreferences.effort(owner),()->{
            if(!editable())return;page.dialog.dismiss();preferences();
        });
    }
    void addMemory(OwnerWorkspace page){
        page.heading("Memory");
        page.row("storage","Remember","Save an explicit fact or correction",()->{if(!editable())return;page.dialog.dismiss();remember();});
        page.row("storage","Review memories","Manage saved local knowledge",()->{if(!current())return;page.dialog.dismiss();review();});
    }
    private boolean current(){return !owner.isDestroyed()&&!owner.isFinishing()&&active.getAsBoolean();}
    private boolean editable(){return current()&&mayEdit.getAsBoolean();}
    private void toast(String message){Toast.makeText(owner,message,Toast.LENGTH_SHORT).show();}
    private int dp(int value){return DesignSystem.dp(owner,value);}
    private LinearLayout form(){LinearLayout panel=DesignSystem.vertical(owner);panel.setPadding(dp(18),dp(10),dp(18),dp(4));return panel;}
    private EditText input(String value,String hint){
        EditText field=new EditText(owner);field.setSingleLine(true);field.setText(value);field.setHint(hint);
        field.setTextColor(DesignSystem.TEXT);field.setHintTextColor(DesignSystem.MUTED);field.setTextSize(13);
        field.setPadding(dp(15),dp(14),dp(13),dp(14));field.setBackground(DesignSystem.shape(owner,DesignSystem.SURFACE2,DesignSystem.EDGE,13));return field;
    }
    private void preferences(){
        LinearLayout panel=form();panel.addView(DesignSystem.text(owner,"Reasoning effort and topics are owner-controlled locally. These preferences do not grant device permissions or authorize actions.",12,DesignSystem.MUTED,false));
        String[] levels={"fast","balanced","deep"};Spinner effortChoice=new Spinner(owner);
        ArrayAdapter<String> adapter=new ArrayAdapter<>(owner,android.R.layout.simple_spinner_item,new String[]{"Fast","Balanced","Deep"});
        adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);effortChoice.setAdapter(adapter);
        String originalEffort=ControlAssistantPreferences.effort(owner),originalGuidance=ControlAssistantPreferences.guidance(owner);
        boolean originalHistory=ControlAssistantPreferences.saveHistory(owner),originalReuse=ControlAssistantPreferences.reuseHistory(owner);
        effortChoice.setSelection("fast".equals(originalEffort)?0:"deep".equals(originalEffort)?2:1);panel.addView(effortChoice);
        EditText guidance=input(originalGuidance,"Optional guidance about response style, creative topics and detail");
        guidance.setSingleLine(false);guidance.setMinLines(3);guidance.setMaxLines(5);guidance.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE);panel.addView(guidance);
        CheckBox keepHistory=new CheckBox(owner);keepHistory.setText("Remember local AI conversations (encrypted on device)");keepHistory.setChecked(originalHistory);panel.addView(keepHistory);
        CheckBox reuseHistory=new CheckBox(owner);reuseHistory.setText("Recover relevant previous conversations in local chat only");reuseHistory.setChecked(originalReuse);reuseHistory.setEnabled(originalHistory);
        keepHistory.setOnCheckedChangeListener((button,checked)->reuseHistory.setEnabled(checked));panel.addView(reuseHistory);
        new AlertDialog.Builder(owner).setTitle("Local Asterion AI preferences").setView(panel)
            .setPositiveButton("Save locally",(dialog,which)->{
                if(!editable())return;
                if(!originalEffort.equals(ControlAssistantPreferences.effort(owner))||!originalGuidance.equals(ControlAssistantPreferences.guidance(owner))||originalHistory!=ControlAssistantPreferences.saveHistory(owner)||originalReuse!=ControlAssistantPreferences.reuseHistory(owner)){
                    toast("Preferences changed. Review the current settings before saving again.");return;
                }
                try{
                    ControlAssistantPreferences.save(owner,levels[effortChoice.getSelectedItemPosition()],guidance.getText().toString(),keepHistory.isChecked(),reuseHistory.isChecked());
                    toast("Local AI preferences saved");saved.run();
                }catch(Exception e){toast("Could not save local preferences: "+e.getClass().getSimpleName());}
            }).setNegativeButton("Cancel",null).show();
    }
    private void remember(){
        LinearLayout panel=form();EditText project=input(defaultProject,"Project or memory category");panel.addView(project);
        EditText content=input("","Fact or correction for local Asterion to remember");content.setSingleLine(false);content.setMinLines(4);content.setMaxLines(7);
        content.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE);panel.addView(content);
        new AlertDialog.Builder(owner).setTitle("Save private assistant memory")
            .setMessage("Only what you explicitly save is retained. Stored encrypted on this phone; never sent to ChatGPT or GitHub.").setView(panel)
            .setPositiveButton("Remember",(dialog,which)->{
                if(!editable())return;
                try{ControlAssistantMemory.remember(owner,project.getText().toString().trim(),"explicit_owner_memory",content.getText().toString().trim(),true);toast("Saved in encrypted local memory");}
                catch(Exception e){toast("Memory not saved: "+e.getClass().getSimpleName());}
            }).setNegativeButton("Cancel",null).show();
    }
    private void review(){
        // Preserve the existing encrypted-memory review query and exact owner-confirmed deletion.
        try{worker.execute(()->{
            JSONArray rows=null;String error="";
            try{rows=ControlAssistantMemory.recent(owner,80);}catch(Exception e){error=e.getClass().getSimpleName();}
            final JSONArray memories=rows;final String failure=error;
            owner.runOnUiThread(()->{
                if(!current())return;
                if(!failure.isEmpty()){new AlertDialog.Builder(owner).setTitle("Encrypted memory unavailable").setMessage(failure).setPositiveButton("Close",null).show();return;}
                if(memories==null||memories.length()==0){new AlertDialog.Builder(owner).setTitle("Local assistant memory").setMessage("No owner-approved memories saved yet.").setPositiveButton("Close",null).show();return;}
                String[] descriptions=new String[memories.length()];
                for(int i=0;i<memories.length();i++){
                    JSONObject row=memories.optJSONObject(i);
                    if(row==null){descriptions[i]="Unavailable memory";continue;}
                    String plain=row.optString("content","");descriptions[i]=row.optString("project","General")+" · "+(plain.length()>75?plain.substring(0,75)+"…":plain);
                }
                new AlertDialog.Builder(owner).setTitle("Review encrypted memories").setItems(descriptions,(dialog,which)->{
                    if(!current())return;JSONObject row=memories.optJSONObject(which);if(row==null)return;String id=row.optString("id","");
                    new AlertDialog.Builder(owner).setTitle("Owner-saved memory").setMessage(row.optString("content",""))
                        .setPositiveButton("Forget",(d,w)->{
                            if(!editable())return;
                            new AlertDialog.Builder(owner).setTitle("Forget this memory?").setMessage("Deletion is permanent for this saved entry.")
                                .setPositiveButton("Delete",(confirm,chosen)->{
                                    if(!editable())return;
                                    try{toast(ControlAssistantMemory.forget(owner,id,true)?"Memory deleted":"Memory no longer exists");}
                                    catch(Exception e){toast("Memory deletion failed: "+e.getClass().getSimpleName());}
                                }).setNegativeButton("Cancel",null).show();
                        }).setNegativeButton("Close",null).show();
                }).setNegativeButton("Close",null).show();
            });
        });}catch(RuntimeException unavailable){if(current())toast("Encrypted memory unavailable");}
    }
}
