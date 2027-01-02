"""Read-only Software Studio source comparison of exact retained pre/postimages."""
from pathlib import Path
import shutil, subprocess
import pytest

def test_exact_original_source_comparison(tmp_path):
    java=shutil.which('java');javac=shutil.which('javac')
    if not java or not javac:pytest.skip('JDK required')
    root=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
    ui=(root/'ControlCognitionActivity.java').read_text();runtime=(root/'ControlCognitionRuntime.java').read_text()
    assert 'runtime.reviewOriginalSourceComparison(owner.id(),owner.exactResultDigest())' in ui
    assert 'runtime.originalSourceComparisonCurrent(owner.id(),owner.exactResultDigest()' in ui
    assert 'GeneratedWorkFiles.pageEnd(sources[i],start[0],32000)' in ui
    assert 'ControlReviewedSourceComparison.review(tasks,cognition,id,digest)' in runtime
    sources=[]
    def write(name,text):
        path=tmp_path/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text);sources.append(str(path))
    write('org/json/JSONObject.java','''package org.json; import java.util.*; public class JSONObject {
        final Map<String,Object> map=new HashMap<>(); public JSONObject put(String k,Object v){map.put(k,v);return this;}
        public Object opt(String k){return map.get(k);} public boolean has(String k){return map.containsKey(k);} public String optString(String k,String d){Object x=opt(k);return x instanceof String?(String)x:d;}
        public String getString(String k){return (String)map.get(k);} public JSONObject getJSONObject(String k){return (JSONObject)map.get(k);} public JSONObject optJSONObject(String k){return opt(k) instanceof JSONObject j?j:null;}
        public JSONArray getJSONArray(String k){return (JSONArray)map.get(k);}
    }''')
    write('org/json/JSONArray.java','''package org.json; import java.util.*; public class JSONArray { final List<Object> rows=new ArrayList<>();public JSONArray put(Object value){rows.add(value);return this;}public int length(){return rows.size();} public JSONObject getJSONObject(int i){return (JSONObject)rows.get(i);} }''')
    write('com/asterion/control/Fixture.java','''package com.asterion.control; import org.json.*; import java.nio.charset.StandardCharsets;import java.security.MessageDigest;import java.util.HexFormat;
      final class ControlCognitiveTasks {static String requestSha256(JSONObject result){return "pin";}JSONObject row;boolean current=true;int calls=0;boolean revokeAfterRead=false;JSONObject task(String id){return row;}boolean reviewedResultCurrent(String id,String pin,String project,String conversation){calls++;return current&&(!revokeAfterRead||calls==1)&&id.equals("task")&&pin.equals("pin")&&project.equals("Project")&&conversation.equals("conversation");}}
      final class ControlCognitiveStore{}
      final class ControlRepositoryAcquisition {static final String OBJECTIVE_REPAIR_OPERATION="repair";static JSONObject original,artifact;static int hydrated=0,documented=0,contract=0;
        static boolean retained(JSONObject request){return Boolean.TRUE.equals(request.opt("retainedRepository"));}
        static JSONObject hydrate(ControlCognitiveTasks t,ControlCognitiveStore s,JSONObject r){hydrated++;return original;}
        static void validateContractCurrent(ControlCognitiveTasks t,ControlCognitiveStore s,JSONObject r){contract++;}
        static JSONObject reviewedDocumentedCandidateArtifact(ControlCognitiveTasks t,ControlCognitiveStore s,String id,String pin){documented++;return artifact;}}
      final class ControlExactCompilerSource {static int reviewed=0;static boolean staticCandidateAvailable(JSONObject r){return Boolean.TRUE.equals(r.opt("static"));}static JSONObject verifyStaticCandidate(JSONObject original,JSONObject r,String objective){reviewed++;return r;}}
      public class Fixture {
        static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
        interface Action{void run()throws Exception;}
        static void denied(Action action)throws Exception{try{action.run();throw new AssertionError("Invalid source admitted");}catch(SecurityException expected){}}
        static String hash(String source)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(source.getBytes(StandardCharsets.UTF_8)));}
        static JSONObject file(String name,String source)throws Exception{return new JSONObject().put("path",name).put("source",source).put("sha256",hash(source));}
        static JSONObject edit(String name,String old,String replacement)throws Exception{return new JSONObject().put("path",name).put("beforeSha256",hash(old)).put("afterSha256",hash(replacement)).put("replacementSource",replacement);}
        public static void main(String[] args)throws Exception{
          String old="first\\r\\n😀alpha\\nkept\\nlast\\n",replacement="first\\r\\n😁beta\\nkept\\nnew\\n";
          JSONObject original=new JSONObject().put("repositoryId","repo").put("revision","r1").put("files",new JSONArray().put(file("src/é.java",old)).put(file("other.txt","stable")));
          JSONObject changed=edit("src/é.java",old,replacement);JSONArray edits=new JSONArray().put(changed);JSONArray comparison=ControlReviewedSourceComparison.comparedFiles(original,edits);
          JSONObject display=comparison.getJSONObject(0);require(display.getString("originalSource").equals(old)&&display.getString("candidateSource").equals(replacement),"Original source not faithfully displayed");
          var span=ControlReviewedSourceComparison.span(old,replacement);require(span.start()==7&&old.substring(0,span.start()).equals(replacement.substring(0,span.start())),"Prefix split Unicode codepoint");
          require(old.substring(span.originalEnd()).equals(replacement.substring(span.candidateEnd())),"Suffix not exact");
          require((old.substring(0,span.start())+replacement.substring(span.start(),span.candidateEnd())+old.substring(span.originalEnd())).equals(replacement),"Changed span cannot reconstruct proposed source");
          var insert=ControlReviewedSourceComparison.span("ab","a😀b");require(insert.start()==1&&insert.originalEnd()==1&&insert.candidateEnd()==3,"Insertion span incorrect");
          var deletion=ControlReviewedSourceComparison.span("a😀b","ab");require(deletion.start()==1&&deletion.originalEnd()==3&&deletion.candidateEnd()==1,"Deletion span incorrect");
          denied(()->ControlReviewedSourceComparison.comparedFiles(original,new JSONArray().put(changed).put(changed)));
          denied(()->ControlReviewedSourceComparison.comparedFiles(original,new JSONArray().put(edit("../escape",old,replacement))));
          changed.put("beforeSha256","bad");denied(()->ControlReviewedSourceComparison.comparedFiles(original,edits));changed.put("beforeSha256",hash(old));
          changed.put("afterSha256","bad");denied(()->ControlReviewedSourceComparison.comparedFiles(original,edits));changed.put("afterSha256",hash(replacement));
          changed.put("beforeSource","wrong");denied(()->ControlReviewedSourceComparison.comparedFiles(original,edits));changed.put("beforeSource",old);
          original.getJSONArray("files").getJSONObject(1).put("sha256","bad");denied(()->ControlReviewedSourceComparison.comparedFiles(original,edits));original.getJSONArray("files").getJSONObject(1).put("sha256",hash("stable"));
          var tasks=new ControlCognitiveTasks();var store=new ControlCognitiveStore();ControlRepositoryAcquisition.original=original;ControlRepositoryAcquisition.artifact=new JSONObject().put("sourceEdits",edits);
          JSONObject request=new JSONObject().put("project","Project").put("conversation_id","conversation").put("operation","repair").put("ownerRepositoryPermission",true).put("retainedRepository",true).put("probeObjective","fix actual issue");
          JSONObject result=new JSONObject().put("static",true).put("sourceProposal",new JSONObject().put("sourceEdits",edits));tasks.row=new JSONObject().put("request",request).put("result",result);
          require(ControlReviewedSourceComparison.review(tasks,store,"task","pin").getJSONArray("files").length()==1&&ControlExactCompilerSource.reviewed==1&&ControlRepositoryAcquisition.contract==1,"Static candidate validator not consumed");
          result.put("static",false).put("editableCandidateArtifact",ControlRepositoryAcquisition.artifact);
          require(ControlReviewedSourceComparison.review(tasks,store,"task","pin").getJSONArray("files").length()==1&&ControlRepositoryAcquisition.documented==1,"Documented candidate validator not consumed");
          tasks.current=false;denied(()->ControlReviewedSourceComparison.review(tasks,store,"task","pin"));tasks.current=true;tasks.revokeAfterRead=true;tasks.calls=0;denied(()->ControlReviewedSourceComparison.review(tasks,store,"task","pin"));
          request.put("ownerRepositoryPermission",false);tasks.revokeAfterRead=false;denied(()->ControlReviewedSourceComparison.review(tasks,store,"task","pin"));
          System.out.println("exact original source comparison passed");
        }
      }''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(root/'ControlReviewedSourceComparison.java'),*sources],check=True,timeout=60)
    observed=subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.Fixture'],check=True,capture_output=True,text=True,timeout=60)
    assert 'exact original source comparison passed' in observed.stdout
