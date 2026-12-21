"""Installed APK readback: hosted storage/PackageManager fixtures, not a phone install."""
from pathlib import Path
import shutil
import subprocess
import httpx
import pytest
from fastapi import HTTPException
from asterion_remote import github_bridge, native_phone_rpc, phone_bridge

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / 'android/app/src/main/java/com/asterion/control'
ROUTE = '/diagnostics/installed-package'


def test_original_paired_routes_scope_and_deny_arguments(monkeypatch):
    seen = []
    monkeypatch.setattr(phone_bridge, 'load', lambda: {'base_url':'http://192.168.1.22:8973','token':'z'*40})
    class Transport:
        def post(self, url, json, headers, timeout):
            assert url == 'http://127.0.0.1:8995/phone/rpc' and headers['Authorization'] == 'Bearer '+'z'*40
            seen.append(native_phone_rpc.resolved_tool(json['method'],json['path'],json['payload']))
            return httpx.Response(200,json={'kind':'json','value':{'fixture': True}})
        def request(self,*a,**kw):
            raise AssertionError('no alternate route during successful authenticated read')
    monkeypatch.setattr(phone_bridge,'_phone_http',Transport())
    assert github_bridge.run({'op':'phone_installed_identity','params':{}},'unused') == {'fixture':True}
    assert seen == [('control_phone_installed_identity', {})]
    with pytest.raises(ValueError):
        github_bridge.run({'op':'phone_installed_identity','params':{'package':'arbitrary'}},'unused')
    with pytest.raises(HTTPException):
        native_phone_rpc.resolved_tool('GET',ROUTE,{'path':'arbitrary'})
    with pytest.raises(HTTPException):
        native_phone_rpc.resolved_tool('POST',ROUTE,None)


def test_streamed_own_identity_and_update_race(tmp_path):
    javac, java = shutil.which('javac'), shutil.which('java')
    if not javac or not java:
        pytest.skip('JDK required')
    stubs = {
        'android/content/Context.java': 'package android.content; public abstract class Context {public abstract String getPackageName();public abstract android.content.pm.PackageManager getPackageManager();}',
        'android/content/pm/PackageManager.java':'package android.content.pm; public abstract class PackageManager {public static final int GET_SIGNING_CERTIFICATES=1;public abstract PackageInfo getPackageInfo(String p,int flags);}',
        'android/content/pm/ApplicationInfo.java':'package android.content.pm; public class ApplicationInfo {public String sourceDir;public String[] splitSourceDirs;}',
        'android/content/pm/PackageInfo.java':'package android.content.pm; public class PackageInfo {public String packageName,versionName;public long version,lastUpdateTime;public long getLongVersionCode(){return version;}public ApplicationInfo applicationInfo=new ApplicationInfo();public SigningInfo signingInfo=new SigningInfo();public String[] splitNames;}',
        'android/content/pm/SigningInfo.java':'package android.content.pm; public class SigningInfo {public Signature[] getApkContentsSigners(){return new Signature[]{new Signature()};}}',
        'android/content/pm/Signature.java':'package android.content.pm; public class Signature {public byte[] toByteArray(){return new byte[]{1,2,3};}}',
        'org/json/JSONObject.java':'package org.json; import java.util.*;public class JSONObject {public final Map<String,Object> fields=new HashMap<>();public JSONObject put(String name,Object value){fields.put(name,value);return this;}}',
        'com/asterion/control/InstalledProbe.java': '''package com.asterion.control;
import java.nio.file.*; import java.security.*; import java.util.*; import android.content.*; import android.content.pm.*;
public class InstalledProbe {
 static class P extends PackageManager {
  String path,mode="normal"; int queries=0;
  public PackageInfo getPackageInfo(String pkg,int f){
   if(!pkg.equals("com.asterion.control")||f!=GET_SIGNING_CERTIFICATES)throw new AssertionError(); queries++;
   PackageInfo r=new PackageInfo();r.packageName=pkg;r.versionName="0.9.48"; r.version=948;r.lastUpdateTime=30000;
   r.applicationInfo.sourceDir=path;
   if(mode.equals("race") && queries>1)r.version++;
   if(mode.equals("split"))r.splitNames=new String[]{"extra"};
   if(mode.equals("missing"))r.signingInfo=null;return r;
  }
 }
 public static void main(String[] args)throws Exception {
  P manager=new P(); Path file=Path.of(args[0]);manager.path=file.toString();
  Context app=new Context(){public String getPackageName(){return "com.asterion.control";}public PackageManager getPackageManager(){return manager;}};
  byte[] bytes=new byte[300017];new Random(5).nextBytes(bytes);Files.write(file,bytes);
  for(String mode:new String[]{"race","split","missing"}){manager.mode=mode;manager.queries=0;
    try{ControlInstalledIdentity.read(app);throw new AssertionError(mode);}catch(java.io.IOException expected){} }
  manager.mode="normal";manager.queries=0;
  Map<String,Object> got=ControlInstalledIdentity.read(app).fields;
  if(!got.keySet().equals(Set.of("schema","packageName","apkBytes","apkSha256","signerSha256","versionCode","versionName","lastUpdateTimeMs")))throw new AssertionError(got);
  MessageDigest hash=MessageDigest.getInstance("SHA-256");
  if(!HexFormat.of().formatHex(hash.digest(bytes)).equals(got.get("apkSha256")) || !HexFormat.of().formatHex(hash.digest(new byte[]{1,2,3})).equals(got.get("signerSha256")) || (long)got.get("apkBytes")!=bytes.length || manager.queries!=2 || (long)got.get("versionCode")!=948L) throw new AssertionError(got);
  if(!RemoteCapabilityPolicy.DIAGNOSTICS.equals(RemoteCapabilityPolicy.http("GET","/diagnostics/installed-package"))||!RemoteCapabilityPolicy.DIAGNOSTICS.equals(RemoteCapabilityPolicy.rpc("control_phone_installed_identity"))||!RemoteCapabilityPolicy.UNKNOWN.equals(RemoteCapabilityPolicy.http("POST","/diagnostics/installed-package")))throw new AssertionError();
 }
}''',
    }
    for name, body in stubs.items():
        source = tmp_path / name; source.parent.mkdir(parents=True,exist_ok=True); source.write_text(body)
    subprocess.run([javac,'--release','17','-d',str(tmp_path),*(str(tmp_path/k) for k in stubs),
                    str(JAVA/'ControlInstalledIdentity.java'),str(JAVA/'RemoteCapabilityPolicy.java')],check=True)
    subprocess.run([java,'-ea','-cp',str(tmp_path),'com.asterion.control.InstalledProbe',str(tmp_path/'inert-bytes.bin')],check=True)
