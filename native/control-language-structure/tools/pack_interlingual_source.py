#!/usr/bin/env python3
"""Deterministically shard native-acquired original lexical source maps.
No external model, lexical mappings or learned parameters are created here.
The Rust acquisition has already performed exact shared ILI/POS joins.
"""
import argparse,gzip,hashlib,json
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('source',type=Path);ap.add_argument('assets',type=Path);ap.add_argument('--parallel-evidence',type=Path);a=ap.parse_args();a.assets.mkdir(parents=True,exist_ok=True)
def sha(b):return hashlib.sha256(b).hexdigest()
def enc(v):return json.dumps(v,ensure_ascii=False,separators=(',',':'),sort_keys=True).encode()
orig=json.loads((a.assets/'original-lexical-bank-manifest.json').read_text());english={}
# Independently recover the actual English lexical sense binding for evaluating
# separately acquired original parallel-corpus candidates; no result trains the
# dictionary source index. The packed source bytes and each shard are verified.
if a.parallel_evidence:
 parts=[(a.assets/p['file']).read_bytes() for p in orig['parts']];assert all(sha(b)==p['sha256'] for b,p in zip(parts,orig['parts']))
 for name,row in orig['buckets'].items():
  if not name.startswith('lexemes:'):continue
  compressed=parts[row['part']][row['offset']:row['offset']+row['bytes']];assert sha(compressed)==row['sha256'];source=json.loads(gzip.decompress(compressed));english.update({k:v.get('senses',[]) for k,v in source.items()})
