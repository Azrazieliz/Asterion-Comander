package com.asterion.control;

import android.content.Context;
import android.content.ContextWrapper;
import android.content.SharedPreferences;
import org.json.JSONArray;
import org.json.JSONObject;
import java.lang.reflect.Field;
import java.util.UUID;

/** Actual encrypted conditional scheduler. Injected observations deliberately
 * do not claim physical battery/network changes or OS notification delivery. */
final class ConditionalScheduleProbe {
    private static void require(boolean value,String label){if(!value)throw new AssertionError(label);}
    private static JSONObject row(Context c,String id)throws Exception{
        JSONArray list=AssistantSchedules.list(c);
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
    private static void due(Context c,Field cache,String id)throws Exception{
        JSONArray list=AssistantSchedules.list(c);
        for(int i=0;i<list.length();i++)if(id.equals(list.getJSONObject(i).getString("id")))
            list.getJSONObject(i).put("next_ms",System.currentTimeMillis()-1000);
        ControlAssistantMemory.saveSchedules(c,list);cache.set(null,null);
    }
    static void run(Context context)throws Exception{
        String suffix=UUID.randomUUID().toString();
        Context isolated=new ContextWrapper(context){
            @Override public Context getApplicationContext(){return this;}
            @Override public SharedPreferences getSharedPreferences(String name,int mode){
                return context.getSharedPreferences(name+"-"+suffix,mode);
            }
            @Override public Object getSystemService(String name){
                if(Context.ALARM_SERVICE.equals(name)||Context.NOTIFICATION_SERVICE.equals(name))return null;
                return super.getSystemService(name);
            }
        };
        Field cache=AssistantSchedules.class.getDeclaredField("rows");cache.setAccessible(true);
        Object original=cache.get(null);
        try{
            cache.set(null,null);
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
            due(isolated,cache,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,dependent)==0,"unfulfilled prerequisite blocks true condition");
            require("waiting".equals(row(isolated,dependent).getString("dependency_state")),"waiting retained");
            due(isolated,cache,parent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.FALSE);
            String prerequisite=row(isolated,parent).getString("occurrence_id");
            require(prerequisite.equals(row(isolated,dependent).getString("dependency_occurrence")),"parent receipt latched at completion");
            AssistantSchedules.delete(isolated,parent);
            due(isolated,cache,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.UNKNOWN);
            require(occurrences(isolated,dependent)==0,"unknown not a match");
            due(isolated,cache,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            JSONObject matched=row(isolated,dependent);
            require(occurrences(isolated,dependent)==1&&matched.getBoolean("condition_latched"),"true observation executes real durable notification occurrence");
            require("notification_unavailable".equals(matched.getString("notification")),"no invented delivery");
            require(prerequisite.equals(matched.getJSONArray("reminder_history").getJSONObject(0).getString("dependency_occurrence")),"exact prerequisite evidence");
            cache.set(null,null);
            due(isolated,cache,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.UNKNOWN);
            require(row(isolated,dependent).getBoolean("condition_latched"),"unknown does not rearm");
            due(isolated,cache,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,dependent)==1,"no duplicate after restart/unknown");
            due(isolated,cache,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.FALSE);
            require(!row(isolated,dependent).getBoolean("condition_latched"),"observed false rearms");
            due(isolated,cache,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,dependent)==2,"new edge executes distinct occurrence");
            AssistantSchedules.pause(isolated,dependent,false);
            due(isolated,cache,dependent);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,dependent)==2,"paused condition not executed");
            String once=AssistantSchedules.createConditional(isolated,"One match","Fixture",offline,1,15,true,"");
            due(isolated,cache,once);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.FALSE);
            require(row(isolated,once).getBoolean("enabled")&&row(isolated,once).getLong("next_ms")>0,"one-shot waits for match");
            due(isolated,cache,once);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,once)==1&&!row(isolated,once).getBoolean("enabled")&&row(isolated,once).getLong("next_ms")==0,
                "one-shot finishes only after true match");
            AssistantSchedules.retryReminder(isolated,once);
            require(occurrences(isolated,once)==2&&row(isolated,once).getLong("next_ms")==0,"explicit notification retry does not rearm");
            String first=AssistantSchedules.create(isolated,new AssistantSchedulePlan("reminder","Old receipt",1,15,"Fixture"),null);
            due(isolated,cache,first);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            String waits=AssistantSchedules.createConditional(isolated,"Wait new receipt","Fixture",battery,1,15,true,first);
            AssistantSchedules.retryReminder(isolated,first);
            due(isolated,cache,waits);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require(occurrences(isolated,waits)==0,"old receipt and manual retry do not satisfy dependency");
            AssistantSchedules.delete(isolated,first);
            due(isolated,cache,waits);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require("unavailable".equals(row(isolated,waits).getString("dependency_state")),"deleted unsatisfied prerequisite is explicit");
            // Interrupted dispatch uses original local reconciliation, never
            // creates a second notification from the same observation.
            JSONArray records=AssistantSchedules.list(isolated);
            for(int i=0;i<records.length();i++){
                JSONObject r=records.getJSONObject(i);
                if(dependent.equals(r.getString("id")))r.put("last_state","reserved")
                    .put("occurrence_id","interrupted-conditional").put("notification","pending_dispatch");
            }
            ControlAssistantMemory.saveSchedules(isolated,records);cache.set(null,null);
            AssistantSchedules.runDueReminders(isolated,rule->ConditionalScheduleRule.Match.TRUE);
            require("outcome_unknown".equals(row(isolated,dependent).getString("last_state")),"interrupted dispatch not replayed");
        }finally{
            isolated.getSharedPreferences("control_assistant_schedules_v1",Context.MODE_PRIVATE).edit().clear().commit();
            cache.set(null,original);ReminderAlarmReceiver.restore(context);
        }
    }
}
