#!/usr/bin/env python3
"""Recover exact human message spans from original Wiki discussion material.
The dataset's platform signature/time attribution had inadvertently survived
normalization. Do not edit human opinions, claims, topics, or words: only
remove reliably identifiable trailing platform attribution, preserving exact
raw span hashes and the immutable existing source ledger. No generated reply.
"""
import argparse,collections,hashlib,json,pathlib,re,struct,unicodedata
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--fitting',type=pathlib.Path,required=True,help='Exact immutable admitted fitting source file')
p.add_argument('--fitting-sha256',required=True)
p.add_argument('--native-checkpoint',type=pathlib.Path,required=True,help='Native checkpoint identity; only header digests are consulted')
p.add_argument('--protected-ledger-root',type=pathlib.Path,required=True,help='Original selection/holdout provenance; hashes used only for exclusion')
p.add_argument('--source-prefix',required=True,help='Explicit original discussion source provenance family; not content topics')
p.add_argument('--output',type=pathlib.Path,required=True)
args=p.parse_args();base=args.protected_ledger_root;out=args.output;out.mkdir(parents=True,exist_ok=False)
def sha(x):return hashlib.sha256(x if isinstance(x,bytes) else x.encode()).hexdigest()
def norm(s):return ' '.join(unicodedata.normalize('NFKC',s).casefold().split())
raw=args.fitting.read_bytes();assert sha(raw)==args.fitting_sha256,"Original fitting source identity changed";rows=json.loads(raw);del raw
# Immutable numerical inventory (source and text hash metadata only).
with args.native_checkpoint.open('rb') as f:h,n=struct.unpack_from('<QQ',f.read(24),8);identity=json.loads(f.read(h))
known=set(identity['source_text_digests']);protected=set();protected_groups=set();ledgers=0
for p in base.rglob('*.json'):
 if out in p.parents or p.stat().st_size>100_000_000 or not any(k in p.name.lower() for k in ('selection','reserved','heldout','preference')):continue
 try:v=json.loads(p.read_bytes())
 except (ValueError,OSError):continue
 if isinstance(v,dict):v=v.get('rows',v.get('examples',[]))
 if not isinstance(v,list):continue
 ledgers+=1
 for r in v:
  if not isinstance(r,dict):continue
  if isinstance(r.get('source'),str):protected_groups.add(r['source'])
  for field in ('text','preferred','alternative','response','answer','prefix','prompt','current'):
   t=r.get(field)
   if isinstance(t,str):protected.add(sha(norm(t)));protected.update(sha(norm(line)) for line in t.splitlines() if line.strip())
# Exact observed date/time/zone signature, anchored at the end of one
# original human comment. Never remove a date mentioned in the middle.
months=r'janv(?:ier)?|f[ée]vr(?:ier)?|mars|avr(?:il)?|mai|juin|jun|juil(?:let)?|ao[uû]t|sept(?:embre)?|oct(?:obre)?|nov(?:embre)?|d[ée]c(?:embre)?'
stamp=re.compile(r'(?i)\b\d{1,2}\s+(?:'+months+r')\.?\s+\d{4}(?:\s+à)?\s+\d{1,2}:\d{2}\s*\((?:CET|CEST|UTC|GMT)\)\s*[.!]?\s*$')
marker=re.compile(r'(?i)\s*\((?:discuter|discussion|d|contrib(?:utions?)?)\)\s*$')
# A preceding human username is removed only if it has an actual visible
# signature delimiter and one unambiguous username-shaped trailing token.
# Otherwise keep it; never erase uncertain human message content.
user=re.compile(r'(?s)(?P<delimiter>\n|[.!?]\s+|\s+[—–-]{1,3}\s*)(?P<name>[^\s.!?()]{1,64})\s*$')
roles=re.compile(r'(?m)^\[(?:user|assistant|owner-language)\]$')
def clean_message(s):
 m=stamp.search(s)
 if m is None:return s,None
 start=m.start();before=s[:start].rstrip();tag=marker.search(before)
 if tag:start=tag.start();previous=s[:start].rstrip();name=user.search(previous)
 else:previous=s[:start].rstrip();name=None
 if name is not None:start=name.start('name')
 # Preserve exact prefix bytes; only trailing whitespace in the removed
 # attribution is included in the discarded span.
 text=s[:start].rstrip();cut=len(text)
 if len(text)<32 or len(text.split())<6:return s,None
 if text==s:return s,None
 return text,{'actualOriginalMessageSha256':sha(s),'actualHumanSpanByteRange':[0,len(text.encode())],'actualHumanSpanSha256':sha(text),'actualRemovedPlatformAttributionSha256':sha(s[cut:]),'actualRemovedPlatformAttributionBytes':len(s[cut:].encode()),'actualExplicitSignatureMarkerPresent':tag is not None,'actualUnambiguousDelimitedUsernameRemoved':name is not None}
