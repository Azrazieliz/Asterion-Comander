"""Exact source-dependent learned concept, pragmatic strategy/preferences and
active investigation memory withdrawal. Existing independently qualified source
contexts are supplied; unrelated retained knowledge must survive."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('kernel',type=Path);ap.add_argument('concept_context',type=Path);ap.add_argument('pragmatic_context',type=Path);ap.add_argument('investigation_context',type=Path);ap.add_argument('output',type=Path);a=ap.parse_args();a.output.mkdir(parents=True,exist_ok=True)
p=subprocess.Popen([str(a.kernel.resolve()),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);count=0;grant={'memoryBytes':768<<20,'work':50000,'transitions':16,'steps':16384}
def ask(context,text,remove=None):
 global count
 count+=1;q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256((f'retract-specific-{count}-'+text).encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,**{k:context[k] for k in ('knowledge','discourse','nativeLearning','selfModel') if k in context}}
 if remove:q['removeSources']=remove
 for _ in range(120):
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
  if d['state'] not in ('suspended','in_progress'):break
  q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
 (a.output/f'turn-{count}.json').write_text(json.dumps({k:d[k] for k in ('state','meaning','answers','answer')},indent=2));print(text,d['state'],d['answer'],flush=True)
 return d['context'],q['sourceId'] if 'sourceId' in q else None,d

def root_of(context,predicate,args,negative=False):return next(f['sources'][0] for f in context['knowledge']['bases'] if f['atom']=={'predicate':predicate,'arguments':args,'negative':negative})
def concept(context):return context['discourse']['nativeConceptHypotheses']['a field unit']['hypotheses']
try:
 c=json.loads(a.concept_context.read_text());assert any(h['status']=='refuted-by-independent-source-observation' for h in concept(c))
 c,_,_=ask(c,'Mira owns Lyra.');unrelated=root_of(c,'own',['mira','lyra']);c,_,_=ask(c,'Who uses Atlas?',[unrelated]);assert any(h['status']=='refuted-by-independent-source-observation' for h in concept(c))
 negative=root_of(c,'be',['nova','a field unit'],True);c,_,_=ask(c,'Who uses Atlas?',[negative]);assert any(h['status']=='source-disjoint-validated-concept-hypothesis' for h in concept(c));assert all(not h['feedback'] for h in concept(c))
 fit=next(h['fitSourceRoots'][0] for h in concept(c));c,_,_=ask(c,'Who uses Atlas?',[fit]);assert not c['discourse'].get('nativeConceptHypotheses',{}).get('a field unit');assert any(f['atom']['predicate']=='support' for f in c['knowledge']['bases']);print('concept selective retraction passed')
 c=json.loads(a.pragmatic_context.read_text());prefs=c['discourse']['nativeCommunicationPreferences'];brief=next(r['source'] for r in prefs if r['value']=='brief');detail=next(r['source'] for r in prefs if r['value']=='detailed');report=c['discourse']['lastOwnerReportedState']['source'];original_identity=c['discourse']['nativeCommunicationStrategy']['identity']
 c,_,d=ask(c,'Who owns the device that serves the city that hosts Orion?',[brief]);assert d['answers']['nativePragmaticResponsePlan']['learnedVerbosityPreference']['value']=='detailed';assert all(r['source']!=brief for r in c['discourse']['nativeCommunicationPreferences']);assert brief not in c['discourse']['nativeCommunicationStrategy']['sourceExperiences'];assert c['discourse']['nativeCommunicationStrategy']['identity']==original_identity
 c,_,_=ask(c,'Who owns Atlas?',[report]);assert not c['discourse'].get('lastOwnerReportedState');assert any(r['source']==detail for r in c['discourse']['nativeCommunicationPreferences']);assert report not in c['discourse']['nativeCommunicationStrategy']['sourceExperiences'];print('pragmatic selective retraction passed')
 c=json.loads(a.investigation_context.read_text());assert c['discourse']['activeSourceInvestigation']['status']=='resolved-by-new-source-evidence';unrelated=root_of(c,'own',['vera','lyra']);new_evidence=root_of(c,'serve',['nova','paris']);c,_,_=ask(c,'Who trusts Atlas?',[unrelated]);assert c['discourse']['activeSourceInvestigation']['status']=='resolved-by-new-source-evidence'
 c,_,_=ask(c,'Who trusts Atlas?',[new_evidence]);assert c['discourse']['activeSourceInvestigation']['status']=='awaiting-independent-observation' and not c['discourse']['activeSourceInvestigation'].get('lastFeedback');c,_,d=ask(c,'Nova serves Paris.');assert d['answers']['conversationalEvidenceFeedback']['replayedQuery']['status']=='supported'
 rule_root=next(r['sources'][0] for r in c['knowledge']['rules'] if r['conclusion']['predicate']=='support');c,_,_=ask(c,'Who trusts Atlas?',[rule_root]);assert not c['discourse'].get('activeSourceInvestigation');assert any(r['conclusion']['predicate']=='trust' for r in c['knowledge']['rules']);print('evidence investigation selective retraction passed')
 print('PASS: independent learned records survive unrelated source withdrawals; source-specific refutation, preferences, private state, strategy experience and active query proof dependencies are withdrawn or restored exactly.')
finally:p.stdin.close();p.wait()
