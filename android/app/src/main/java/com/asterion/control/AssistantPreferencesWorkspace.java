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
        page.row("storage","Remember","Save a new explicit private fact",()->{if(!editable())return;page.dialog.dismiss();remember();});
        page.row("storage","Review memories","Find, correct or forget saved facts",()->{if(!current())return;page.dialog.dismiss();review();});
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
            .setMessage("This memory is separate from conversation history and stored encrypted on this phone. It may be used for relevant questions in its exact project when automatic memory retrieval is enabled. Saving it does not authorize actions.").setView(panel)
            .setPositiveButton("Remember",(dialog,which)->{
                if(!editable())return;
                try{ControlAssistantMemory.remember(owner,project.getText().toString().trim(),"explicit_owner_memory",content.getText().toString().trim(),true);toast("Saved in encrypted local memory");}
                catch(Exception e){toast("Memory not saved: "+e.getClass().getSimpleName());}
            }).setNegativeButton("Cancel",null).show();
    }
    private void review(){reviewPage(null,java.util.List.of());}
    private void reviewPage(ControlAssistantMemory.HistoryCursor after,java.util.List<ControlAssistantMemory.HistoryCursor> back){
        if(!current())return;
        try{worker.execute(()->{
            ControlAssistantMemory.OwnerMemoryPage result=null;String error="";
            try{result=ControlAssistantMemory.ownerMemoryPage(owner,after);}catch(Exception e){error=e.getClass().getSimpleName();}
            final ControlAssistantMemory.OwnerMemoryPage page=result;final String failure=error;
            owner.runOnUiThread(()->{
                if(!current())return;
                if(page==null){new AlertDialog.Builder(owner).setTitle("Encrypted memory unavailable").setMessage(failure).setPositiveButton("Close",null).show();return;}
                java.util.List<ControlAssistantMemory.OwnerMemoryReview> rows=page.rows();
                OwnerWorkspace list=new OwnerWorkspace(owner,"Review encrypted memories");
                list.add(list.body,list.text((rows.isEmpty()?"No readable records in this page. ":"")+(page.unreadable()>0?page.unreadable()+" unavailable record(s). ":"")+
                    "Saved facts survive conversation history changes. "+(ControlAssistantPreferences.reuseHistory(owner)?"Relevant same-project reuse enabled.":"Automatic reuse currently off."),13,DesignSystem.MUTED,false));
                list.gap(12);
                for(var row:rows){String plain=row.content();if(plain.codePointCount(0,plain.length())>100)plain=plain.substring(0,plain.offsetByCodePoints(0,100))+"…";
                    list.row("storage",plain,row.project(),()->{if(!current())return;list.dialog.dismiss();reviewRecord(row,after,back);});}
                // A fixed page size is a working set, not a memory ceiling.
                // Navigation contains only row identities, never private text.
                if(!back.isEmpty())list.bottomAction("Previous",()->{list.dialog.dismiss();var trail=new java.util.ArrayList<>(back);var cursor=trail.remove(trail.size()-1);reviewPage(cursor,trail);});
                if(page.next()!=null)list.bottomAction("Next page",()->{list.dialog.dismiss();var trail=new java.util.ArrayList<>(back);trail.add(after);reviewPage(page.next(),trail);});
                list.show();
            });
        });}catch(RuntimeException unavailable){if(current())toast("Encrypted memory unavailable");}
    }
    private void reviewRecord(ControlAssistantMemory.OwnerMemoryReview row,ControlAssistantMemory.HistoryCursor after,java.util.List<ControlAssistantMemory.HistoryCursor> back){
        if(!current())return;AlertDialog.Builder review=new AlertDialog.Builder(owner).setTitle("Owner-saved memory · "+row.project())
            .setMessage(row.content()).setPositiveButton("Forget",(d,w)->{
                if(!editable())return;new AlertDialog.Builder(owner).setTitle("Forget this exact memory?")
                    .setMessage("The saved fact and its dependent native reuse will be removed. Independent conversations and other sources are preserved.")
                    .setPositiveButton("Delete",(confirm,chosen)->changeMemory(row,null,after,back)).setNegativeButton("Cancel",null).show();
            }).setNegativeButton("Back",(d,w)->reviewPage(after,back));
        if("explicit_owner_memory".equals(row.origin()))review.setNeutralButton("Correct",(d,w)->correctMemory(row,after,back));
        review.show();
    }
    private void correctMemory(ControlAssistantMemory.OwnerMemoryReview row,ControlAssistantMemory.HistoryCursor after,java.util.List<ControlAssistantMemory.HistoryCursor> back){
        if(!editable())return;LinearLayout panel=form();EditText value=input(row.content(),"Corrected remembered statement");value.setSingleLine(false);value.setMinLines(4);value.setMaxLines(8);value.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE);panel.addView(value);
        AlertDialog confirm=new AlertDialog.Builder(owner).setTitle("Correct memory in "+row.project())
            .setMessage("Replace this exact saved fact with a corrected version in the same project. Its old source revision and dependent recalled context will no longer be reused. Other sources remain unchanged.")
            .setView(panel).setPositiveButton("Replace reviewed memory",null).setNegativeButton("Cancel",null).create();
        confirm.setOnShowListener(ignored->confirm.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!editable()){confirm.dismiss();return;}String replacement=value.getText().toString().strip();if(replacement.isBlank()||replacement.equals(row.content())){value.setError("Enter the corrected statement");return;}
            confirm.dismiss();changeMemory(row,replacement,after,back);
        }));confirm.show();
    }
    private void changeMemory(ControlAssistantMemory.OwnerMemoryReview row,String replacement,ControlAssistantMemory.HistoryCursor after,java.util.List<ControlAssistantMemory.HistoryCursor> back){
        if(!editable())return;
        try{worker.execute(()->{
            boolean changed=false;String error="";try{if(!editable())return;changed=ControlAssistantMemory.changeReviewedMemory(owner,row,replacement,true);}catch(Exception e){error=e.getClass().getSimpleName();}
            final boolean complete=changed;final String failure=error;owner.runOnUiThread(()->{
                if(!current())return;toast(!failure.isEmpty()?"Memory change failed: "+failure:complete?(replacement==null?"Memory deleted":"Corrected memory saved"):"Original memory changed; review again");
                if(complete)saved.run();reviewPage(null,java.util.List.of());
            });
        });}catch(RuntimeException unavailable){if(current())toast("Memory change unavailable");}
    }
}