def clean_prefix(prefix):
 markers=list(roles.finditer(prefix));out=[];at=0;edits=[]
 for i,m in enumerate(markers):
  end=markers[i+1].start() if i+1<len(markers) else len(prefix)
  out.append(prefix[at:m.end()]);seg=prefix[m.end():end];
  if not seg.strip('\n'):out.append(seg);at=end;continue
  leading=len(seg)-len(seg.lstrip('\n'));trailing=len(seg)-len(seg.rstrip('\n'));core=seg[leading:len(seg)-trailing if trailing else len(seg)]
  clean,e=clean_message(core)
  if e:edits.append({'actualOriginalRoleOrdinal':i,'actualOriginalRoleMarker':m.group(0),**e})
  out.append(seg[:leading]+clean+(seg[len(seg)-trailing:] if trailing else ''));at=end
 if not markers:return prefix,[]
 return ''.join(out)+prefix[at:],edits
# Current active roots/record identities are the original source authority.
byroot=collections.defaultdict(lambda:[set(),set()]);known_records=set()
for row in rows:
 byroot[row['source']][0].add(row['record']);byroot[row['source']][1].add(row['prefix']);known_records.add((row['source'],row['record']))
new=[];attribution=[];target_seen=set();content_seen=set();stats=collections.Counter();kindrows=collections.Counter();signature_samples=0
for row in rows:
 if not row['source'].startswith(args.source_prefix) or row['source'] in protected_groups:continue
 target,target_edit=clean_message(row['text'])
 if target_edit is None:continue
 signature_samples+=1;prefix,prefix_edits=clean_prefix(row['prefix'])
 if sha(target) in known or sha(norm(target)) in protected or sha(target) in target_seen:stats['existing_or_protected_target']+=1;continue
 # Preserve original history/current role meaning, and the actual new byte
 # boundary after removing metadata from each exact original role segment.
 k=row['context_kind'];history='|original-history-current-boundary/1|' in k
 owner=k.startswith('public-human-original-owner-language');kind='public-human-original-clean-owner-language' if owner else 'public-human-original-clean-multiturn-discussion' if history else 'public-human-original-clean-discussion'
 kind+=('|original-history-current-boundary/1' if history else '')+'|matched-current-role-baseline/1'
 old_record=row['record'].split('#original-history-boundary:',1)[0];record=old_record+'#verified-human-message-span:'+sha(row['record']+'\0'+prefix+'\0'+target)[:24]
 if history:
  pos=prefix.rfind('\n[user]\n')
  if pos<=0:stats['unresolved_history_boundary']+=1;continue
  record+=f'#original-history-boundary:{len(prefix[:pos].encode())}'
 if (row['source'],record) in known_records:stats['existing_record']+=1;continue
 if not owner and sha(prefix) in known and prefix not in byroot[row['source']][1]:stats['prior_cross_group_context']+=1;continue
 if sha(norm(prefix)) in protected or any(sha(norm(line)) in protected for line in prefix.splitlines() if len(line)>30):stats['protected_context']+=1;continue
 parts=[prefix.encode(),target.encode()];content=sha(b''.join(len(x).to_bytes(8,'little')+x for x in parts))
 if content in known or content in content_seen:stats['duplicate_content']+=1;continue
 new.append({'source':row['source'],'record':record,'prefix':prefix,'text':target,'language':'fr','context_kind':kind});target_seen.add(sha(target));content_seen.add(content);kindrows[kind]+=1
 attribution.append({'source':row['source'],'originalRecord':row['record'],'newRecord':record,'actualOriginalFittingTargetSha256':sha(row['text']),'actualOriginalFittingPrefixSha256':sha(row['prefix']),'actualExactHumanTargetSpan':target_edit,'actualOriginalPrefixRoleSpanEdits':prefix_edits,'actualNewHumanTargetSha256':sha(target),'actualNewHumanPrefixSha256':sha(prefix),'sourceLicense':'Wikipedia CC BY-SA; original source page/revision attribution retained by exact original root and record identity','actualPreviouslyAcquiredSourceNotRewritten':True})
