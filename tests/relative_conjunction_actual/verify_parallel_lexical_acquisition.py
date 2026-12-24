"""Actual native lookup and ordinary translation over independently acquired
original PUD parallel-source lexical correspondences, with source evidence
and no unqualified semantic assertion."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);ap.add_argument('--original-corpus',type=Path);a=ap.parse_args();a.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(a.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def request(q):
 p.stdin.write(json.dumps(q,ensure_ascii=False)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def lookup(source,target,word,wanted,path_length):
 d=request({'operation':'cognition.language.parallel_lexical_lookup','sourceLanguage':source,'targetLanguage':target,'lemma':word})
 assert d['semanticTruthQualified'] is False and d['worldFactsAsserted'] is False and d['externalModel'] is False
 if wanted is None:assert not d['candidates'];return
 r=next(r for r in d['candidates'] if r['targetLemma']==wanted);assert len(r['sourceAlignmentPath'])==path_length
 for edge in r['sourceAlignmentPath']:
  original=edge['originalCorrespondence'];assert edge['originalDocumentDisjoint'] and original['heldoutSupport']>0
  assert set(original['fitDistinctDocuments']).isdisjoint(original['heldoutDistinctDocuments'])
  assert all(x['dependencyRolePath'] for x in original['heldoutSourceEvidence'])
 assert r['semanticTruthQualified'] is False
 if path_length>1:assert r['sharedOriginalDocumentCorpus'] and not r['independentCrossPairValidationEstablished']
 (a.output/f'{source}-{target}-{word}.json').write_text(json.dumps(d,ensure_ascii=False,indent=2))
 print(source,target,word,'→',wanted,'path',path_length,flush=True)
def turn(text):
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','grant':{'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}}
 for _ in range(120):
  d=request(q)
  if d['state'] not in ('suspended','in_progress'):return d
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':q['grant']}
 raise AssertionError('lexical dialogue did not finish')
try:
 if a.original_corpus:
  original=a.original_corpus;left=(original/"en-pud.conllu").read_text();right=(original/"fr-pud.conllu").read_text();provenance=json.loads((original/"provenance.json").read_text())
  learned=request({"operation":"cognition.language.acquire_parallel_lexicon","method":"structural-role","sourceLanguage":"en","targetLanguage":"fr","sourceConllu":left,"targetConllu":right,"provenance":provenance,"grant":{"memoryBytes":768<<20}})
  assert learned["fitSentences"]==763 and learned["heldoutSentences"]==237 and learned["sourceDisjointAlignmentHypotheses"]==47 and learned["manualLexicalPairsSupplied"] is False
  assert set(learned["fitDocuments"]).isdisjoint(learned["heldoutDocuments"]) and learned["heldoutParametersUpdated"] is False
  (a.output/"actual-source-acquisition.json").write_text(json.dumps(learned,ensure_ascii=False,indent=2));print("Actual original-corpus acquisition: 47 source-disjoint hypotheses",flush=True)
 lookup('en','fr','government','gouvernement',1);lookup('en','de','say','sagen',1);lookup('en','ja','film','映画',1)
 lookup('de','fr','regierung','gouvernement',2);lookup('fr','de','gouvernement','regierung',2);lookup('en','fr','blorb',None,0)
 d=turn('Translate "government" into French.');assert d['state']=='answered' and 'gouvernement' in d['answer']
 assert d['answers']['status']=='source-aligned-lexical-candidate' and d['answers']['semanticTransfer'] is False and d['answers']['parallelLexicalEvidence']['candidates']
 (a.output/'ordinary-translation.json').write_text(json.dumps({k:d[k] for k in ('meaning','answers','answer','state')},ensure_ascii=False,indent=2));print(d['answer'],flush=True)
 print('PASS: actual source-acquired native original document-disjoint lexical correspondences applied to direct/reverse/pivot lookup and an ordinary translation request without assuming unsupported semantic equivalence.')
finally:p.stdin.close();p.wait()
