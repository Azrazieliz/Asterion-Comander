package com.asterion.control;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.UUID;

/** Extends the existing owner-enabled AgentService tick and native inference queue.
 * No external calls, no new model engine, no automatic dispatch of model-proposed actions.
 */
final class AssistantSchedules {
    private static final Object LOCK=new Object();
    private static final String CHANNEL="asterion_local_schedules";
    // A slow condition observer never holds the mutation lock. The exact
    // encrypted journal revision is checked again before it can fire.
    private static final java.util.Set<String> OBSERVING=new java.util.HashSet<>();
    record Page(JSONArray rows,long next,long total){}
    static Page page(Context c,long after,int limit,boolean prerequisites)throws Exception{
        return ControlAssistantMemory.schedules(c,rows->{
            JSONArray page=rows.page(after,limit,prerequisites);
            long next=page.length()==limit?page.getJSONObject(page.length()-1).getLong("_journal_seq"):0;
            return new Page(page,next,rows.count());
        });
    }
    static JSONObject read(Context c,String id)throws Exception{return ControlAssistantMemory.schedules(c,rows->rows.require(id));}
    static JSONArray history(Context c,String id,long after,int limit)throws Exception{
        return ControlAssistantMemory.schedules(c,rows->{rows.require(id);return rows.receipts(id,after,limit);});
    }
    private static void put(Context c,JSONObject row)throws Exception{
        ControlAssistantMemory.schedules(c,rows->{rows.put(row);return null;});
    }
    static boolean active(JSONObject r){return "submitted".equals(r.optString("last_state"))||"reserved".equals(r.optString("last_state"))||"cancel_requested".equals(r.optString("last_state"));}
    static boolean local(JSONObject r){return "reminder".equals(r.optString("kind"))||"conditional".equals(r.optString("kind"));}
    static String createConditional(Context c,String title,String prompt,ConditionalScheduleRule rule,
        int delay,int checkMinutes,boolean once,String prerequisite)throws Exception{
        AssistantSchedulePlan validated=new AssistantSchedulePlan("reminder",title,delay,checkMinutes,prompt);
        if(checkMinutes<15)throw new IllegalArgumentException("Minimum check interval is 15 minutes");
        String parentId=prerequisite==null?"":prerequisite;
        synchronized(LOCK){
            String id=ControlAssistantMemory.schedules(c,rows->{
                String newId=UUID.randomUUID().toString(),previousOccurrence="";
                if(!parentId.isEmpty()){
                    JSONObject parent=rows.require(parentId);
                    if(!local(parent))throw new IllegalArgumentException("Choose a local task prerequisite");
                    previousOccurrence=parent.optString("occurrence_id","");
                }
                long now=System.currentTimeMillis();
                rows.put(new JSONObject().put("id",newId).put("kind","conditional").put("title",validated.title)
                    .put("prompt",validated.prompt).put("delay_minutes",delay).put("interval_minutes",checkMinutes)
                    .put("enabled",true).put("next_ms",AssistantSchedulePlan.first(now,delay))
                    .put("last_state","not_run").put("last_result","").put("last_finished_ms",0)
                    .put("condition",rule.type).put("condition_threshold",rule.threshold)
                    .put("condition_once",once).put("condition_latched",false)
                    .put("condition_observation","not_observed").put("condition_observed_ms",0)
                    .put("condition_dependency",parentId).put("dependency_baseline",previousOccurrence)
                    .put("dependency_admitted_ms",now).put("dependency_occurrence","")
                    .put("dependency_state",parentId.isEmpty()?"not_required":"waiting"));
                return newId;
            });
            rearmRemindersLocked(c);return id;
        }
    }
    static String create(Context c,AssistantSchedulePlan p,String id)throws Exception{
        final String identity=id==null?UUID.randomUUID().toString():id;
        if(!identity.matches("[a-f0-9-]{36}"))throw new IllegalArgumentException("Invalid schedule identity");
        synchronized(LOCK){
            ControlAssistantMemory.schedules(c,rows->{
                JSONObject prior=rows.get(identity);
                if(prior!=null){
                    if(!prior.getString("kind").equals(p.kind)||!prior.getString("prompt").equals(p.prompt)||
                        !prior.getString("title").equals(p.title)||prior.getInt("interval_minutes")!=p.intervalMinutes||
                        prior.getInt("delay_minutes")!=p.delayMinutes)throw new IllegalArgumentException("Schedule identity conflict");
                    return null;
                }
                if(p.kind.equals("inference")&&p.prompt.length()>OnDeviceModelProfile.read(c).inputChars)
                    throw new IllegalArgumentException("Prompt exceeds installed model input budget");
                rows.put(new JSONObject().put("id",identity).put("kind",p.kind).put("title",p.title).put("prompt",p.prompt)
                    .put("delay_minutes",p.delayMinutes).put("interval_minutes",p.intervalMinutes)
                    .put("enabled",true).put("next_ms",AssistantSchedulePlan.first(System.currentTimeMillis(),p.delayMinutes))
                    .put("last_state","not_run").put("last_result","").put("last_finished_ms",0));
                return null;
            });
            if("reminder".equals(p.kind))rearmRemindersLocked(c);
            return identity;
        }
    }
    static void pause(Context c,String id,boolean resume)throws Exception{
        synchronized(LOCK){
            JSONObject r=ControlAssistantMemory.schedules(c,rows->{
                JSONObject row=rows.require(id);
                if(resume){
                    long due=row.getLong("next_ms");
                    if(due==0)throw new IllegalStateException("One-time task has already been claimed; create a new task");
                    if(due<=System.currentTimeMillis())row.put("next_ms",AssistantSchedulePlan.first(System.currentTimeMillis(),
                        row.getInt("interval_minutes")==0?1:row.getInt("interval_minutes")));
                }
                row.put("enabled",resume);rows.put(row);return row;
            });
            if(local(r))rearmRemindersLocked(c);
        }
    }
    static void delete(Context c,String id)throws Exception{
        synchronized(LOCK){
            JSONObject row=ControlAssistantMemory.schedules(c,rows->{
                JSONObject r=rows.require(id);
                if(active(r))throw new IllegalStateException("Wait for the running occurrence or cancel it first");
                rows.delete(r);return r;
            });
            if(local(row)){
                NotificationManager manager=c.getSystemService(NotificationManager.class);
                if(manager!=null)manager.cancel("schedule-"+id,2301);
                rearmRemindersLocked(c);
            }
        }
    }
    static void cancel(Context c,String id)throws Exception{
        String occurrence=null;
        synchronized(LOCK){
            JSONObject r=read(c,id);
            if(active(r)&&r.getString("kind").equals("inference")){
                occurrence=r.getString("occurrence_id");
                // Withdraw the schedule's result authority before contacting
                // the executor. A lost cancel reply cannot publish its output.
                if(!"cancel_requested".equals(r.optString("last_state"))){
                    r.put("last_state","cancel_requested").put("cancel_requested_ms",System.currentTimeMillis());
                    put(c,r);
                }
            }else if("conditional".equals(r.getString("kind"))&&!active(r)){
                r.put("enabled",false);put(c,r);rearmRemindersLocked(c);
            }
        }
        if(occurrence!=null)OnDeviceAiJobs.cancel(c,occurrence);
    }
    private static String notifyResult(Context c,String scheduleId){
        try{
            NotificationManager nm=c.getSystemService(NotificationManager.class);
            if(nm==null||!nm.areNotificationsEnabled())return "notification_unavailable";
            nm.createNotificationChannel(new NotificationChannel(CHANNEL,"Asterion scheduled tasks",NotificationManager.IMPORTANCE_DEFAULT));
            NotificationChannel channel=nm.getNotificationChannel(CHANNEL);
            if(channel==null||channel.getImportance()==NotificationManager.IMPORTANCE_NONE)return "notification_unavailable";
            Intent open=new Intent(c,MainActivity.class).putExtra("open_schedules",true);
            open.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_SINGLE_TOP);
            PendingIntent action=PendingIntent.getActivity(c,scheduleId.hashCode(),open,PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT);
            nm.notify("schedule-"+scheduleId,2301,new Notification.Builder(c,CHANNEL)
                .setSmallIcon(android.R.drawable.ic_menu_recent_history)
                .setContentTitle("Asterion scheduled task")
                .setContentText("Open Control to review the result.")
                .setVisibility(Notification.VISIBILITY_SECRET)
                .setContentIntent(action).setAutoCancel(true).build());
            return "notification_posted";
        }catch(Exception unavailable){return "notification_unavailable";}
    }
    private static void finish(Context c,JSONObject r,String status,String output)throws Exception{
        if(!r.has("occurrence_id"))r.put("occurrence_id","legacy-uncertain-"+r.getString("id"));
        if(!r.has("last_due_ms"))r.put("last_due_ms",0);
        r.put("last_state",status).put("last_result",output).put("last_finished_ms",System.currentTimeMillis())
            .put("notification","not_attempted");
        ControlAssistantMemory.schedules(c,rows->{
            rows.put(r);rows.receipt(r.getString("id"),new JSONObject().put("occurrence_id",r.getString("occurrence_id"))
                .put("due_ms",r.getLong("last_due_ms")).put("state",status).put("finished_ms",r.getLong("last_finished_ms"))
                .put("result",output).put("notification","not_attempted_at_result_commit"));
            return null;
        });
        // Persist result before notification; no notification replay after process death.
        if(status.equals("completed")){
            String notice=notifyResult(c,r.getString("id"));
            r.put("notification",notice);
            ControlAssistantMemory.schedules(c,rows->{
                rows.put(r);rows.receiptNotification(r.getString("id"),r.getString("occurrence_id"),notice);return null;
            });
        }
    }
    private static void rearmRemindersLocked(Context c)throws Exception{
        long earliest=ControlAssistantMemory.schedules(c,rows->rows.earliestLocal(System.currentTimeMillis()));
        ReminderAlarmReceiver.arm(c,earliest);
    }
    static void rearmReminders(Context c)throws Exception{
        synchronized(LOCK){rearmRemindersLocked(c);}
    }
    private static JSONObject appendReminderHistory(JSONObject row)throws Exception{
        JSONArray old=row.optJSONArray("reminder_history"),history=new JSONArray();
        if(old!=null)for(int i=Math.max(0,old.length()-11);i<old.length();i++)history.put(old.getJSONObject(i));
        JSONObject receipt=new JSONObject().put("occurrence_id",row.getString("occurrence_id"))
          .put("due_ms",row.optLong("last_due_ms")).put("claimed_ms",row.optLong("last_claimed_ms"))
          .put("finished_ms",row.optLong("last_finished_ms")).put("state",row.getString("last_state"))
          .put("notification",row.optString("notification")).put("skipped_intervals",row.optLong("skipped_intervals"))
          .put("manual_retry",row.optBoolean("manual_retry"));
        if("conditional".equals(row.optString("kind")))receipt
          .put("condition",row.getString("condition")).put("condition_threshold",row.getInt("condition_threshold"))
          .put("condition_observation",row.optString("trigger_observation","unknown"))
          .put("condition_observed_ms",row.optLong("trigger_observed_ms"))
          .put("dependency_occurrence",row.optString("dependency_occurrence"));
        history.put(receipt);
        row.put("reminder_history",history);return receipt;
    }
    private static String notifyReminder(Context c,JSONObject r){
        try{
            NotificationManager nm=c.getSystemService(NotificationManager.class);
            if(nm==null||!nm.areNotificationsEnabled())return "notification_unavailable";
            nm.createNotificationChannel(new NotificationChannel(CHANNEL,"Asterion scheduled tasks",NotificationManager.IMPORTANCE_DEFAULT));
            NotificationChannel channel=nm.getNotificationChannel(CHANNEL);
            if(channel==null||channel.getImportance()==NotificationManager.IMPORTANCE_NONE)return "notification_unavailable";
            String id=r.getString("id"),occurrence=r.getString("occurrence_id");
            Intent open=new Intent(c,MainActivity.class).putExtra("open_schedules",true);
            open.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK|Intent.FLAG_ACTIVITY_SINGLE_TOP);
            PendingIntent action=PendingIntent.getActivity(c,id.hashCode(),open,PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT);
            android.os.Bundle extra=new android.os.Bundle();extra.putString("asterion_occurrence_id",occurrence);
            nm.notify("schedule-"+id,2301,new Notification.Builder(c,CHANNEL)
                .setSmallIcon(android.R.drawable.ic_menu_recent_history)
                .setContentTitle("Asterion reminder").setContentText("Open Control to review your reminder.")
                .setVisibility(Notification.VISIBILITY_SECRET).setContentIntent(action).setAutoCancel(true)
                .addExtras(extra).build());
            return activeReminderNotification(c,r)?"notification_posted":"notification_post_requested";
        }catch(Exception unavailable){return "notification_unavailable";}
    }
    private static boolean activeReminderNotification(Context c,JSONObject r){
        try{
            NotificationManager nm=c.getSystemService(NotificationManager.class);
            if(nm==null)return false;
            String tag="schedule-"+r.getString("id"),occurrence=r.getString("occurrence_id");
            for(android.service.notification.StatusBarNotification notice:nm.getActiveNotifications())
                if(notice.getId()==2301&&tag.equals(notice.getTag())&&
                   occurrence.equals(notice.getNotification().extras.getString("asterion_occurrence_id")))return true;
        }catch(Exception unavailable){}
        return false;
    }
    private static void finishReminder(Context c,JSONObject r,String notice,boolean completed)throws Exception{
        r.put("last_state",completed?"completed":"outcome_unknown")
          .put("last_result",completed?r.getString("prompt"):"Reminder dispatch was interrupted; no automatic replay.")
          .put("last_finished_ms",System.currentTimeMillis()).put("notification",notice);
        JSONObject receipt=appendReminderHistory(r);
        ControlAssistantMemory.schedules(c,rows->{
            rows.put(r);rows.receipt(r.getString("id"),receipt);
            if(completed&&!r.optBoolean("manual_retry")){
                // A receipt and its dependent authorizations commit together.
                // Pages bound memory; no collection-wide decryption or history
                // rotation can lose a prerequisite that has become satisfied.
                long after=0;
                for(;;){
                    JSONArray dependents=rows.dependents(r.getString("id"),after);
                    if(dependents.length()==0)break;
                    for(int i=0;i<dependents.length();i++){
                        JSONObject dependent=dependents.getJSONObject(i);
                        after=dependent.getLong("_journal_seq");
                        if(!"conditional".equals(dependent.optString("kind")))continue;
                        if(!r.getString("occurrence_id").equals(dependent.optString("dependency_baseline"))&&
                           r.optLong("last_claimed_ms")>=dependent.optLong("dependency_admitted_ms")){
                            dependent.put("dependency_occurrence",r.getString("occurrence_id")).put("dependency_state","satisfied");
                            rows.put(dependent);
                        }
                    }
                }
            }
            return null;
        });
    }
    private static void claimReminder(Context c,JSONObject r,long due,long now,boolean retry)throws Exception{
        int interval=r.getInt("interval_minutes");
        if(!retry&&"conditional".equals(r.optString("kind"))&&r.optBoolean("condition_once"))interval=0;
        if(!retry){
            long next=AssistantSchedulePlan.next(due,now,interval);
            r.put("next_ms",next).put("enabled",next>0);
        }
        String occurrence=retry?"reminder-retry-"+UUID.randomUUID():"schedule-"+r.getString("id")+"-"+due;
        r.put("occurrence_id",occurrence).put("last_due_ms",due).put("last_claimed_ms",now)
          .put("last_state","reserved").put("last_result","").put("last_finished_ms",0)
          .put("notification","pending_dispatch").put("manual_retry",retry)
          .put("skipped_intervals",retry||interval==0?0:Math.max(0,(now-due)/(60000L*interval)));
        put(c,r); // durable reservation before any OS-visible notification
        String notice=notifyReminder(c,r);
        finishReminder(c,r,notice,true);
    }
    private static boolean dependencySatisfied(Context c,JSONObject r)throws Exception{
        String id=r.getString("condition_dependency");
        if(id.isEmpty()){r.put("dependency_state","not_required");return true;}
        if(!r.optString("dependency_occurrence").isEmpty()){
            r.put("dependency_state","satisfied");return true;
        }
        // Normally finishReminder atomically persists the matching receipt
        // on the dependent. The legacy preview covers pre-migration states.
        JSONObject parent=ControlAssistantMemory.schedules(c,rows->rows.get(id));
        if(parent==null||!local(parent)){r.put("dependency_state","unavailable");return false;}
        String baseline=r.optString("dependency_baseline");
        long admitted=r.getLong("dependency_admitted_ms");
        JSONArray history=parent.optJSONArray("reminder_history");
        if(history!=null)for(int i=history.length()-1;i>=0;i--){
            JSONObject occurrence=history.getJSONObject(i);
            String candidate=occurrence.optString("occurrence_id","");
            if(!candidate.isEmpty()&&!candidate.equals(baseline)&&
               "completed".equals(occurrence.optString("state"))&&!occurrence.optBoolean("manual_retry")&&
               occurrence.optLong("claimed_ms")>=admitted&&occurrence.optLong("finished_ms")>=admitted){
                r.put("dependency_occurrence",candidate).put("dependency_state","satisfied");return true;
            }
        }
        r.put("dependency_state","waiting");return false;
    }
    private static void runConditionalChecks(Context c,ConditionalScheduleRule.Observer observer)throws Exception{
        // Renewable callback quantum, not a collection-size ceiling. Choose
        // earliest due rows by index and release LOCK during the observation.
        int fired=0;
        for(int checked=0;checked<16&&fired<4;checked++){
            JSONObject selected;String id;long revision,due;
            synchronized(LOCK){
                selected=ControlAssistantMemory.schedules(c,rows->rows.due("conditional",System.currentTimeMillis()));
                if(selected==null)return;
                id=selected.getString("id");revision=selected.getLong("_journal_revision");due=selected.getLong("next_ms");
                if(!OBSERVING.add(id))return;
            }
            try{
                ConditionalScheduleRule rule=new ConditionalScheduleRule(selected.getString("condition"),selected.getInt("condition_threshold"));
                long began=android.os.SystemClock.elapsedRealtime();
                ConditionalScheduleRule.Match sample;
                try{sample=observer.observe(rule);}catch(RuntimeException unavailable){sample=ConditionalScheduleRule.Match.UNKNOWN;}
                if(sample==null||android.os.SystemClock.elapsedRealtime()-began>5000)sample=ConditionalScheduleRule.Match.UNKNOWN;
                synchronized(LOCK){
                    JSONObject r=ControlAssistantMemory.schedules(c,rows->rows.get(id));
                    long now=System.currentTimeMillis();
                    if(r==null||r.getLong("_journal_revision")!=revision||active(r)||!r.optBoolean("enabled")||
                       r.getLong("next_ms")!=due||due>now)continue;
                    boolean prerequisite=dependencySatisfied(c,r),latched=r.optBoolean("condition_latched");
                    r.put("condition_observation",sample.name().toLowerCase(java.util.Locale.ROOT)).put("condition_observed_ms",now);
                    if(ConditionalScheduleRule.shouldFire(sample,prerequisite,latched)){
                        r.put("condition_latched",true).put("trigger_observation","true").put("trigger_observed_ms",now);
                        claimReminder(c,r,due,now,false);fired++;
                    }else{
                        r.put("condition_latched",ConditionalScheduleRule.nextLatch(sample,latched))
                         .put("next_ms",AssistantSchedulePlan.next(due,now,r.getInt("interval_minutes")));
                        put(c,r);
                    }
                }
            }finally{synchronized(LOCK){OBSERVING.remove(id);}}
        }
    }
    static void runDueReminders(Context c)throws Exception{runDueReminders(c,rule->rule.observe(c));}
    static void runDueReminders(Context c,ConditionalScheduleRule.Observer observer)throws Exception{
        try{
            synchronized(LOCK){
                for(int batch=0;batch<4;batch++){
                    JSONObject recovering=ControlAssistantMemory.schedules(c,rows->rows.active(true));
                    if(recovering!=null){
                        boolean observed=activeReminderNotification(c,recovering);
                        if(!recovering.has("occurrence_id"))recovering.put("occurrence_id","legacy-uncertain-"+recovering.getString("id"));
                        finishReminder(c,recovering,observed?"notification_posted":"notification_outcome_unknown",observed);
                        continue;
                    }
                    long now=System.currentTimeMillis();
                    JSONObject chosen=ControlAssistantMemory.schedules(c,rows->rows.due("reminder",now));
                    if(chosen==null)break;
                    claimReminder(c,chosen,chosen.getLong("next_ms"),now,false);
                }
            }
            runConditionalChecks(c,observer);
        }finally{synchronized(LOCK){rearmRemindersLocked(c);}}
    }
    static void retryReminder(Context c,String id)throws Exception{
        synchronized(LOCK){
            JSONObject row=read(c,id);
            if(!local(row)||active(row)||
               !("outcome_unknown".equals(row.optString("last_state"))||
                 "notification_unavailable".equals(row.optString("notification"))||
                 "notification_post_requested".equals(row.optString("notification"))))
                throw new IllegalStateException("No reminder requiring explicit retry");
            long now=System.currentTimeMillis();
            try{claimReminder(c,row,now,now,true);}finally{rearmRemindersLocked(c);}
        }
    }
    static void tick(Context c)throws Exception{
        if(!AgentService.running)return;
        runDueReminders(c);
        synchronized(LOCK){
            JSONObject r=ControlAssistantMemory.schedules(c,rows->rows.active(false));
            if(r!=null){
                JSONObject observation;
                boolean withdrawn="cancel_requested".equals(r.optString("last_state"));
                try{
                    observation=OnDeviceAiJobs.status(c,r.getString("occurrence_id"));
                    if(withdrawn&&java.util.Set.of("queued","running").contains(observation.optString("state")))
                        observation=OnDeviceAiJobs.cancel(c,r.getString("occurrence_id"));
                }
                catch(Exception unknown){
                    finish(c,r,"outcome_unknown","No recoverable inference receipt. No automatic replay.");return;
                }
                String phase=observation.optString("state","outcome_unknown");
                if("queued".equals(phase)||"running".equals(phase)||"cancel_requested".equals(phase))return;
                if(withdrawn){
                    finish(c,r,"cancelled".equals(phase)?"cancelled":"outcome_unknown",
                        "Schedule result authority withdrawn; no late output or notification accepted.");
                    return;
                }
                String answer=observation.optString("text","");
                if(phase.equals("completed")&&!answer.isBlank()){
                    if(answer.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>12000)
                        finish(c,r,"failed","Generated result exceeded the retained output budget.");
                    else finish(c,r,"completed",answer);
                }else if(phase.equals("cancelled")||phase.equals("failed"))
                    finish(c,r,phase,"Local inference "+phase+". No external action was executed.");
                else finish(c,r,"outcome_unknown","Result unavailable after interruption. No automatic replay.");
                return;
            }
            if(OnDeviceLlm.inferenceBusy()||!AgentService.running)return;
            long now=System.currentTimeMillis();
            JSONObject chosen=ControlAssistantMemory.schedules(c,rows->rows.due("inference",now));
            if(chosen==null)return;
            long due=chosen.getLong("next_ms");
            long next=AssistantSchedulePlan.next(due,now,chosen.getInt("interval_minutes"));
            String occurrence="schedule-"+chosen.getString("id")+"-"+due;
            chosen.put("occurrence_id",occurrence).put("last_due_ms",due).put("last_state","reserved")
                .put("last_result","").put("last_finished_ms",0).put("notification","not_attempted")
                .put("next_ms",next).put("enabled",next>0);
            put(c,chosen);
            try{OnDeviceAiJobs.submit(c,new JSONObject().put("request_id",occurrence).put("prompt",chosen.getString("prompt")));}
            catch(Exception failure){
                finish(c,chosen,"outcome_unknown","Submission could not be confirmed. No automatic replay.");return;
            }
            chosen.put("last_state","submitted");put(c,chosen);
        }
    }
}
