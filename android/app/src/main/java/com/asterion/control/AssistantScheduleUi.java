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
    private static String kind(String value){return switch(value){case "conditional"->"Conditional notification";case "conditional_inference"->"Conditional native AI answer";case "inference"->"Offline AI answer";default->"Reminder";};}
    private static String cadence(JSONObject row){
        int minutes=row.optInt("interval_minutes");
        return AssistantSchedules.conditional(row)?
            "Check every "+minutes+" minutes · "+(row.optBoolean("condition_once")?"Once when matched":"On observed false-to-true transitions"):
            cadence(minutes);
    }
    private static String conditionDetail(JSONObject row){
        if(!AssistantSchedules.conditional(row))return "";
        ConditionalScheduleRule rule=new ConditionalScheduleRule(row.optString("condition"),row.optInt("condition_threshold"));
        return "\nCondition: "+rule.description()+"\nLast observation: "+row.optString("condition_observation","not_observed")+
            " · "+date(row.optLong("condition_observed_ms"))+
            "\nPrerequisite: "+row.optString("dependency_state","not_required")+
            (row.optString("dependency_occurrence").isEmpty()?"":"\nPrerequisite receipt: "+row.optString("dependency_occurrence"))+
            (row.optBoolean("condition_latched")&&!row.optBoolean("condition_once")?"\nWaiting for an observed false state before rearming.":"");
    }
    private static String cadence(int mins){return mins==0?"Once":"Every "+mins+" minutes";}
    private static String state(JSONObject row){
        long next=row.optLong("next_ms");boolean enabled=row.optBoolean("enabled");
        if(AssistantSchedules.active(row)){
            return switch(row.optString("native_task_state")){
                case "blocked"->"Waiting in Native work";
                case "paused"->"Paused in Native work";
                case "queued"->"Queued in Native work";
                default->"Occurrence in progress";
            };
        }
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
    static void show(Activity a){
        if(a.isFinishing())return;
        try{
            JSONArray list=AssistantSchedules.list(a);
            LinearLayout form=DesignSystem.vertical(a);
            form.setPadding(DesignSystem.dp(a,16),DesignSystem.dp(a,8),DesignSystem.dp(a,16),DesignSystem.dp(a,8));
            form.addView(DesignSystem.text(a,AgentService.running?"Control service active":"Control service stopped",15,
                AgentService.running?DesignSystem.TEAL:DesignSystem.WARNING,true));
            heading(a,form,list.length()+" saved tasks",
                "Reminders and conditional notifications use Android's inexact local alarms, independently of remote access. "+
                "Timed and conditional native answers require the active Control service. No external actions execute automatically.");
            AlertDialog dialog=new AlertDialog.Builder(a).setTitle("Scheduled tasks").setView(scroll(a,form))
                .setPositiveButton("Create task",(d,w)->chooseTask(a)).setNeutralButton("Refresh",(d,w)->show(a))
                .setNegativeButton("Close",null).create();
            if(list.length()==0)form.addView(DesignSystem.text(a,"No scheduled tasks. Create a reminder, condition, or native answer.",13,DesignSystem.MUTED,false));
            for(int i=0;i<list.length();i++){
                JSONObject row=list.getJSONObject(i);
                LinearLayout item=DesignSystem.card(a);
                item.addView(DesignSystem.text(a,row.getString("title"),16,DesignSystem.TEXT,true));
                heading(a,item,kind(row.getString("kind"))+" · "+cadence(row),
                    state(row)+"\nNext: "+date(row.optLong("next_ms"))+conditionDetail(row));
                DesignSystem.clickable(item,a,DesignSystem.SURFACE,DesignSystem.EDGE,22);
                item.setOnClickListener(v->{dialog.dismiss();try{detail(a,row);}catch(Exception failure){notice(a,"Task unavailable.");}});
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.topMargin=DesignSystem.dp(a,9);
                form.addView(item,lp);
            }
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
            .setItems(new String[]{"Scheduled reminder","Conditional notification","Scheduled native AI answer","Conditional native AI answer"},(d,i)->{
                if(i==1||i==3)createConditional(a,i==3);
                else create(a,i==2);
            }).setNegativeButton("Cancel",(d,w)->show(a)).show();
    }
    private static void createConditional(Activity a,boolean nativeAnswer){
        LinearLayout form=new LinearLayout(a);form.setOrientation(LinearLayout.VERTICAL);
        form.setPadding(DesignSystem.dp(a,20),0,DesignSystem.dp(a,20),0);
        heading(a,form,nativeAnswer?"Title and native answer":"Title and notification",nativeAnswer?"Run a private read-only native answer when the selected condition is actually observed. No remote command or external action.":"A private local notification, not an AI prompt or remote command.");
        EditText title=field(a,form,"Task title","",false);
        EditText prompt=field(a,form,nativeAnswer?"Instructions for native answer":"Notification text","",false);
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
        heading(a,form,"Check schedule",nativeAnswer?"The active Control service checks when native Work is available. Brief unobserved transitions never trigger a run.":"Android may defer inexact checks; brief state changes between checks may not be observed.");
        EditText delay=field(a,form,"First check delay (minutes)","1",true);
        EditText interval=field(a,form,"Check every (minutes, minimum 15)","15",true);
        Spinner repeat=new Spinner(a);repeat.setAdapter(new ArrayAdapter<>(a,android.R.layout.simple_spinner_dropdown_item,
            new String[]{"Once when condition matches","Repeat on observed false-to-true transitions"}));form.addView(repeat);
        heading(a,form,"Prerequisite","Optional: wait for a new completed notification or verified native answer. Previous results, unverified native responses and manual retries do not qualify.");
        java.util.ArrayList<String> ids=new java.util.ArrayList<>(),names=new java.util.ArrayList<>();
        ids.add("");names.add("No prerequisite");
        try{
            JSONArray rows=AssistantSchedules.list(a);
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);
                if(AssistantSchedules.eligiblePrerequisite(row)&&row.optLong("next_ms")>0){
                    ids.add(row.getString("id"));names.add(row.getString("title")+" · "+state(row));
                }
            }
        }catch(Exception unavailable){notice(a,"Local task prerequisites unavailable.");return;}
        Spinner parent=new Spinner(a);parent.setAdapter(new ArrayAdapter<>(a,android.R.layout.simple_spinner_dropdown_item,names));form.addView(parent);
        TextView error=DesignSystem.text(a,"",12,DesignSystem.WARNING,true);form.addView(error);
        AlertDialog dialog=new AlertDialog.Builder(a).setTitle(nativeAnswer?"Conditional native AI answer":"Conditional notification").setView(scroll(a,form))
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
                new AssistantSchedulePlan(nativeAnswer?"inference":"reminder",name,first,minutes,message);
                boolean once=repeat.getSelectedItemPosition()==0;
                String prerequisite=ids.get(parent.getSelectedItemPosition()),prerequisiteName=names.get(parent.getSelectedItemPosition());
                dialog.dismiss();
                new AlertDialog.Builder(a).setTitle(nativeAnswer?"Authorize conditional native answer":"Authorize conditional notification")
                    .setMessage(name+"\n"+rule.description()+"\nFirst check: "+date(AssistantSchedulePlan.first(System.currentTimeMillis(),first))+
                        "\nCheck interval: "+minutes+" minutes\n"+(once?"Stop after first match":"Repeat only after observed false then true")+
                        "\nPrerequisite: "+prerequisiteName+"\n\n"+message+
                        (nativeAnswer?"\n\nOnly a private read-only native answer is authorized. The active Control service and an actual observed match are required; no proposed tools or external actions execute automatically.":"\n\nOnly local notification delivery is authorized. No model, remote access or external action. Android may defer checks."))
                    .setPositiveButton("Save condition",(d,w)->{
                        try{AssistantSchedules.createConditional(a,name,message,rule,first,minutes,once,prerequisite,nativeAnswer);show(a);}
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
    private static void reviewCurrentRun(Activity a,AssistantScheduleAdmission.ReviewedOccurrence pin){
        try{
            AssistantScheduleAdmission.ReviewedRun reviewed=AssistantSchedules.reviewRun(a,pin);
            java.util.ArrayList<String> actions=new java.util.ArrayList<>(),labels=new java.util.ArrayList<>();
            if(reviewed.permits("pause")){actions.add("pause");labels.add("Pause this occurrence");}
            if(reviewed.permits("resume")){actions.add("resume");labels.add("Resume this occurrence");}
            if(reviewed.permits("cancel")){actions.add("cancel");labels.add("Cancel this occurrence");}
            String summary="Current native Work: "+reviewed.status()+(reviewed.requested().isBlank()?"":" · "+reviewed.requested()+" requested")+"\nOccurrence: "+pin.occurrence()+"\nFuture runs are controlled separately. No new occurrence is submitted.";
            LinearLayout body=DesignSystem.vertical(a);body.setPadding(DesignSystem.dp(a,20),DesignSystem.dp(a,8),DesignSystem.dp(a,20),DesignSystem.dp(a,8));
            body.addView(DesignSystem.text(a,summary,14,DesignSystem.TEXT,false));
            AlertDialog dialog=new AlertDialog.Builder(a).setTitle("Current scheduled run").setView(scroll(a,body)).setNegativeButton("Back",(d,w)->show(a)).setNeutralButton("Refresh",(d,w)->reviewCurrentRun(a,pin)).create();
            if(actions.isEmpty())body.addView(DesignSystem.text(a,"No control available for this occurrence. Review its latest schedule status.",13,DesignSystem.MUTED,false));
            for(int i=0;i<actions.size();i++){
                String action=actions.get(i),label=labels.get(i);TextView button=DesignSystem.text(a,label,15,DesignSystem.TEXT,true);
                button.setPadding(0,DesignSystem.dp(a,14),0,DesignSystem.dp(a,14));DesignSystem.clickable(button,a,DesignSystem.SURFACE,DesignSystem.EDGE,12);
                body.addView(button);button.setOnClickListener(v->{dialog.dismiss();new AlertDialog.Builder(a).setTitle(label+"?")
                    .setMessage(summary).setPositiveButton("Confirm",(d,w)->{
                        try{String receipt=AssistantSchedules.controlReviewedRun(a,reviewed,action);new AlertDialog.Builder(a).setMessage(receipt).setPositiveButton("Review schedule",(x,y)->show(a)).show();}
                        catch(Exception changed){new AlertDialog.Builder(a).setMessage("The reviewed occurrence is no longer controllable. No new run was submitted.").setPositiveButton("Review schedule",(x,y)->show(a)).show();}
                    }).setNegativeButton("Back",(d,w)->show(a)).show();});
            }
            dialog.show();
        }catch(Exception changed){new AlertDialog.Builder(a).setMessage("Current occurrence unavailable or changed. No new run was submitted.").setPositiveButton("Review schedule",(d,w)->show(a)).show();}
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
            summary+="\n\nRecent occurrences:";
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
        if(active&&AssistantSchedules.inference(r)){
            AssistantScheduleAdmission.ReviewedOccurrence pin=AssistantScheduleAdmission.ReviewedOccurrence.of(r);
            dialog.setNeutralButton("Current run",(d,w)->reviewCurrentRun(a,pin));
        }else if(!active&&AssistantSchedules.local(r)&&
                  ("outcome_unknown".equals(r.optString("last_state"))||
                   "notification_unavailable".equals(r.optString("notification"))||
                   "notification_post_requested".equals(r.optString("notification")))){
            dialog.setNeutralButton("Reminder actions",(d,w)->new AlertDialog.Builder(a)
              .setTitle("Reminder actions").setItems(new String[]{"Retry now","Delete schedule"},(choice,index)->{
                if(index==0)new AlertDialog.Builder(a).setTitle("Post a new reminder?")
                  .setMessage("An earlier notification may already have appeared. This creates a separate, owner-requested retry without altering future scheduled times.")
                  .setPositiveButton("Retry",(x,y)->{
                    try{AssistantSchedules.retryReminder(a,AssistantScheduleAdmission.ReviewedReminder.of(r));show(a);}
                    catch(Exception failure){notice(a,"Reviewed reminder retry unavailable or changed. Review the current occurrence.");}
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
