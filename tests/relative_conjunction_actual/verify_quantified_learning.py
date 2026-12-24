"""Actual acquisition of quantified restricted source rules, negative scope,
class definition, source-disjoint new entity transfer and exact deletion.
Existential source meaning never invents or asserts a named witness."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(args.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);context={};grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384};count=0
source=lambda text:'utterance:'+hashlib.sha256(text.encode()).hexdigest()
def ask(text,remove=None):
 global context,count
 count+=1;q={'operation':'cognition.interact','text':text,'sourceId':source(text),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 context=d['context'];(args.output/'source-context.json').write_text(json.dumps(context));(args.output/f'{count}.json').write_text(json.dumps(d,indent=2));print(json.dumps({'request':text,'state':d['state'],'answer':d['answer'],'status':d['answers'].get('status'),'act':d['meaning'].get('act'),'quantifier':d['meaning'].get('quantifier')}),flush=True);return d
def rule(text,quant,predicate,negative,required):
 d=ask(text);m=d['meaning'];assert d['state']=='answered' and m['act']=='rule' and m['quantifier']==quant,m;assert m['composition']=='asterion.control.quantified-restrictive-rule/1';assert m['conclusion']['predicate']==predicate and m['conclusion']['negative']==negative;assert {a['predicate'] for a in m['premises']}==required;assert m['sourceQuantifiedEvidence']['completeSourceCoverage'] and m['rangeRestricted'] and not m['converseInferred'];return d
def query(text,status):
 d=ask(text);assert d['answers']['status']==status,(text,d['answers']);return d
try:
 universal='Every device that supports Orion uses Atlas.';negative='No device that uses Atlas hosts Vega.';definition='Any device that supports Orion and uses Atlas is a field unit.'
 rule(universal,'every','use',False,{'be','support'});rule(negative,'no','host',True,{'be','use'});rule(definition,'any','be',False,{'be','support','use'})
 for s in ['Nova is a device.','Nova supports Orion.','Lyra is a service.','Lyra supports Orion.','Mira is a device.','Mira uses Atlas.']:
  assert ask(s)['state']=='answered'
 query('Does Nova use Atlas?','supported');query('Does Nova host Vega?','refuted');query('Is Nova a field unit?','supported');query('Does Lyra use Atlas?','unknown');query('Does Mira support Orion?','unknown');query('Is Mira a field unit?','unknown')
 # Converse not inferred; an explicitly classified entity alone does not
 # establish either original defining relation.
 ask('Vera is a field unit.');query('Does Vera support Orion?','unknown')
 before=len(context['knowledge']['bases']);d=ask('Some devices support Jupiter.');assert d['answers']['status']=='attributed-existential-meaning' and d['answers']['namedWitnessEstablished'] is False;assert len(context['knowledge']['bases'])==before;assert any(a['predicate']=='be' and a['arguments'][1]=='a device' for a in d['meaning']['boundConditions'])
 d=ask('Does Nova use Atlas?',remove=[source(universal)]);assert d['answers']['status']=='unknown';query('Does Mira host Vega?','refuted');query('Is Nova a field unit?','unknown')
 print('PASS: quantified source restrictions and no-member negation joined actual independent new entities, class definition remained sufficient-only, existential interpretation did not invent a witness, and withdrawing one source invalidated dependent deductions only.')
finally:p.stdin.close();p.wait()
