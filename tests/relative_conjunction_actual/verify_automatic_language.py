"""Exact shared host source-acquired candidate ID, open-set unknowns, and
ordinary automatically routed foreign-language queries. No global fluency
or blanket unseen-language recognition claim."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('source_context',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context=json.loads(args.source_context.read_text());grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def run(q):
 p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();return json.loads(p.stdout.readline())
def identify(text):
 r=run({'operation':'cognition.language.identify_source_language','text':text,'grant':{'memoryBytes':128<<20}});assert r['ok'],r.get('error');d=r['result'];(args.output/f'id-{hashlib.sha256(text.encode()).hexdigest()[:10]}.json').write_text(json.dumps(d,indent=2));return d
def ask(text,lang='auto'):
 global context
 q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':lang,'objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 for _ in range(120):
  res=run(q);assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/f'chat-{hashlib.sha256(text.encode()).hexdigest()[:10]}.json').write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'language':lang,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status')}),flush=True);return d
try:
 st=run({'operation':'cognition.language.native_source_language_id_status'});assert st['ok'];e=st['result']['independentOriginalSourceEvaluation']['results'];assert sum(e[l]['metrics']['full']['accepted'] for l in ['en','fr','de','ja'])==3569;assert all(e[l]['metrics']['full']['accepted']==e[l]['metrics']['full']['acceptedCorrect'] for l in ['en','fr','de','ja']);assert not st['result']['openSetUniversallyQualified']
 for text,lang in [('The original observations support the proposed explanation.','en'),('Qui possède Atlas ?','fr'),('Wer liest Vega?','de'),('日本語の文章を理解するために、元の情報を調べる。','ja')]:
  r=identify(text);assert r['bestCandidate']==lang and r['relativeSourceEvidenceQualified'],r
 r=identify('Vega');assert not r['sourceEvidenceQualified'],r
 for text in ['Necesitamos revisar los resultados obtenidos antes de publicar el informe.', 'Este trabalho precisa de uma revisão antes de ser publicado.']:
  r=identify(text);assert not r['sourceEvidenceQualified'],r
 assert ask('Vera reads Vega.','en')['state']=='answered'
 r=ask('Qui possède Atlas ?');assert r['state']=='answered' and r['answers']['status']=='source-interlingual-conditional-query' and 'Mira' in r['answer'],r['answers'];assert r['meaning']['sourceLanguageIdentification']['sourceLanguageCandidateIndependentlyStructurallyRead']
 r=ask('Wer liest Vega?');assert r['state']=='answered' and r['answers']['status']=='source-interlingual-conditional-query' and 'Vera' in r['answer'],r['answers']
 r=ask('Vega');assert not r['meaning'].get('sourceLanguageIdentification',{}).get('sourceLanguageCandidateIndependentlyStructurallyRead'),r['meaning']
 print('PASS: independently calibrated native source-language candidate recognition and automatic read-only Chat source role routing.')
finally:p.stdin.close();p.wait()
