"""Exact source-only candidate -> existing reviewed compiler plan admission.
The native interpreter's inability to replay a candidate is not an execution
grant and must not suppress a verified isolated static source transaction."""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT=Path(__file__).resolve().parents[2]
JAVA=ROOT/"android/app/src/main/java/com/asterion/control"

def test_static_candidate_reopens_every_original_source_and_allows_only_plan_review(tmp_path):
    java,javac=shutil.which("java"),shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    json=tmp_path/"org/json";json.mkdir(parents=True)
    (json/"JSONObject.java").write_text(r'''
package org.json;
public class JSONObject extends java.util.LinkedHashMap<String,Object>{
    public static final Object NULL=new Object();
    public JSONObject put(String name,Object value){super.put(name,value);return this;}
    public String getString(String key){return (String)get(key);}
    public String optString(String key){return get(key) instanceof String s?s:"";}
    public boolean optBoolean(String key,boolean fallback){return get(key) instanceof Boolean b?b:fallback;}
    public Object opt(String key){return get(key);}
    public boolean has(String key){return containsKey(key);}
    public JSONArray optJSONArray(String key){return get(key) instanceof JSONArray j?j:null;}
    public JSONArray getJSONArray(String key){return (JSONArray)get(key);}
    public JSONObject optJSONObject(String key){return get(key) instanceof JSONObject j?j:null;}
    public JSONObject getJSONObject(String key){return (JSONObject)get(key);}
}
''')
    (json/"JSONArray.java").write_text(r'''
package org.json;
public class JSONArray extends java.util.ArrayList<Object>{
    public JSONArray put(Object value){add(value);return this;}
    public int length(){return size();}
    public JSONObject getJSONObject(int i){return (JSONObject)get(i);}
}
''')
    app=tmp_path/"CompilerHost.java"
    app.write_text(r'''
package com.asterion.control;
import org.json.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
class NexusLibraryProtocol{
    static String hash(byte[] bytes)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(bytes));}
}
class CompilerHost{
    static String hash(String source)throws Exception{return NexusLibraryProtocol.hash(source.getBytes(StandardCharsets.UTF_8));}
    static void require(boolean value){if(!value)throw new AssertionError();}
    interface Check{void run()throws Exception;}
    static void reject(Check check)throws Exception{try{check.run();throw new AssertionError("Invalid source transaction admitted");}catch(SecurityException expected){}}
    static JSONObject file(String path,String module,String source)throws Exception{return new JSONObject().put("path",path).put("module",module).put("source",source).put("sha256",hash(source));}
    static JSONObject snapshot(String revision,JSONObject... rows){JSONArray files=new JSONArray();for(JSONObject row:rows)files.put(row);return new JSONObject().put("repositoryId","owner/real-original").put("revision",revision).put("files",files);}
    static JSONObject result(JSONObject revised,String objective,JSONObject edit){
        return new JSONObject().put("schema","asterion.control.source-autodiscovered-repair/1")
            .put("actualOriginalCompilerDiagnosticAlternativeAvailable",true).put("actualOriginalStaticSourceIndexEstablished",true)
            .put("actualNativeImporterRequiredForOriginalSourceInvestigation",false)
            .put("actualStaticCandidateRequiresReviewedCompilerAndFreshIndependentBehavior",true).put("actualOriginalSourcePreimagesVerified",true)
            .put("complete",true).put("objectiveComplete",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false).put("productionActivationAuthorized",false)
            .put("originalObjective",objective).put("candidateSnapshot",revised)
            .put("sourceProposal",new JSONObject().put("sourceEdits",new JSONArray().put(edit)).put("actualOriginalAndRevisedSourceInventoryRevalidated",true)
                .put("written",false).put("actualIndependentOriginalBehaviorEstablished",false).put("actualHostCompilationEstablished",false));
    }
    public static void main(String[] args)throws Exception{
        String objective="Repair the original project after a failed state update.";
        var base=snapshot("v1",file("a.py","a","def f(x): return x"),file("b.py","b","def unrelated(): return 42"),file("README.md","","Original objective"));
        var newSource=file("a.py","a","def f(x): return x+1");
        var revised=snapshot("isolated",newSource,file("b.py","b","def unrelated(): return 42"),file("README.md","","Original objective"));
        JSONObject edit=new JSONObject().put("path","a.py").put("beforeSha256",hash("def f(x): return x")).put("afterSha256",hash("def f(x): return x+1")).put("replacementSource","def f(x): return x+1");
        var report=result(revised,objective,edit);
        require(ControlExactCompilerSource.staticCandidateAvailable(report)&&ControlExactCompilerSource.originalDiagnosticAvailable(report));
        require(ControlExactCompilerSource.verifyStaticCandidate(base,report,objective)==revised);
        require(ControlExactCompilerSource.sourceManifest(base).getString("b.py").equals(hash("def unrelated(): return 42")));
        reject(()->ControlExactCompilerSource.verifyStaticCandidate(base,report,"different objective"));
        reject(()->ControlExactCompilerSource.verifyStaticCandidate(base,result(snapshot("isolated",newSource,file("b.py","b","tampered"),file("README.md","","Original objective")),objective,edit),objective));
        reject(()->ControlExactCompilerSource.verifyStaticCandidate(base,result(snapshot("isolated",newSource,file("b.py","other","def unrelated(): return 42"),file("README.md","","Original objective")),objective,edit),objective));
        reject(()->ControlExactCompilerSource.verifyStaticCandidate(base,result(snapshot("isolated",newSource,file("b.py","b","def unrelated(): return 42")),objective,edit),objective));
        reject(()->ControlExactCompilerSource.verifyStaticCandidate(base,result(revised,objective,edit.put("beforeSha256","f".repeat(64))),objective));
        edit.put("beforeSha256",hash("def f(x): return x"));
        reject(()->ControlExactCompilerSource.verifyStaticCandidate(base,report.put("productionActivationAuthorized",true),objective));
        require(!ControlExactCompilerSource.hasSource(new JSONObject()));
        JSONArray one=new JSONArray().put(new JSONObject().put("path","a.py"));
        for(String field:new String[]{"generatedFiles","candidateSourceFiles"})require(ControlExactCompilerSource.hasSource(new JSONObject().put(field,one)));
        require(ControlExactCompilerSource.hasSource(new JSONObject().put("candidateSnapshot",new JSONObject().put("files",one))));
        for(String field:new String[]{"isolatedSourceTransaction","actualSourceTransaction","sourceProposal"})
            require(ControlExactCompilerSource.hasSource(new JSONObject().put(field,new JSONObject().put("sourceEdits",one))));
        require(!ControlExactCompilerSource.hasSource(new JSONObject().put("candidateSourceFiles",new JSONArray())));
        System.out.println("Exact static source preimages, unchanged inventory/objective/authority and native materializer representation eligibility passed");
    }
}
''')
    subprocess.run([javac,"-d",str(tmp_path),str(JAVA/"ControlExactCompilerSource.java"),str(app),*map(str,json.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.CompilerHost"],check=True)
    host=(JAVA/"ControlProjectCompilerContinuation.java").read_text()
    assert "ControlRepositoryAcquisition.validateCurrent(store,request);ControlRepositoryAcquisition.validateContractCurrent(tasks,store,request);" in host
    assert "ControlExactCompilerSource.verifyStaticCandidate(indexedSnapshot,result,request.getString(\"probeObjective\"))" in host
    assert "tasks.reviewedResultCurrent(id,pin,request.getString(\"project\")" in host
    assert "if(!ControlExactCompilerSource.hasSource(candidate))continue;" in host
    assert 'else if(r.indexedSnapshot!=null)q.put("originalSourceFiles",r.indexedSnapshot.getJSONArray("files"));' in host
    assert 'new DiagnosticSource(r.indexedSnapshot,null,binding)' in host
    native=(ROOT/"native/control-intelligence/src/cognition/engineering/compiler_repair_continuation.rs").read_text()
    assert ".filter(|r|candidate_source(r))" in native
    assert '["isolatedSourceTransaction","actualSourceTransaction","sourceProposal"].iter().find_map' in native
    assert 'filter(|v|source_rows(v))' in native
    # Worker remains separately approved and observation reads only.
    gate=(ROOT/"asterion_remote/whole_project_verification_gate.py").read_text()
    assert 'trusted_owner_approval!=' in gate and '"isolated_offline_compile_and_original_acceptance"' in gate
    assert '"newBuildAuthorized",false' in host or 'Boolean.FALSE.equals(body.opt("newBuildAuthorized"))' in host
