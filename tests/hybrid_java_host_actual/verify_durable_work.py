"""Actual ControlCognitiveTasks encrypted Work and production wrapper,
real native processor and isolated real worker service; platform pairing
and transport fixtures only."""
import pathlib,subprocess,sys,tempfile
repo=pathlib.Path(__file__).resolve().parents[2];kernel=pathlib.Path(sys.argv[1]).resolve();fixture=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();jar=pathlib.Path(sys.argv[4]).resolve();src=repo/'android/app/src/main/java/com/asterion/control'
sys.path.insert(0,str(repo/'tests/native_control'))
from cognitive_host_sources import presentation_sources
with tempfile.TemporaryDirectory() as root:
 p=pathlib.Path(root);sources=presentation_sources(p);sources.extend([src/'ElysiumInitiative.java',src/'ControlSourceCompetence.java'])
 fixture_source=(repo/'tests/hybrid_java_host_actual/verify.py').read_text();a=fixture_source.index("'com/asterion/control/ControlIntegrationServices.java':'''")+len("'com/asterion/control/ControlIntegrationServices.java':'''");b=fixture_source.index("'''",a);adapter=fixture_source[a:b]
 adapter=adapter.replace('static Process worker;static BufferedReader input;static BufferedWriter output;static int reads;', 'static Process worker;static BufferedReader input;static BufferedWriter output;static int reads;static String pairing="f".repeat(64);static String pairedScope(android.content.Context app){return pairing;}')
 f=p/'host-input/com/asterion/control/ControlIntegrationServices.java';f.parent.mkdir(parents=True,exist_ok=True);f.write_text(adapter);sources.append(f)
 sources.extend([src/'ControlHybridWork.java',src/'ControlHybridWorkflow.java',src/'ControlHybridFindings.java',repo/'tests/native_control/ControlCognitiveTasksTest.java',repo/'tests/hybrid_java_host_actual/HybridHostHarness.java',repo/'tests/hybrid_java_host_actual/HybridDurableWorkHarness.java'])
 subprocess.run(['javac','--release','17','-cp',str(jar),'-d',str(p),*[str(f) for f in sources]],check=True)
 subprocess.run(['java','-Xmx1500m','-cp',str(p)+':'+str(jar),'-Dcontrol.kernel='+str(kernel),'-Dcontrol.python='+sys.executable,'-Dcontrol.worker='+str(repo/'tests/hybrid_java_host_actual/worker_fixture.py'),'-Dcontrol.fixture='+str(fixture),'-Dcontrol.repo='+str(repo),'com.asterion.control.HybridDurableWorkHarness',str(fixture),str(out)],check=True,timeout=240)
