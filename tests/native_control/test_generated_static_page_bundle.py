"""Actual exact static generated page/resource routing, without Android rendering claims."""
from pathlib import Path
import shutil
import subprocess
import pytest


def test_exact_manifest_local_static_page(tmp_path):
    root=Path(__file__).resolve().parents[2]
    src=root/'android/app/src/main/java/com/asterion/control'
    activity=(src/'ControlCognitionActivity.java').read_text()
    assert 'openGeneratedFile(files.get(i),files,owner,sheet)' in activity
    assert 'sheet.withExactPreview(owner.exactResultDigest())' in activity
    assert 'preview.loadUrl(bundle.pageUrl())' in activity and 'GeneratedStaticPageBundle.STATIC_CSP' in activity
    preview=activity[activity.index('    private void openVerifiedGeneratedPage('):activity.index('    private void exportGeneratedFile(')]
    assert all(x in preview for x in ('settings.setJavaScriptEnabled(false)','settings.setBlockNetworkLoads(true)','settings.setAllowFileAccess(false)','settings.setAllowContentAccess(false)','settings.setDomStorageEnabled(false)','settings.setAllowUniversalAccessFromFileURLs(false)','request.deny()','callback.onReceiveValue(null)','bundle.close()'))
    assert 'return true;' in preview and '403,"Blocked"' in preview and 'addJavascriptInterface' not in preview
    javac,java=shutil.which('javac'),shutil.which('java')
    if not javac or not java:pytest.skip('JDK unavailable')
    json=tmp_path/'org/json';json.mkdir(parents=True)
    (json/'JSONObject.java').write_text('''package org.json;
public class JSONObject extends java.util.LinkedHashMap<String,Object>{
 public JSONObject put(String k,Object v){super.put(k,v);return this;}public String getString(String k){return (String)get(k);}public Object opt(String k){return get(k);}
 public String optString(String k,String d){return get(k) instanceof String s?s:d;}public JSONArray optJSONArray(String k){return get(k) instanceof JSONArray j?j:null;}public JSONArray getJSONArray(String k){return (JSONArray)get(k);}
}
''')
    (json/'JSONArray.java').write_text('''package org.json;public class JSONArray extends java.util.ArrayList<Object>{public JSONArray put(Object v){add(v);return this;}public int length(){return size();}public JSONObject getJSONObject(int i){return (JSONObject)get(i);}}
''')
    host=tmp_path/'StaticBundleHost.java'
    host.write_text('''package com.asterion.control;
import java.util.*;import java.net.URI;import java.nio.charset.StandardCharsets;import org.json.*;
class StaticBundleHost{
 static String sha(byte[] b)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(b));}
 static JSONObject source(String path,String s)throws Exception{return new JSONObject().put("path",path).put("source",s).put("sha256",sha(s.getBytes(StandardCharsets.UTF_8)));}
 static JSONObject binary(String path,byte[] b)throws Exception{JSONArray data=new JSONArray();for(byte x:b)data.put(x&255);return new JSONObject().put("path",path).put("bytes",data).put("sha256",sha(b));}
 static void expect(boolean v){if(!v)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
   String html="<!doctype html><link rel=stylesheet href=../assets/interface.css><h1>Native layout</h1><script src=../app.js></script>";
   String css="h1{color:#2040a0;background:url('icon.png')}";byte[] image=new byte[]{(byte)137,80,78,71,13,10,26,10};
   JSONArray raw=new JSONArray().put(source("page/index.html",html)).put(source("assets/interface.css",css)).put(binary("assets/icon.png",image)).put(source("app.js","bad()"))
       .put(source("other.html","not the selected page")).put(source("secret.txt","not a resource")).put(binary("assets/inaccurate.png",new byte[]{0,1,2}));
   var files=GeneratedWorkFiles.manifest(raw);var bundle=GeneratedStaticPageBundle.prepare(files.get(0),files,100000,()->false);
   expect(bundle.verifiedCompanions()==2&&bundle.skipped()==1);String page=bundle.pageUrl(),base=URI.create(page).resolve("/").toString();
   String stylesheet=URI.create(page).resolve("../assets/interface.css").toString(),icon=URI.create(stylesheet).resolve("icon.png").toString();
   expect(bundle.request(stylesheet,"GET",false)==null&&!bundle.mainReturned());
   var main=bundle.request(page,"GET",true);expect(main!=null&&main.mime().equals("text/html")&&Arrays.equals(main.input().readAllBytes(),html.getBytes(StandardCharsets.UTF_8))&&bundle.mainReturned());
   var sheet=bundle.request(stylesheet,"GET",false);var pic=bundle.request(icon,"GET",false);expect(sheet!=null&&sheet.mime().equals("text/css")&&Arrays.equals(sheet.input().readAllBytes(),css.getBytes(StandardCharsets.UTF_8)));expect(pic!=null&&Arrays.equals(pic.input().readAllBytes(),image)&&bundle.returnedCompanions()==2);
   for(String invalid:List.of(base+"app.js",base+"other.html",base+"secret.txt",base+"assets/inaccurate.png",base+"%61ssets/interface.css",base+"page/../assets/interface.css",stylesheet+"?variant=1",stylesheet+"#fragment","https://external.example/assets/interface.css","file:///android_asset/config","content://provider/document/2",stylesheet.replace(".invalid/",".invalid:443/")))expect(bundle.request(invalid,"GET",false)==null);
   expect(bundle.request(stylesheet,"POST",false)==null&&bundle.request(stylesheet,"GET",true)==null&&bundle.request(page,"GET",true)==null&&bundle.request(page,"GET",false)==null);
   expect(GeneratedStaticPageBundle.STATIC_CSP.contains("script-src 'none'")&&GeneratedStaticPageBundle.STATIC_CSP.contains("form-action 'none'")&&GeneratedStaticPageBundle.STATIC_CSP.contains("base-uri 'none'"));
   bundle.close();expect(bundle.request(stylesheet,"GET",false)==null);expect(Arrays.equals(sheet.bytes(),new byte[css.getBytes(StandardCharsets.UTF_8).length]));
   var partial=GeneratedStaticPageBundle.prepare(files.get(0),files,3L*html.length(),()->false);expect(partial.skipped()>=1);partial.close();
   boolean refused=false;try{GeneratedStaticPageBundle.prepare(files.get(0),files,1,()->false);}catch(SecurityException expected){refused=true;}expect(refused);
   raw.getJSONObject(1).put("source","different bytes");refused=false;try{GeneratedStaticPageBundle.prepare(files.get(0),files,100000,()->false);}catch(SecurityException expected){refused=true;}expect(refused);
 }
}
''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(host),str(json/'JSONObject.java'),str(json/'JSONArray.java'),str(src/'GeneratedWorkFiles.java'),str(src/'GeneratedStaticPageBundle.java')],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.StaticBundleHost'],check=True)
