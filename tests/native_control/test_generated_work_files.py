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
    public JSONObject(){}
    public JSONObject(String value){throw new UnsupportedOperationException("parse not used in host");}
    public JSONObject put(String name,Object value){super.put(name,value);return this;}
    public String getString(String key){return (String)get(key);}
    public String optString(String key,String fallback){return get(key) instanceof String s?s:fallback;}
    public String optString(String key){return optString(key,"");}
    public Object opt(String key){return get(key);}
    public JSONObject optJSONObject(String key){return get(key) instanceof JSONObject j?j:null;}
    public JSONObject getJSONObject(String key){return (JSONObject)get(key);}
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
    # Reuse the production path/credential/cache exclusions and optional
    # Python import identity, without mocking the eligibility logic.
    intake=(ROOT/"RepositoryFolderIntake.java").read_text()
    intake_host=tmp_path/"RepositoryFolderIntake.java"
    intake_host.write_text("package com.asterion.control;\nimport java.io.*;import java.nio.charset.StandardCharsets;import java.util.*;\n"+
        "class FolderBundle {static class Node {String name;boolean directory;Node(String id,String name,boolean directory,long size,long modified){this.name=name;this.directory=directory;}}}\n"+
        "class RepositoryFolderIntake {\n"+intake[intake.index("    private static String segment("):intake.index("    static Inventory inventory(")]+
        intake[intake.index("    static String module("):])
    scope_host=tmp_path/"ScopeHost.java"
    scope_host.write_text(r'''package com.asterion.control;
class NexusLibraryProtocol{
  static boolean sha(String p){return p!=null&&p.matches("[0-9a-f]{64}");}
  static String hash(byte[] bytes)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(bytes));}
}
class ControlCognitiveTasks{
  static String requestSha256(org.json.JSONObject object)throws Exception{return NexusLibraryProtocol.hash(object.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));}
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
        String resultPin="1".repeat(64);
        var files=new JSONArray().put(source("src/main.rs","fn main(){}")).put(source("src/newlang.zig","hello")).put(source("src/empty.py",""))
            .put(source(".git/config","private metadata")).put(source("src/.env","password=secret")).put(source("node_modules/x.js","cache"))
            .put(new JSONObject().put("path","assets/image.png").put("bytes",new JSONArray().put(0).put(1).put(255)).put("sha256",hash(binary)));
        var inventory=GeneratedRepositorySnapshot.inspect(files,"work-id",resultPin);
        check(inventory.included()==3&&inventory.rows().size()==7&&inventory.repository().equals("Control-generated-work:work-id")&&
            inventory.revision().equals("generated-result-sha256:"+resultPin));
        check(inventory.rows().get(3).omitted().contains("metadata")&&inventory.rows().get(4).omitted().contains("credential")&&
            inventory.rows().get(5).omitted().contains("cache")&&!inventory.rows().get(6).included());
        var candidateEntries=GeneratedWorkFiles.manifest(files);
        check(GeneratedRepositorySnapshot.read(candidateEntries.get(0),inventory.rows().get(0)).equals("fn main(){}"));
        check(GeneratedRepositorySnapshot.read(candidateEntries.get(2),inventory.rows().get(2)).isEmpty());
        denied(()->GeneratedRepositorySnapshot.read(candidateEntries.get(1),inventory.rows().get(0)));
        denied(()->GeneratedRepositorySnapshot.read(candidateEntries.get(4),inventory.rows().get(4)));
        check(GeneratedRepositorySnapshot.modules(inventory,"src").get(2).equals("empty"));
        var changed=new JSONArray().put(source("src/main.rs","fn main(){println!(\"different\");}"));
        check(!GeneratedRepositorySnapshot.inspect(changed,"work-id",resultPin).equals(inventory));
        denied(()->GeneratedRepositorySnapshot.inspect(new JSONArray().put(source("src/file.rs","bad").put("sha256","0".repeat(64))),"work-id",resultPin));
        denied(()->GeneratedRepositorySnapshot.inspect(new JSONArray().put(source("src/file.rs","\uD800")),"work-id",resultPin));
        var conflict=GeneratedRepositorySnapshot.inspect(new JSONArray().put(source("src/pkg.py","")).put(source("src/pkg/__init__.py","")),"work-id",resultPin);
        denied(()->GeneratedRepositorySnapshot.modules(conflict,"src"));
        // Independent expected pin from the pinned native domain/canonical convention.
        String objective="Construct an original project",root="utterance:"+"a".repeat(64);
        var manifestA=new JSONArray().put(source("src/main.rs","fn main(){}")).put(source("README.md","Example"));
        var manifestB=new JSONArray().put(source("src/main.rs","fn main(){println!(\"other\");}"));
        String aPin=ControlGeneratedSourcePortfolio.artifactDigest(manifestA),bPin=ControlGeneratedSourcePortfolio.artifactDigest(manifestB);
        check(aPin.equals("7d6d51a12177a2a462af03bdc8d443d360a7a81f83c368443253e83d453ef801")&&!aPin.equals(bPin));
        JSONObject structured=new JSONObject().put("schema","asterion.control.isolated-original-project-source-preview/1").put("actualNativeProjectPreviewOnly",true)
            .put("publicationAuthorized",false).put("externalEffectsAuthorized",false).put("productionActivationAuthorized",false)
            .put("actualIndependentWholeObjectiveFulfillmentEstablished",false).put("complete",true).put("originalObjective",objective)
            .put("originalObjectiveSha256",hash(objective.getBytes(StandardCharsets.UTF_8))).put("sourceRoot",root).put("actualSourceArtifactDigest",aPin)
            .put("generatedFiles",manifestA).put("actualNativeOriginalRouteCandidate",new JSONObject().put("generatedFiles",manifestA));
        JSONObject learned=new JSONObject();learned.putAll(structured);learned.remove("actualNativeOriginalRouteCandidate");
        learned.put("actualOriginalSourceOriginatedByNativeGeneration",true).put("actualNativeModelCheckpointSha256","4".repeat(64))
            .put("actualNativeLearnedProposalSourceSha256","5".repeat(64)).put("complete",false).put("generatedFiles",manifestB).put("actualSourceArtifactDigest",bPin);
        check(ControlGeneratedSourcePortfolio.preview(structured,objective,root,"structured").files().length()==2);
        // No structured-route metadata is required for actual learned source.
        check(ControlGeneratedSourcePortfolio.preview(learned,objective,root,"learned").files().length()==1);
        JSONObject outcome=new JSONObject().put("answers",new JSONObject().put("publicationAuthorized",false).put("externalEffectsAuthorized",false)
            .put("candidate",structured).put("actualOtherOriginalProjectSourceCandidates",new JSONArray().put(learned)))
            .put("meaning",new JSONObject().put("utteranceSource",root)).put("grounding",new JSONObject().put("utteranceSource",root).put("worldEffectsExecuted",false));
        var ordinary=ControlGeneratedSourcePortfolio.interaction(outcome,objective,root);
        check(ordinary.size()==2&&ordinary.get(0).pin().equals(aPin)&&ordinary.get(1).pin().equals(bPin));
        JSONObject whole=new JSONObject().put("schema","asterion.control.whole-project-original-goal/1").put("publicationAuthorized",false)
            .put("externalEffectsAuthorized",false).put("productionActivationAuthorized",false)
            .put("nativeEngineeringRouteResults",new JSONArray().put(new JSONObject().put("route","first").put("result",structured)).put(new JSONObject().put("route","second").put("result",learned)));
        var work=ControlGeneratedSourcePortfolio.work(whole);
        check(work.size()==2&&work.get(0).files().length()==2&&work.get(1).files().length()==1&&!work.get(0).pin().equals(work.get(1).pin()));
        // A nonportable original path remains unchanged but cannot erase a
        // different correctly identified source alternative.
        JSONObject unavailable=new JSONObject();unavailable.putAll(learned);
        unavailable.put("generatedFiles",new JSONArray().put(source("src/élément.py","def calculate(): return 42")));
        outcome.getJSONObject("answers").put("actualOtherOriginalProjectSourceCandidates",new JSONArray().put(unavailable).put(learned));
        var ordinaryAssessment=ControlGeneratedSourcePortfolio.assessInteraction(outcome,objective,root);
        check(ordinaryAssessment.choices().size()==2&&ordinaryAssessment.unavailable()==1&&!ordinaryAssessment.notice().isBlank());
        check(unavailable.getJSONArray("generatedFiles").getJSONObject(0).getString("path").equals("src/élément.py"));
        whole.getJSONArray("nativeEngineeringRouteResults").put(new JSONObject().put("route","third").put("result",unavailable));
        var workAssessment=ControlGeneratedSourcePortfolio.assessWork(whole);
        check(workAssessment.choices().size()==2&&workAssessment.unavailable()==1);
        unavailable.put("externalEffectsAuthorized",true);
        denied(()->ControlGeneratedSourcePortfolio.assessWork(whole));
        denied(()->ControlGeneratedSourcePortfolio.assessInteraction(outcome,objective,root));
        unavailable.put("externalEffectsAuthorized",false);

        check(!GeneratedRepositorySnapshot.inspect(manifestA,"work-id",resultPin,work.get(0).pin()).revision().equals(
            GeneratedRepositorySnapshot.inspect(manifestB,"work-id",resultPin,work.get(1).pin()).revision()));
        denied(()->ControlGeneratedSourcePortfolio.preview(learned.put("actualSourceArtifactDigest",aPin),objective,root,"learned"));
        System.out.println("Generated exact file identities, original exclusions, independent native artifact pin and distinct multi-candidate delivery passed");
    }
}
''')
    subprocess.run([javac, "-d", str(tmp_path), str(json/"JSONObject.java"), str(json/"JSONArray.java"),
                    str(ROOT/"GeneratedWorkFiles.java"), str(ROOT/"GeneratedRepositorySnapshot.java"), str(ROOT/"ControlGeneratedSourcePortfolio.java"), str(intake_host), str(scope_host), str(host)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.GeneratedFilesHost"], check=True)


def test_preview_is_exact_retained_work_and_never_activates_html():
    code=(ROOT/"ControlCognitionActivity.java").read_text()
    assert 'row.primary("Browse generated files",()->browseGeneratedSystem(generated,sheet))' in code
    preview=code[code.index("    private void browseGeneratedSystem("):code.index("    private static JSONArray sourceDraftChanges(")]
    assert "owner.current(state)" in preview and "GeneratedWorkFiles.checkedBytes(file)" in preview
    assert "new PendingExport(original,owner)" in preview
    assert "GeneratedWorkFiles.manifest(selectedGeneratedFiles(result,candidatePin))" in preview
    assert "settings.setJavaScriptEnabled(false)" in preview and "settings.setBlockNetworkLoads(true)" in preview
    assert "settings.setAllowFileAccess(false)" in preview and "settings.setAllowContentAccess(false)" in preview

def test_generated_repository_continuation_reuses_exact_native_project_index():
    code=(ROOT/"ControlCognitionActivity.java").read_text()
    runtime=(ROOT/"ControlCognitionRuntime.java").read_text()
    assert 'addAction(row,"Continue from generated project source…",()->reviewGeneratedRepository(generated,sheet))' in code
    route=code[code.index("    private record GeneratedRepositoryOwner("):code.index("    private void browseGeneratedSystem(")]
    assert "reviewGeneratedWorkSnapshot" in route and "inventory.equals(current)" in route
    assert "currentRuntime.retainRepositoryFile(origin.project(),inventory.repository(),inventory.revision(),row.path(),original,row.sha256())" in route
    assert "currentRuntime.submitRetainedRepository(origin.project(),inventory.repository(),inventory.revision(),java.util.List.copyOf(sources))" in route
    assert "sources.size()!=inventory.included()" in route and "origin.current(currentRuntime)" in route
    assert "No source executes" in route and "original project" in route
    guard=runtime[runtime.index("    JSONObject reviewGeneratedWorkSnapshot("):runtime.index("    JSONObject retainRepositoryFile(")]
    assert "tasks.reviewedResultCurrent(taskId,digest,project,conversation)" in guard
    assert "digest.equals(ControlCognitiveTasks.requestSha256(result))" in guard
    assert "project.equals(request.optString" in guard and "conversation.equals(request.optString" in guard

def test_exact_native_source_alternatives_are_not_silently_discarded():
    code=(ROOT/"ControlCognitionActivity.java").read_text()
    chat=(ROOT/"AssistantActivity.java").read_text()
    projection=(ROOT/"ControlCognitivePresentation.java").read_text()
    assert "Review generated source alternatives" in code and "chooseGeneratedPortfolio" in code
    assert "selectedGeneratedFiles(reopened,origin.candidatePin())" in code
    assert "reviewedGeneratedSourceAlternatives" in projection and "savedPreviews(candidates)" in projection
    assert "chooseChatGeneratedSource" in chat and "currentChatGeneratedChoice" in chat
    assert "Retain exactly this source candidate?" in chat and "runtime.submitRetainedRepository(project,inventory.repository(),inventory.revision()" in chat
