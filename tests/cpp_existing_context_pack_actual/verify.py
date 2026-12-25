"""Actual Control C++ original header function and original repository inline callback.
Can run host-only, through current integrated native source engine, or through
a separately built exact source compiler with actual prior native semantics.
The latter explicitly does not qualify a full newly integrated Control binary.
"""
import json,pathlib,subprocess,sys,hashlib,shutil,itertools,os
root=pathlib.Path(sys.argv[1]).resolve();kernel=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(parents=True,exist_ok=True)
host_only='--host-only' in sys.argv
standalone=None
if '--standalone' in sys.argv:standalone=pathlib.Path(sys.argv[sys.argv.index('--standalone')+1]).resolve()
header='android/app/src/main/cpp/context_pack.h';test='tests/native/context_pack_test.cpp'
header_source=(root/header).read_text();test_source=(root/test).read_text();original_lambda='[](const std::string&s,int){return s.size()<=6;}'
assert test_source.count(original_lambda)==1;lambda_start=len(test_source[:test_source.index(original_lambda)].encode());lambda_end=lambda_start+len(original_lambda.encode())
compiler=shutil.which('g++');assert compiler
original_tests=out/'actual_original_repository_tests'
subprocess.run([compiler,'-std=c++17','-Wall','-Wextra','-Werror','-I',str((root/header).parent),str(root/test),'-o',str(original_tests)],check=True)
original_stdout=subprocess.check_output([original_tests],text=True);assert 'Context pack behavior passed' in original_stdout
# The callback expression is verbatim exact bytes from the original repository
# test source, not a manually substituted model or invented comparator.
driver=out/'driver.cpp'
driver.write_text(r'''#include "context_pack.h"
#include <iostream>
#include <string>
#include <vector>
#include <cstdint>
static std::string decode(const std::string& text) {
 if(text=="-")return {};
 std::string result;
 for(std::size_t i=0;i<text.size();i+=2)result.push_back(char(std::stoul(text.substr(i,2),nullptr,16)));
 return result;
}
static std::string encode(const std::string& data) {
 static const char* digits="0123456789abcdef"; std::string out;
 for(unsigned char c:data){out+=digits[c>>4];out+=digits[c&15];}return out;
}
static_assert(sizeof(int)==4 && sizeof(std::size_t)==8,"qualified host ABI");
int main() {
 std::string base;
 int count;
 std::size_t n;
 while(std::cin>>base>>count>>n){
  std::vector<std::string> references;
  for(std::size_t i=0;i<n;++i){std::string block;std::cin>>block;references.push_back(decode(block));}
  ContextPack out{"sentinel",123,456};
  bool admitted=pack_context(decode(base),references,count,'''+original_lambda+r''',out);
  if(!admitted&&(out.system!="sentinel"||out.first_message!=123||out.omitted_blocks!=456))return 2;
  if(admitted)std::cout<<"{\"return\":true,\"outputs\":{\"out\":{\"written\":true,\"systemHex\":\""<<encode(out.system)<<"\",\"first_message\":"<<out.first_message<<",\"omitted_blocks\":"<<out.omitted_blocks<<"}}}\n";
  else std::cout<<"{\"return\":false,\"outputs\":{\"out\":{\"written\":false,\"value\":null}}}\n";
 }
}
''')
exe=out/'actual_original_function'
subprocess.run([compiler,'-std=c++17','-Wall','-Wextra','-Werror','-I',str((root/header).parent),str(driver),'-o',str(exe)],check=True)
def encode(s):return s.encode('utf-8').hex() or '-'
def actual(data):
 raw=''.join(' '.join([encode(x['base']),str(x['count']),str(len(x['references'])),*[encode(v) for v in x['references']]])+'\n' for x in data)
 rows=[json.loads(line) for line in subprocess.check_output([exe],input=raw,text=True).splitlines()]
 for r in rows:
  slot=r['outputs']['out']
  if slot['written']:
   slot['value']={'system':bytes.fromhex(slot.pop('systemHex')).decode('utf-8'),'first_message':slot.pop('first_message'),'omitted_blocks':slot.pop('omitted_blocks')}
 return rows
