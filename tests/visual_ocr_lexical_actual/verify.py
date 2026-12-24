"""Actual original raster glyph lattice, native source-backed lexical hypotheses.
The original intended strings are NOT supplied to the decoder."""
import hashlib,json,pathlib,subprocess,sys
k=pathlib.Path(sys.argv[1]).resolve(); source=pathlib.Path(sys.argv[2]);out=pathlib.Path(sys.argv[3]);out.mkdir(exist_ok=True,parents=True)
e=json.loads(source.read_text());lattices=[f for f in e['facts'] if f['atom']['predicate']=='local_ocr_candidate_glyph_lattice']
assert lattices,'missing measured input glyph alternatives'
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);results=[]
try:
 for f in lattices[:4]:
  q={'operation':'cognition.vision.ocr.lexical_candidates','originalGlyphLattice':f['atom']['arguments'][1],'context':'read the original visual document report','grant':{'memoryBytes':384<<20}}
  p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');v=res['result']
  assert v['sourcePixelAlternativesOnly'] and not v['observedTextEstablished'];assert not v['externalModel']
  for word in v['wordHypotheses']:
   assert not word['admittedGlyphsChanged'] and not word['missingGlyphsReconstructed']
   for row in word['rankedWordCandidates']:
    assert not row['candidateTextVerified']
    for glyph in row['originalGlyphWitnesses']:
     source_rows=[r for r in q['originalGlyphLattice'] if r['bounds']==glyph['bounds']]
     assert source_rows and any(a['label']==glyph['label'] for r in source_rows for a in r['alternatives'])
  results.append({'sourceFactWitness':f['id'],'candidate':v})
 (out/'assessment.json').write_text(json.dumps({'actualReviewedRaster':e['sourceRoot'],'sourceLatticesAssessed':len(results),'nativeResults':results,'worldTextEstablished':False},indent=2));print(json.dumps({'lattices':len(results),'candidateWordGroups':sum(len(v['candidate']['wordHypotheses']) for v in results),'sourceSupportedWordCandidates':sum(sum(sum(c['originalLexicalSupport'] for c in w['rankedWordCandidates']) for w in v['candidate']['wordHypotheses']) for v in results)}))
finally:p.stdin.close();p.wait()
