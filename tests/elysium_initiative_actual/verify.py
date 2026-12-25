"""One integrated native B24 qualification; no separately compiled Rust
surrogate. The JVM uses the frozen production store/presence sources. The
review decisions are authored host-test events, not actual owner preferences."""
import os,pathlib,subprocess,sys,tempfile,hashlib
root=pathlib.Path(__file__).resolve().parents[2]
kernel=pathlib.Path(sys.argv[1]).resolve();frozen=pathlib.Path(sys.argv[2]).resolve()
out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(exist_ok=True,parents=True)
receipt=pathlib.Path(sys.argv[4]).resolve();jar=pathlib.Path(sys.argv[5]).resolve()
sys.path.insert(0,str(root/'tests/native_control'))
import cognitive_host_sources as helper
helper.SRC=frozen/'android/app/src/main/java/com/asterion/control'
with tempfile.TemporaryDirectory()as d:
 d=pathlib.Path(d);sources=helper.presentation_sources(d)
 sources.extend([helper.SRC/'ElysiumInitiative.java',helper.SRC/'ControlSourceCompetence.java',helper.SRC/'ControlSourceSuccession.java',root/'tests/elysium_initiative_actual/PresenceInitiativeHarness.java'])
 subprocess.run(['javac','-J-Xmx384m','-cp',str(jar),'-d',str(d),*[str(x)for x in sources]],check=True)
 subprocess.run(['java','-Xmx512m','-cp',str(d)+os.pathsep+str(jar),'-Dcontrol.initiative.native='+str(kernel),'com.asterion.control.PresenceInitiativeHarness',str(receipt),str(out/'assessment.json')],check=True)
 import json
 a=json.loads((out/'assessment.json').read_text())
 with kernel.open('rb') as f:a['actualIntegratedKernelSha256']=hashlib.file_digest(f,'sha256').hexdigest()
 (out/'assessment.json').write_text(json.dumps(a,indent=2)+'\n');print(json.dumps(a,indent=2))
