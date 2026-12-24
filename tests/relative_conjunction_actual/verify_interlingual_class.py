"""Actual original multilingual noun concept ancestry and natural source class
assertion -> independently source-verified generalized class inference,
without transferring the foreign statement as an invented English assertion.
"""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context={};grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def run(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();r=json.loads(p.stdout.readline());assert r['ok'],r.get('error');return r['result']
def noun(source,lemma,target,cls):
 d=run({'operation':'cognition.language.interlingual_noun_entailment','sourceLanguage':source,'sourceLemma':lemma,'targetLanguage':target,'targetLemma':cls,'grant':{'memoryBytes':96<<20},'maxNodes':4096,'maxDepth':18});(args.output/f'{source}-{target}-{hashlib.sha256(lemma.encode()).hexdigest()[:10]}-ancestry.json').write_text(json.dumps(d,indent=2));print(json.dumps({'source':source,'lemma':lemma,'target':target,'class':cls,'mappedSenses':d['sourceMappedNounSenseCount'],'sourceMappingComplete':d['sourceOriginalSenseMappingComplete'],'allOriginalSourceSensesCovered':d['allOriginalSourceSensesCovered'],'mappedCovered':d['mappedSourceSensesShareTargetAncestor']}),flush=True);return d
def ask(text,lang='en',remove=None):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':lang,'objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  d=run(q)
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/(hashlib.sha256(text.encode()).hexdigest()[:10]+'.json')).write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status')}),flush=True);return d
try:
 a=noun('ja','猫','en','animal');assert a['allOriginalSourceSensesCovered'] and a['sourceOriginalSenseMappingComplete'] and a['originalAncestryPaths'];assert not a['worldFactsAsserted']
 a=noun('fr','microscope','en','instrument');assert a['mappedSourceSensesShareTargetAncestor'] and not a['allOriginalSourceSensesCovered'] and a['sourceUnmappedOriginalNounRows']
 a=noun('fr','violon','en','musical instrument');assert a['allOriginalSourceSensesCovered'] and a['sourceOriginalSenseMappingComplete']
 a=noun('fr','ordinateur','en','animal');assert not a['allOriginalSourceSensesCovered'] and not a['mappedSourceSensesShareTargetAncestor']
 # Actual foreign source copular statement; original foreign class label
 # must be retained, no English member inserted as independent source fact.
 a=ask('Vega est un violon.','fr');assert a['state']=='answered' and a['meaning']['composition']=='asterion.control.native-interlingual-class-frame/1';assert a['meaning']['atoms']==[{'predicate':'be','arguments':['vega','fr:class:violon'],'negative':False}]
 b=ask('Is Vega a musical instrument?');assert b['answers']['status']=='supported';assert any(r['sourceClass']=='fr:class:violon' and r['targetClass']=='a musical instrument' and r['originalInterlingualConceptEvidence']['allOriginalSourceSensesCovered'] for r in b['meaning']['interlingualTaxonomyPreparation']['evidence']);assert not any(f['atom']=={'predicate':'be','arguments':['vega','a musical instrument'],'negative':False} for f in context['knowledge']['bases'])
 c=ask('Is Vega a musical instrument?',remove=['utterance:'+hashlib.sha256('Vega est un violon.'.encode()).hexdigest()]);assert c['answers']['status']=='unknown'
 # A source class with known unmapped original senses may have useful
 # conditional source ancestry, but must not be promoted to an actual rule.
 a=ask('Mira est un microscope.','fr');assert a['state']=='answered'
 b=ask('Is Mira an instrument?');assert b['answers']['status']=='source-interlingual-concept-conditional';assert not b['answers']['allOriginalSensesCovered'] and not b['answers']['worldFactsAsserted'];assert not any(r['conclusion']=={'predicate':'be','arguments':[{'var':'entity'},'an instrument'],'negative':False} and any(p.get('arguments',[None,None])[1]=='fr:class:microscope' for p in r['premises']) for r in context['knowledge']['rules'])
 print('PASS: independently verified full and incomplete cross-language source lexical ancestry, actual original foreign class membership, complete source lexical rule transfer, exact source fact retraction, and no incomplete-sense promotion.')
finally:p.stdin.close();p.wait()
