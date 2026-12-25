"""Acquire reusable additive coordination productions from original UD EWT.
Generalize shared-subject list syntax independently of argument valency.
Only exact observed marker/punctuation schedules, source witnesses and
lengths enter the profile, never example lexical content or reply strings."""
import argparse,collections,hashlib,json
from pathlib import Path
sha=lambda v:hashlib.sha256(v).hexdigest()
emit=lambda v:json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':')).encode()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('source',type=Path);ap.add_argument('profile',type=Path);a=ap.parse_args();raw=a.source.read_bytes();assert sha(raw)=='fa6b2c9fc048273ee52f9609bcdc5880df366b6b72847e01a353259ea78c2a37'
 groups={s:collections.defaultdict(list)for s in ('fit','held')};all_docs={s:set()for s in groups};all_candidates=collections.Counter()
 for sent in raw.decode().split('\n\n'):
  lines=sent.splitlines();sid=next((x.split(' = ',1)[1]for x in lines if x.startswith('# sent_id = ')),None)
  if not sid:continue
  doc=sid.rsplit('-',1)[0];side='held'if hashlib.sha256(doc.encode()).digest()[0]%5==0 else'fit';all_docs[side].add(doc)
  tokens={int(x.split('\t')[0]):x.split('\t')for x in lines if x and not x.startswith('#')and x.split('\t')[0].isdigit()}
  child=lambda n,rel:[r for r in tokens.values()if r[6]==n[0]and r[7]==rel]
  for head in tokens.values():
   if head[3]!='VERB' or len(child(head,'nsubj'))!=1:continue
   cons=sorted([r for r in child(head,'conj')if r[3]=='VERB'],key=lambda x:int(x[0]))
   if len(cons)<2 or len(cons)>5 or any(int(r[0])<int(head[0])or child(r,'nsubj')for r in cons):continue
   all_candidates[side]+=1;parts=[]
   for r in cons:
    markers=child(r,'cc');punct=child(r,'punct')
    if len(markers)>1 or any(p[1]!=','for p in punct):break
    words=[]
    # UD attaches a list comma/marker to its own conjunct. Verify actual
    # source ordering before acquiring a reusable separator production.
    if any(int(p[0])>=int(r[0])for p in punct+markers):break
    for p in sorted(punct+markers,key=lambda x:int(x[0])):words.append(p[1].lower())
    parts.append(' '.join(words))
   if len(parts)!=len(cons)or parts[-1]not in ('and',', and')or any(p not in (',','and')for p in parts[:-1]):continue
   # Only uniform additive recurrence is transferable to an arbitrary
   # number of clauses; not adversative/disjunctive or mixed speech acts.
   if len(set(parts[:-1]))!=1:continue
   family=parts[0]+' -> '+parts[-1]
   groups[side][family].append({'document':doc,'sentence':sid,'headToken':int(head[0]),'conjunctTokens':[int(r[0])for r in cons],'clauseCount':1+len(cons),'separatorSchedule':parts})
 def pack(groups):
  return {k:{'occurrences':len(v),'documents':len({r['document']for r in v}),'observedLengths':dict(collections.Counter(r['clauseCount']for r in v)),'originalSourceWitnesses':v[:40]}for k,v in sorted(groups.items())}
 assert all_docs['fit'].isdisjoint(all_docs['held']);p={'schema':'asterion.control.original-nary-additive-coordination/1','originalSourceSha256':sha(raw),'originalSourceCommit':'491be069d36e378f67c29f183699eea88308ea42','originalSourceUrl':'https://raw.githubusercontent.com/UniversalDependencies/UD_English-EWT/491be069d36e378f67c29f183699eea88308ea42/en_ewt-ud-train.conllu','attribution':'Universal Dependencies English-EWT contributors; CC BY-SA 4.0','originalDocumentDisjoint':True,'fitOriginalDocuments':len(all_docs['fit']),'heldOriginalDocuments':len(all_docs['held']),'allObservedMultiVerbSharedSubjectCandidates':dict(all_candidates),'fitProductions':pack(groups['fit']),'heldoutProductionOccurrences':pack(groups['held']),'noOriginalLexicalProseRetained':True,'noExternalModel':True}
 p['revision']=sha(emit(p));a.profile.write_bytes(emit(p));print({k:{'fit':v['occurrences'],'fitDocs':v['documents'],'held':p['heldoutProductionOccurrences'].get(k,{}).get('occurrences',0),'lengths':v['observedLengths']}for k,v in p['fitProductions'].items()})
if __name__=='__main__':main()
