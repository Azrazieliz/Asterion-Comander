package com.asterion.control;

import android.content.Context;
import android.content.ContextWrapper;
import android.content.SharedPreferences;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.UUID;

/** Real encrypted reminder lifecycle in disposable emulator preferences.
 * The fixture withholds notification/alarm services to verify honest denial,
 * not a fabricated OS delivery. No inference or external actions execute. */
final class ReminderScheduleProbe {
    private static void save(Context c,JSONArray page)throws Exception{
        ControlAssistantMemory.schedules(c,rows->{for(int i=0;i<page.length();i++)rows.put(page.getJSONObject(i));return null;});
    }
  private static void require(boolean value,String label){
    if(!value)throw new AssertionError(label);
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
      String id=AssistantSchedules.create(isolated,new AssistantSchedulePlan("reminder","Fixture",1,15,"Private fixture reminder"),null);
      JSONArray rows=AssistantSchedules.page(isolated,0,100,false).rows();
      JSONObject row=rows.getJSONObject(0);
      require(id.equals(row.getString("id")),"retained schedule ID");
      long due=System.currentTimeMillis()-1800000;
      row.put("next_ms",due);
      save(isolated,rows);
      require(!AgentService.running,"fixture does not start remote Control");
      AssistantSchedules.runDueReminders(isolated);
      row=AssistantSchedules.page(isolated,0,100,false).rows().getJSONObject(0);
      require("completed".equals(row.getString("last_state")),"reminder result retained");
      require("notification_unavailable".equals(row.getString("notification")),"unavailable OS delivery explicit");
      require(row.getLong("next_ms")>System.currentTimeMillis(),"missed intervals skipped");
      require(row.getLong("skipped_intervals")>=2,"actual missed cadence retained");
      require(row.getJSONArray("reminder_history").length()==1,"one executed occurrence");
      String occurrence=row.getString("occurrence_id");
      long next=row.getLong("next_ms");
      AssistantSchedules.runDueReminders(isolated);
      row=AssistantSchedules.page(isolated,0,100,false).rows().getJSONObject(0);
      require(row.getJSONArray("reminder_history").length()==1,"restart no replay");
      require(occurrence.equals(row.getString("occurrence_id")),"same durable receipt");
      AssistantSchedules.retryReminder(isolated,id);
      row=AssistantSchedules.page(isolated,0,100,false).rows().getJSONObject(0);
      require(row.getJSONArray("reminder_history").length()==2,"explicit retry retained separately");
      require(!occurrence.equals(row.getString("occurrence_id"))&&row.getBoolean("manual_retry"),"distinct owner retry");
      require(row.getLong("next_ms")==next,"manual retry preserves future cadence");
      AssistantSchedules.pause(isolated,id,false);
      rows=AssistantSchedules.page(isolated,0,100,false).rows();row=rows.getJSONObject(0);
      row.put("next_ms",System.currentTimeMillis()-1000);
      save(isolated,rows);
      AssistantSchedules.runDueReminders(isolated);
      row=AssistantSchedules.page(isolated,0,100,false).rows().getJSONObject(0);
      require(row.getJSONArray("reminder_history").length()==2,"paused reminder not executed");
      // Simulate process interruption AFTER the encrypted claim, BEFORE
      // any observable notification. The engine must not replay it.
      rows=AssistantSchedules.page(isolated,0,100,false).rows();row=rows.getJSONObject(0);
      row.put("last_state","reserved").put("occurrence_id","fixture-interrupted")
        .put("notification","pending_dispatch").put("last_due_ms",System.currentTimeMillis()-1000)
        .put("last_claimed_ms",System.currentTimeMillis()-500);
      save(isolated,rows);
      AssistantSchedules.runDueReminders(isolated);
      row=AssistantSchedules.page(isolated,0,100,false).rows().getJSONObject(0);
      require("outcome_unknown".equals(row.getString("last_state")),"interrupted dispatch not replayed");
      require("notification_outcome_unknown".equals(row.getString("notification")),"uncertain notification retained");
      require(row.getJSONArray("reminder_history").length()==3,"interrupted occurrence recorded");
      require(!row.getBoolean("enabled"),"pause survives recovery");
      AssistantSchedules.delete(isolated,id);
      require(AssistantSchedules.page(isolated,0,100,false).rows().length()==0,"owner deletion");
    }finally{
      isolated.getSharedPreferences("control_assistant_schedules_v1",Context.MODE_PRIVATE).edit().clear().commit();
            isolated.deleteDatabase("asterion_control_ai_memories_v1.db");
      ReminderAlarmReceiver.restore(context);
    }
  }
}