inputs=[{'base':base,'references':refs,'count':count} for base,refs,count in [
 ('base',['a','b'],1),('base',['long block','ok'],5),('base',[],5),('overlong',[],5),('base',[],4),('base',[],0),('base',[],-3),('',['','a','b','c'],9),
 ('α',['商品','x',''],7),('α',['β','γ'],11),('ab\x00',['x','\x00','y'],3),('abcde',['x'],1),('abcdef',['a','b'],13),('abcdefg',[],1),('',[],1),
 ('b',['long block','a','','b','c'],25),('abc',['α','x'],101),('αβγ',[],11),('日本',[''],3),
 ('',['']*20+['a']*100,51),('x',['abc','','d','f'],5),('x',['α','β','γ'],19),('base',['\n'],3),('12345',[''],99)
]]
expected=actual(inputs);assert expected[0]['outputs']['out']['value']['system']=='base\na'
assert expected[3]['outputs']['out']=={'written':False,'value':None}
assert any(v['outputs']['out']['written'] and v['outputs']['out']['value']['first_message']==0 for v in expected)
assert any(v['outputs']['out']['written'] and v['outputs']['out']['value']['omitted_blocks']>0 for v in expected)
if host_only:print(json.dumps({'actualOriginalRepositoryTestStdout':original_stdout.strip(),'actualIndependentlyCompiledOriginalFunctionCases':len(inputs),'actualHostCompilerVersion':subprocess.check_output([compiler,'--version'],text=True).splitlines()[0],'originalInlineLambdaSourceSpan':[lambda_start,lambda_end]},indent=2));sys.exit(0)
files={header:header_source,test:test_source}
for p in ('android/app/src/main/cpp/native_vision.cpp','android/app/src/main/cpp/on_device_llm.cpp','native/control-intelligence/src/cognition/induction.rs'):files[p]=(root/p).read_text()
snapshot={'repositoryId':'Azrazieliz/Asterion-Comander','revision':'exact-repository-original-context-pack-and-caller','files':[{'path':p,'source':v} for p,v in sorted(files.items())]}
(out/'original-source-manifest.json').write_text(json.dumps(snapshot,indent=2))
grant={'steps':100000,'primitiveWork':10000000,'work':32,'memoryBytes':768<<20}
entry={'language':'cpp','path':header,'symbol':'pack_context'}
proc=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def invoke(q):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'],res;return res['result']
def run(q,resume=None):
 for i in range(500):
  d=invoke(q)
  if d.get('complete',d.get('state')!='suspended'):return d
  q={'operation':resume,'checkpoint':d['checkpoint'],'grant':grant} if resume else {**q,'checkpoint':d['checkpoint']}
 raise AssertionError('No complete native output')
if standalone:
 env=os.environ|{'CONTROL_PREEXISTING_KERNEL':str(kernel)}
 linked=json.loads(subprocess.check_output([standalone],input=json.dumps({'snapshot':snapshot,'entry':entry,'grant':grant}),text=True,env=env));assert 'error' not in linked,linked
