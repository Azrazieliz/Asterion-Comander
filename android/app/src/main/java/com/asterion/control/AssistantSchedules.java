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
    private static JSONArray rows;
    private static final int MAX=32;
    private static final String CHANNEL="asterion_local_schedules";
    private static JSONArray state(Context c)throws Exception{
        if(rows==null){
            JSONArray loaded=ControlAssistantMemory.loadSchedules(c);
            if(loaded.length()>MAX)throw new IllegalStateException("schedule_count_budget");
            rows=loaded;
        }
        return rows;
    }
    private static JSONArray copy(Context c)throws Exception{return new JSONArray(state(c).toString());}
    private static void commit(Context c,JSONArray updated)throws Exception{
        ControlAssistantMemory.saveSchedules(c,updated);rows=updated;
    }
    private static JSONObject find(JSONArray a,String id)throws Exception{
        for(int i=0;i<a.length();i++)if(a.getJSONObject(i).getString("id").equals(id))return a.getJSONObject(i);
        throw new IllegalArgumentException("Schedule unavailable");
    }
    static JSONArray list(Context c)throws Exception{synchronized(LOCK){return copy(c);}}
    static boolean active(JSONObject r){return "submitted".equals(r.optString("last_state"))||"reserved".equals(r.optString("last_state"));}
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
            if(a.length()>=MAX)throw new IllegalStateException("32 local schedules maximum; review old tasks");
            if(p.kind.equals("inference")&&p.prompt.length()>OnDeviceModelProfile.read(c).inputChars)
                throw new IllegalArgumentException("Prompt exceeds installed model input budget");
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
            if("reminder".equals(r.getString("kind")))rearmRemindersLocked(c);
        }
    }
    static void delete(Context c,String id)throws Exception{
        synchronized(LOCK){
            JSONArray a=copy(c);JSONObject r=find(a,id);
            if(active(r))throw new IllegalStateException("Wait for the running occurrence or cancel it first");
            for(int i=0;i<a.length();i++)if(a.getJSONObject(i).getString("id").equals(id)){a.remove(i);break;}
            commit(c,a);
            if("reminder".equals(r.getString("kind"))){
                NotificationManager manager=c.getSystemService(NotificationManager.class);
                if(manager!=null)manager.cancel("schedule-"+id,2301);
                rearmRemindersLocked(c);
            }
        }
    }
    static void cancel(Context c,String id)throws Exception{
        synchronized(LOCK){
            JSONObject r=find(state(c),id);
            if(active(r)&&r.getString("kind").equals("inference"))
                OnDeviceAiJobs.cancel(c,r.getString("occurrence_id"));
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
        commit(c,a);
        // Persist result before notification; no notification replay after process death.
        if(status.equals("completed")){
            String notice=notifyResult(c,r.getString("id"));
            JSONArray next=copy(c);find(next,r.getString("id")).put("notification",notice);commit(c,next);
        }
    }
    /** The same reminder journal is used by the local OS alarm and the
     * existing service tick. Reservation and publication are serialized. */
    private static void rearmRemindersLocked(Context c)throws Exception{
        JSONArray a=state(c);long earliest=0;
        for(int i=0;i<a.length();i++){
            JSONObject row=a.getJSONObject(i);
            if(!"reminder".equals(row.getString("kind")))continue;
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
        history.put(new JSONObject().put("occurrence_id",row.getString("occurrence_id"))
          .put("due_ms",row.optLong("last_due_ms")).put("claimed_ms",row.optLong("last_claimed_ms"))
          .put("finished_ms",row.optLong("last_finished_ms")).put("state",row.getString("last_state"))
          .put("notification",row.optString("notification")).put("skipped_intervals",row.optLong("skipped_intervals"))
          .put("manual_retry",row.optBoolean("manual_retry")));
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
        appendReminderHistory(r);commit(c,a);
    }
    private static void claimReminder(Context c,JSONArray a,JSONObject r,long due,long now,boolean retry)throws Exception{
        int interval=r.getInt("interval_minutes");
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
    static void runDueReminders(Context c)throws Exception{
        synchronized(LOCK){
            try{
                // At most four deliveries/reconciliations per OS callback;
                // delayed recurring schedules skip backlog, never flood.
                for(int batch=0;batch<4;batch++){
                    JSONArray a=copy(c);JSONObject chosen=null;
                    long now=System.currentTimeMillis();boolean recovered=false;
                    for(int i=0;i<a.length();i++){
                        JSONObject r=a.getJSONObject(i);
                        if(!"reminder".equals(r.getString("kind")))continue;
                        if(active(r)){
                            boolean observed=activeReminderNotification(c,r);
                            if(!r.has("occurrence_id"))r.put("occurrence_id","legacy-uncertain-"+r.getString("id"));
                            finishReminder(c,a,r,observed?"notification_posted":"notification_outcome_unknown",observed);
                            recovered=true;break;
                        }
                        long due=r.optLong("next_ms");
                        if(r.optBoolean("enabled")&&due>0&&due<=now&&
                           (chosen==null||due<chosen.getLong("next_ms")))chosen=r;
                    }
                    if(recovered)continue;
                    if(chosen==null)break;
                    claimReminder(c,a,chosen,chosen.getLong("next_ms"),now,false);
                }
            }finally{rearmRemindersLocked(c);}
        }
    }
    static void retryReminder(Context c,String id)throws Exception{
        synchronized(LOCK){
            JSONArray a=copy(c);JSONObject row=find(a,id);
            if(!"reminder".equals(row.getString("kind"))||active(row)||
               !("outcome_unknown".equals(row.optString("last_state"))||
                 "notification_unavailable".equals(row.optString("notification"))||
                 "notification_post_requested".equals(row.optString("notification"))))
                throw new IllegalStateException("No reminder requiring explicit retry");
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
                if(r.getString("kind").equals("reminder"))continue;
                JSONObject observation;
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
            long now=System.currentTimeMillis();
            JSONObject chosen=null;
            for(int i=0;i<a.length();i++){
                JSONObject r=a.getJSONObject(i);long due=r.getLong("next_ms");
                if("reminder".equals(r.getString("kind"))||!r.optBoolean("enabled")||due<=0||due>now)continue;
                if(r.getString("kind").equals("inference")&&(inferenceActive||OnDeviceLlm.inferenceBusy()))continue;
                if(chosen==null||due<chosen.getLong("next_ms"))chosen=r;
            }
            if(chosen==null)return;
            JSONObject r=chosen;long due=r.getLong("next_ms");
            long next=AssistantSchedulePlan.next(due,now,r.getInt("interval_minutes"));
            String occurrence="schedule-"+r.getString("id")+"-"+due;
            r.put("occurrence_id",occurrence).put("last_due_ms",due).put("last_state","reserved")
                .put("last_result","").put("last_finished_ms",0).put("notification","not_attempted")
                .put("next_ms",next).put("enabled",next>0);
            commit(c,a);
            try{
                OnDeviceAiJobs.submit(c,new JSONObject().put("request_id",occurrence).put("prompt",r.getString("prompt")));
            }catch(Exception failure){
                finish(c,a,r,"outcome_unknown","Submission could not be confirmed. No automatic replay.");return;
            }
            JSONArray updated=copy(c);find(updated,r.getString("id")).put("last_state","submitted");commit(c,updated);
        }
    }
}
