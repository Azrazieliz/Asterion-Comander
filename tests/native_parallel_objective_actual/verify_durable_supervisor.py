"""Actual native supervisor + actual encrypted host scheduler/retained source
preparer, platform fixture. No synthetic source-work result."""
import pathlib,subprocess,sys,tempfile
repo=pathlib.Path(__file__).resolve().parents[2];kernel=pathlib.Path(sys.argv[1]).resolve();supervisor=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();jar=pathlib.Path(sys.argv[4]).resolve();src=repo/'android/app/src/main/java/com/asterion/control'
sys.path.insert(0,str(repo/'tests/native_control'))
from cognitive_host_sources import presentation_sources
with tempfile.TemporaryDirectory() as root:
 p=pathlib.Path(root);sources=presentation_sources(p);sources.extend([src/'ElysiumInitiative.java',src/'ControlSourceCompetence.java',src/'ControlSourceSuccession.java',repo/'tests/native_control/ControlCognitiveTasksTest.java',repo/'tests/native_parallel_objective_actual/ParallelObjectiveDurableHarness.java'])
 subprocess.run(['javac','--release','17','-cp',str(jar),'-d',str(p),*[str(f) for f in sources]],check=True)
 subprocess.run(['java','-Xmx1500m','-cp',str(p)+':'+str(jar),'-Dcontrol.kernel='+str(kernel),'-Dcontrol.supervisor='+str(supervisor),'com.asterion.control.ParallelObjectiveDurableHarness',str(out)],check=True,timeout=420)