assert new and len(new)==len(target_seen)==len(content_seen)
prepared=len(new);eligible=[];evidence=[];format_omissions=collections.Counter();original={(r['source'],r['record']):r for r in rows}
platform_metadata=re.compile(r'\(discuter\)|\(CEST\)|\(CET\)|\(UTC\)|\b\d{1,2}:\d{2}\s*\(',re.I)
for r,a in zip(new,attribution):
 old=original[(a['source'],a['originalRecord'])];assert old['text'].startswith(r['text'])
 closing=next((x for x in ('\n[assistant]\n','\n[owner-language]\n') if old['prefix'].endswith(x)),None)
 if closing is None or not r['prefix'].endswith(closing):format_omissions['unresolved_exact_role_boundary']+=1;continue
 if platform_metadata.search(r['text']) or platform_metadata.search(r['prefix']):format_omissions['remaining_platform_attribution']+=1;continue
 eligible.append(r);evidence.append(a)
assert eligible and len(eligible)==len(evidence)
fit=out/'fit.json';fit.write_text(json.dumps(eligible,ensure_ascii=False,separators=(',',':'))+'\n');(out/'original-human-span-attribution.json').write_text(json.dumps(evidence,ensure_ascii=False,indent=2)+'\n')
manifest={'schema':'asterion.control.original-human-dialogue-span-quality-acquisition/1','actualImmutablePriorFittingSourceSha256':args.fitting_sha256,'actualOriginalTrailingMetadataCandidateRows':signature_samples,'actualPreparedCandidateSpans':prepared,'actualNewExactHumanUtteranceSpans':len(eligible),'actualNewSourceGroups':0,'actualExistingOriginalGroupsExtended':len({r['source'] for r in eligible}),'actualNewTargetBytes':sum(len(r['text'].encode()) for r in eligible),'actualProtectedLedgersHashExclusionOnly':ledgers,'actualNewKindRows':dict(collections.Counter(r['context_kind'] for r in eligible)),'actualOmissions':dict(stats),'actualFormatQualificationOmissions':dict(format_omissions),'actualNewFitSourceSha256':sha(fit.read_bytes()),'actualRetainedExactOriginalRoleBoundaries':True,'actualRecognizablePlatformSignatureOrTimestampMatchesInNewTargetAndPrefix':0,'actualOriginalHumanWordsNotGeneratedOrRewritten':True,'actualOnlyRecognizedTrailingPlatformAttributionRemoved':True,'actualPreviousSourceLedgerPreserved':True,'actualProtectedAnswersUsedForLearning':False,'actualCorpusAdmissionIsNotAcquiredCompetence':True};(out/'manifest.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n');print(json.dumps(manifest,ensure_ascii=False))
