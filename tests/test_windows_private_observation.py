"""Compile and execute the real process-local Windows source lease with host fixtures.
No device access; Android preference and JSON fixture classes supply only the
same APIs used by the production projection and lease.
"""
from pathlib import Path
import shutil
import subprocess
import os
import pytest

ROOT=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

def test_private_windows_source_identity_revocation_and_ordinary_delivery_guards(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    def put(path,text):
        p=tmp_path/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(text);return p
    paths=[put("android/content/SharedPreferences.java",'''package android.content;
import java.util.*;
public class SharedPreferences {
 public interface OnSharedPreferenceChangeListener{void onSharedPreferenceChanged(SharedPreferences p,String key);}
 public final Map<String,Object> data=new HashMap<>();final Set<OnSharedPreferenceChangeListener> listeners=new HashSet<>();
 public String getString(String k,String d){return data.get(k) instanceof String s?s:d;} public boolean getBoolean(String k,boolean d){return data.get(k) instanceof Boolean b?b:d;}
 public void registerOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener l){listeners.add(l);} public void unregisterOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener l){listeners.remove(l);}
 public void set(String k,Object v){data.put(k,v);for(var l:new ArrayList<>(listeners))l.onSharedPreferenceChanged(this,k);}
}'''),put("android/content/Context.java",'''package android.content;import java.util.*;
public class Context {public static final int MODE_PRIVATE=0;final Map<String,SharedPreferences> p=new HashMap<>();public Context getApplicationContext(){return this;}
public SharedPreferences getSharedPreferences(String k,int x){return p.computeIfAbsent(k,z->new SharedPreferences());}}'''),put("android/os/Looper.java",'''package android.os;public class Looper{public static Looper getMainLooper(){return new Looper();}}'''),put("android/os/Handler.java",'''package android.os;public class Handler{public Handler(Looper l){}public boolean postDelayed(Runnable r,long t){return true;}}'''),put("org/json/JSONArray.java",'''package org.json;import java.util.*;public class JSONArray extends ArrayList<Object>{public JSONArray(){}public JSONArray(Collection<?> v){super(v);}public JSONArray put(Object o){add(o);return this;}public int length(){return size();}public JSONObject getJSONObject(int i){return (JSONObject)get(i);}public String getString(int i){return (String)get(i);}}'''),put("org/json/JSONObject.java",'''package org.json;import java.util.*;public class JSONObject extends LinkedHashMap<String,Object>{public static final Object NULL=new Object(){public String toString(){return "null";}};static final Map<String,Map<String,Object>> copies=new HashMap<>();public JSONObject(){}public JSONObject(String s){super(copies.get(s));}public JSONObject put(String k,Object v){super.put(k,v);return this;}public Object opt(String k){return get(k);}public String getString(String k){return (String)get(k);}public boolean getBoolean(String k){return (Boolean)get(k);}public JSONObject getJSONObject(String k){return (JSONObject)get(k);}public JSONArray getJSONArray(String k){return (JSONArray)get(k);}public String toString(){String s=super.toString();copies.put(s,new LinkedHashMap<>(this));return s;}}'''),put("com/asterion/control/Fixture.java",'''package com.asterion.control;import android.content.*;import java.util.*;import org.json.*;
class AgentService{static final String PREF_REMOTE_ENABLED="enabled";}
class ControlSecurityPolicy{static boolean canRemote(Context c,String m,String p){return c.getSharedPreferences("owner_security_policy_v1",0).getBoolean("allowed",true);}}
class ControlReviewedEvidence{static String sha(String s)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(s.getBytes(java.nio.charset.StandardCharsets.UTF_8)));}}
class Fixture{
 static void require(boolean b){if(!b)throw new AssertionError();}
 static JSONObject node(String t,String name,boolean password){return new JSONObject().put("ticket",t).put("name",name).put("automation_id","").put("control_type","ControlType.Button").put("enabled",true).put("offscreen",false).put("password",password).put("children",false).put("actions",password?new JSONArray():new JSONArray().put("invoke"));}
 static JSONObject page(){return new JSONObject().put("ok",true).put("source","windows_ui_automation_control_view").put("pixel_fallback_used",false).put("window",new JSONObject().put("foreground_bound",true)).put("parent",node("a".repeat(32),"Écran",false)).put("children",new JSONArray().put(node("b".repeat(32),"Same",false)).put(node("c".repeat(32),"Same",false)).put(node("d".repeat(32),"",true))).put("next_after",JSONObject.NULL);}
 public static void main(String[] args)throws Exception{
  Context app=new Context();var control=app.getSharedPreferences("control",0);var agent=app.getSharedPreferences("agent",0);var policy=app.getSharedPreferences("owner_security_policy_v1",0);
  control.set("url","https://paired");control.set("token","w".repeat(32));agent.set("token","p".repeat(32));agent.set("enabled",true);
  JSONObject original=page();var projected=WindowsTransientObservation.project(original,101L);String text=projected.getString("text");
  require(text.contains("Écran")&&text.contains("currentForegroundEstablished=false")&&text.contains("externalEffectsAuthorized=false"));
  require(!text.contains("a".repeat(32))&&!text.contains("b".repeat(32))&&!text.contains("c".repeat(32))&&!text.contains("d".repeat(32)));
  var facts=projected.getJSONArray("facts");List<String> same=new ArrayList<>();for(Object o:facts){var f=(JSONObject)o;var atom=f.getJSONObject("atom");if("alias_of".equals(atom.opt("predicate"))&&"Same".equals(atom.getJSONArray("arguments").get(0)))same.add(atom.getJSONArray("arguments").getString(1));}require(same.size()==2&&!same.get(0).equals(same.get(1)));
  try{var bad=page().put("children",new JSONArray().put(node("b".repeat(32),"secret",true)));WindowsTransientObservation.project(bad,102L);throw new AssertionError();}catch(IllegalArgumentException expected){}
  var scope=new WindowsTransientObservation.Scope(app);var lease=WindowsTransientObservation.capture(scope,original,101L);String id=lease.offer();require(!id.isBlank()&&WindowsTransientObservation.claim(id)==lease&&WindowsTransientObservation.claim(id)==null&&lease.current());
  require(lease.source().getString("sourceRoot").equals(projected.getString("sourceRoot")));
  boolean[] revoked={false};lease.onRevoked(()->revoked[0]=true);agent.set("token","q".repeat(32));agent.set("token","p".repeat(32));require(revoked[0]&&!lease.current());try{lease.source();throw new AssertionError();}catch(SecurityException expected){}
  var next=WindowsTransientObservation.capture(new WindowsTransientObservation.Scope(app),original,101L);policy.set("allowed",false);policy.set("allowed",true);require(!next.current());
  var finalLease=WindowsTransientObservation.capture(new WindowsTransientObservation.Scope(app),original,101L);finalLease.close();require(!finalLease.current());
  System.out.println("Actual Windows evidence projection, duplicate identities, ticket exclusion, one-time handoff and irreversible scope revocation passed");
 }
}''')]
    subprocess.run([javac,"-d",str(tmp_path),*(str(p) for p in paths),str(ROOT/"WindowsTransientObservation.java")],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.Fixture"],check=True)
    session=(ROOT/"AssistantSession.java").read_text();runtime=(ROOT/"ControlCognitionRuntime.java").read_text();activity=(ROOT/"AssistantActivity.java").read_text();memory=(ROOT/"ControlAssistantMemory.java").read_text();conversation=(ROOT/"AssistantConversation.java").read_text();semantic=(ROOT/"WindowsSemanticUi.java").read_text()
    private=session[session.index("private boolean sendPrivateWindows("):session.index("private boolean send(Context context",session.index("private boolean sendPrivateWindows("))]
    assert "conversePrivateWindowsObservation" in private and "save(" not in private and "AppBridge" not in private and "lease.current()" in private
    narrow=runtime[runtime.index("JSONObject conversePrivateWindowsObservation("):runtime.index("JSONObject converseReviewedEvidence(",runtime.index("JSONObject conversePrivateWindowsObservation("))]
    assert "transientInteraction" in narrow and "executeReviewedDialogueQuantum" in narrow and "finishReviewedProposal" not in narrow and "reviewedGoalOffers" not in narrow
    assert "if(conversation.privateWindows()||!ControlAssistantPreferences.saveHistory(context))return;" in memory
    assert 'if(privateWindows)throw new SecurityException("Private desktop discussion cannot be forked")' in conversation
    assert 'if(!c.privateWindows()&&!m.state.equals("running"))' in activity and 'FLAG_SECURE' in activity
    assert 'if(c.privateWindows()){TextView privateText=label(m.displayText()' in activity
    assert 'WindowsTransientObservation.capture(scope,exact,time)' in semantic and 'if(dialog!=null)dialog.dismiss();' in semantic
