"""Host exercise of AndroidX's documented delete result and transient failure.
The real private ProfileStore and on-device storage clearance are not exercised.
"""
from pathlib import Path
import shutil
import subprocess
import pytest


def test_private_profile_recovery_retries_failed_names_without_loading_live_storage(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not java or not javac:
        pytest.skip("JDK required")
    files = []
    def source(name, body):
        path = tmp_path / (name+".java")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("package "+name.rsplit("/", 1)[0].replace("/", ".")+";\n"+body)
        files.append(str(path))
    source("android/webkit/WebView", "public class WebView{public String profile;}")
    source("androidx/webkit/Profile", """public record Profile(String name){
        public String getName(){return name;}public Object getWebStorage(){return this;}}""")
    source("androidx/webkit/WebViewFeature", """public class WebViewFeature{
        public static String MULTI_PROFILE="multi",DELETE_BROWSING_DATA="delete";
        public static boolean isFeatureSupported(String feature){return true;}}""")
    source("androidx/webkit/WebViewCompat", """public class WebViewCompat{
        public static void setProfile(android.webkit.WebView v,String name){v.profile=name;}
        public static Profile getProfile(android.webkit.WebView v){return new Profile(v.profile);}}""")
    source("androidx/webkit/WebStorageCompat", """public class WebStorageCompat{
        public static int calls;public static Runnable pending;
        public static void deleteBrowsingData(Object data,Runnable cb){
          if(calls++==0)throw new IllegalStateException("temporary wipe refusal");pending=cb;}}""")
    source("androidx/webkit/ProfileStore", """import java.util.*;
      public class ProfileStore{
        static final ProfileStore store=new ProfileStore();
        public static ProfileStore getInstance(){return store;}
        public final List<String> names=new ArrayList<>(),attempts=new ArrayList<>();
        public String fail;public int listings;public boolean failList;
        public List<String> getAllProfileNames(){listings++;if(failList)throw new IllegalStateException("listing busy");return new ArrayList<>(names);}
        public boolean deleteProfile(String name){
          attempts.add(name);if(name.equals(fail)){fail=null;throw new IllegalStateException("busy");}
          return names.remove(name);}}""")
    source("com/asterion/control/ProfileRetry", """import androidx.webkit.*;import android.webkit.WebView;
      class ProfileRetry{
        static void check(boolean v){if(!v)throw new AssertionError();}
        public static void main(String[] args){
          var store=ProfileStore.getInstance();
          if(args.length!=0){
            store.failList=true;
            String fresh=BrowserPrivateProfiles.newName();BrowserPrivateProfiles.attach(new WebView(),fresh);store.names.add(fresh);
            WebStorageCompat.calls=1;BrowserPrivateProfiles.released(fresh,()->{});WebStorageCompat.pending.run();
            store.failList=false;BrowserPrivateProfiles.cleanPreviousProcess();
            check(store.listings==2&&store.attempts.isEmpty());return;
          }
          String old="asterion-private-64af0152-7dc7-4e56-a528-e941fafd9348",
            gone="asterion-private-5f2eab04-abb5-4a56-a008-52796b4a1f62",other="asterion-private-my-work";
          store.names.addAll(java.util.List.of("Default",other,old,gone));store.fail=old;
          BrowserPrivateProfiles.cleanPreviousProcess();
          check(store.names.contains(old)&&!store.names.contains(gone)&&store.listings==1);
          String current=BrowserPrivateProfiles.newName();WebView view=new WebView();
          BrowserPrivateProfiles.attach(view,current);store.names.add(current);
          check(store.attempts.size()==3&&!store.names.contains(old)&&store.listings==1);
          BrowserPrivateProfiles.cleanPreviousProcess();
          check(store.names.containsAll(java.util.List.of("Default",other,current))&&store.attempts.size()==3);
          int[] done={0};
          try{BrowserPrivateProfiles.released(current,()->done[0]++);throw new AssertionError();}
          catch(IllegalStateException expected){}
          String next=BrowserPrivateProfiles.newName();check(!next.equals(current)&&done[0]==0&&WebStorageCompat.calls==2);
          BrowserPrivateProfiles.cleanPreviousProcess();check(WebStorageCompat.calls==2&&store.attempts.size()==3);
          WebStorageCompat.pending.run();check(done[0]==1);
          try{BrowserPrivateProfiles.attach(new WebView(),current);throw new AssertionError();}
          catch(IllegalStateException expected){}
          BrowserPrivateProfiles.cleanPreviousProcess();check(store.listings==1&&!store.attempts.contains(current));
        }}""")
    production = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control/BrowserPrivateProfiles.java"
    subprocess.run([javac, "-d", str(tmp_path), *files, str(production)], check=True)
    for args in ([], ["delayed-first-scan"]):
        subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.ProfileRetry", *args], check=True)
