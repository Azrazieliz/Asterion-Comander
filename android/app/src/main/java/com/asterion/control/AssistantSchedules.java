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
    private static final int CONDITIONAL_CHECKS_PER_WAKE=32;
    private static final String CHANNEL="asterion_local_schedules";
    private static final String DURABLE_NATIVE=AssistantScheduleAdmission.DURABLE_NATIVE;
    private static boolean durable(JSONObject row){return DURABLE_NATIVE.equals(row.optString("execution_engine"));}
    private static JSONArray copy(Context c)throws Exception{
        return ControlAssistantMemory.loadSchedules(c);
    }
    private static void commit(Context c,JSONArray updated)throws Exception{
        ControlAssistantMemory.saveSchedules(c,updated);
    }
    private static JSONObject find(JSONArray a,String id)throws Exception{
        for(int i=0;i<a.length();i++)if(a.getJSONObject(i).getString("id").equals(id))return a.getJSONObject(i);
        throw new IllegalArgumentException("Schedule unavailable");
    }
    static JSONArray list(Context c)throws Exception{synchronized(LOCK){return copy(c);}}
    static boolean active(JSONObject r){return AssistantScheduleAdmission.active(r);}
    static boolean local(JSONObject r){return "reminder".equals(r.optString("kind"))||"conditional".equals(r.optString("kind"));}
    static boolean conditional(JSONObject r){return "conditional".equals(r.optString("kind"))||"conditional_inference".equals(r.optString("kind"));}
    static boolean inference(JSONObject r){return "inference".equals(r.optString("kind"))||"conditional_inference".equals(r.optString("kind"));}
    static boolean eligiblePrerequisite(JSONObject r){return local(r)||inference(r);}

    static String createConditional(Context c,String title,String prompt,ConditionalScheduleRule rule,
        int delay,int checkMinutes,boolean once,String prerequisite)throws Exception{return createConditional(c,title,prompt,rule,delay,checkMinutes,once,prerequisite,false);}
    static String createConditional(Context c,String title,String prompt,ConditionalScheduleRule rule,
        int delay,int checkMinutes,boolean once,String prerequisite,boolean nativeAnswer)throws Exception{
        // Reuse the same input and recurrence validation; this is exclusively
        // an owner-local admission path, not a model-proposed schedule block.
        AssistantSchedulePlan validated=new AssistantSchedulePlan(nativeAnswer?"inference":"reminder",title,delay,checkMinutes,prompt);
        if(checkMinutes<15)throw new IllegalArgumentException("Minimum check interval is 15 minutes");
        synchronized(LOCK){
            JSONArray a=copy(c);
            String id=UUID.randomUUID().toString();
            String previousOccurrence="";
            if(prerequisite!=null&&!prerequisite.isEmpty()){
                JSONObject parent=find(a,prerequisite);
                if(!eligiblePrerequisite(parent))throw new IllegalArgumentException("Choose an existing local task or native answer prerequisite");
                previousOccurrence=parent.optString("occurrence_id","");
            }else prerequisite="";
            long now=System.currentTimeMillis();
            a.put(new JSONObject().put("id",id).put("kind",nativeAnswer?"conditional_inference":"conditional").put("title",validated.title)
                .put("prompt",validated.prompt).put("delay_minutes",delay).put("interval_minutes",checkMinutes)
                .put("enabled",true).put("next_ms",AssistantSchedulePlan.first(now,delay))
                .put("last_state","not_run").put("last_result","").put("last_finished_ms",0)
                .put("condition",rule.type).put("condition_threshold",rule.threshold)
                .put("condition_once",once).put("condition_latched",false)
                .put("condition_observation","not_observed").put("condition_observed_ms",0)
                .put("condition_dependency",prerequisite).put("dependency_baseline",previousOccurrence)
                .put("dependency_admitted_ms",now).put("dependency_occurrence","")
                .put("dependency_state",prerequisite.isEmpty()?"not_required":"waiting"));
            commit(c,a);if(!nativeAnswer)rearmRemindersLocked(c);return id;
        }
    }
    static String create(Context c,AssistantSchedulePlan p,String id)throws Exception{
        synchronized(LOCK){
            if(id==null)id=UUID.randomUUID().toString();
            if(!id.matches("[a-f0-9-]{36}"))throw new IllegalArgumentException("Invalid schedule identity");
            JSONArray a=copy(c);
            for(int i=0;i<a.length();i++){
                JSONObject prior=a.getJSONObject(i);
                if(prior.getString("id").equals(id)){
                    if(!prior.getString("kind").equals(p.kind)||!prior.getString("prompt").equals(p.prompt)||
                        !prior.getString("title").equals(p.title)||prior.getInt("interval_minutes")!=p.intervalMinutes||
                        prior.getInt("delay_minutes")!=p.delayMinutes)throw new IllegalArgumentException("Schedule identity conflict");
                    return id;
                }
            }
            a.put(new JSONObject().put("id",id).put("kind",p.kind).put("title",p.title).put("prompt",p.prompt)
                .put("delay_minutes",p.delayMinutes).put("interval_minutes",p.intervalMinutes)
                .put("enabled",true).put("next_ms",AssistantSchedulePlan.first(System.currentTimeMillis(),p.delayMinutes))
                .put("last_state","not_run").put("last_result","").put("last_finished_ms",0));
            commit(c,a);
            if("reminder".equals(p.kind))rearmRemindersLocked(c);
            return id;
        }
    }
    static void pause(Context c,String id,boolean resume)throws Exception{
        synchronized(LOCK){
            JSONArray a=copy(c);JSONObject r=find(a,id);
            if(resume){
                long due=r.getLong("next_ms");
                if(due==0)throw new IllegalStateException("One-time task has already been claimed; create a new task");
                if(due<=System.currentTimeMillis())
                    r.put("next_ms",AssistantSchedulePlan.first(System.currentTimeMillis(),r.getInt("interval_minutes")==0?1:r.getInt("interval_minutes")));
            }
            r.put("enabled",resume);commit(c,a);
            if(local(r))rearmRemindersLocked(c);
        }
    }
    static void delete(Context c,String id)throws Exception{
        synchronized(LOCK){
            JSONArray a=copy(c);JSONObject r=find(a,id);
            if(active(r))throw new IllegalStateException("Wait for the running occurrence or cancel it first");
            if(r.optBoolean("native_history")){
                // A failed cleanup must not leave the deleted recurrence able
                // to publish another answer or strand its private work input.
                r.put("enabled",false);commit(c,a);
                ControlCognitionRuntime.get(c).deleteScheduledText(id);
            }
            for(int i=0;i<a.length();i++)if(a.getJSONObject(i).getString("id").equals(id)){a.remove(i);break;}
            commit(c,a);
            if(local(r)){
                NotificationManager manager=c.getSystemService(NotificationManager.class);
                if(manager!=null)manager.cancel("schedule-"+id,2301);
                rearmRemindersLocked(c);
            }
        }
    }
    /** Read actual controls for the owner-reviewed occurrence, never for a
     * later recurrence that happens to share a schedule ID. */
    static AssistantScheduleAdmission.ReviewedRun reviewRun(Context c,AssistantScheduleAdmission.ReviewedOccurrence pin)throws Exception{
        synchronized(LOCK){
            if(pin==null||!pin.current(find(copy(c),pin.scheduleId())))throw new SecurityException("Scheduled occurrence changed; review again");
            if(!pin.durable()){
                // Preserve legacy cancellation only; it has no durable resume cursor.
                JSONObject observation=OnDeviceAiJobs.status(c,pin.occurrence());String state=observation.optString("state");
                return new AssistantScheduleAdmission.ReviewedRun(pin,0,"",state,"","",java.util.Set.of("queued","running").contains(state));
            }
            JSONObject observation=ControlCognitionRuntime.get(c).scheduledTextStatus(pin.scheduleId(),pin.occurrence(),pin.prompt());
            long created=observation.optLong("taskCreatedAt",-1);String operation=observation.optString("taskOperation");
            if(created<=0||!"cognition.interact".equals(operation))throw new SecurityException("Exact native occurrence identity unavailable");
            return new AssistantScheduleAdmission.ReviewedRun(pin,created,operation,observation.optString("state"),observation.optString("ownerPrimaryControl"),observation.optString("ownerRequestedControl"),observation.optBoolean("ownerCanCancel"));
        }
    }
    static String controlReviewedRun(Context c,AssistantScheduleAdmission.ReviewedRun reviewed,String action)throws Exception{
        synchronized(LOCK){
            if(reviewed==null||!reviewed.permits(action))throw new SecurityException("Control was not reviewed");
            AssistantScheduleAdmission.ReviewedRun current=reviewRun(c,reviewed.occurrence());
            if(!current.equals(reviewed)||!current.permits(action))throw new SecurityException("Scheduled occurrence changed; review again");
            AssistantScheduleAdmission.ReviewedOccurrence pin=current.occurrence();
            if(!pin.durable()){
                JSONObject receipt=OnDeviceAiJobs.cancel(c,pin.occurrence()); // exact legacy occurrence only
                return "Legacy occurrence: "+receipt.optString("state","unknown")+(Boolean.TRUE.equals(receipt.opt("cancel_effective"))?"; cancellation requested":"; cancellation effect not established")+". Future schedule unchanged.";
            }
            // Atomically recheck exact task creation, operation and admitted
            // scheduler action. Resume uses the existing checkpoint, not submit.
            JSONObject receipt=ControlCognitionRuntime.get(c).reviewedTaskAction(pin.occurrence(),action,current.taskCreatedAt(),current.operation());
            return "Native occurrence: "+receipt.optString("status","unknown")+(receipt.optString("requestedControl").isBlank()?"":"; requested "+receipt.optString("requestedControl"))+". Future schedule unchanged.";
        }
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
    private static void finish(Context c,JSONArray a,JSONObject r,String status,String output)throws Exception{
        r.put("last_state",status).put("last_result",output).put("last_finished_ms",System.currentTimeMillis())
            .put("notification","not_attempted");
        boolean exactOccurrence=!r.optString("occurrence_id").isBlank();if(exactOccurrence)appendReminderHistory(r);
        if(exactOccurrence&&status.equals("completed")&&AssistantScheduleAdmission.verifiedNativeOccurrence(lastOccurrence(r)))markDependentCompletion(a,r);
        commit(c,a);
        // Persist result and actual completion dependency before notification;
        // process death must never replay a new occurrence or lose its proof.
        if(status.equals("completed")){
            String notice=notifyResult(c,r.getString("id"));
            JSONArray next=copy(c);JSONObject finished=find(next,r.getString("id"));finished.put("notification",notice);JSONObject history=lastOccurrence(finished);if(exactOccurrence&&history!=null&&r.getString("occurrence_id").equals(history.opt("occurrence_id")))history.put("notification",notice);commit(c,next);
        }
    }
    /** The same reminder journal is used by the local OS alarm and the
     * existing service tick. Reservation and publication are serialized. */
    private static void rearmRemindersLocked(Context c)throws Exception{
        JSONArray a=copy(c);long earliest=0;
        for(int i=0;i<a.length();i++){
            JSONObject row=a.getJSONObject(i);
            if(!local(row))continue;
            long due=active(row)?System.currentTimeMillis():row.optBoolean("enabled")?row.optLong("next_ms"):0;
            if(due>0&&(earliest==0||due<earliest))earliest=due;
        }
        ReminderAlarmReceiver.arm(c,earliest);
    }
    static void rearmReminders(Context c)throws Exception{
        synchronized(LOCK){rearmRemindersLocked(c);}
    }
    private static void appendReminderHistory(JSONObject row)throws Exception{
        JSONArray old=row.optJSONArray("reminder_history"),history=new JSONArray();
        if(old!=null)for(int i=Math.max(0,old.length()-11);i<old.length();i++)history.put(old.getJSONObject(i));
        JSONObject receipt=new JSONObject().put("occurrence_id",row.getString("occurrence_id"))
          .put("due_ms",row.optLong("last_due_ms")).put("claimed_ms",row.optLong("last_claimed_ms"))
          .put("finished_ms",row.optLong("last_finished_ms")).put("state",row.getString("last_state"))
          .put("notification",row.optString("notification")).put("skipped_intervals",row.optLong("skipped_intervals"))
          .put("manual_retry",row.optBoolean("manual_retry"));
        if(conditional(row))receipt
          .put("condition",row.getString("condition")).put("condition_threshold",row.getInt("condition_threshold"))
          .put("condition_observation",row.optString("trigger_observation","unknown"))
          .put("condition_observed_ms",row.optLong("trigger_observed_ms"))
          .put("dependency_occurrence",row.optString("dependency_occurrence"));
        if(inference(row))receipt.put("execution_engine",row.optString("execution_engine")).put("native_answer_sha256",row.optString("native_answer_sha256")).put("native_checkpoint_sha256",row.optString("native_checkpoint_sha256"));
        history.put(receipt);
        row.put("reminder_history",history);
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
    private static void finishReminder(Context c,JSONArray a,JSONObject r,String notice,boolean completed)throws Exception{
        r.put("last_state",completed?"completed":"outcome_unknown")
          .put("last_result",completed?r.getString("prompt"):"Reminder dispatch was interrupted; no automatic replay.")
          .put("last_finished_ms",System.currentTimeMillis()).put("notification",notice);
        appendReminderHistory(r);
        if(completed&&!r.optBoolean("manual_retry"))markDependentCompletion(a,r);
        commit(c,a);
    }
    private static JSONObject lastOccurrence(JSONObject r){JSONArray history=r.optJSONArray("reminder_history");return history==null||history.length()==0?null:history.optJSONObject(history.length()-1);}
    private static void markDependentCompletion(JSONArray rows,JSONObject r)throws Exception{
        // Preserve the actual new receipt immediately, not a stale baseline,
        // even if the bounded display history later rotates or is deleted.
        for(int i=0;i<rows.length();i++){
            JSONObject dependent=rows.getJSONObject(i);
            if(conditional(dependent)&&r.getString("id").equals(dependent.optString("condition_dependency"))&&dependent.optString("dependency_occurrence").isEmpty()&&!r.getString("occurrence_id").equals(dependent.optString("dependency_baseline"))&&r.optLong("last_claimed_ms")>=dependent.optLong("dependency_admitted_ms"))dependent.put("dependency_occurrence",r.getString("occurrence_id")).put("dependency_state","satisfied");
        }
    }
    private static void claimReminder(Context c,JSONArray a,JSONObject r,long due,long now,boolean retry)throws Exception{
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
        commit(c,a); // durable reservation before any OS-visible notification
        String notice=notifyReminder(c,r);
        finishReminder(c,a,r,notice,true);
    }
    private static boolean dependencySatisfied(JSONArray rows,JSONObject r)throws Exception{
        String id=r.getString("condition_dependency");
        if(id.isEmpty()){r.put("dependency_state","not_required");return true;}
        if(!r.optString("dependency_occurrence").isEmpty()){
            r.put("dependency_state","satisfied");return true;
        }
        JSONObject parent=null;
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);
            if(id.equals(row.optString("id"))){parent=row;break;}
        }
        if(parent==null||!eligiblePrerequisite(parent)){r.put("dependency_state","unavailable");return false;}
        String baseline=r.optString("dependency_baseline");
        long admitted=r.getLong("dependency_admitted_ms");
        JSONArray history=parent.optJSONArray("reminder_history");
        if(history!=null)for(int i=history.length()-1;i>=0;i--){
            JSONObject occurrence=history.getJSONObject(i);
            String candidate=occurrence.optString("occurrence_id","");
            // Require a new actual occurrence claimed after admission, not
            // merely an old completed record or a manual notification retry.
            if(!candidate.isEmpty()&&!candidate.equals(baseline)&&
               "completed".equals(occurrence.optString("state"))&&!occurrence.optBoolean("manual_retry")&&
               (local(parent)||AssistantScheduleAdmission.verifiedNativeOccurrence(occurrence))&&
               occurrence.optLong("claimed_ms")>=admitted&&occurrence.optLong("finished_ms")>=admitted){
                r.put("dependency_occurrence",candidate).put("dependency_state","satisfied");return true;
            }
        }
        r.put("dependency_state","waiting");return false;
    }
    private static void runConditionalChecksLocked(Context c,ConditionalScheduleRule.Observer observer)throws Exception{
        // Bound each callback's work. Never synthesize catch-up observations.
        int fired=0;java.util.HashSet<String> checked=new java.util.HashSet<>();
        while(fired<4&&checked.size()<CONDITIONAL_CHECKS_PER_WAKE){
            JSONArray a=copy(c);long now=System.currentTimeMillis();
            JSONObject r=AssistantScheduleAdmission.nextConditionalDue(a,now,checked);
            if(r==null)break;
            checked.add(r.getString("id"));long due=r.getLong("next_ms");
            ConditionalScheduleRule rule=new ConditionalScheduleRule(r.getString("condition"),r.getInt("condition_threshold"));
            ConditionalScheduleRule.Match sample;
            try{sample=observer.observe(rule);}catch(RuntimeException unavailable){sample=ConditionalScheduleRule.Match.UNKNOWN;}
            if(sample==null)sample=ConditionalScheduleRule.Match.UNKNOWN;
            boolean prerequisite=dependencySatisfied(a,r),latched=r.optBoolean("condition_latched");
            r.put("condition_observation",sample.name().toLowerCase(java.util.Locale.ROOT))
                .put("condition_observed_ms",now);
            if(ConditionalScheduleRule.shouldFire(sample,prerequisite,latched)){
                r.put("condition_latched",true).put("trigger_observation","true").put("trigger_observed_ms",now);
                claimReminder(c,a,r,due,now,false);
                fired++;
            }else{
                r.put("condition_latched",ConditionalScheduleRule.nextLatch(sample,latched))
                    .put("next_ms",AssistantSchedulePlan.next(due,now,r.getInt("interval_minutes")));
                commit(c,a);
            }
        }
    }
    static void runDueReminders(Context c)throws Exception{runDueReminders(c,rule->rule.observe(c));}
    static void runDueReminders(Context c,ConditionalScheduleRule.Observer observer)throws Exception{
        synchronized(LOCK){
            try{
                // At most four deliveries/reconciliations per OS callback;
                // delayed recurring schedules skip backlog, never flood.
                for(int batch=0;batch<4;batch++){
                    JSONArray a=copy(c);JSONObject chosen=null;
                    long now=System.currentTimeMillis();boolean recovered=false;
                    for(int i=0;i<a.length();i++){
                        JSONObject r=a.getJSONObject(i);
                        if(!local(r))continue;
                        if(active(r)){
                            boolean observed=activeReminderNotification(c,r);
                            if(!r.has("occurrence_id"))r.put("occurrence_id","legacy-uncertain-"+r.getString("id"));
                            finishReminder(c,a,r,observed?"notification_posted":"notification_outcome_unknown",observed);
                            recovered=true;break;
                        }
                        if(!"reminder".equals(r.optString("kind")))continue;
                        long due=r.optLong("next_ms");
                        if(r.optBoolean("enabled")&&due>0&&due<=now&&
                           (chosen==null||due<chosen.getLong("next_ms")))chosen=r;
                    }
                    if(recovered)continue;
                    if(chosen==null)break;
                    claimReminder(c,a,chosen,chosen.getLong("next_ms"),now,false);
                }
                runConditionalChecksLocked(c,observer);
            }finally{rearmRemindersLocked(c);}
        }
    }
    static void retryReminder(Context c,AssistantScheduleAdmission.ReviewedReminder reviewed)throws Exception{
        synchronized(LOCK){
            if(reviewed==null||!reviewed.retryEligible())throw new SecurityException("No reviewed reminder requiring explicit retry");
            JSONArray a=copy(c);JSONObject row=find(a,reviewed.scheduleId());
            if(!reviewed.current(row))throw new SecurityException("Reminder changed; review its current occurrence");
            long now=System.currentTimeMillis();
            try{claimReminder(c,a,row,now,now,true);}finally{rearmRemindersLocked(c);}
        }
    }
    static void tick(Context c)throws Exception{
        if(!AgentService.running)return;
        runDueReminders(c);
        synchronized(LOCK){
            JSONArray a=copy(c);
            boolean inferenceActive=false;
            for(int i=0;i<a.length();i++){
                JSONObject r=a.getJSONObject(i);
                if(!active(r))continue;
                if(local(r))continue;
                JSONObject observation;
                if(durable(r)){
                    ControlCognitionRuntime runtime;
                    try{runtime=ControlCognitionRuntime.get(c);}catch(Exception unavailable){inferenceActive=true;continue;}
                    try{observation=runtime.scheduledTextStatus(r.getString("id"),r.getString("occurrence_id"),r.getString("prompt"));}
                    catch(IllegalArgumentException absent){
                        if(!"task_not_found".equals(absent.getMessage()))throw absent;
                        finish(c,a,r,"outcome_unknown","No recoverable native occurrence receipt. No automatic replay.");return;
                    }catch(SecurityException unverified){
                        finish(c,a,r,"failed","The native occurrence identity or answer could not be verified.");return;
                    }catch(Exception unavailable){inferenceActive=true;continue;}
                    String phase=observation.getString("state");
                    if(!phase.equals(r.optString("native_task_state"))){
                        r.put("native_task_state",phase);commit(c,a);
                    }
                    if(java.util.Set.of("queued","running","paused").contains(phase)||
                        ("blocked".equals(phase)&&!java.util.Set.of("unresolved","awaiting-action").contains(observation.optString("nativeState")))){
                        inferenceActive=true;continue;
                    }
                    if("completed".equals(phase)&&Boolean.FALSE.equals(observation.opt("worldEffectsExecuted"))){
                        String answer=observation.getString("text");
                        if(answer.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>12000)
                            finish(c,a,r,"failed","Generated result exceeded the retained output budget.");
                        else{
                            r.put("native_answer_sha256",observation.getString("answerSha256"))
                                .put("native_checkpoint_sha256",observation.getString("checkpointSha256"));
                            finish(c,a,r,"completed",answer);
                        }
                    }else if("blocked".equals(phase)){
                        // Proposed or unresolved work does not execute an
                        // action and may not be marked as a completed answer.
                        runtime.cancelScheduledText(r.getString("id"),r.getString("occurrence_id"),r.getString("prompt"));
                        finish(c,a,r,"unresolved","Native cognition could not establish a complete read-only answer. No external action was executed.");
                    }else if("cancelled".equals(phase)||"failed".equals(phase))
                        finish(c,a,r,phase,"Native occurrence "+phase+". No external action was executed.");
                    else finish(c,a,r,"outcome_unknown","Result unavailable. No automatic replay.");
                    return;
                }
                // A previously admitted old occurrence keeps its original
                // receipt route. Never resubmit it as new durable work.
                try{observation=OnDeviceAiJobs.status(c,r.getString("occurrence_id"));}
                catch(Exception unknown){
                    finish(c,a,r,"outcome_unknown","No recoverable inference receipt. No automatic replay.");return;
                }
                String phase=observation.optString("state","outcome_unknown");
                if("queued".equals(phase)||"running".equals(phase)||"cancel_requested".equals(phase)){inferenceActive=true;continue;}
                String answer=observation.optString("text","");
                if(phase.equals("completed")&&!answer.isBlank()){
                    if(answer.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>12000)finish(c,a,r,"failed","Generated result exceeded the retained output budget.");
                    else finish(c,a,r,"completed",answer);
                }else if(phase.equals("cancelled")||phase.equals("failed"))
                    finish(c,a,r,phase,"Local inference "+phase+". No external action was executed.");
                else finish(c,a,r,"outcome_unknown","Result unavailable after interruption. No automatic replay.");
                return;
            }
            if(inferenceActive||!NativeControlKernel.available())return;
            long now=System.currentTimeMillis();JSONObject chosen=null;java.util.HashSet<String> checked=new java.util.HashSet<>();
            // Only the active service checks conditional native Work. Unlike
            // notifications, a match must not be reserved by the OS alarm
            // while native execution is unavailable. Sample actual device
            // state, and never reconstruct unseen false-to-true transitions.
            while(checked.size()<CONDITIONAL_CHECKS_PER_WAKE){
                a=copy(c);now=System.currentTimeMillis();chosen=AssistantScheduleAdmission.nextInferenceDue(a,now,checked);if(chosen==null)return;
                if(!"conditional_inference".equals(chosen.optString("kind")))break;
                checked.add(chosen.getString("id"));long due=chosen.getLong("next_ms");ConditionalScheduleRule rule=new ConditionalScheduleRule(chosen.getString("condition"),chosen.getInt("condition_threshold"));
                ConditionalScheduleRule.Match sample=rule.observe(c);boolean prerequisite=dependencySatisfied(a,chosen),latched=chosen.optBoolean("condition_latched");
                chosen.put("condition_observation",sample.name().toLowerCase(java.util.Locale.ROOT)).put("condition_observed_ms",now);
                if(ConditionalScheduleRule.shouldFire(sample,prerequisite,latched)){chosen.put("condition_latched",true).put("trigger_observation","true").put("trigger_observed_ms",now);break;}
                chosen.put("condition_latched",ConditionalScheduleRule.nextLatch(sample,latched)).put("next_ms",AssistantSchedulePlan.next(due,now,chosen.getInt("interval_minutes")));commit(c,a);chosen=null;
            }
            if(chosen==null)return;
            JSONObject r=chosen;long due=r.getLong("next_ms");int interval=conditional(r)&&r.optBoolean("condition_once")?0:r.getInt("interval_minutes");
            long next=AssistantSchedulePlan.next(due,now,interval);
            String occurrence="schedule-"+r.getString("id")+"-"+due;
            if(!AgentService.running)return;
            ControlCognitionRuntime runtime;
            try{runtime=ControlCognitionRuntime.get(c);}catch(Exception unavailable){return;}
            r.put("occurrence_id",occurrence).put("last_due_ms",due).put("last_claimed_ms",now).put("manual_retry",false).put("skipped_intervals",interval==0?0:Math.max(0,(now-due)/(60000L*interval))).put("last_state","reserved")
                .put("last_result","").put("last_finished_ms",0).put("notification","not_attempted")
                .put("execution_engine",DURABLE_NATIVE).put("native_history",true).put("native_task_state","reserved")
                .put("next_ms",next).put("enabled",next>0);
            r.remove("native_answer_sha256");r.remove("native_checkpoint_sha256");
            commit(c,a);
            if(!AgentService.running)return;
            try{runtime.submitScheduledText(r.getString("id"),occurrence,r.getString("prompt"));}
            catch(Exception failure){
                // If submission committed but its return was lost, reconcile
                // on the next tick against the exact durable task ID.
                return;
            }
            JSONArray updated=copy(c);find(updated,r.getString("id")).put("last_state","submitted");commit(c,updated);
        }
    }
}