source_paths={'fr':('https://raw.githubusercontent.com/omwn/omw-data/406bf83b3c507a3d1f26e88252d5d66893fd36bf/wns/fra/wn-data-fra.tab','fr-LICENSE.txt'),'ja':('https://raw.githubusercontent.com/omwn/omw-data/406bf83b3c507a3d1f26e88252d5d66893fd36bf/wns/jpn/wn-data-jpn.tab','ja-LICENSE.txt'),'de':('https://raw.githubusercontent.com/hdaSprachtechnologie/odenet/8ba741223048c28f67d4c38560ea4c0ee89568bb/odenet/wordnet/deWordNet.xml','de-LICENSE.txt')}
pack_parts={}
manifest={'schema':'asterion.control.native-interlingual-source-pack/1','originalEnglishArchiveSha256':orig['originalArchiveSha256'],'bucketCount':64,'languages':{},'roleEquivalenceQualified':False,'generalTranslationQualified':False,'externalModel':False}
for lang in ['fr','de','ja']:
 d=json.loads((a.source/f'{lang}-acquired-lexicon.json').read_text());assert d['schema']=='asterion.control.native-interlingual-source-lexicon/1' and d['englishOriginalArchiveSha256']==orig['originalArchiveSha256'];assert not d['externalModel'];parts=[bytearray()];buckets={}
 for direction in ['forward','inverse']+(['unmapped'] if d.get('perLemmaOriginalSourceCoverageRecorded')else []):
  rows=[{} for _ in range(64)]
  for key,val in d['unmappedOriginalSenseRowsByLemma' if direction=='unmapped' else direction].items():rows[hashlib.sha256(key.encode()).digest()[0]%64][key]=val
  for i,row in enumerate(rows):
   raw=enc(row);gz=gzip.compress(raw,compresslevel=9,mtime=0);assert len(gz)<=2*1024*1024
   if len(parts[-1])+len(gz)>2*1024*1024:parts.append(bytearray())
   buckets[f'{direction}:{i}']={'part':len(parts)-1,'offset':len(parts[-1]),'bytes':len(gz),'decodedBytes':len(raw),'sha256':sha(gz),'keys':len(row)};parts[-1].extend(gz)
 part_rows=[];file_names=[];combined=hashlib.sha256()
 for i,packed in enumerate(parts):
  file=f'native-interlingual-{lang}-{i:03}.bin';(a.assets/file).write_bytes(packed);file_names.append(file);combined.update(packed);part_rows.append({'file':file,'bytes':len(packed),'sha256':sha(packed)})
 pack_parts[lang]=file_names;licname=f'native-interlingual-{lang}-LICENSE'+('.html' if lang=='fr' else '.txt');lic=(a.source/source_paths[lang][1]).read_bytes();(a.assets/licname).write_bytes(lic)
 record={k:v for k,v in d.items() if k not in ('forward','inverse','unmappedOriginalSenseRowsByLemma')};record.update({'parts':part_rows,'bytes':sum(len(v)for v in parts),'sha256':combined.hexdigest(),'buckets':buckets,'sourceUrl':source_paths[lang][0],'originalLicenseFile':licname,'originalLicenseSha256':sha(lic),'componentLicense':d['originalSource']['license'],'sourceCiliMappingUrl':'https://raw.githubusercontent.com/globalwordnet/cili/a895d7ecb18019dda3443f98901e59d81ce8722b/ili-map-pwn30.tab'})
 if a.parallel_evidence:
  p=json.loads((a.parallel_evidence/f'en-{lang}-role-acquisition.json').read_text());results=[];posmap={'NOUN':'n','PROPN':'n','VERB':'v','ADJ':'a','ADV':'r','n':'n','v':'v','a':'a','s':'a','r':'r'}
  for row in p['correspondences']:
   # Candidate evidence is independently frozen and checked on original PUD
   # heldout documents. No dictionary source parameters update from it.
   if row.get('status')!='source-disjoint-structural-correspondence-hypothesis':continue
   source=row.get('sourceLemma');target=row.get('targetLemma');part=posmap.get(row.get('sourcePartOfSpeech'),None)
   if not source or not target:continue
   en={v['synset'] for v in english.get(source.lower(),[]) if not part or posmap.get(v.get('pos'))==part};foreign=d['forward'].get(target.lower().replace('_',' '),[]);target_ids={sid for v in foreign if not part or v['partOfSpeech']==part for sid in v['englishSourceSynsets']};shared=sorted(en&target_ids)
   results.append({'source':source,'target':target,'partOfSpeech':part,'sourceSenseAvailable':bool(en),'targetSenseAvailable':bool(target_ids),'exactSharedSourceSynsets':shared})
  available=sum(x['sourceSenseAvailable'] and x['targetSenseAvailable'] for x in results);shared=sum(bool(x['exactSharedSourceSynsets'])for x in results)
  record['independentFrozenParallelCorpusComparison']={'candidates':len(results),'bothSourceLexiconsAvailable':available,'sharedExactSenseCandidates':shared,'notGeneralTranslationAccuracy':True,'parametersUpdated':False,'results':results,'sourceOriginalSha256':p['sourceOriginalSha256'],'targetOriginalSha256':p['targetOriginalSha256']}
 manifest['languages'][lang]=record;print(lang,'bytes',sum(len(v)for v in parts),'indexed parts',len(parts),'max decoded shard',max(row['decodedBytes']for row in buckets.values()),record.get('independentFrozenParallelCorpusComparison',{}).get('sharedExactSenseCandidates'))
lic=(a.source/'cili-LICENSE.txt').read_bytes();(a.assets/'native-interlingual-CILI-LICENSE.txt').write_bytes(lic);manifest['ciliLicenseSha256']=sha(lic);manifest['ciliLicenseFile']='native-interlingual-CILI-LICENSE.txt';manifest['revision']=sha(enc(manifest));(a.assets/'native-interlingual-manifest.json').write_bytes(enc(manifest))

parts_source=['// Deterministic generated original-source lexical data part index; no model weights.']
for lang,files in pack_parts.items():parts_source.append('pub static '+lang.upper()+': &[&[u8]] = &[ '+', '.join('include_bytes!(\"../assets/'+f+'\")' for f in files)+' ];')
(a.assets.parent/'src'/'native-interlingual-parts.rs').write_text('\n'.join(parts_source)+'\n')
for lang in pack_parts:
 old=a.assets/f'native-interlingual-{lang}.bin'
 if old.exists():old.unlink()
