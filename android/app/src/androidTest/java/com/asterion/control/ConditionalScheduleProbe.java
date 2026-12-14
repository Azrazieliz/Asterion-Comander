package com.asterion.control;

import android.content.Context;
import android.content.ContextWrapper;
import android.content.SharedPreferences;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.UUID;

/** Actual encrypted conditional scheduler. Injected observations deliberately
 * do not claim physical battery/network changes or OS notification delivery. */
final class ConditionalScheduleProbe {
    private static void save(Context c,JSONArray page)throws Exception{
        ControlAssistantMemory.schedules(c,rows->{for(int i=0;i<page.length();i++)rows.put(page.getJSONObject(i));return null;});
    }
    private static void require(boolean value,String label){if(!value)throw new AssertionError(label);}
    private static JSONObject row(Context c,String id)throws Exception{
        JSONArray list=AssistantSchedules.page(c,0,100,false).rows();
        for(int i=0;i<list.length();i++){
            JSONObject row=list.getJSONObject(i);
            if(id.equals(row.getString("id")))return row;
        }
        throw new AssertionError("Missing schedule");
    }
    private static int occurrences(Context c,String id)throws Exception{
        JSONArray history=row(c,id).optJSONArray("reminder_history");
        return history==null?0:history.length();
    }
    private static void due(Context c,String id)throws Exception{
        JSONArray list=AssistantSchedules.page(c,0,100,false).rows();
        for(int i=0;i<list.length();i++)if(id.equals(list.getJSONObject(i).getString("id")))
            list.getJSONObject(i).put("next_ms",System.currentTimeMillis()-1000);
        save(c,list);
    }
    static void run(Context context)throws Exception{
        String suffix=UUID.randomUUID().toString();
        Context isolated=new ContextWrapper(context){
            @Override public Context getApplicationContext(){return this;}
            @Override public SharedPreferences getSharedPreferences(String name,int mode){
                return context.getSharedPreferences(name+"-"+suffix,mode);
            }
            @Override public android.database.sqlite.SQLiteDatabase openOrCreateDatabase(String name,int mode,android.database.sqlite.SQLiteDatabase.CursorFactory factory){
                return context.openOrCreateDatabase(name+"-"+suffix,mode,factory);
            }
            @Override public android.database.sqlite.SQLiteDatabase openOrCreateDatabase(String name,int mode,android.database.sqlite.SQLiteDatabase.CursorFactory factory,android.database.DatabaseErrorHandler handler){
                return context.openOrCreateDatabase(name+"-"+suffix,mode,factory,handler);
            }
            @Override public java.io.File getDatabasePath(String name){return context.getDatabasePath(name+"-"+suffix);}
            @Override public boolean deleteDatabase(String name){return context.deleteDatabase(name+"-"+suffix);}
            @Override public Object getSystemService(String name){
                if(Context.ALARM_SERVICE.equals(name)||Context.NOTIFICATION_SERVICE.equals(name))return null;
                return super.getSystemService(name);
            }
        };
        try{
            require(!AgentService.running,"conditional checks do not start remote Control");
            ConditionalScheduleRule battery=new ConditionalScheduleRule(ConditionalScheduleRule.BATTERY_LOW,20);
            require(battery.batteryObservation(20,100,0)==ConditionalScheduleRule.Match.TRUE,"inclusive threshold");
            require(battery.batteryObservation(201,1000,0)==ConditionalScheduleRule.Match.FALSE,"no rounded false match");
            require(battery.batteryObservation(-1,100,0)==ConditionalScheduleRule.Match.UNKNOWN,"missing battery");
            ConditionalScheduleRule offline=new ConditionalScheduleRule(ConditionalScheduleRule.NOT_VALIDATED,0);
            require(offline.networkObservation(false,false,false,false)==ConditionalScheduleRule.Match.UNKNOWN,"missing network observation");
            require(offline.networkObservation(true,false,false,false)==ConditionalScheduleRule.Match.TRUE,"observed absent default network");
            require(offline.networkObservation(true,true,true,true)==ConditionalScheduleRule.Match.FALSE,"actual validated network");
            String parent=AssistantSchedules.create(isolated,new AssistantSchedulePlan("reminder","Prerequisite",1,15,"Fixture"),null);
            String dependent=AssistantSchedules.createConditional(isolated,"Battery watch","Fixture notification",battery,1,15,false,parent);
            // A real boot/alarm callback can read the application store at
            // any time. Alternate two independently encrypted fixture stores.
            Context other=new ContextWrapper(context){
                @Override public Context getApplicationContext(){return this;}
                @Override public SharedPreferences getSharedPreferences(String name,int mode){
                    return context.getSharedPreferences(name+"-other-"+suffix,mode);
                }
            @Override public android.database.sqlite.SQLiteDatabase openOrCreateDatabase(String name,int mode,android.database.sqlite.SQLiteDatabase.CursorFactory factory){
                return context.openOrCreateDatabase(name+"-other-"+suffix,mode,factory);
            }
            @Override public android.database.sqlite.SQLiteDatabase openOrCreateDatabase(String name,int mode,android.database.sqlite.SQLiteDatabase.CursorFactory factory,android.database.DatabaseErrorHandler handler){
                return context.openOrCreateDatabase(name+"-other-"+suffix,mode,factory,handler);
            }
            @Override public java.io.File getDatabasePath(String name){return context.getDatabasePath(name+"-other-"+suffix);}
            @Override public boolean deleteDatabase(String name){return context.deleteDatabase(name+"-other-"+suffix);}
                @Override public Object getSystemService(String name){
                    if(Context.ALARM_SERVICE.equals(name)||Context.NOTIFICATION_SERVICE.equals(name))return null;
                    return super.getSystemService(name);
                }
            };
            try{
                require(AssistantSchedules.page(other,0,100,false).rows().length()==0,"separate encrypted store starts empty");
                String separate=AssistantSchedules.create(other,new AssistantSchedulePlan("reminder","Separate",1,15,"Fixture"),null);
                require(AssistantSchedules.page(isolated,0,100,false).rows().length()==2,"first store preserved");
                require(row(isolated,parent).getString("id").equals(parent),"first store exact identity");
                require(row(other,separate).getString("id").equals(separate),"second store exact identity");
                AssistantSchedules.delete(other,separate);
                require(AssistantSchedules.page(isolated,0,100,false).rows().length()==2,"other store deletion isolated");
            }finally{
                other.getSharedPreferences("control_assistant_schedules_v1",Context.MODE_PRIVATE).edit().clear().commit();
            other.deleteDatabase("asterion_control_ai_memories_v1.db");
            }
            due(isolated,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,dependent)==0,"unfulfilled prerequisite blocks true condition");
            require("waiting".equals(row(isolated,dependent).getString("dependency_state")),"waiting retained");
            due(isolated,parent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.FALSE);
            String prerequisite=row(isolated,parent).getString("occurrence_id");
            require(prerequisite.equals(row(isolated,dependent).getString("dependency_occurrence")),"parent receipt latched at completion");
            AssistantSchedules.delete(isolated,parent);
            due(isolated,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.UNKNOWN);
            require(occurrences(isolated,dependent)==0,"unknown not a match");
            due(isolated,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            JSONObject matched=row(isolated,dependent);
            require(occurrences(isolated,dependent)==1&&matched.getBoolean("condition_latched"),"true observation executes real durable notification occurrence");
            require("notification_unavailable".equals(matched.getString("notification")),"no invented delivery");
            require(prerequisite.equals(matched.getJSONArray("reminder_history").getJSONObject(0).getString("dependency_occurrence")),"exact prerequisite evidence");
            due(isolated,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.UNKNOWN);
            require(row(isolated,dependent).getBoolean("condition_latched"),"unknown does not rearm");
            due(isolated,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,dependent)==1,"no duplicate after restart/unknown");
            due(isolated,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.FALSE);
            require(!row(isolated,dependent).getBoolean("condition_latched"),"observed false rearms");
            due(isolated,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,dependent)==2,"new edge executes distinct occurrence");
            AssistantSchedules.pause(isolated,dependent,false);
            due(isolated,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,dependent)==2,"paused condition not executed");
            String once=AssistantSchedules.createConditional(isolated,"One match","Fixture",offline,1,15,true,"");
            due(isolated,once);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.FALSE);
            require(row(isolated,once).getBoolean("enabled")&&row(isolated,once).getLong("next_ms")>0,"one-shot waits for match");
            due(isolated,once);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,once)==1&&!row(isolated,once).getBoolean("enabled")&&row(isolated,once).getLong("next_ms")==0,
                "one-shot finishes only after true match");
            AssistantSchedules.retryReminder(isolated,once);
            require(occurrences(isolated,once)==2&&row(isolated,once).getLong("next_ms")==0,"explicit notification retry does not rearm");
            String first=AssistantSchedules.create(isolated,new AssistantSchedulePlan("reminder","Old receipt",1,15,"Fixture"),null);
            due(isolated,first);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            String waits=AssistantSchedules.createConditional(isolated,"Wait new receipt","Fixture",battery,1,15,true,first);
            AssistantSchedules.retryReminder(isolated,first);
            due(isolated,waits);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,waits)==0,"old receipt and manual retry do not satisfy dependency");
            AssistantSchedules.delete(isolated,first);
            due(isolated,waits);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require("unavailable".equals(row(isolated,waits).getString("dependency_state")),"deleted unsatisfied prerequisite is explicit");
            // Interrupted dispatch uses original local reconciliation, never
            // creates a second notification from the same observation.
            JSONArray records=AssistantSchedules.page(isolated,0,100,false).rows();
            for(int i=0;i<records.length();i++){
                JSONObject r=records.getJSONObject(i);
                if(dependent.equals(r.getString("id")))r.put("last_state","reserved")
                    .put("occurrence_id","interrupted-conditional").put("notification","pending_dispatch");
            }
            save(isolated,records);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require("outcome_unknown".equals(row(isolated,dependent).getString("last_state")),"interrupted dispatch not replayed");
            String stale=AssistantSchedules.createConditional(isolated,"Stale sample","Fixture",battery,1,15,true,"");
            due(isolated,stale);
            java.util.concurrent.CountDownLatch started=new java.util.concurrent.CountDownLatch(1);
            java.util.concurrent.CountDownLatch release=new java.util.concurrent.CountDownLatch(1);
            java.util.concurrent.atomic.AtomicReference<Throwable> error=new java.util.concurrent.atomic.AtomicReference<>();
            Thread worker=new Thread(()->{
                try{AssistantSchedules.runDueReminders(isolated,rule->{
                    started.countDown();
                    try{release.await();}catch(InterruptedException stopped){Thread.currentThread().interrupt();return ConditionalScheduleRule.Match.UNKNOWN;}
                    return ConditionalScheduleRule.Match.TRUE;
                });}catch(Throwable failure){error.set(failure);}
            });
            worker.start();
            try{
                require(started.await(5,java.util.concurrent.TimeUnit.SECONDS),"observer started");
                AssistantSchedules.pause(isolated,stale,false);
            }finally{release.countDown();worker.join(10000);}
            require(!worker.isAlive()&&error.get()==null&&occurrences(isolated,stale)==0,"late observation cannot fire paused revision");
            java.util.ArrayList<String> added=new java.util.ArrayList<>();
            for(int i=0;i<70;i++)added.add(AssistantSchedules.create(isolated,new AssistantSchedulePlan("reminder","Indexed fixture "+i,60,15,"Fixture"),null));
            long cursor=0,count=0;
            do{
                AssistantSchedules.Page page=AssistantSchedules.page(isolated,cursor,17,false);
                count+=page.rows().length();cursor=page.next();
            }while(cursor>0);
            require(count==AssistantSchedules.page(isolated,0,17,false).total()&&count>32,"paged collection exceeds retired ceiling");
            for(String item:added)AssistantSchedules.delete(isolated,item);

        }finally{
            isolated.getSharedPreferences("control_assistant_schedules_v1",Context.MODE_PRIVATE).edit().clear().commit();
            isolated.deleteDatabase("asterion_control_ai_memories_v1.db");
            ReminderAlarmReceiver.restore(context);
        }
    }
}