else:
 # Qualify the natural-role selection stage itself without subsequently
 # executing generated i32-max cardinality cases. Independently authored
 # G++ workflows below exercise the actual integrated selected entry.
 req={'operation':'cognition.engineering.repository.probe_behavior','snapshot':snapshot,'probeObjective':'Investigate context pack behavior.','diagnoseOnly':True,'observeSourceBehavior':True,'targetedObjectiveProbes':True,'grant':grant}
 assert 'entries' not in req and 'entry' not in req
 for step in range(120):
  diag=invoke(req);state=diag.get('checkpoint',{}).get('state',{})
  if state.get('phase')=='diagnose' and state.get('selected'):
   rows=state['selected'];checkpoint=diag['checkpoint']['digest'];break
  if diag.get('complete'):
   rows=diag.get('entryDiscovery',{}).get('selectedEntries',[]);checkpoint=None;break
  blocker=diag.get('blocker') or {}
  assert blocker.get('kind')!='memory',blocker
  req['checkpoint']=diag['checkpoint']
 else:raise AssertionError('No selected original C++ entry reached within qualification budget')
 selected=[e for e in rows if e.get('language')=='cpp' and e.get('symbol')=='pack_context' and e.get('path')==header]
 assert len(selected)==1,(rows,diag.get('detail'));entry=selected[0]
 (out/'actual-native-discovery.json').write_text(json.dumps({'actualSelectedEntries':rows,'nativeSelectionCheckpointDigest':checkpoint,'naturalOriginalObjective':req['probeObjective'],'sourceEntriesInRequest':False,'originalUnknownDomainProbeCompletionClaimed':False},indent=2))
 linked=invoke({'operation':'cognition.engineering.repository.import','snapshot':snapshot,'entry':entry,'grant':grant})
(out/'exact-linked.json').write_text(json.dumps(linked,indent=2))
assert {x['path'] for x in linked['sourceClosure']}=={header,test}
w=linked['originalEntryBinding']['originalInlineCallbackSpecializations'][0];assert w['sourcePath']==test and w['startByte']==lambda_start and w['endByte']==lambda_end and w['sourceSha256']==hashlib.sha256(test_source.encode()).hexdigest()
assert linked['originalEntryBinding']['writeOnlyOriginalOutputReferences']==['out']
proofs=linked['originalEntryBinding']['originalFiniteLoopProofs'];assert any(p.get('originalRangeForIteration') and p.get('originalContinueSkipsRemainingCurrentBody') for p in proofs) and any(p.get('originalWhile') and p.get('originalSingleUnconditionalProgressWrite') and p.get('firstFalseTestDisablesLaterIterations') for p in proofs)
for i,(data,e) in enumerate(zip(inputs,expected)):
 if standalone:
  result=run({'operation':'cognition.program.run','program':linked['program'],'input':data,'grant':grant},'cognition.program.resume');assert result['state']=='completed' and result['result']==e,(i,data,e,result)
 else:
  result=run({'operation':'cognition.engineering.repository.execute_workflow','snapshot':snapshot,'entry':entry,'input':data,'grant':grant});assert result['state']=='repository-computed' and result['result']==e,(i,data,e,result)
 (out/f'actual-native-case-{i}.json').write_text(json.dumps(result,indent=2))
proc.stdin.close();proc.wait()
assessment={'schema':'asterion.control.actual-own-cpp-context-pack-source/1','originalRepositoryHeader':header,'originalRepositoryHeaderSha256':hashlib.sha256(header_source.encode()).hexdigest(),'originalRepositoryTestSource':test,'originalRepositoryTestSourceSha256':hashlib.sha256(test_source.encode()).hexdigest(),'actualOriginalRepositoryTestsCompiledAndExecuted':True,'originalRepositoryTestStdout':original_stdout.strip(),'actualIndependentOriginalFunctionCases':len(inputs),'actualOriginalInlineCallbackSourceEvidence':w,'originalOutputWriteOnlyProjection':linked['originalEntryBinding']['originalOutputReferenceProjection'],'originalFiniteLoopProofs':proofs,'exactNativeProgramDigest':linked['programDigest'],'actualHostCompilerVersion':subprocess.check_output([compiler,'--version'],text=True).splitlines()[0],'fullCurrentNativeRepositoryIntegrated':not bool(standalone),'actualPreviousNativeSemanticsExecutedForExactNewSourceCompiler':bool(standalone),'originalSnapshotModified':False,'namedOriginalLambdaSpecializationQualified':False,'generalCPlusPlusQualified':False,'publicationAuthorized':False}
(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment,indent=2))
