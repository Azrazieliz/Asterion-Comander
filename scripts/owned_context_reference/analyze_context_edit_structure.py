#!/usr/bin/env python3
"""Fit-only source alignment diagnostics for multi-edit transduction.
No held labels are opened. Exact question tokens retained by dynamic
programming; complete provenance for each nonshared target span."""
import argparse,pathlib,json,collections,hashlib
from fit_context_reference_model import tokenize
def tokens(s):return tuple(t for t,_ in tokenize(s))
def align(a,b):
 n,m=len(a),len(b);d=[[0]*(m+1)for _ in range(n+1)]
 for i in range(n-1,-1,-1):
  for j in range(m-1,-1,-1):
   d[i][j]=(1+d[i+1][j+1]) if a[i]==b[j] else max(d[i+1][j],d[i][j+1])
 i=j=0;edits=[];start=None
 while i<n or j<m:
  if i<n and j<m and a[i]==b[j]:
   if start is not None:edits.append((start[0],i,b[start[1]:j]));start=None
   i+=1;j+=1;continue
  if start is None:start=(i,j)
  if i<n and (j==m or d[i+1][j]>=d[i][j+1]):i+=1
  else:j+=1
 if start is not None:edits.append((start[0],i,b[start[1]:j]))
 return edits
def source_span(h,phrase):return not phrase or any(any(tuple(turn[i:i+len(phrase)])==phrase for i in range(len(turn)-len(phrase)+1)) for turn in h)
def run(rows):
 counts=collections.Counter();operations=collections.Counter();lexical=collections.Counter();examples=0
 for r in rows:
  q=tokens(r['Question']);a=tokens(r['Rewrite']);h=[tokens(t)for t in r['History'][2:]]
  es=align(q,a);counts['questions']+=1;counts['edits-'+str(len(es))]+=1
  chunks=[source_span(h,v)for _,_,v in es];source_words={t for turn in h for t in turn}
  counts['allEditsExactSourceCopy']+=all(chunks);counts['allMultiEditsExactSourceCopy']+=len(es)>1 and all(chunks)
  counts['oneEditExactSourceCopy']+=len(es)==1 and all(chunks)
  counts['allTargetTermsAvailableInQuestionOrContext']+=set(a)<=set(q)|source_words
  for (i,j,v),copied in zip(es,chunks):
   operations['total']+=1;operations['copied']+=copied;operations['deletion']+=not v
   if not copied:
    operations['noncopy']+=1
    for term in v:
     if term not in source_words and term not in q:lexical[term]+=1
 return {'counts':dict(counts),'operations':dict(operations),'uniqueUnseenAddedLexicalTerms':len(lexical),'fitUnseenAddedTermFrequencySummary':{'once':sum(v==1 for v in lexical.values()),'atLeastTen':sum(v>=10 for v in lexical.values()),'total':sum(lexical.values())}}
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();root=a.source
 raw=(root/'train.json').read_bytes(); r={'schema':'asterion.control.original-fit-multi-edit-structure/1','originalSourceSha256':hashlib.sha256(raw).hexdigest(),'fitOnly':True,'heldAccessed':False,**run(json.loads(raw))}
 out=a.out;out.write_text(json.dumps(r,indent=2));print(json.dumps(r),flush=True)
if __name__=='__main__':main()
