"""Production Java ControlHybridWorkflow with actual native kernel and
actual worker service. Test replaces Android transport/platform only."""
import pathlib,subprocess,sys,tempfile
repo=pathlib.Path(__file__).resolve().parents[2];kernel=pathlib.Path(sys.argv[1]).resolve();fixture=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();jar=pathlib.Path(sys.argv[4]).resolve();source=repo/'android/app/src/main/java/com/asterion/control'
with tempfile.TemporaryDirectory() as tmp:
 p=pathlib.Path(tmp)
 files={
 'android/content/Context.java':'package android.content; public class Context {}',
 'com/asterion/control/ControlNativeCognition.java':'package com.asterion.control; final class ControlNativeCognition {interface Kernel {org.json.JSONObject call(org.json.JSONObject q)throws Exception;}}',
 # Actual production digest implementation is extracted unchanged below.
 'com/asterion/control/ControlIntegrationServices.java':'''package com.asterion.control; import org.json.*;import java.io.*;final class ControlIntegrationServices {
 static Process worker;static BufferedReader input;static BufferedWriter output;static int reads;
 static JSONObject call(JSONObject q)throws Exception{if(worker==null){ProcessBuilder builder=new ProcessBuilder(System.getProperty("control.python"),System.getProperty("control.worker"),System.getProperty("control.fixture"));builder.directory(new java.io.File(System.getProperty("control.repo")));builder.environment().put("PYTHONPATH",System.getProperty("control.repo"));worker=builder.redirectError(java.lang.ProcessBuilder.Redirect.INHERIT).start();input=new BufferedReader(new InputStreamReader(worker.getInputStream()));output=new BufferedWriter(new OutputStreamWriter(worker.getOutputStream()));}
 output.write(q.toString());output.newLine();output.flush();JSONObject r=new JSONObject(input.readLine());if(r.getInt("status")!=200)throw new IOException(r.toString());return r.getJSONObject("body");}
 static JSONObject catalog(android.content.Context app,boolean fresh)throws Exception{return call(new JSONObject().put("operation","catalog"));}
 static JSONObject read(android.content.Context app,JSONObject catalog,JSONObject plan)throws Exception{reads++;return call(new JSONObject().put("operation","read").put("plan",plan));}
 static void close()throws Exception{if(worker!=null){output.close();worker.waitFor();}}
 }'''
 }
 # Reuse actual production digest function (the fixture does not mock equality).
 s=(source/'ControlCognitiveTasks.java').read_text();a=s.index('    public static String requestSha256(');b=s.index('\n    private ',s.index('    private static void digestValue(',a)+1)
 digest=s[a:b];h=s.index('    private static String hex(');e=s.index('\n    ',h+5);hexfn=s[h:e]
 files['com/asterion/control/ControlCognitiveTasks.java']='package com.asterion.control;import org.json.*;import java.security.*;import java.util.*;import java.nio.charset.StandardCharsets;final class ControlCognitiveTasks {\n'+digest+'\n'+hexfn+'\n}'
 for name,text in files.items():
  f=p/name;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(text)
 subprocess.run(['javac','-cp',str(jar),'-d',str(p),*[str(p/f) for f in files],str(source/'ControlHybridWorkflow.java'),str(repo/'tests/hybrid_java_host_actual/HybridHostHarness.java')],check=True)
 subprocess.run(['java','-Xmx1500m','-cp',str(p)+':'+str(jar),'-Dcontrol.kernel='+str(kernel),'-Dcontrol.python='+sys.executable,'-Dcontrol.worker='+str(repo/'tests/hybrid_java_host_actual/worker_fixture.py'),'-Dcontrol.fixture='+str(fixture),'-Dcontrol.repo='+str(repo),'com.asterion.control.HybridHostHarness',str(fixture),str(out)],check=True,timeout=240)
