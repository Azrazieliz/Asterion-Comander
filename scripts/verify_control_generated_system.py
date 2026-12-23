#!/usr/bin/env python3
"""Materialize only the exact proposed product in a temporary directory.
Compile actual domain and Android sources, run original-spec-derived
prospective cases against actual durable application services, and verify
transaction failure. No APK installation, external publication or source edits."""
import argparse,hashlib,json,pathlib,subprocess,tempfile
def sha(data):return hashlib.sha256(data).hexdigest()
JAVA=r'''
import __PACKAGE__.*;
import org.json.*;
import java.nio.file.Path;
import java.nio.file.Files;
import java.io.*;
public final class GeneratedSystemIndependentHostCheck {
 static int checks=0,steps=0,restarts=0,negative=0,scenarios=0;
 static void check(boolean yes,String message){checks++;if(!yes)throw new AssertionError(message);}
 static boolean same(JSONObject a,JSONObject b){return a.similar(b);}
 static String quoted(String value){
  StringBuilder out=new StringBuilder("\"");for(int i=0;i<value.length();i++){char c=value.charAt(i);switch(c){
   case '\"':out.append("\\\"");break;case '\\':out.append("\\\\");break;case '\b':out.append("\\b");break;case '\f':out.append("\\f");break;case '\n':out.append("\\n");break;case '\r':out.append("\\r");break;case '\t':out.append("\\t");break;
   default:if(c<32)out.append(String.format("\\u%04x",(int)c));else out.append(c);
  }}return out.append('\"').toString();
 }
 static String canonical(Object v)throws Exception{
  if(v instanceof JSONObject object){java.util.ArrayList<String> keys=new java.util.ArrayList<>(object.keySet());java.util.Collections.sort(keys);StringBuilder out=new StringBuilder("{");boolean first=true;for(String key:keys){if(!first)out.append(',');first=false;out.append(quoted(key)).append(':').append(canonical(object.get(key)));}return out.append('}').toString();}
  if(v instanceof JSONArray array){StringBuilder out=new StringBuilder("[");for(int i=0;i<array.length();i++){if(i>0)out.append(',');out.append(canonical(array.get(i)));}return out.append(']').toString();}
  if(v instanceof String text)return quoted(text);if(v==null||v==JSONObject.NULL)return "null";return v.toString();
 }
 static String digest(JSONObject state)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(canonical(state).getBytes(java.nio.charset.StandardCharsets.UTF_8)));}
 static boolean stateMatches(JSONObject actual,JSONObject step,String field)throws Exception{return step.has(field+"Sha256")?digest(actual).equals(step.getString(field+"Sha256")):same(actual,step.getJSONObject(field));}
 public static void main(String[] args)throws Exception{
  JSONObject draft=new JSONObject(Files.readString(Path.of(args[0])));
  JSONArray suite=draft.getJSONObject("assessmentPlan").getJSONArray("scenarioSuite");JSONObject firstWorkflowBefore=null,firstWorkflowCommand=null;
  Path root=Path.of(args[1]);Files.createDirectories(root);
  for(int i=0;i<suite.length();i++){
   JSONObject scenario=suite.getJSONObject(i);Path file=root.resolve("case-"+i).resolve("state.json");scenarios++;
   SystemService service=new SystemService(Schema.PERSISTENT?new FileStore(file.toFile()):new MemoryStore());
   JSONArray chain=scenario.getJSONArray("steps");
   for(int j=0;j<chain.length();j++){
    JSONObject step=chain.getJSONObject(j),command=step.getJSONObject("command");steps++;
    JSONObject before=service.snapshot();
    check(stateMatches(before,step,"stateBefore"),"pre-state "+scenario.opt("id")+" "+j+" got "+before+" expected "+step.opt("stateBeforeSha256"));
    if(firstWorkflowBefore==null&&"workflow".equals(command.optString("action"))&&step.getJSONObject("expected").getBoolean("ok")){firstWorkflowBefore=before;firstWorkflowCommand=command;}
    JSONObject result=service.execute(command);
    check(same(result,step.getJSONObject("expected")),"response "+scenario.opt("id")+" "+j+" command "+command+" got "+result+" expected "+step.opt("expected"));
    JSONObject after=service.snapshot();
    check(stateMatches(after,step,"stateAfter"),"post-state "+scenario.opt("id")+" "+j+" got "+after+" expected "+step.opt("stateAfterSha256"));
    if(step.has("changedEntities")){java.util.ArrayList<String> changed=new java.util.ArrayList<>();for(String name:before.keySet())if(!before.getJSONArray(name).similar(after.getJSONArray(name)))changed.add(name);java.util.Collections.sort(changed);check(new JSONArray(changed).similar(step.getJSONArray("changedEntities")),"wrong changed entity set");}
    if(!result.optBoolean("ok")){negative++;check(same(before,service.snapshot()),"rejected operation mutated domain state");}
    if(Schema.PERSISTENT){
      // An actual separately instantiated service reads the committed
      // store after every command, not just a simulated restart flag.
      service=new SystemService(new FileStore(file.toFile()));restarts++;
      check(stateMatches(service.snapshot(),step,"stateAfter"),"real durable restart changed state");
    }
   }
  }
  JSONObject firstCreate=null;JSONArray first=suite.getJSONObject(0).getJSONArray("steps");
  for(int i=0;i<first.length();i++){JSONObject row=first.getJSONObject(i),command=row.getJSONObject("command");if("create".equals(command.optString("action"))&&row.getJSONObject("expected").getBoolean("ok")){firstCreate=command;break;}}
  check(firstCreate!=null,"missing prospective successful transition");
  Store failing=new Store(){
    public JSONObject load()throws Exception{return DomainEngine.empty();}
    public void commit(JSONObject ignored)throws Exception{throw new IOException("injected independent store failure");}
  };
  SystemService blocked=new SystemService(failing);JSONObject before=blocked.snapshot();
  JSONObject rejected=blocked.execute(firstCreate);check(!rejected.getBoolean("ok")&&"persistence-failed".equals(rejected.getString("error")),"transaction store failure not represented");
  check(same(before,blocked.snapshot()),"transaction incorrectly committed its in-memory state when persistence failed");
  boolean compoundFailureChecked=false;
  if(firstWorkflowBefore!=null){
   final JSONObject prior=firstWorkflowBefore;
   Store workflowFailingStore=new Store(){public JSONObject load()throws Exception{return new JSONObject(prior.toString());}public void commit(JSONObject ignored)throws Exception{throw new IOException("independent multi-record commit failure");}};
   SystemService transaction=new SystemService(workflowFailingStore);JSONObject failed=transaction.execute(firstWorkflowCommand);
   check(!failed.getBoolean("ok")&&"persistence-failed".equals(failed.getString("error")),"compound transaction failure missing");
   check(same(prior,transaction.snapshot()),"multi-record transaction partially committed after persistence failure");
   compoundFailureChecked=true;
  }
  System.out.println(new JSONObject().put("checks",checks).put("scenarios",scenarios).put("workflowSteps",steps).put("actualDurableReopens",restarts).put("negativeCases",negative).put("independentStoreFailureChecked",true).put("independentCompoundStoreFailureChecked",compoundFailureChecked).put("ok",true));
 }
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('draft',type=pathlib.Path);p.add_argument('--javac',required=True,type=pathlib.Path);p.add_argument('--java',required=True,type=pathlib.Path);p.add_argument('--android-jar',required=True,type=pathlib.Path);p.add_argument('--json-jar',required=True,type=pathlib.Path);p.add_argument('--report',required=True,type=pathlib.Path);a=p.parse_args()
 draft=json.loads(a.draft.read_bytes())
 if draft['schema']!='asterion.control.complete-system-source-draft/1' or draft['state']!='isolated-interconnected-system-source-constructed' or draft['publicationAuthorized'] or draft['originalSnapshotModified']:raise ValueError('not an isolated native system draft')
 files=draft['files'];plan=draft['assessmentPlan'];suite=plan['scenarioSuite'];ids={r['id']for r in suite}
 if len(ids)!=len(suite) or {r['partition']for r in suite}!={'fit','candidate-selection','final-evaluation'} or any(r['independentlyAuthored'] or r['generatedImplementationUsedAsOracle'] for r in suite):raise ValueError('invalid specification-derived scenarios')
 deps={str(p):sha(p.read_bytes())for p in [a.android_jar,a.json_jar]}
 with tempfile.TemporaryDirectory(prefix='control-generated-system-')as tmp:
  root=pathlib.Path(tmp);sources=[];pins={}
  for f in files:
   relative=pathlib.PurePosixPath(f['path'])
   if relative.is_absolute()or any(x in ('.','..','')for x in relative.parts)or f['path']in pins:raise ValueError('noncanonical source draft path')
   source=f['source'].encode();actual=sha(source)
   if actual!=f['sha256']:raise ValueError('source draft hash mismatch')
   path=root/relative;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(source);pins[f['path']]=actual
   if relative.suffix=='.java':sources.append(path)
  android=[s for s in sources if s.name=='MainActivity.java'];domain=[s for s in sources if s.name!='MainActivity.java']
  if len(android)!=1 or len(domain)<7:raise ValueError('system architecture source closure missing')
  host_classes=root/'host-classes';android_classes=root/'android-classes';host_classes.mkdir();android_classes.mkdir()
  runner=root/'GeneratedSystemIndependentHostCheck.java';runner.write_text(JAVA.replace('__PACKAGE__',draft['namespace']))
  javac=subprocess.run([str(a.javac.resolve()),'--release','17','-cp',str(a.json_jar.resolve()),'-d',str(host_classes),*map(str,domain),str(runner)],capture_output=True,text=True);print(javac.stdout+javac.stderr,flush=True);javac.check_returncode()
  mobile=subprocess.run([str(a.javac.resolve()),'--release','17','-cp',str(a.android_jar.resolve()),'-d',str(android_classes),*map(str,sources)],capture_output=True,text=True);print(mobile.stdout+mobile.stderr,flush=True);mobile.check_returncode()
  result=subprocess.run([str(a.java.resolve()),'-cp',str(host_classes)+':'+str(a.json_jar.resolve()),'GeneratedSystemIndependentHostCheck',str(a.draft.resolve()),str(root/'isolated-state')],capture_output=True,text=True);print(result.stdout+result.stderr,flush=True);result.check_returncode()
  metrics=json.loads(result.stdout.strip().splitlines()[-1]);unchanged=all(sha((root/f).read_bytes())==h for f,h in pins.items())
  report={'schema':'asterion.control.generated-system-host-assessment/1','designDigest':draft['designDigest'],'sourceDigest':draft['sourceDigest'],'generatedFiles':len(files),'sourcePins':pins,'dependencies':deps,'sourceUnchangedDuringVerification':unchanged,'domainCompiledAndExecuted':True,'androidInterfaceCompiledAgainstSdk':True,'androidApkBuilt':False,'androidDeviceExecuted':False,'casesDerivedFromReviewedSpec':True,'independentlyAuthoredCases':False,'generalEngineeringQualified':False,**metrics}
  if not unchanged:raise ValueError('source modified by verification')
  a.report.parent.mkdir(parents=True,exist_ok=True);a.report.write_text(json.dumps(report,indent=2));print(json.dumps(report))
if __name__=='__main__':main()
