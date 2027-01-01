"""Use the production generated-file manifest and byte decoder, with inert JSON and UI boundaries."""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def test_generated_manifest_exact_bytes_and_complete_unicode_pages(tmp_path):
    java, javac = shutil.which("java"), shutil.which("javac")
    if not java or not javac:
        pytest.skip("JDK required")
    json = tmp_path / "org/json"; json.mkdir(parents=True)
    (json / "JSONObject.java").write_text(r'''
package org.json;
public class JSONObject extends java.util.LinkedHashMap<String,Object>{
    public JSONObject put(String name,Object value){super.put(name,value);return this;}
    public String getString(String key){return (String)get(key);}
    public String optString(String key,String fallback){return get(key) instanceof String s?s:fallback;}
    public Object opt(String key){return get(key);}
    public JSONArray optJSONArray(String key){return get(key) instanceof JSONArray j?j:null;}
    public JSONArray getJSONArray(String key){return (JSONArray)get(key);}
}
''')
    (json / "JSONArray.java").write_text(r'''
package org.json;
public class JSONArray extends java.util.ArrayList<Object>{
    public JSONArray put(Object value){add(value);return this;}
    public int length(){return size();}
    public JSONObject getJSONObject(int i){return (JSONObject)get(i);}
}
''')
    host = tmp_path / "GeneratedFilesHost.java"
    host.write_text(r'''
package com.asterion.control;
import org.json.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
class GeneratedFilesHost{
    static String hash(byte[] bytes)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));}
    static JSONObject source(String path,String source)throws Exception{
        return new JSONObject().put("path",path).put("source",source).put("sha256",hash(source.getBytes(StandardCharsets.UTF_8)));
    }
    static void denied(Throwing action)throws Exception{
        try{action.run();throw new AssertionError("Invalid generated source admitted");}catch(SecurityException expected){}
    }
    interface Throwing{void run()throws Exception;}
    static void check(boolean yes){if(!yes)throw new AssertionError();}
    public static void main(String[] args)throws Exception{
        String content="ab😀c𐐷de";
        JSONObject first=source("src/main.rs",content);
        byte[] binary=new byte[]{0,1,(byte)255};
        JSONObject second=new JSONObject().put("path","report.docx").put("bytes",new JSONArray().put(0).put(1).put(255)).put("sha256",hash(binary));
        var entries=GeneratedWorkFiles.manifest(new JSONArray().put(first).put(second));
        check(entries.size()==2&&entries.get(0).filename().equals("main.rs"));
        check(entries.get(1).mime().endsWith("wordprocessingml.document"));
        check(Arrays.equals(GeneratedWorkFiles.checkedBytes(entries.get(0)),content.getBytes(StandardCharsets.UTF_8)));
        check(Arrays.equals(GeneratedWorkFiles.checkedBytes(entries.get(1)),binary));
        check(GeneratedWorkFiles.previewText(entries.get(1),binary)==null);
        check(GeneratedWorkFiles.previewText(entries.get(0),GeneratedWorkFiles.checkedBytes(entries.get(0))).equals(content));
        StringBuilder reconstructed=new StringBuilder();int start=0;
        while(start<content.length()){
            int end=GeneratedWorkFiles.pageEnd(content,start,3);
            check(end>start&&!(end<content.length()&&Character.isSurrogatePair(content.charAt(end-1),content.charAt(end))));
            reconstructed.append(content.substring(start,end));start=end;
        }
        check(reconstructed.toString().equals(content));
        denied(()->GeneratedWorkFiles.manifest(new JSONArray().put(first).put(source("src/main.rs","different"))));
        denied(()->GeneratedWorkFiles.manifest(new JSONArray().put(source("../escape","bad"))));
        denied(()->GeneratedWorkFiles.manifest(new JSONArray().put(source("src\\evil","bad"))));
        denied(()->GeneratedWorkFiles.manifest(new JSONArray().put(source("x","bad").put("sha256","invalid"))));
        denied(()->GeneratedWorkFiles.checkedBytes(GeneratedWorkFiles.manifest(new JSONArray().put(source("x","bad").put("sha256","a".repeat(64)))).get(0)));
        denied(()->GeneratedWorkFiles.checkedBytes(GeneratedWorkFiles.manifest(new JSONArray().put(second.put("bytes",new JSONArray().put(0).put(1).put("255")))).get(0)));
        var html=GeneratedWorkFiles.manifest(new JSONArray().put(source("preview.html","<h1>Local</h1>"))).get(0);
        check(html.mime().equals("text/html"));
        System.out.println("Generated file identities, exact text/binary bytes, malformed inputs and complete Unicode pagination passed");
    }
}
''')
    subprocess.run([javac, "-d", str(tmp_path), str(json/"JSONObject.java"), str(json/"JSONArray.java"),
                    str(ROOT/"GeneratedWorkFiles.java"), str(host)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.GeneratedFilesHost"], check=True)


def test_preview_is_exact_retained_work_and_never_activates_html():
    code=(ROOT/"ControlCognitionActivity.java").read_text()
    assert 'row.primary("Browse generated files",()->browseGeneratedSystem(generated,sheet))' in code
    preview=code[code.index("    private void browseGeneratedSystem("):code.index("    private static JSONArray sourceDraftChanges(")]
    assert "owner.current(state)" in preview and "GeneratedWorkFiles.checkedBytes(file)" in preview
    assert "new PendingExport(original,owner)" in preview
    assert "GeneratedWorkFiles.manifest(generatedSystemFiles(result))" in preview
    assert "settings.setJavaScriptEnabled(false)" in preview and "settings.setBlockNetworkLoads(true)" in preview
    assert "settings.setAllowFileAccess(false)" in preview and "settings.setAllowContentAccess(false)" in preview
