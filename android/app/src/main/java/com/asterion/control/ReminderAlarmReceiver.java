package com.asterion.control;

import android.app.AlarmManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import java.util.concurrent.atomic.AtomicBoolean;

/** One OS alarm for the existing encrypted local reminder collection.
 * No exact-alarm permission, remote access, service launch or model work. */
public final class ReminderAlarmReceiver extends BroadcastReceiver {
  static final String ACTION="com.asterion.control.LOCAL_REMINDER_DUE";
  private static final AtomicBoolean running=new AtomicBoolean();
  private static final Object ALARM_LOCK=new Object();
  private static volatile String lastState="not_armed_in_process";
  private static volatile long lastDue=0;
  static String state(){return lastState;}
  static long due(){return lastDue;}
  static void arm(Context context,long due){
    synchronized(ALARM_LOCK){
      if(due==lastDue&&("no_enabled_reminders".equals(lastState)||
          ("inexact_alarm_requested".equals(lastState)&&due>System.currentTimeMillis())))return;
      try{
        AlarmManager alarms=context.getSystemService(AlarmManager.class);
        if(alarms==null)throw new IllegalStateException("AlarmManager unavailable");
        Intent intent=new Intent(context,ReminderAlarmReceiver.class).setAction(ACTION);
        PendingIntent pending=PendingIntent.getBroadcast(context,2403,intent,
          PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT);
        if(due<=0){
          alarms.cancel(pending);lastDue=0;lastState="no_enabled_reminders";return;
        }
        // Android may defer inexact alarms in Doze or under background
        // restrictions. This is a requested deadline, not proof of delivery.
        alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP,Math.max(due,System.currentTimeMillis()+1000),pending);
        lastDue=due;lastState="inexact_alarm_requested";
      }catch(RuntimeException unavailable){
        lastDue=due;lastState="alarm_unavailable";
      }
    }
  }
  static void restore(Context context){
    try{AssistantSchedules.rearmReminders(context.getApplicationContext());}
    catch(Exception unavailable){lastState="encrypted_schedule_unavailable";}
  }
  @Override public void onReceive(Context context,Intent intent){
    String action=intent==null?null:intent.getAction();
    if(!ACTION.equals(action)&&!Intent.ACTION_BOOT_COMPLETED.equals(action)&&
       !Intent.ACTION_MY_PACKAGE_REPLACED.equals(action)&&!Intent.ACTION_TIME_CHANGED.equals(action)&&
       !Intent.ACTION_TIMEZONE_CHANGED.equals(action))return;
    if(!running.compareAndSet(false,true))return;
    synchronized(ALARM_LOCK){lastState="alarm_callback";}
    PendingResult result=goAsync();
    Context app=context.getApplicationContext();
    new Thread(()->{
      try{AssistantSchedules.runDueReminders(app);}
      catch(Exception failure){
        lastState="reminder_recovery_unavailable";
        android.util.Log.w("AsterionReminder","Local reminder could not be recovered: "+failure.getClass().getSimpleName());
      }finally{
        running.set(false);
        result.finish();
      }
    },"asterion-local-reminder").start();
  }
}
