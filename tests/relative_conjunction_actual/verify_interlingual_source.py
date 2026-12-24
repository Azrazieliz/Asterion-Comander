"""Actual shared native original multilingual lexical evidence and source-
conditional ordinary query transfer without a taught role mapping. No
translation or original current lexical sense is claimed universally true."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def run(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();return json.loads(p.stdout.readline())
def lookup(source,target,lemma,pos=None,mem=48<<20):
 r=run({'operation':'cognition.language.interlingual_lexical_lookup','sourceLanguage':source,'targetLanguage':target,'lemma':lemma,'partOfSpeech':pos,'grant':{'memoryBytes':mem}});assert r['ok'],r.get('error');d=r['result'];(args.output/f'{source}-{target}-{hashlib.sha256(lemma.encode()).hexdigest()[:10]}.json').write_text(json.dumps(d,indent=2));return d
def forms(d):return {t['targetLexicalForm'] for row in d['sourceSenseAlternatives'] for t in row['targetOriginalSourceCandidates']}
def ask(text,lang='en',remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':lang,'objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  res=run(q);assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'language':lang,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status')}),flush=True);return d
try:
 status=run({'operation':'cognition.language.interlingual_source_status'});assert status['ok'];d=status['result'];assert d['languages']['fr']['exactIliJoinedSenseRows']==81084 and d['languages']['de']['exactIliJoinedSenseRows']==88097 and d['languages']['ja']['exactIliJoinedSenseRows']==139323 and d['memoryBoundedSourceShardLookup'];assert not d['externalModel']
 a=lookup('fr','en','ordinateur','NOUN');assert 'computer' in forms(a) and 'laptop' in forms(a) and a['polysemousSource'];assert not a['semanticMeaningEstablished']
 a=lookup('fr','de','ordinateur','NOUN');assert 'Computer' in forms(a) and 'Rechner' in forms(a)
 a=lookup('ja','en','猫','NOUN');assert 'cat' in forms(a) and a['uniqueMappedSourceSense']
 a=lookup('en','ja','microscope','NOUN');assert '顕微鏡' in forms(a)
 a=lookup('en','fr','bank','NOUN');assert a['sourceOriginalSenseCount']>=5 and a['polysemousSource']
 a=lookup('fr','en','zqxvuun');assert a['status']=='original-lexical-source-unresolved' and not a['sourceSenseAlternatives']
 low=run({'operation':'cognition.language.interlingual_lexical_lookup','sourceLanguage':'fr','targetLanguage':'en','lemma':'ordinateur','grant':{'memoryBytes':4096}});assert not low['ok'] and 'E_RESOURCE' in str(low['error'])
 print('actual native interlingual lexical source lookup passed',flush=True)
 a=ask('Translate "microscope" into Japanese.');assert a['state']=='answered' and a['answers']['status']=='original-interlingual-lexical-candidate' and '顕微鏡' in a['answer'];assert not a['answers']['semanticTransfer']
 # The owned English source context contains Mira owns Atlas, but no taught
 # French/German equivalence. Actual source lexical identity and actual
 # target source proof support a conditional reading without asserting facts.
 a=ask('Qui possède Atlas ?','fr');assert a['state']=='answered' and a['answers']['status']=='source-interlingual-conditional-query';r=a['answers'];assert not r['roleEquivalenceQualified'] and not r['worldFactsAsserted'];assert any(row['candidateTargetAtom']['predicate']=='own' and any(v['bindings'].get('answer')=='mira' for v in row['targetSourceProof']['positive']) for row in r['candidateReadings']);assert 'Mira' in a['answer']
 assert not any(f['atom']['predicate']=='fr:posséder' and f['atom']['arguments']==['mira','atlas'] for f in context['knowledge']['bases'])
 a=ask('Vera reads Vega.');assert a['state']=='answered';a=ask('Wer liest Vega?','de');assert a['state']=='answered' and a['answers']['status']=='source-interlingual-conditional-query';assert any(row['candidateTargetAtom']['predicate']=='read' and any(v['bindings'].get('answer')=='vera' for v in row['targetSourceProof']['positive']) for row in a['answers']['candidateReadings']);assert 'Vera' in a['answer'] and not a['answers']['semanticTransferQualified']
 # Remove actual observed fact; original dictionary remains available, but
 # source-conditional query must not invent a replacement answer.
 a=ask('Wer liest Vega?','de',remove=['utterance:'+hashlib.sha256('Vera reads Vega.'.encode()).hexdigest()]);assert not any(f['atom']['predicate']=='read' and f['atom']['arguments']==['vera','vega'] for f in context['knowledge']['bases']);assert a['answers'].get('status')!='source-interlingual-conditional-query' or not any(v['bindings'].get('answer')=='vera' for row in a['answers']['candidateReadings'] for v in row['targetSourceProof']['positive'])
 print('PASS: native original ILI lexical evidence, ordinary lexical fallback, source-conditional foreign query without owner-taught mapping, and exact independent fact retraction.')
finally:p.stdin.close();p.wait()
