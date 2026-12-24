#!/usr/bin/env python3
"""Compile exact owner-admitted original and native-proposed isolated Kotlin
source. Independent author checks never enter native candidate construction."""
import argparse,hashlib,json,pathlib,subprocess,tempfile
def sha(x):return hashlib.sha256(x).hexdigest()
DRIVER=r'''
import policy.validRange
import ui.message
import service.route
fun main() {
    val inputs = (-128..128).toList()+listOf(Int.MIN_VALUE,Int.MAX_VALUE)
    var checks=0
    var disagreements=0
    for (value in inputs){
        val expected=value in 0..10
        for (match in listOf(validRange(value)==expected,
                message(value)==(if(expected) "accepted" else "rejected"),
                route(value)==(if(expected) "start" else "stop"))){
            checks++
            if(!match)disagreements++
        }
    }
    println("$checks,$disagreements")
}
'''
def main():
 p=argparse.ArgumentParser();p.add_argument('work',type=pathlib.Path);p.add_argument('--java',required=True);p.add_argument('--compiler-inputs',type=pathlib.Path,required=True);p.add_argument('--stdlib',type=pathlib.Path,required=True);p.add_argument('--report',type=pathlib.Path,required=True);a=p.parse_args()
 x=json.loads(a.work.read_text());r=x['repair'];assert r['state']=='objective-derived-isolated-repair-proposed' and len(r['selectedEdits'])==2 and not r['originalSnapshotModified'];candidate=r['candidate']
 original=x['originalFiles'];path=candidate['sourcePath'];assert path in original;revised={**original,path:candidate['replacementSource']}
 assert sha(original[path].encode())==candidate['beforeSha256'] and sha(revised[path].encode())==candidate['afterSha256']
 libraries=sorted(a.compiler_inputs.glob('*.jar'));stdlib=a.stdlib.resolve();classpath=':'.join(str(j.resolve())for j in libraries+[stdlib])
 reports=[]
 for name,sources in [('original',original),('nativeCandidate',revised)]:
  with tempfile.TemporaryDirectory(prefix='control-compound-compiler-')as tmp:
   root=pathlib.Path(tmp);files=[]
   for rel,src in sources.items():
    file=(root/rel).resolve();assert file.is_relative_to(root);file.parent.mkdir(parents=True,exist_ok=True);file.write_text(src);files.append(str(file))
   driver=root/'Independent.kt';driver.write_text(DRIVER);classes=root/'classes'
   run=subprocess.run([a.java,'-cp',classpath,'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler','-no-stdlib','-no-reflect','-classpath',str(stdlib),'-jvm-target','17','-d',str(classes),*files,str(driver)],capture_output=True,text=True)
   if run.returncode:raise RuntimeError('Actual Kotlin compiler: '+run.stderr)
   executed=subprocess.run([a.java,'-cp',str(classes)+':'+str(stdlib),'IndependentKt'],capture_output=True,text=True,check=True)
   checks,failures=map(int,executed.stdout.strip().split(','));reports.append({'revision':name,'checks':checks,'failures':failures,'compiled':True,'executed':True,'sourcePins':{k:sha(v.encode())for k,v in sources.items()}})
 assert reports[0]['failures']==6 and reports[1]['failures']==0,reports
 report={'schema':'asterion.control.compound-source-repair-host-assessment/1','originalWorkSha256':sha(a.work.read_bytes()),'originalRequirementsProvided':True,'independentlyAuthoredCompilerDriverSha256':sha(DRIVER.encode()),'independentCasesNotUsedInConstruction':True,'compilerInputPins':{j.name:sha(j.read_bytes())for j in libraries+[stdlib]},'actualHostExecution':True,'androidDeviceExecuted':False,'originalModules':len(original),'reports':reports,'generalEngineeringQualified':False}
 a.report.write_text(json.dumps(report,indent=2,sort_keys=True)+'\n');print(json.dumps({'originalChecks':reports[0]['checks'],'originalFailures':reports[0]['failures'],'repairedChecks':reports[1]['checks'],'repairedFailures':reports[1]['failures'],'compiledModules':len(original),'ok':True}))
if __name__=='__main__':main()
