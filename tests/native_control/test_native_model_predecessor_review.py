"""Exact compact native model provenance review. Stored metrics, not new assessment or activation."""
from pathlib import Path
import shutil, subprocess
import pytest

def test_exact_native_model_provenance(tmp_path):
    java=shutil.which('java');javac=shutil.which('javac')
    if not java or not javac:pytest.skip('JDK required')
    root=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
    runtime=(root/'ControlCognitionRuntime.java').read_text();tasks=(root/'ControlCognitiveTasks.java').read_text();ui=(root/'ControlCognitionActivity.java').read_text();status=(root/'ModelStatusWorkspace.java').read_text()
    model=runtime[runtime.index('    JSONObject reviewSequenceModel('):runtime.index('    String submitSequenceEvolutionWork(')]
    assert 'verifyRoleSourceMetadata(cognition,request)' in model and 'dialogue_candidate_status' in model and 'register_dialogue_candidate' not in model and 'checkpointPacked' not in model
    review=tasks[tasks.index('    synchronized JSONObject reviewedSequenceModelReport('):tasks.index('    synchronized JSONArray reviewedSequencePredecessorChoices(')]
    assert 'reviewedSequencePredecessor(id,digest,project,false)' in review and 'ControlNativeModelReview.project' in review
    assert 'runtime.reviewSequenceModel(project,"",task,digest)' in ui and 'Queue reviewed successor study' in ui and 'reviewPin.equals(ControlCognitiveTasks.requestSha256(fresh))' in ui
    assert 'reviewOrdinaryDialogueModel(project,conversation)' in status
    sources=[]
    def write(name,text):
        path=tmp_path/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text);sources.append(str(path))
    write('org/json/JSONObject.java','''package org.json; import java.util.*;public class JSONObject {
        final Map<String,Object> map=new LinkedHashMap<>();public JSONObject put(String k,Object v){map.put(k,v);return this;}
        public Object opt(String k){return map.get(k);} public boolean has(String k){return map.containsKey(k);}public String optString(String k){return optString(k,"");} public String optString(String k,String d){return opt(k) instanceof String s?s:d;}
        public int optInt(String k){return opt(k) instanceof Number n?n.intValue():0;} public String getString(String k){return (String)map.get(k);}public int getInt(String k){return ((Number)opt(k)).intValue();}public double getDouble(String k){return ((Number)opt(k)).doubleValue();}public long getLong(String k){return ((Number)opt(k)).longValue();}
        public JSONArray getJSONArray(String k){return (JSONArray)map.get(k);}public JSONArray optJSONArray(String k){return opt(k) instanceof JSONArray j?j:null;}public JSONObject getJSONObject(String k){return (JSONObject)map.get(k);}public JSONObject optJSONObject(String k){return opt(k) instanceof JSONObject j?j:null;}public String toString(){return map.toString();}
    }''')
    write('org/json/JSONArray.java','''package org.json; import java.util.*;public class JSONArray { final List<Object> rows=new ArrayList<>();public JSONArray put(Object value){rows.add(value);return this;}public int length(){return rows.size();} public JSONObject getJSONObject(int i){return (JSONObject)rows.get(i);}public String toString(){return rows.toString();} }''')
    write('com/asterion/control/Fixture.java','''package com.asterion.control;import org.json.*;import java.nio.charset.StandardCharsets;import java.security.MessageDigest;import java.util.HexFormat;
      final class ControlCognitiveTasks {static String requestSha256(JSONObject j)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(j.toString().getBytes(StandardCharsets.UTF_8)));}}
      final class ControlSequenceWork {static boolean numericalEvidence(JSONObject row){return Boolean.TRUE.equals(row.opt("assessmentComplete"))&&Boolean.TRUE.equals(row.opt("exactSourceAndTextDisjoint"))&&Boolean.FALSE.equals(row.opt("weightsUpdated"))&&Boolean.FALSE.equals(row.opt("candidateActivated"));}}
      public class Fixture {
        static String pin="a".repeat(64),select="b".repeat(64),held="c".repeat(64),sha="d".repeat(64);
        static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
        interface Action{void run()throws Exception;}
        static void denied(Action action)throws Exception{try{action.run();throw new AssertionError("Invalid model evidence admitted");}catch(SecurityException expected){}}
        static JSONObject assessment(String source,double accuracy,long tokens){return new JSONObject().put("checkpointSha256",pin).put("assessmentComplete",true).put("exactSourceAndTextDisjoint",true).put("weightsUpdated",false).put("candidateActivated",false).put("evaluationSourceDigest",source).put("tokens",tokens).put("nextTokenAccuracy",accuracy).put("meanCrossEntropy",2.5).put("perLanguage",new JSONArray().put(new JSONObject().put("language","fr").put("tokens",tokens).put("contextualTargetTokens",3L).put("nextTokenAccuracy",accuracy).put("meanCrossEntropy",2.5).put("actualLanguageContextEvidenceQualified",true)));}
        static JSONObject source(String partition,String group){return new JSONObject().put("partition",partition).put("sourceGroup",group).put("sha256",sha).put("revision","r1").put("language","fr");}
        static JSONObject reference(String source,long targets){return new JSONObject().put("sameOriginalTargetTokensEstablished",true).put("referenceComparisonQualified",true).put("actualReference",new JSONObject().put("evaluationSourceDigest",source).put("candidateWeightsUsedForPrediction",false).put("actualReferenceScore",new JSONObject().put("tokens",targets).put("nextTokenAccuracy",0.2).put("meanCrossEntropy",3.0)));}
        public static void main(String[] args)throws Exception{
            JSONObject a=assessment(select,0.3,12L),b=assessment(held,0.25,8L);JSONObject model=new JSONObject().put("checkpointSha256",pin).put("candidateActivated",false).put("candidateRetainedInPrivateWorkCheckpoint",true).put("parameterCount",13160143L).put("trainedTokens",100000L).put("selectionAssessment",a).put("heldoutAssessment",b).put("selectionEmpiricalReferenceComparison",reference(select,12L)).put("heldoutEmpiricalReferenceComparison",reference(held,8L)).put("checkpointPacked","PRIVATE_NEVER_DISPLAY");
            JSONArray refs=new JSONArray().put(source("train","fit")).put(source("selection","select")).put(source("heldout","held"));
            JSONObject request=new JSONObject().put("sequenceScope",new JSONObject().put("references",refs));
            JSONObject desc=new JSONObject().put("checkpointSha256",pin).put("taskId","work-id").put("project","Project").put("resultDigest",ControlCognitiveTasks.requestSha256(model)).put("selectionAssessmentPin",ControlCognitiveTasks.requestSha256(a)).put("heldoutAssessmentPin",ControlCognitiveTasks.requestSha256(b)).put("configuration",new JSONObject().put("nativeArchitectureKind","owned-causal-transformer"));
            JSONObject report=ControlNativeModelReview.project(desc,request,model);String text=ControlNativeModelReview.describe(report);
            require(!text.contains("PRIVATE_NEVER_DISPLAY")&&!report.has("checkpointPacked"),"Packed source leaked");
            require(text.contains("30.00%")&&text.contains("25.00%")&&text.contains("20.00%")&&text.contains("3 contextual")&&text.contains("not proof of coherent conversation"),"Measured evidence distinction lost");
            require(report.getInt("fitSourceGroups")==1&&report.getInt("selectionSourceGroups")==1&&report.getInt("heldoutSourceGroups")==1&&!report.has("nativeResidency"),"Invented source or residency");
            denied(()->ControlNativeModelReview.assessment(a,reference(held,12L),pin,ControlCognitiveTasks.requestSha256(a)));
            denied(()->ControlNativeModelReview.assessment(a,null,held,ControlCognitiveTasks.requestSha256(a)));
            denied(()->ControlNativeModelReview.assessment(a,null,pin,"bad"));
            refs.getJSONObject(2).put("sourceGroup","fit");denied(()->ControlNativeModelReview.project(desc,request,model));refs.getJSONObject(2).put("sourceGroup","held");
            model.put("candidateActivated",true);desc.put("resultDigest",ControlCognitiveTasks.requestSha256(model));denied(()->ControlNativeModelReview.project(desc,request,model));
            System.out.println("exact native model provenance passed");
        }
      }''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(root/'ControlNativeModelReview.java'),*sources],check=True,timeout=60)
    observed=subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.Fixture'],check=True,capture_output=True,text=True,timeout=60)
    assert 'exact native model provenance passed' in observed.stdout
