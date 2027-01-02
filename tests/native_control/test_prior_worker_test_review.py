"""Receipt-only owner review: actual probe inventory, execution boundary, no oracle claim."""
from pathlib import Path
import shutil, subprocess
import pytest

def test_exact_prior_worker_test_receipt_projection(tmp_path):
    java=shutil.which('java');javac=shutil.which('javac')
    if not java or not javac:pytest.skip('JDK required')
    root=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
    flow=(root/'ControlProjectCompilerContinuation.java').read_text();runtime=(root/'ControlCognitionRuntime.java').read_text();ui=(root/'ControlCognitionActivity.java').read_text()
    read=flow[flow.index('    static JSONObject reviewPriorWorkerTest('):flow.index('    private static Object pointer(')]
    assert 'readWorkerReceipt(app,pair,p.plan,' in read and 'reviewAdvance(app,tasks,store,choice)' in read and 'ControlPriorWorkerTestReview.summarize' in read
    assert 'call.call(' not in read and 'submit' not in read
    assert 'ControlProjectCompilerContinuation.reviewPriorWorkerTest(app,tasks,cognition,choice)' in runtime
    select=ui[ui.index('    private void continueOriginalProjectCompiler('):ui.index('    private boolean priorWorkerTestCurrent(')]
    assert 'runtime.reviewPriorWorkerTest(choice)' in select and 'submitProjectCompilerContinuation' not in select
    assert 'new PendingExport(bytes,owner)' in ui and 'reviewScopeDigest' in ui
    sources=[]
    def write(name,text):
        path=tmp_path/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text);sources.append(str(path))
    write('org/json/JSONObject.java','''package org.json; import java.util.*; public class JSONObject {
        final Map<String,Object> map=new HashMap<>();public static final Object NULL=new Object();public JSONObject put(String k,Object v){map.put(k,v);return this;}
        public Object opt(String k){return map.get(k);} public boolean has(String k){return map.containsKey(k);}public String optString(String k){return opt(k) instanceof String x?x:"";} public String getString(String k){return (String)map.get(k);}
        public JSONArray getJSONArray(String k){return (JSONArray)map.get(k);}public JSONArray optJSONArray(String k){return opt(k) instanceof JSONArray j?j:null;}public JSONObject optJSONObject(String k){return opt(k) instanceof JSONObject j?j:null;}
    }''')
    write('org/json/JSONArray.java','''package org.json; import java.util.*; public class JSONArray { final List<Object> rows=new ArrayList<>();public JSONArray put(Object value){rows.add(value);return this;}public int length(){return rows.size();} public JSONObject getJSONObject(int i){return (JSONObject)rows.get(i);} }''')
    write('com/asterion/control/Fixture.java','''package com.asterion.control;import org.json.*;public class Fixture {
        static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
        interface Action{void run()throws Exception;}
        static void denied(Action action)throws Exception{try{action.run();throw new AssertionError("Invalid worker receipt admitted");}catch(SecurityException expected){}}
        static JSONObject probe(String id){return new JSONObject().put("id",id);}
        static JSONObject outcome(String id,Object value){return new JSONObject().put("probeId",id).put("actual",value);}
        public static void main(String[] args)throws Exception{
            String a="a".repeat(64),b="b".repeat(64),c="c".repeat(64);JSONObject plan=new JSONObject().put("independentProbePlan",new JSONArray().put(probe(a)).put(probe(b)));
            JSONObject row=new JSONObject().put("workerProfileKind","python").put("workerProfileSha256",a).put("workerImageDigest","sha256:"+b).put("exitCode",0).put("independentAcceptanceExitCode",1).put("probeOutcomes",new JSONArray().put(outcome(a,JSONObject.NULL))).put("diagnosticTranscriptComplete",false).put("actualCompilerStepObservations",new JSONArray().put(new JSONObject())).put("candidateDerivedAssessmentObservation",new JSONObject()).put("runtimeDiagnosticStreams",new JSONObject());
            JSONObject choice=new JSONObject().put("workerProfileKind","python").put("compilerExitCode",0).put("independentAcceptanceExitCode",1);
            JSONObject reviewed=ControlPriorWorkerTestReview.summarize(row,plan,choice);
            require(reviewed.opt("actualReportedProbeCount").equals(1)&&reviewed.opt("originalPlannedProbeCount").equals(2),"Missing probe fabricated as success");
            require(Boolean.FALSE.equals(reviewed.opt("diagnosticTranscriptComplete"))&&Boolean.TRUE.equals(reviewed.opt("runtimeDiagnosticStreamsPresent")),"Failure evidence omitted");
            require(Boolean.FALSE.equals(reviewed.opt("newExecutionAuthorized"))&&Boolean.FALSE.equals(reviewed.opt("independentOutcomeComparisonPerformedByReview"))&&Boolean.FALSE.equals(reviewed.opt("physicalDeviceExecutionEstablished")),"Observation misrepresented as new qualification or physical execution");
            row.put("probeOutcomes",new JSONArray().put(outcome(a,1)).put(outcome(a,2)));denied(()->ControlPriorWorkerTestReview.summarize(row,plan,choice));
            row.put("probeOutcomes",new JSONArray().put(outcome(c,1)));denied(()->ControlPriorWorkerTestReview.summarize(row,plan,choice));
            row.put("probeOutcomes",new JSONArray().put(new JSONObject().put("probeId",a)));denied(()->ControlPriorWorkerTestReview.summarize(row,plan,choice));
            row.put("probeOutcomes",new JSONArray().put(outcome(a,1))).put("independentAcceptanceExitCode",JSONObject.NULL);denied(()->ControlPriorWorkerTestReview.summarize(row,plan,choice));
            choice.put("independentAcceptanceExitCode",JSONObject.NULL);denied(()->ControlPriorWorkerTestReview.summarize(row,plan,choice));
            row.put("probeOutcomes",new JSONArray()).put("exitCode",1);choice.put("compilerExitCode",1);reviewed=ControlPriorWorkerTestReview.summarize(row,plan,choice);require(reviewed.opt("independentAcceptanceExitCode")==JSONObject.NULL,"Compiler failure invented acceptance");
            plan.put("diagnosticMode","original-source-compiler-diagnostics-only").put("independentProbePlan",new JSONArray());require(ControlPriorWorkerTestReview.summarize(row,plan,choice).opt("originalPlannedProbeCount").equals(0),"Diagnostic only acquired test assertions");
            row.put("exitCode",0).put("independentAcceptanceExitCode",0);choice.put("compilerExitCode",0).put("independentAcceptanceExitCode",0);denied(()->ControlPriorWorkerTestReview.summarize(row,plan,choice));
            System.out.println("actual prior worker receipt projection passed");
        }
      }''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(root/'ControlPriorWorkerTestReview.java'),*sources],check=True,timeout=60)
    observed=subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.Fixture'],check=True,capture_output=True,text=True,timeout=60)
    assert 'actual prior worker receipt projection passed' in observed.stdout
