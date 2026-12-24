#!/usr/bin/env python3
"""Build a real unsigned Android APK from the exact isolated source draft
using platform javac, official D8 and AAPT2. No signer, device, publication
or original source modification. This is a separate toolchain assessment."""
import argparse,hashlib,json,pathlib,subprocess,tempfile,zipfile,xml.etree.ElementTree as ET
def sha(data):return hashlib.sha256(data).hexdigest()
def run(cmd):
 r=subprocess.run(list(map(str,cmd)),capture_output=True,text=True);print(r.stdout+r.stderr,flush=True);r.check_returncode();return r.stdout
def main():
 p=argparse.ArgumentParser();p.add_argument('draft',type=pathlib.Path);p.add_argument('--javac',type=pathlib.Path,required=True);p.add_argument('--java',type=pathlib.Path,required=True);p.add_argument('--android-jar',type=pathlib.Path,required=True);p.add_argument('--aapt2',type=pathlib.Path,required=True);p.add_argument('--r8-jar',type=pathlib.Path,required=True);p.add_argument('--apk',type=pathlib.Path,required=True);p.add_argument('--report',type=pathlib.Path,required=True);a=p.parse_args()
 draft=json.loads(a.draft.read_bytes())
 lifecycle=draft['schema']=='asterion.control.lifecycle-interface-source/1'
 replica=draft['schema']=='asterion.control.replica-algebra-android/1'
 program_application=draft['schema']=='asterion.control.native-program-application/1'
 if draft['schema'] not in ('asterion.control.complete-system-source-draft/1','asterion.control.lifecycle-interface-source/1','asterion.control.replica-algebra-android/1','asterion.control.native-program-application/1') or draft['publicationAuthorized'] or draft['originalSnapshotModified']:raise ValueError('not an isolated native source draft')
 if lifecycle:
  if draft['externalEffectsAuthorized'] or draft['interfacePlan']['informationStructure']!='concurrent-resource-state-board' or not draft['interfacePlan']['background']['networkStartsOnlyAfterExplicitAction']:raise ValueError('original resource effect scope not established')
  draft['files']=draft['generatedFiles']
 if replica:
  if draft['externalEffectsAuthorized'] or not draft['networkStartsOnlyAfterExplicitAction'] or not draft['networkEndpointRequiresHttps']:raise ValueError('replica effect scope not established')
  draft['files']=draft['generatedFiles']
 if program_application:
  if draft['externalEffectsAuthorized'] or not draft['retainsExactSourceProgram'] or not draft['sourceExamplesInferredShape']:raise ValueError('original native application scope not established')
  draft['files']=draft['generatedFiles']
 # Extract the exact generated platform literals, not local defaults.
 build=next(r for r in draft['files']if r['path']=='app/build.gradle')['source']
 import re
 min_sdk=int(re.search(r'\bminSdk\s+(\d+)',build).group(1));target_sdk=int(re.search(r'\btargetSdk\s+(\d+)',build).group(1))
 package=draft['namespace'];pins={}
 with tempfile.TemporaryDirectory(prefix='control-generated-apk-')as tmp:
  root=pathlib.Path(tmp);sources=[]
  for f in draft['files']:
   relative=pathlib.PurePosixPath(f['path'])
   if relative.is_absolute()or any(x in ('.','..','')for x in relative.parts)or f['path']in pins:raise ValueError('noncanonical source draft path')
   source=f['source'].encode();actual=sha(source)
   if actual!=f['sha256']:raise ValueError('source draft hash mismatch')
   path=root/relative;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(source);pins[f['path']]=actual
   if relative.suffix=='.java':sources.append(path)
  classes=root/'android-classes';classes.mkdir();dex=root/'dex';dex.mkdir()
  run([a.javac.resolve(),'--release','17','-cp',a.android_jar.resolve(),'-d',classes,*sources])
  run([a.java.resolve(),'-cp',a.r8_jar.resolve(),'com.android.tools.r8.D8','--min-api',min_sdk,'--lib',a.android_jar.resolve(),'--output',dex,*sorted(classes.rglob('*.class'))])
  # Reproduce ordinary manifest merging of the reviewed Gradle namespace
  # and version properties without changing the original emitted manifest.
  manifest=root/'app/src/main/AndroidManifest.xml';ET.register_namespace('android','http://schemas.android.com/apk/res/android');ns='{http://schemas.android.com/apk/res/android}'
  tree=ET.parse(manifest);m=tree.getroot();m.set('package',package)
  m.set(ns+'versionCode','1');m.set(ns+'versionName','1.0')
  if m.find('uses-sdk')is None:ET.SubElement(m,'uses-sdk',{ns+'minSdkVersion':str(min_sdk),ns+'targetSdkVersion':str(target_sdk)})
  merged=root/'MergedAndroidManifest.xml';tree.write(merged,encoding='utf-8',xml_declaration=True)
  linked=root/'linked.apk';run([a.aapt2.resolve(),'link','-I',a.android_jar.resolve(),'--manifest',merged,'-o',linked])
  dexes=sorted(dex.glob('classes*.dex'));assert dexes
  with zipfile.ZipFile(linked,'a',compression=zipfile.ZIP_DEFLATED)as z:
   for file in dexes:z.write(file,file.name)
  badging=run([a.aapt2.resolve(),'dump','badging',linked]);permissions=run([a.aapt2.resolve(),'dump','permissions',linked])
  if f"name='{package}'" not in badging or f"name='{package}.MainActivity'" not in badging:raise ValueError('APK launch package identity mismatch')
  if lifecycle:
   actual=set(re.findall(r"uses-permission: name='([^']+)'",permissions))
   expected={'android.permission.INTERNET','android.permission.FOREGROUND_SERVICE','android.permission.FOREGROUND_SERVICE_DATA_SYNC'}
   if actual!=expected:raise ValueError('resource application permission scope changed: '+str(actual))
   service=m.find('application/service')
   if service is None or service.get(ns+'exported')!='false' or service.get(ns+'foregroundServiceType')!='dataSync':raise ValueError('generated effect service is not an isolated foreground data sync service')
  elif replica:
   actual=set(re.findall(r"uses-permission: name='([^']+)'",permissions))
   if actual!={'android.permission.INTERNET'} or m.find('application').get(ns+'usesCleartextTraffic')!='false':raise ValueError('replica network scope changed')
  elif 'android.permission.INTERNET' in permissions:raise ValueError('unexpected network permission')
  with zipfile.ZipFile(linked)as z:
   if z.testzip()is not None or not {'AndroidManifest.xml','classes.dex'}.issubset(z.namelist()):raise ValueError('APK assembly incomplete')
   if any(x.upper().startswith('META-INF/')and x.upper().endswith(('.RSA','.DSA','.SF'))for x in z.namelist()):raise ValueError('unexpected signing data')
  unchanged=all(sha((root/f).read_bytes())==h for f,h in pins.items());assert unchanged
  a.apk.parent.mkdir(parents=True,exist_ok=True);a.apk.write_bytes(linked.read_bytes())
  report={'schema':'asterion.control.generated-system-unsigned-apk-assessment/1','designDigest':draft['designDigest'],'sourceDigest':draft['sourceDigest'],'generatedFiles':len(pins),'sourcePins':pins,'sourceUnchangedDuringVerification':unchanged,'androidBytecodeCompiled':True,'dexFiles':len(dexes),'androidApkAssembled':True,'unsigned':True,'androidDeviceExecuted':False,'publicationAuthorized':False,'package':package,'badging':badging,'permissions':permissions,'apkSha256':sha(a.apk.read_bytes()),'apkBytes':a.apk.stat().st_size,'toolSha256':{k:sha(path.read_bytes())for k,path in [('android.jar',a.android_jar),('aapt2',a.aapt2),('r8.jar',a.r8_jar)]}}
  a.report.parent.mkdir(parents=True,exist_ok=True);a.report.write_text(json.dumps(report,indent=2));print(json.dumps(report))
if __name__=='__main__':main()
