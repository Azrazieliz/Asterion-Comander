#!/usr/bin/env python3
"""Fit-only source narrative prototype retrieval. Original held labels and
narratives assess transfer after the prototype selection is frozen.
No stored original test narratives or test images enter the bank."""
import argparse,pathlib,json,sys,hashlib,collections,numpy as np,re
def sha(x):return hashlib.sha256(x).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('fitted',type=pathlib.Path);p.add_argument('parity',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('--profiles',type=int,default=2048);p.add_argument('--native-reference',type=pathlib.Path);a=p.parse_args()
 sys.path.insert(0,str(a.source));from fit_original_visual_narrative_alignment import text_matrix,unit
 manifest=(a.source/'narrative-expanded-source/manifest.json').read_bytes();records=json.loads(manifest)['records'];fit={id for id,r in records.items()if r['partition']=='fit'}
 validated=(a.source/'validation-localized-narrative-captions.jsonl');captions={}
 for line in validated.open():
  row=json.loads(line);uid=str(row.get('image_id'));caption=row.get('caption')
  if uid in fit and isinstance(caption,str)and caption.strip()and uid not in captions:captions[uid]=caption
 assert set(captions)==fit
 # Original source verified classes stratify initial memory; size is a
 # replaceable packed resource profile, not a fixed reasoning vocabulary.
 strata=collections.defaultdict(list)
 for uid in fit:
  labels=tuple(sorted(k for k,v in records[uid]['labels'].items()if v==1));strata[labels].append(uid)
 for labels,ids in strata.items():ids.sort(key=lambda i:sha(('control.photo-narrative-prototype/1:'+i).encode()))
 ids=[];groups=sorted(strata,key=lambda key:sha(str(key).encode()))
 while len(ids)<min(a.profiles,len(fit)):
  for k in groups:
   if strata[k] and len(ids)<a.profiles:ids.append(strata[k].pop())
 weights=np.load(a.fitted/'alignment-joint.npz');assessment=json.load(open(a.fitted/'assessment.json'));assert assessment['sourceManifestSha256']==sha(manifest)
 rows=[(id,'fit',None,captions[id],None)for id in ids];text,_=text_matrix(rows,weights['idf']);embedding=unit(text@weights['textW'])[0]
 quantized=np.clip(np.rint(embedding*127),-127,127).astype(np.int8)
 packed=quantized.tobytes();metadata=[{'sourceImageId':id,'sourceNarrative':captions[id],'sourceNarrativeSha256':sha(captions[id].encode()),'sourcePositiveClassIds':[k for k,v in records[id]['labels'].items()if v==1]}for id in ids]
 a.out.mkdir(exist_ok=True,parents=True)
 (a.out/'original-narrative-prototypes.i8').write_bytes(packed)
 meta=(json.dumps(metadata,ensure_ascii=False,separators=(',',':'))+'\n').encode();(a.out/'original-narrative-prototypes.json').write_bytes(meta)
 base={'schema':'asterion.control.owned-visual-narrative-prototype-bank/1','prototypeCount':len(ids),'vectorDimensions':96,'sourceManifestSha256':sha(manifest),'sourceCaptionSha256':sha(validated.read_bytes()),'fittedModelSha256':assessment['modelSha256'],'packedVectorsSha256':sha(packed),'prototypeMetadataSha256':sha(meta),'quantization':'round(unit_embedding*127)','fitOnly':True,'externalModel':False,'originalNarrativesSource':'https://google.github.io/localized-narratives/index.html'}
 (a.out/'prototype-selection-frozen.json').write_text(json.dumps(base,sort_keys=True,indent=2))
 held=json.loads(a.parity.read_text());assert {r['id']for r in held['rows']}.isdisjoint(ids)
 # Grounded transfer uses held verified human labels, not the same embedding
 # score used to rank. Compare class overlap and lexical correspondence to
 # a deterministic fit-only same-capacity baseline.
 q=np.array([r['image']for r in held['rows']],np.float32);rank=np.argsort(-(q@quantized.astype(np.float32).T),axis=1)[:,:5]
 dense=np.argmax(q@embedding.T,axis=1)
 stop={'a','an','the','is','are','and','of','to','in','on','this','there','it','at','with','that','can','see','we','as','image','picture','some','have','has','for','from','by','be'}
 def words(s):return set(re.findall('[a-z0-9]+',s.lower()))-stop
 def overlap(a,b):return len(a&b)/max(1,len(a|b))
 metrics=collections.defaultdict(float)
 for i,row in enumerate(held['rows']):
  actual={k for k,v in records[row['id']]['labels'].items()if v==1};word=words(row['caption'])
  baseline=int(sha(('original-source-fixed-baseline:'+row['id']).encode())[:8],16)%len(ids)
  for kind,idx in [('retrieved',int(rank[i,0])),('baseline',baseline)]:
   predicted=set(metadata[idx]['sourcePositiveClassIds']);metrics[kind+'KnownPositiveJaccard']+=overlap(actual,predicted);metrics[kind+'NarrativeContentJaccard']+=overlap(word,words(metadata[idx]['sourceNarrative']));metrics[kind+'KnownClassIntersection']+=bool(actual&predicted)
  metrics['quantizedTop1Agreement']+=int(rank[i,0]==dense[i])
 metrics={k:v/len(held['rows'])for k,v in metrics.items()}
 qualified=metrics['retrievedKnownPositiveJaccard']>metrics['baselineKnownPositiveJaccard'] and metrics['retrievedNarrativeContentJaccard']>metrics['baselineNarrativeContentJaccard'] and metrics['quantizedTop1Agreement']>=.90
 result={**base,'heldPhotos':len(held['rows']),'heldParametersUpdated':False,'heldOpenedAfterSelectionFrozen':True,'metrics':metrics,'qualifiedAsSourceAnalogueRanking':qualified,'generalVisualQualified':False,'retrievedNarrativesAssertedAsCurrentSceneTruth':False}
 (a.out/'original-narrative-prototype-assessment.json').write_text(json.dumps(result,sort_keys=True,indent=2)+'\n');print(json.dumps(result),flush=True)
 if a.native_reference is not None:
  for i,row in enumerate(held['rows']):row['prototypeIndex']=int(rank[i,0])
  a.native_reference.write_text(json.dumps(held,ensure_ascii=False))
if __name__=='__main__':main()
