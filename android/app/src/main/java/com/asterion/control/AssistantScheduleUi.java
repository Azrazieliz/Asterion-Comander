package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Spinner;
import android.widget.ArrayAdapter;
import android.text.InputType;
import org.json.JSONArray;
import org.json.JSONObject;
import java.text.DateFormat;
import java.util.Date;
import java.util.function.Consumer;

/** Owner-local scheduling UI. No automatic action is approved by generated text. */
final class AssistantScheduleUi {
    private static void notice(Activity a,String msg){new AlertDialog.Builder(a).setMessage(msg).setPositiveButton("Close",null).show();}
    private static String date(long at){
        if(at<=0)return "None";
        return DateFormat.getDateTimeInstance().format(new Date(at))+" ("+
            java.util.TimeZone.getDefault().getID()+")";
    }
    private static String kind(String value){return "conditional".equals(value)?"Conditional notification":"inference".equals(value)?"Offline AI answer":"Reminder";}
    private static String cadence(JSONObject row){
        int minutes=row.optInt("interval_minutes");
        return "conditional".equals(row.optString("kind"))?
            "Check every "+minutes+" minutes · "+(row.optBoolean("condition_once")?"Once when matched":"On observed false-to-true transitions"):
            cadence(minutes);
    }
    private static String conditionDetail(JSONObject row){
        if(!"conditional".equals(row.optString("kind")))return "";
        ConditionalScheduleRule rule=new ConditionalScheduleRule(row.optString("condition"),row.optInt("condition_threshold"));
        return "\nCondition: "+rule.description()+"\nLast observation: "+row.optString("condition_observation","not_observed")+
            " · "+date(row.optLong("condition_observed_ms"))+
            "\nPrerequisite: "+row.optString("dependency_state","not_required")+
            (row.optString("dependency_occurrence").isEmpty()?"":"\nPrerequisite receipt: "+row.optString("dependency_occurrence"))+
            (row.optBoolean("condition_latched")?"\nWaiting for an observed false state before rearming.":"");
    }
    private static String cadence(int mins){return mins==0?"Once":"Every "+mins+" minutes";}
    private static String state(JSONObject row){
        long next=row.optLong("next_ms");boolean enabled=row.optBoolean("enabled");
        if(AssistantSchedules.active(row))return "Occurrence in progress";
        if(next>0&&!enabled)return "Paused";
        if(next>0&&enabled&&AssistantSchedules.local(row)){
            if("alarm_unavailable".equals(ReminderAlarmReceiver.state())||
               "encrypted_schedule_unavailable".equals(ReminderAlarmReceiver.state()))
                return "Saved; Android alarm unavailable";
            return next<=System.currentTimeMillis()?"Due; awaiting Android delivery":"Scheduled · Android may defer delivery";
        }
        if(next>0&&enabled&&!AgentService.running)return "Waiting for Control service";
        if(next>0&&enabled&&next<=System.currentTimeMillis())return "Due; awaiting execution";
        if(next>0&&enabled)return "Scheduled";
        String last=row.optString("last_state","not_run");
        return "completed".equals(last)?"Completed":"No further execution · "+last.replace('_',' ');
    }
    private static void heading(Activity a,LinearLayout form,String title,String helper){
        TextView label=DesignSystem.text(a,title,14,DesignSystem.TEXT,true);
        label.setPadding(0,DesignSystem.dp(a,12),0,DesignSystem.dp(a,4));form.addView(label);
        if(!helper.isEmpty())form.addView(DesignSystem.text(a,helper,12,DesignSystem.MUTED,false));
    }
    private static android.widget.ScrollView scroll(Activity a,LinearLayout form){
        android.widget.ScrollView sc=new android.widget.ScrollView(a);sc.addView(form);return sc;
    }
    static void show(Activity a){showPage(a,0);}
    private static void showPage(Activity a,long after){
        if(a.isFinishing())return;
        try{
            AssistantSchedules.Page page=AssistantSchedules.page(a,after,50,false);
            JSONArray list=page.rows();
            LinearLayout form=DesignSystem.vertical(a);
            form.setPadding(DesignSystem.dp(a,16),DesignSystem.dp(a,8),DesignSystem.dp(a,16),DesignSystem.dp(a,8));
            form.addView(DesignSystem.text(a,AgentService.running?"Control service active":"Control service stopped",15,
                AgentService.running?DesignSystem.TEAL:DesignSystem.WARNING,true));
            heading(a,form,page.total()+" saved tasks · "+list.length()+" on this page",
                "Reminders and conditional checks use Android's inexact local alarms, independently of remote access. "+
                "Offline AI tasks retain their existing service requirement. No external actions execute automatically.");
            AlertDialog dialog=new AlertDialog.Builder(a).setTitle("Scheduled tasks").setView(scroll(a,form))
                .setPositiveButton("Create task",(d,w)->chooseTask(a)).setNeutralButton("Refresh",(d,w)->showPage(a,after))
                .setNegativeButton("Close",null).create();
            if(list.length()==0)form.addView(DesignSystem.text(a,"No scheduled tasks. Create a reminder or a conditional notification.",13,DesignSystem.MUTED,false));
            for(int i=0;i<list.length();i++){
                JSONObject row=list.getJSONObject(i);
                LinearLayout item=DesignSystem.card(a);
                item.addView(DesignSystem.text(a,row.getString("title"),16,DesignSystem.TEXT,true));
                heading(a,item,kind(row.getString("kind"))+" · "+cadence(row),
                    state(row)+"\nNext: "+date(row.optLong("next_ms"))+conditionDetail(row));
                DesignSystem.clickable(item,a,DesignSystem.SURFACE,DesignSystem.EDGE,22);
                item.setOnClickListener(v->{dialog.dismiss();try{detail(a,AssistantSchedules.read(a,row.getString("id")));}catch(Exception failure){notice(a,"Task unavailable.");}});
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=DesignSystem.dp(a,9);
                form.addView(item,lp);
                android.widget.Button history=new android.widget.Button(a);history.setText("Occurrence history");
                history.setOnClickListener(v->{try{showHistory(a,row.getString("id"),0);}catch(Exception unavailable){notice(a,"History unavailable.");}});
                form.addView(history);
            }
            if(after>0){android.widget.Button first=new android.widget.Button(a);first.setText("First page");form.addView(first);
                first.setOnClickListener(v->{dialog.dismiss();showPage(a,0);});}
            if(page.next()>0){android.widget.Button more=new android.widget.Button(a);more.setText("Next page");form.addView(more);
                more.setOnClickListener(v->{dialog.dismiss();showPage(a,page.next());});}
            dialog.show();
        }catch(Exception failure){notice(a,"Encrypted scheduled tasks unavailable.");}
    }
    private static EditText field(Activity a,LinearLayout form,String title,String value,boolean numeric){
        EditText e=new EditText(a);e.setId(android.view.View.generateViewId());
        e.setText(value);e.setSaveEnabled(false);
        e.setImportantForAutofill(android.view.View.IMPORTANT_FOR_AUTOFILL_NO);
        if(numeric){e.setInputType(InputType.TYPE_CLASS_NUMBER);e.setSingleLine(true);}
        e.setTextColor(DesignSystem.TEXT);
        TextView label=DesignSystem.text(a,title,13,DesignSystem.TEXT,true);
        label.setLabelFor(e.getId());label.setPadding(0,DesignSystem.dp(a,8),0,0);
        form.addView(label);form.addView(e);return e;
    }
    private static Integer boundedNumber(EditText field,int min,int max,String help){
        try{
            int value=Integer.parseInt(field.getText().toString().strip());
            if(value>=min&&value<=max){field.setError(null);return value;}
        }catch(NumberFormatException invalid){}
        field.setError(help);field.requestFocus();return null;
    }
    private static void relevantOnly(Spinner selector,LinearLayout region,int position){
        android.widget.AdapterView.OnItemSelectedListener update=new android.widget.AdapterView.OnItemSelectedListener(){
            @Override public void onItemSelected(android.widget.AdapterView<?> parent,android.view.View item,int index,long id){
                region.setVisibility(index==position?android.view.View.VISIBLE:android.view.View.GONE);
            }
            @Override public void onNothingSelected(android.widget.AdapterView<?> parent){
                region.setVisibility(android.view.View.GONE);
            }
        };
        selector.setOnItemSelectedListener(update);
        region.setVisibility(selector.getSelectedItemPosition()==position?android.view.View.VISIBLE:android.view.View.GONE);
    }
    private static void chooseTask(Activity a){
        new AlertDialog.Builder(a).setTitle("Create local task")
            .setItems(new String[]{"Scheduled reminder","Conditional notification","Existing offline inference task"},(d,i)->{
                if(i==1)createConditional(a);
                else create(a,i==2);
            }).setNegativeButton("Cancel",(d,w)->show(a)).show();
    }
    private static void choosePrerequisite(Activity a,long after,Consumer<JSONObject> selected){
        try{
            AssistantSchedules.Page page=AssistantSchedules.page(a,after,50,true);
            JSONArray rows=page.rows();
            java.util.ArrayList<String> labels=new java.util.ArrayList<>();
            labels.add("No prerequisite");
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);
                labels.add(row.getString("title")+" · "+state(row));
            }
            if(page.next()>0)labels.add("Next page");
            if(after>0)labels.add("First page");
            new AlertDialog.Builder(a).setTitle("Choose local prerequisite")
                .setItems(labels.toArray(new String[0]),(d,index)->{
                    if(index==0){selected.accept(null);return;}
                    if(index<=rows.length()){selected.accept(rows.optJSONObject(index-1));return;}
                    if(page.next()>0&&index==rows.length()+1)choosePrerequisite(a,page.next(),selected);
                    else choosePrerequisite(a,0,selected);
                }).setNegativeButton("Cancel",null).show();
        }catch(Exception unavailable){notice(a,"Local task prerequisites unavailable.");}
    }
    private static void showHistory(Activity a,String id,long after){
        try{
            JSONArray rows=AssistantSchedules.history(a,id,after,50);
            LinearLayout form=DesignSystem.vertical(a);
            form.setPadding(DesignSystem.dp(a,16),DesignSystem.dp(a,8),DesignSystem.dp(a,16),DesignSystem.dp(a,8));
            heading(a,form,"Retained occurrence receipts","Local completion and notification delivery are separate outcomes.");
            for(int i=0;i<rows.length();i++){
                JSONObject receipt=rows.getJSONObject(i);
                LinearLayout item=DesignSystem.card(a);
                heading(a,item,receipt.getString("state")+" · "+date(receipt.optLong("finished_ms")),
                    "Occurrence: "+receipt.getString("occurrence_id")+"\nDue: "+date(receipt.optLong("due_ms"))+
                    "\nNotification: "+receipt.optString("notification","unknown"));
                if(receipt.has("result"))item.addView(DesignSystem.text(a,receipt.optString("result"),13,DesignSystem.TEXT,false));
                form.addView(item);
            }
            AlertDialog dialog=new AlertDialog.Builder(a).setTitle("Occurrence history").setView(scroll(a,form))
                .setPositiveButton("Close",null).create();
            if(rows.length()==50){
                long next=rows.getJSONObject(49).getLong("_journal_seq");
                android.widget.Button more=new android.widget.Button(a);more.setText("Next page");form.addView(more);
                more.setOnClickListener(v->{dialog.dismiss();showHistory(a,id,next);});
            }
            if(after>0){
                android.widget.Button first=new android.widget.Button(a);first.setText("First page");form.addView(first);
                first.setOnClickListener(v->{dialog.dismiss();showHistory(a,id,0);});
            }
            dialog.show();
        }catch(Exception unavailable){notice(a,"Retained occurrence history unavailable.");}
    }
    private static void createConditional(Activity a){
        LinearLayout form=new LinearLayout(a);form.setOrientation(LinearLayout.VERTICAL);
        form.setPadding(DesignSystem.dp(a,20),0,DesignSystem.dp(a,20),0);
        heading(a,form,"Title and notification","A private local notification, not an AI prompt or remote command.");
        EditText title=field(a,form,"Task title","",false);
        EditText prompt=field(a,form,"Notification text","",false);
        String[] types={ConditionalScheduleRule.BATTERY_LOW,ConditionalScheduleRule.CHARGING,
            ConditionalScheduleRule.UNPLUGGED,ConditionalScheduleRule.VALIDATED,
            ConditionalScheduleRule.NOT_VALIDATED,ConditionalScheduleRule.WIFI};
        String[] labels={"Battery at or below threshold","External power connected","External power disconnected",
            "Validated internet available","No validated internet on default network","Validated Wi-Fi"};
        heading(a,form,"Observed condition","A missing or changing observation never counts as a match.");
        Spinner condition=new Spinner(a);condition.setAdapter(new ArrayAdapter<>(a,android.R.layout.simple_spinner_dropdown_item,labels));
        form.addView(condition);
        LinearLayout battery=DesignSystem.vertical(a);
        EditText threshold=field(a,battery,"Battery threshold (%)","20",true);
        form.addView(battery);relevantOnly(condition,battery,0);
        heading(a,form,"Check schedule","Android may defer inexact checks; brief state changes between checks may not be observed.");
        EditText delay=field(a,form,"First check delay (minutes)","1",true);
        EditText interval=field(a,form,"Check every (minutes, minimum 15)","15",true);
        Spinner repeat=new Spinner(a);repeat.setAdapter(new ArrayAdapter<>(a,android.R.layout.simple_spinner_dropdown_item,
            new String[]{"Once when condition matches","Repeat on observed false-to-true transitions"}));form.addView(repeat);
        heading(a,form,"Prerequisite","Optional: wait for a new completed occurrence of an existing local task. Previous results and manual retries do not qualify.");
        final String[] selectedParent={"","No prerequisite"};
        android.widget.Button parent=new android.widget.Button(a);parent.setText("No prerequisite");form.addView(parent);
        parent.setOnClickListener(v->choosePrerequisite(a,0,row->{
            try{selectedParent[0]=row==null?"":row.getString("id");
                selectedParent[1]=row==null?"No prerequisite":row.getString("title");
                parent.setText(selectedParent[1]);}
            catch(Exception unavailable){notice(a,"Local task prerequisite unavailable.");}
        }));
        TextView error=DesignSystem.text(a,"",12,DesignSystem.WARNING,true);form.addView(error);
        AlertDialog dialog=new AlertDialog.Builder(a).setTitle("Conditional notification").setView(scroll(a,form))
            .setPositiveButton("Review",null).setNegativeButton("Cancel",(d,w)->show(a)).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{
                int selected=condition.getSelectedItemPosition();
                if(selected<0||selected>=types.length)return;
                Integer level=0;
                if(selected==0){level=boundedNumber(threshold,1,100,"Enter 1–100%.");if(level==null)return;}
                ConditionalScheduleRule rule=new ConditionalScheduleRule(types[selected],level);
                String name=title.getText().toString().strip(),message=prompt.getText().toString();
                Integer checkedDelay=boundedNumber(delay,1,525600,"Enter 1–525600 minutes.");if(checkedDelay==null)return;
                Integer checkedInterval=boundedNumber(interval,15,525600,"Enter 15–525600 minutes.");if(checkedInterval==null)return;
                int first=checkedDelay,minutes=checkedInterval;
                new AssistantSchedulePlan("reminder",name,first,minutes,message);
                boolean once=repeat.getSelectedItemPosition()==0;
                String prerequisite=selectedParent[0],prerequisiteName=selectedParent[1];
                dialog.dismiss();
                new AlertDialog.Builder(a).setTitle("Authorize conditional notification")
                    .setMessage(name+"\n"+rule.description()+"\nFirst check: "+date(AssistantSchedulePlan.first(System.currentTimeMillis(),first))+
                        "\nCheck interval: "+minutes+" minutes\n"+(once?"Stop after first match":"Repeat only after observed false then true")+
                        "\nPrerequisite: "+prerequisiteName+"\n\n"+message+
                        "\n\nOnly local notification delivery is authorized. No model, remote access or external action. Android may defer checks.")
                    .setPositiveButton("Save condition",(d,w)->{
                        try{AssistantSchedules.createConditional(a,name,message,rule,first,minutes,once,prerequisite);show(a);}
                        catch(Exception failure){notice(a,"Conditional task not saved: "+failure.getClass().getSimpleName());}
                    }).setNegativeButton("Cancel",(d,w)->show(a)).show();
            }catch(Exception invalid){error.setText("Enter valid title, text, delay, threshold and check interval (15–525600 minutes).");}
        }));dialog.show();
    }
    private static void create(Activity a,boolean inference){
        LinearLayout form=new LinearLayout(a);form.setOrientation(LinearLayout.VERTICAL);
        form.setPadding(DesignSystem.dp(a,20),0,DesignSystem.dp(a,20),0);
        heading(a,form,"Task type","Choose a notification or an offline inference result.");
        Spinner mode=new Spinner(a);
        mode.setAdapter(new ArrayAdapter<>(a,android.R.layout.simple_spinner_dropdown_item,new String[]{"Reminder","Offline AI answer"}));
        mode.setSelection(inference?1:0);
        form.addView(mode);
        EditText title=field(a,form,"Task title","",false);
        EditText prompt=field(a,form,"Reminder text or offline instructions","",false);
        EditText delay=field(a,form,"Start after (minutes)","15",true);
        heading(a,form,"Repeat","");
        Spinner recurrence=new Spinner(a);
        recurrence.setAdapter(new ArrayAdapter<>(a,android.R.layout.simple_spinner_dropdown_item,new String[]{"Run once","Repeat on an interval"}));
        form.addView(recurrence);
        LinearLayout recurring=DesignSystem.vertical(a);
        EditText interval=field(a,recurring,"Repeat every (minutes, minimum 15)","60",true);
        form.addView(recurring);relevantOnly(recurrence,recurring,1);
        TextView error=DesignSystem.text(a,"",12,DesignSystem.WARNING,true);form.addView(error);
        AlertDialog dialog=new AlertDialog.Builder(a).setTitle("Create scheduled task").setView(scroll(a,form))
            .setPositiveButton("Review",null).setNegativeButton("Cancel",null).create();
        dialog.setOnShowListener(ignored->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            try{
                Integer start=boundedNumber(delay,1,525600,"Enter 1–525600 minutes.");if(start==null)return;
                Integer repeatMinutes=0;
                if(recurrence.getSelectedItemPosition()==1){
                    repeatMinutes=boundedNumber(interval,15,525600,"Enter 15–525600 minutes.");
                    if(repeatMinutes==null)return;
                }
                AssistantSchedulePlan p=new AssistantSchedulePlan(mode.getSelectedItemPosition()==0?"reminder":"inference",
                    title.getText().toString().strip(),start,repeatMinutes,prompt.getText().toString());
                dialog.dismiss();review(a,p,null,id->show(a));
            }catch(Exception invalid){error.setText("Enter a title and reminder text or offline instructions.");}
        }));
        dialog.show();
    }
    static void review(Activity a,AssistantSchedulePlan p,String id,Consumer<String> created){
        new AlertDialog.Builder(a).setTitle("Authorize local schedule")
            .setMessage(p.title+"\nType: "+kind(p.kind)+"\nFirst execution: "+p.delayMinutes+" minutes after approval"+
                "\nApproximate local time: "+date(AssistantSchedulePlan.first(System.currentTimeMillis(),p.delayMinutes))+
                "\nRepeat: "+cadence(p.intervalMinutes)+"\n\n"+p.prompt+
                "\n\nInstructions and latest result are encrypted on this phone. No external actions are authorized. "+
                ("reminder".equals(p.kind)?
                 "Android will request local reminder delivery; power restrictions may delay it. Remote Control access is not required.":
                 AgentService.running?"Control service is active.":"Control service is stopped; enable it before execution."))
            .setPositiveButton("Save schedule",(d,w)->{
                try{String saved=AssistantSchedules.create(a,p,id);created.accept(saved);}
                catch(Exception failure){notice(a,"Schedule was not saved: "+failure.getClass().getSimpleName());}
            }).setNegativeButton("Cancel",null).show();
    }
    private static void detail(Activity a,JSONObject r)throws Exception{
        String id=r.getString("id");
        boolean active=AssistantSchedules.active(r),enabled=r.optBoolean("enabled");
        String result=r.optString("last_result","");
        String summary="Type: "+kind(r.getString("kind"))+"\nState: "+state(r)+"\nNext: "+date(r.getLong("next_ms"))+
            "\nRecurrence: "+cadence(r)+conditionDetail(r)+
            "\nLast state: "+r.optString("last_state")+"\nLast finished: "+date(r.optLong("last_finished_ms"))+
            "\nNotification: "+r.optString("notification","not attempted")+"\n\nInstructions:\n"+r.getString("prompt")+
            (result.isEmpty()?"":"\n\nLatest result:\n"+result);
        JSONArray history=r.optJSONArray("reminder_history");
        if(history!=null&&history.length()>0){
            summary+="\n\nRecent reminder occurrences:";
            for(int i=history.length()-1;i>=0;i--){
                JSONObject entry=history.getJSONObject(i);
                summary+="\n"+date(entry.optLong("due_ms"))+" · "+entry.optString("state")+
                    " · "+entry.optString("notification")+
                    (entry.has("condition")?" · Condition "+entry.optString("condition_observation")+
                        " at "+date(entry.optLong("condition_observed_ms")):"")+
                    (entry.optBoolean("manual_retry")?" · Owner retry":"")+
                    (entry.optLong("skipped_intervals")>0?" · "+entry.optLong("skipped_intervals")+" missed intervals skipped":"");
            }
        }
        String primary=enabled?(active?"Pause future runs":"Pause"):(active?"Resume future runs":"Resume");
        AlertDialog.Builder dialog=new AlertDialog.Builder(a).setTitle(r.getString("title")).setMessage(summary)
            .setNegativeButton("Back",(d,w)->show(a));
        if(r.getLong("next_ms")>0)dialog.setPositiveButton(primary,(d,w)->{
            try{AssistantSchedules.pause(a,id,!enabled);show(a);}
            catch(Exception failure){notice(a,"Task change unavailable.");}
        });
        if(active&&r.getString("kind").equals("inference")){
            dialog.setNeutralButton("Cancel run",(d,w)->{
                try{AssistantSchedules.cancel(a,id);show(a);}
                catch(Exception failure){notice(a,"Cancellation could not be confirmed.");}
            });
        }else if(!active&&AssistantSchedules.local(r)&&
                  ("outcome_unknown".equals(r.optString("last_state"))||
                   "notification_unavailable".equals(r.optString("notification"))||
                   "notification_post_requested".equals(r.optString("notification")))){
            dialog.setNeutralButton("Reminder actions",(d,w)->new AlertDialog.Builder(a)
              .setTitle("Reminder actions").setItems(new String[]{"Retry now","Delete schedule"},(choice,index)->{
                if(index==0)new AlertDialog.Builder(a).setTitle("Post a new reminder?")
                  .setMessage("An earlier notification may already have appeared. This creates a separate, owner-requested retry without altering future scheduled times.")
                  .setPositiveButton("Retry",(x,y)->{
                    try{AssistantSchedules.retryReminder(a,id);show(a);}
                    catch(Exception failure){notice(a,"Reminder retry unavailable.");}
                  }).setNegativeButton("Cancel",null).show();
                else new AlertDialog.Builder(a).setTitle("Delete this schedule and retained history?")
                  .setPositiveButton("Delete",(x,y)->{try{AssistantSchedules.delete(a,id);show(a);}catch(Exception failure){notice(a,"Unable to delete.");}})
                  .setNegativeButton("Cancel",null).show();
              }).setNegativeButton("Back",(x,y)->show(a)).show());
        }else if(!active){
            dialog.setNeutralButton("Delete",(d,w)->{
                new AlertDialog.Builder(a).setTitle("Delete this schedule and retained result?")
                    .setPositiveButton("Delete",(x,y)->{try{AssistantSchedules.delete(a,id);show(a);}catch(Exception failure){notice(a,"Unable to delete.");}})
                    .setNegativeButton("Cancel",null).show();
            });
        }
        dialog.show();
    }
}
