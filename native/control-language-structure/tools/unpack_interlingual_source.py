#!/usr/bin/env python3
"""Recover complete editable per-language native-acquired lexical data from
licensed source packs, verifying original pack and each shard integrity."""
import argparse,gzip,hashlib,json
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument('assets',type=Path);ap.add_argument('output',type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
def sha(b):return hashlib.sha256(b).hexdigest()
m=json.loads((args.assets/'native-interlingual-manifest.json').read_text())
for lang,entry in m['languages'].items():
 parts=[(args.assets/r['file']).read_bytes() for r in entry['parts']];assert all(sha(data)==r['sha256'] and len(data)==r['bytes'] for data,r in zip(parts,entry['parts']));assert sha(b''.join(parts))==entry['sha256'];forward={};inverse={};unmapped={}
 for k,b in entry['buckets'].items():
  data=parts[b['part']];raw=data[b['offset']:b['offset']+b['bytes']];assert sha(raw)==b['sha256'];plain=gzip.decompress(raw);assert len(plain)==b['decodedBytes'];rows=json.loads(plain);assert len(rows)==b['keys'];(forward if k.startswith('forward:')else inverse if k.startswith('inverse:')else unmapped).update(rows)
 output={k:v for k,v in entry.items() if k not in ('parts','bytes','sha256','buckets','sourceUrl','originalLicenseFile','originalLicenseSha256','componentLicense','sourceCiliMappingUrl','independentFrozenParallelCorpusComparison')};output.update({'forward':forward,'inverse':inverse});
 if entry.get('perLemmaOriginalSourceCoverageRecorded'):output['unmappedOriginalSenseRowsByLemma']=unmapped
 (args.output/f'{lang}-acquired-lexicon.json').write_text(json.dumps(output,ensure_ascii=False,indent=2));lic=args.assets/entry['originalLicenseFile'];assert sha(lic.read_bytes())==entry['originalLicenseSha256'];(args.output/lic.name).write_bytes(lic.read_bytes())
