"""Run the actual boot receiver using inert host Android and preference doubles."""
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[1]
SOURCES = {
    "android/Manifest.java": """package android;
public class Manifest { public static class permission { public static final String POST_NOTIFICATIONS="notifications"; }}""",
    "android/R.java": """package android;
public class R { public static class drawable { public static final int ic_btn_speak_now=1; }}""",
    "android/os/Build.java": """package android.os;
public class Build { public static class VERSION { public static int SDK_INT=37; }}""",
    "android/util/Log.java": """package android.util;
public class Log { public static int w(String k,String s){return 0;} }""",
    "android/content/pm/PackageManager.java": """package android.content.pm;
public class PackageManager { public static final int PERMISSION_GRANTED=0; }""",
    "android/content/BroadcastReceiver.java": """package android.content;
public abstract class BroadcastReceiver { public abstract void onReceive(Context c,Intent i); }""",
    "android/content/Intent.java": """package android.content;
public class Intent {
 public static final String ACTION_BOOT_COMPLETED="boot",ACTION_MY_PACKAGE_REPLACED="replace";
 public static final int FLAG_ACTIVITY_NEW_TASK=1,FLAG_ACTIVITY_SINGLE_TOP=2;
 public final Class<?> component; private final String action;
 public Intent(String a){action=a;component=null;} public Intent(Context c,Class<?> k){component=k;action=null;}
 public String getAction(){return action;} public Intent addFlags(int f){return this;}
}""",
    "android/content/Context.java": """package android.content;
public class Context {
 public static final int MODE_PRIVATE=0;
 public boolean remote,voice,failRemote,failVoice,failStart,failDiagnostics,failMigration,notifyAllowed=true,failNotice;
 public int remoteStarts,migrations,diagnostics,notices;
 public static class Preferences { final boolean value; Preferences(boolean v){value=v;}
   public boolean getBoolean(String k,boolean d){return value;} }
 public Preferences getSharedPreferences(String n,int m) {
   if("agent".equals(n)){if(failRemote)throw new IllegalStateException();return new Preferences(remote);}
   if(failVoice)throw new IllegalStateException();return new Preferences(voice);
 }
 public void startService(Intent i){startForegroundService(i);}
 public void startForegroundService(Intent i){
   if(!i.component.getName().endsWith(".AgentService"))throw new AssertionError("Unexpected startup component");
   if(failStart)throw new IllegalStateException();remoteStarts++;
 }
 public int checkSelfPermission(String s){return notifyAllowed?0:-1;}
 public <T>T getSystemService(Class<T> k){return k.cast(new android.app.NotificationManager(this));}
}""",
    "android/app/NotificationChannel.java": """package android.app;
public class NotificationChannel { public NotificationChannel(String s,String n,int p){} }""",
    "android/app/NotificationManager.java": """package android.app;
public class NotificationManager {
 public static final int IMPORTANCE_DEFAULT=3; private final android.content.Context c;
 public NotificationManager(android.content.Context c){this.c=c;}
 public void createNotificationChannel(NotificationChannel channel){if(c.failNotice)throw new IllegalStateException();}
 public void notify(int id,Notification n){c.notices++;}
}""",
    "android/app/PendingIntent.java": """package android.app;
public class PendingIntent {
 public static final int FLAG_UPDATE_CURRENT=1,FLAG_IMMUTABLE=2;
 public static PendingIntent getActivity(android.content.Context c,int id,android.content.Intent i,int f){return new PendingIntent();}
}""",
    "android/app/Notification.java": """package android.app;
public class Notification { public static class Builder {
 public Builder(android.content.Context t,String c){}
 public Builder setSmallIcon(int i){return this;} public Builder setContentTitle(String s){return this;}
 public Builder setContentText(String s){return this;} public Builder setContentIntent(PendingIntent p){return this;}
 public Builder setAutoCancel(boolean b){return this;} public Notification build(){return new Notification();}
}}""",
    "com/asterion/control/AgentService.java": """package com.asterion.control;
public class AgentService { public static final String PREF_REMOTE_ENABLED="remote"; }""",
    "com/asterion/control/MainActivity.java": """package com.asterion.control; public class MainActivity {}""",
    "com/asterion/control/VoiceDialogueService.java": """package com.asterion.control;
public class VoiceDialogueService { public static final String ALWAYS_ON_PREF="voice";
 public static void migrateMusicSafePreferences(android.content.Context c){c.migrations++;
   if(c.failMigration)throw new IllegalStateException();}
}""",
    "com/asterion/control/ConnectionDiagnostics.java": """package com.asterion.control;
public class ConnectionDiagnostics { public static void failure(android.content.Context c,String s,String d){
 c.diagnostics++;if(c.failDiagnostics)throw new IllegalStateException();
} }""",
    "com/asterion/control/RestoreReceiverHost.java": """package com.asterion.control;
import android.content.*;
public class RestoreReceiverHost {
 static void check(boolean b,String label){if(!b)throw new AssertionError(label);}
 static void run(Context c,String a){new RestoreReceiver().onReceive(c,a==null?null:new Intent(a));}
 public static void main(String[] args) {
  Context idle=new Context();run(idle,null);run(idle,"locked");check(idle.migrations==0,"ignored events");
  run(idle,"boot");check(idle.remoteStarts==0&&idle.notices==0,"no implicit restoration");
  Context allowed=new Context();allowed.remote=true;allowed.voice=true;run(allowed,"replace");
  check(allowed.remoteStarts==1&&allowed.notices==1,"ordinary authorized restoration");
  Context unavailable=new Context();unavailable.failRemote=true;unavailable.voice=true;run(unavailable,"boot");
  check(unavailable.remoteStarts==0&&unavailable.notices==1,"remote preference unavailable must not silence independent voice notice");
  Context start=new Context();start.remote=true;start.voice=true;start.failStart=true;start.failDiagnostics=true;run(start,"boot");
  check(start.remoteStarts==0&&start.diagnostics==1&&start.notices==1,"optional diagnostics must not abort recovery notice");
  Context voice=new Context();voice.remote=true;voice.voice=true;voice.failVoice=true;run(voice,"boot");
  check(voice.remoteStarts==1&&voice.notices==0,"unreadable voice preference never starts or notifies");
  Context migration=new Context();migration.remote=true;migration.voice=true;migration.failMigration=true;run(migration,"boot");
  check(migration.remoteStarts==1&&migration.notices==0,"unknown migrated consent cannot imply voice restoration");
  Context denied=new Context();denied.voice=true;denied.notifyAllowed=false;run(denied,"boot");
  check(denied.remoteStarts==0&&denied.notices==0,"notification permission remains enforced");
  Context notification=new Context();notification.remote=true;notification.voice=true;notification.failNotice=true;run(notification,"boot");
  check(notification.remoteStarts==1&&notification.notices==0,"notification failure can't undo private agent start");
 }
}""",
}


def test_restore_obeys_prior_consent_and_handles_independent_failures(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    files = []
    for relative, content in SOURCES.items():
        path = tmp_path / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
        files.append(str(path))
    production = ROOT / "android/app/src/main/java/com/asterion/control/RestoreReceiver.java"
    subprocess.run([javac, "-d", str(tmp_path), str(production), *files], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.RestoreReceiverHost"], check=True)
