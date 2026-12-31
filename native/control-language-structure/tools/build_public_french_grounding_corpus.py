#!/usr/bin/env python3
"""Original human French comprehension pairs; exact evidence-span supervision.

The PIAF publisher's training file is frozen by byte identity. Article groups
are disjoint, and the previous fitting/selection inventory is exclusion-only.
No protected evaluation outcomes, synthetic responses, external model or
invented question/answer is consumed. The source remains separate from claims
of independently established world truth or ordinary conversation competence.
"""
import argparse, collections, hashlib, json, pathlib, struct
import pyarrow.parquet as pq
REV='bda8c063bc7297180796cd835d1974c0bc71c521'
PIN='868b00642fd947182dd406becee1f7981c4ab69c2dc78ee5f0e6e7a42d98ebad'
CARD='81618efb85c5cd312c4ec3b642252faba51e3d3657700282e8eef45d6b885c19'
H=lambda b:hashlib.sha256(b).hexdigest()
S=lambda t:H(t.encode('utf-8'))

def inventory(row):
 a,b=row['prefix'].encode(),row['text'].encode()
 return {H(a),H(b),H(struct.pack('<Q',len(a))+a+struct.pack('<Q',len(b))+b)}

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('source',type=pathlib.Path);p.add_argument('source_card',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--prior-study',type=pathlib.Path,action='append',default=[]);a=p.parse_args()
 assert hashlib.file_digest(a.source.open('rb'),'sha256').hexdigest()==PIN and H(a.source_card.read_bytes())==CARD
 prior=set();groups=set();manifests=[]
 for study in a.prior_study:
  raw=(study/'manifest.json').read_bytes();m=json.loads(raw);manifests.append(H(raw))
  for part in ('fit','selection'):
   data=(study/(part+'.json')).read_bytes();assert H(data)==m['partitions'][part]['sha256']
   for r in json.loads(data):prior.update(inventory(r));groups.add(r['source'])
 candidates=collections.defaultdict(list);rejected=collections.Counter();original=0;attribution={}
 for batch in pq.ParquetFile(a.source).iter_batches(batch_size=512,columns=['id','title','context','question','answers']):
  for obj in batch.to_pylist():
   original+=1;title,context,question=obj['title'],obj['context'],obj['question'];answer=obj['answers'];source='piaf:'+REV+':'+S(title)
   if source in groups:rejected['prior_article_group']+=1;continue
   if not context.strip() or not question.strip():rejected['missing_original_context']+=1;continue
   spans=[(start,text)for start,text in zip(answer['answer_start'],answer['text'])if isinstance(start,int)and start>=0 and isinstance(text,str)and text.strip() and context[start:start+len(text)]==text]
   if not spans:rejected['invalid_original_answer_span']+=1;continue
   start,text=spans[0];prefix='\n[reference]\n'+context+'\n\n[user]\n'+question+'\n\n[assistant]\n'
   row={'source':source,'record':str(obj['id'])+':'+S(context)+':'+str(start)+':'+str(start+len(text)),'prefix':prefix,'text':text,'language':'fr','context_kind':'human-original-document-question-answer-extractive|matched-current-role-baseline/1'}
   if prior&inventory(row):rejected['prior_exact_content']+=1;continue
   attribution[source]=title;candidates['selection'if int(S(title)[:8],16)%9==0 else 'fit'].append(row)
 result={};partitions={};seen=set(prior);a.output.mkdir(exist_ok=False)
 for part in ('fit','selection'):
  admitted=[];local=set()
  for row in sorted(candidates[part],key=lambda r:S(r['source']+'|'+r['record'])):
   keys=inventory(row);occurrence=S(row['prefix']+'\0'+row['text'])
   if occurrence in local or keys&seen:rejected['duplicate_or_partition_overlap']+=1;continue
   local.add(occurrence);admitted.append(row)
  for row in admitted:seen.update(inventory(row))
  raw=json.dumps(admitted,ensure_ascii=False,separators=(',',':')).encode();(a.output/(part+'.json')).write_bytes(raw);result[part]=admitted
  partitions[part]={'sha256':H(raw),'rows':len(admitted),'targetBytes':sum(len(z['text'].encode())for z in admitted),'sourceTrees':len(set(z['source']for z in admitted)),'languages':{'fr':len(admitted)}}
 assert {r['source']for r in result['fit']}.isdisjoint(r['source']for r in result['selection']);assert all(partitions[k]['rows']>0 for k in partitions)
 source_titles={k:v for k,v in attribution.items()if any(r['source']==k for part in result.values()for r in part)}
 attr=json.dumps(source_titles,ensure_ascii=False,sort_keys=True).encode();(a.output/'original-article-attribution.json').write_bytes(attr)
 manifest={'schema':'asterion.control.original-french-grounded-language-acquisition/1','source':'https://huggingface.co/datasets/AgentPublic/piaf/tree/'+REV,'publisherSourceSha256':PIN,'publisherCardSha256':CARD,'publisherDeclaredLicense':'MIT','underlyingFrenchWikipediaArticleAttributionSha256':H(attr),'underlyingWikipediaSourceLicense':'CC-BY-SA; retain article attribution and publisher source','originalPublisherTrainRows':original,'priorStudyManifestSha256':manifests,'partitions':partitions,'exactOriginalAnswerSpansVerified':True,'actualPublisherEvaluationPartitionsOpened':False,'actualPriorEvaluationOutcomesOpened':False,'sourceMaterialNotIndependentlyEstablishedWorldTruth':True,'ordinaryConversationCompetenceNotEstablishedByExtractiveSupervision':True,'excluded':dict(rejected)}
 (a.output/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2));print(json.dumps(manifest,ensure_ascii=False,indent=2))

if __name__=='__main__':main()
