"""Exercise the actual review pin and schedule control path using inert native Work and legacy hosts."""
from pathlib import Path
import shutil, subprocess
import pytest

def test_exact_scheduled_run_review(tmp_path):
    java=shutil.which('java');javac=shutil.which('javac')
    if not java or not javac:pytest.skip('JDK required')
    root=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
    source=(root/'AssistantSchedules.java').read_text()
    runtime=(root/'ControlCognitionRuntime.java').read_text()
    ui=(root/'AssistantScheduleUi.java').read_text()
    methods=source[source.index('    static AssistantScheduleAdmission.ReviewedRun reviewRun('):source.index('    private static String notifyResult(')]
    assert 'reviewedTaskAction(pin.occurrence(),action,current.taskCreatedAt(),current.operation())' in methods
    assert 'submitScheduledText(' not in methods
    assert 'ControlCognitiveTasks.ownerTaskControls(task,task.optBoolean("workerActive"))' in runtime
    assert 'AssistantSchedules.controlReviewedRun(a,reviewed,action)' in ui
    assert 'AssistantSchedules.retryReminder(a,AssistantScheduleAdmission.ReviewedReminder.of(r))' in ui
    sources=[]
    def write(name,text):
        path=tmp_path/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text);sources.append(str(path))
    write('org/json/JSONObject.java','''package org.json; import java.util.*; public class JSONObject {
        final Map<String,Object> map=new HashMap<>(); public JSONObject put(String k,Object v){map.put(k,v);return this;}
        public Object opt(String k){return map.get(k);} public String optString(String k){return optString(k,"");}
        public String optString(String k,String d){Object x=opt(k);return x instanceof String?(String)x:d;}
        public long optLong(String k){return optLong(k,0);} public long optLong(String k,long d){Object x=opt(k);return x instanceof Number?((Number)x).longValue():d;}
        public boolean optBoolean(String k){return Boolean.TRUE.equals(opt(k));} }
    ''')
    write('org/json/JSONArray.java','''package org.json; public class JSONArray { public int length(){return 0;} public JSONObject optJSONObject(int i){return null;} }''')
    write('com/asterion/control/Fixture.java','''package com.asterion.control; import org.json.*; import java.util.*;
        final class Context{}
        final class ControlCognitionRuntime {
            static final ControlCognitionRuntime instance=new ControlCognitionRuntime();static ControlCognitionRuntime get(Context c){return instance;}
            String state="paused",primary="resume",requested="";long created=100;int actions=0;boolean cancel=true;
            JSONObject scheduledTextStatus(String id,String occurrence,String prompt){return new JSONObject().put("state",state).put("taskCreatedAt",created).put("taskOperation","cognition.interact").put("ownerPrimaryControl",primary).put("ownerRequestedControl",requested).put("ownerCanCancel",cancel);}
            JSONObject reviewedTaskAction(String id,String action,long stamp,String operation){if(!id.equals("schedule-X-100")||stamp!=created||!operation.equals("cognition.interact"))throw new SecurityException(); actions++;return new JSONObject().put("status","queued");}
        }
        final class OnDeviceAiJobs {static int actions=0;static JSONObject status(Context c,String id){return new JSONObject().put("state","running");}static JSONObject cancel(Context c,String id){actions++;return new JSONObject().put("state","cancel_requested").put("cancel_effective",true);}}
        final class AssistantSchedules {
            static final Object LOCK=new Object();static JSONObject row;
            static JSONArray copy(Context c){return new JSONArray();}static JSONObject find(JSONArray a,String id){if(!id.equals(row.optString("id")))throw new SecurityException();return row;}
    '''+methods+''' }
        public class Fixture {
          static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
          interface Action{void run()throws Exception;}
          static void denied(Action action)throws Exception{try{action.run();throw new AssertionError("Stale or unauthorized action admitted");}catch(SecurityException expected){}}
          public static void main(String[] args)throws Exception{
            Context c=new Context();JSONObject row=new JSONObject().put("id","X").put("kind","conditional_inference").put("prompt","original instructions").put("occurrence_id","schedule-X-100").put("last_claimed_ms",100).put("last_state","submitted").put("execution_engine",AssistantScheduleAdmission.DURABLE_NATIVE).put("next_ms",900).put("enabled",false);
            AssistantSchedules.row=row;var p=AssistantScheduleAdmission.ReviewedOccurrence.of(row);var run=AssistantSchedules.reviewRun(c,p);
            require(run.permits("resume")&&!run.permits("pause")&&run.permits("cancel"),"Paused native Work lost actual controls");
            denied(()->AssistantSchedules.controlReviewedRun(c,run,"pause"));
            row.put("occurrence_id","schedule-X-200");denied(()->AssistantSchedules.controlReviewedRun(c,run,"cancel"));row.put("occurrence_id","schedule-X-100");
            row.put("prompt","replacement");denied(()->AssistantSchedules.controlReviewedRun(c,run,"resume"));row.put("prompt","original instructions");
            var nativeHost=ControlCognitionRuntime.instance;nativeHost.created=101;denied(()->AssistantSchedules.controlReviewedRun(c,run,"resume"));nativeHost.created=100;
            nativeHost.primary="pause";denied(()->AssistantSchedules.controlReviewedRun(c,run,"resume"));nativeHost.primary="resume";
            require(nativeHost.actions==0,"Stale action dispatched");
            require(AssistantSchedules.controlReviewedRun(c,run,"resume").contains("queued")&&nativeHost.actions==1,"Exact source-bound resume not forwarded");
            require(row.optLong("next_ms")==900&&!row.optBoolean("enabled"),"Current run changed future schedule");
            row.put("execution_engine","legacy");denied(()->AssistantSchedules.controlReviewedRun(c,run,"cancel"));var legacy=AssistantSchedules.reviewRun(c,AssistantScheduleAdmission.ReviewedOccurrence.of(row));require(!legacy.permits("resume")&&legacy.permits("cancel"),"Legacy route invented restart");
            AssistantSchedules.controlReviewedRun(c,legacy,"cancel");require(OnDeviceAiJobs.actions==1,"Exact legacy cancellation missing");
            row.put("last_state","completed");require(AssistantScheduleAdmission.ReviewedOccurrence.of(row)==null,"Settled run got controls");
            row.put("kind","conditional").put("notification","notification_unavailable");var reminder=AssistantScheduleAdmission.ReviewedReminder.of(row);require(reminder.retryEligible()&&reminder.current(row),"Reviewed reminder recovery unavailable");
            row.put("occurrence_id","schedule-X-300");require(!reminder.current(row),"Stale reminder review selected newer occurrence");
            System.out.println("exact scheduled occurrence controls passed");
          }
        }''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(root/'AssistantScheduleAdmission.java'),*sources],check=True,timeout=60)
    observed=subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.Fixture'],check=True,capture_output=True,text=True,timeout=60)
    assert 'exact scheduled occurrence controls passed' in observed.stdout
