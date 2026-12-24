"""Actual shipping presentation class, actual host receipt fixture."""
import pathlib,subprocess,sys,tempfile
repo=pathlib.Path(__file__).resolve().parents[2];fixture=pathlib.Path(sys.argv[1]).resolve();jar=pathlib.Path(sys.argv[2]).resolve()
sys.path.insert(0,str(repo/'tests/native_control'))
from cognitive_host_sources import presentation_sources
with tempfile.TemporaryDirectory() as root:
 p=pathlib.Path(root);sources=presentation_sources(p);sources.append(repo/"android/app/src/main/java/com/asterion/control/ElysiumInitiative.java")
 subprocess.run(['javac','--release','17','-encoding','UTF-8','-cp',str(jar),'-d',str(p),*[str(x) for x in sources],str(repo/'tests/hybrid_java_host_actual/HybridPresentationHarness.java')],check=True)
 subprocess.run(['java','-cp',str(p)+':'+str(jar),'com.asterion.control.HybridPresentationHarness',str(fixture)],check=True,timeout=60)
