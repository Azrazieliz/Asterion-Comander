"""Actual production public research quantum and durable encrypted scheduler;
Android Context/pairing and controlled worker transport fixtures only."""
import pathlib,subprocess,sys,tempfile
repo=pathlib.Path(__file__).resolve().parents[2];kernel=pathlib.Path(sys.argv[1]).resolve();out=pathlib.Path(sys.argv[2]).resolve();jar=pathlib.Path(sys.argv[3]).resolve();src=repo/'android/app/src/main/java/com/asterion/control'
sys.path.insert(0,str(repo/'tests/native_control'))
from cognitive_host_sources import presentation_sources
with tempfile.TemporaryDirectory() as root:
 p=pathlib.Path(root);sources=presentation_sources(p);sources.extend([src/'ElysiumInitiative.java',src/'ControlSourceCompetence.java',src/'ControlSourceSuccession.java',src/'NexusLibraryProtocol.java'])
 fixture_source=(repo/'tests/hybrid_java_host_actual/verify.py').read_text();a=fixture_source.index("'com/asterion/control/ControlIntegrationServices.java':'''")+len("'com/asterion/control/ControlIntegrationServices.java':'''");b=fixture_source.index("'''",a);adapter=fixture_source[a:b]
 adapter=adapter.replace('static JSONObject read(android.content.Context app,JSONObject catalog,JSONObject plan)throws Exception{', 'static JSONObject scopedRead(android.content.Context app,JSONObject catalog,JSONObject plan,JSONObject scope,String pairing)throws Exception{return read(app,catalog,plan);}static JSONObject read(android.content.Context app,JSONObject catalog,JSONObject plan)throws Exception{')
 adapter=adapter.replace('static Process worker;static BufferedReader input;static BufferedWriter output;static int reads;', 'static Process worker;static BufferedReader input;static BufferedWriter output;static int reads;static String pairing="f".repeat(64);static String pairedScope(android.content.Context app){return pairing;}').replace(',System.getProperty("control.fixture")','')
 f=p/'host-input/com/asterion/control/ControlIntegrationServices.java';f.parent.mkdir(parents=True,exist_ok=True);f.write_text(adapter);sources.append(f)
 sources.extend([src/'ControlPublicResearchWork.java',src/'ControlDocumentObjectiveWork.java',repo/'tests/native_control/ControlCognitiveTasksTest.java',repo/'tests/native_source_discovery_actual/PublicResearchDurableHarness.java'])
 hetero='--heterogeneous' in sys.argv;document='--document' in sys.argv
 if hetero or document:sources.extend([repo/'tests/native_parallel_objective_actual/ParallelObjectiveDurableHarness.java',repo/'tests/native_parallel_objective_actual/HeterogeneousObjectiveDurableHarness.java'])
 if document:sources.append(repo/'tests/native_parallel_objective_actual/DocumentObjectiveDurableHarness.java')
 subprocess.run(['javac','--release','17','-cp',str(jar),'-d',str(p),*[str(f) for f in sources]],check=True)
 if '--compile-only' not in sys.argv:
  extra=['-Dcontrol.supervisor='+str(pathlib.Path(sys.argv[sys.argv.index('--heterogeneous')+1]).resolve())] if hetero else []
  name='HeterogeneousObjectiveDurableHarness' if hetero else 'DocumentObjectiveDurableHarness' if document else 'PublicResearchDurableHarness'
  subprocess.run(['java','-Xmx1500m','-cp',str(p)+':'+str(jar),'-Dcontrol.kernel='+str(kernel),'-Dcontrol.python='+sys.executable,'-Dcontrol.worker='+str(repo/'tests/native_source_discovery_actual/research_worker_fixture.py'),'-Dcontrol.repo='+str(repo),*extra,'com.asterion.control.'+name,str(out)],check=True,timeout=480)
