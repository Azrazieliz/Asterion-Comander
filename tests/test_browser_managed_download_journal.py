"""Execute the shipping DownloadManager receipt journal using real file bytes.
The Android persistence interface is doubled, including a failed disk commit
that still changes process-local preferences. No APK or device claim.
"""
import os
from pathlib import Path
import shutil
import subprocess
import pytest


ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"
STUB = """package android.content;
public interface SharedPreferences{
  String getString(String key,String otherwise);Editor edit();
  interface Editor{Editor putString(String key,String value);boolean commit();}
}"""
HARNESS = """package com.asterion.control;
import android.content.SharedPreferences;
import org.json.*;
import java.io.*;
import java.nio.file.*;
final class ManagedDownloadProof{
  static final class Store implements SharedPreferences{
    String disk,memory;boolean fail;
    public String getString(String k,String otherwise){return memory==null?otherwise:memory;}
    public Editor edit(){return new Editor(){String writing;public Editor putString(String k,String v){writing=v;return this;}
      public boolean commit(){memory=writing;if(fail)return false;disk=writing;return true;}};}
  }
  static final String uri="content://downloads/public_downloads/20261221",moved="content://downloads/public_downloads/20261222";
  static int checks;
  static void check(boolean yes){checks++;if(!yes)throw new AssertionError(checks);}
  interface Attempt{void run()throws Exception;}
  static void refused(Attempt action)throws Exception{try{action.run();throw new AssertionError("Expected no verified observation");}
    catch(IOException bad){checks++;}}
  static BrowserDownloadContract.DestinationEvidence read(Path file)throws Exception{
    try(InputStream in=Files.newInputStream(file)){return BrowserDownloadContract.readDestination(in,3,()->false);}
  }
  public static void main(String[] args)throws Exception{
    Path content=Path.of(args[0],"downloads.bin");Files.writeString(content,"abc");
    var original=read(content);Store store=new Store();
    BrowserManagedDownloadJournal.remember(store,42,"example.test",34L);
    check(BrowserManagedDownloadJournal.read(store,42,uri,3)==null);
    check(BrowserManagedDownloadJournal.compareOrRetain(store,42,uri,original));
    check(!BrowserManagedDownloadJournal.compareOrRetain(store,42,uri,original));
    String retained=store.disk;
    var restart=new Store();restart.memory=restart.disk=store.disk;
    check(original.sha256.equals(BrowserManagedDownloadJournal.read(restart,42,uri,-1).sha256));
    Files.writeString(content,"abd");var changed=read(content);
    refused(()->BrowserManagedDownloadJournal.compareOrRetain(restart,42,uri,changed));
    refused(()->BrowserManagedDownloadJournal.compareOrRetain(restart,42,moved,original));
    refused(()->BrowserManagedDownloadJournal.read(restart,42,uri,4));
    refused(()->BrowserManagedDownloadJournal.remember(restart,42,"other.example",123L));
    refused(()->BrowserManagedDownloadJournal.compareOrRetain(restart,53,uri,original));
    check(restart.disk.equals(retained));
    BrowserManagedDownloadJournal.remember(restart,43,"example.test",34L);
    restart.fail=true;refused(()->BrowserManagedDownloadJournal.compareOrRetain(restart,43,moved,original));
    check(BrowserManagedDownloadJournal.read(restart,43,moved,-1)==null);
    refused(()->BrowserManagedDownloadJournal.compareOrRetain(restart,43,moved,changed));
    restart.fail=false;check(BrowserManagedDownloadJournal.compareOrRetain(restart,43,moved,original));
    check(original.sha256.equals(BrowserManagedDownloadJournal.read(restart,43,moved,3).sha256));
    var rows=new JSONArray(restart.disk);rows.getJSONObject(0).put("local_readback_v1","corrupt");
    restart.disk=restart.memory=rows.toString();
    refused(()->BrowserManagedDownloadJournal.compareOrRetain(restart,43,moved,original));
    check(restart.disk.equals(rows.toString()));
    for(int id=50;id<93;id++)BrowserManagedDownloadJournal.remember(restart,id,"example.test",34L);
    check(new JSONArray(restart.disk).length()==40);
    refused(()->BrowserManagedDownloadJournal.read(restart,42,uri,3));
    System.out.println("Ordinary Browser download journal: "+checks+" assertions");
  }
}"""


def test_android_download_history_keeps_first_readback_across_restart_and_refuses_changed_bytes(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    stub = tmp_path / "SharedPreferences.java"
    harness = tmp_path / "ManagedDownloadProof.java"
    stub.write_text(STUB)
    harness.write_text(HARNESS)
    sources = ["BrowserManagedDownloadJournal", "BrowserDownloadContract", "BrowserNavigationPolicy",
               "TorAddressPolicy", "TorRoutePolicy"]
    subprocess.run([javac, "-d", str(tmp_path), "-cp", jar, str(stub), str(harness),
                    *(str(SRC / (name+".java")) for name in sources)], check=True)
    subprocess.run([java, "-cp", str(tmp_path)+os.pathsep+jar, "com.asterion.control.ManagedDownloadProof", str(tmp_path)],
                   check=True)
