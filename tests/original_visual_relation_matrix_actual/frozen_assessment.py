"""One complex original visual meaning objective; evaluator stays out of input.

The source is an existing immutable rendered museum operations matrix,
independently authored source relationship semantics were frozen before the
native execution. No external OCR, inferred text, authored graph, or oracle
is provided to the native perception/interpretation operation.
"""
from pathlib import Path
import argparse, hashlib, json, re, subprocess, time
from PIL import Image

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
ORIGINAL = REPO / 'docs/control-native-intelligence/evidence/20261226-actual-rendered-visuals/museum-map.png'
ORACLE = HERE / 'frozen_oracle.json'
def sha(b): return hashlib.sha256(b).hexdigest()

def prepare():
    oracle = json.loads(ORACLE.read_text())
    raw = ORIGINAL.read_bytes()
    assert sha(raw) == oracle['originalPngSha256']
    with Image.open(ORIGINAL) as im:
        rgb = im.convert('RGB')
        assert list(rgb.size) == oracle['originalRasterDimensions']
        pixels = rgb.tobytes()
    assert sha(pixels) == oracle['decodedOriginalRgbSha256']
    # Native receives the natural objective and original RGB only. In
    # particular there is no text layer, table grid, labels, or truth graph.
    q = {
        'operation': 'cognition.vision.resolve_source_objective',
        'objective': oracle['ordinaryOriginalObjective'],
        'source': {
            'sourceId': 'original-image:'+sha(pixels),
            'width': rgb.width, 'height': rgb.height,
            'frames': [{'ordinal':0, 'rgb':pixels.hex(), 'rgbSha256':sha(pixels)}]
        },
        'grant': {'memoryBytes':768<<20, 'sourceAnalysisLimit':6,
                  'work':50000, 'steps':200000, 'transitions':16,
                  'sourceFrameSampleLimit':1, 'sourceOriginalResolutionTileLimit':24,
                  'sourceLocalRegionLimit':3}
    }
    return q, oracle

def normalize(s):
    return re.sub(r'[^a-z0-9\s]+',' ',s.lower()).replace('  ',' ')

def exact_relation_witness(answer, edge):
    # A mere co-occurrence of names does not count. The evaluator asks for
    # the actual relation phrase between the specific actor and target.
    # This conservative automatic score is a lower bound; a human can review
    # alternate faithfully paraphrased triples in the exact native answer.
    source=normalize(edge['subject']).strip()
    target=normalize(edge['object']).strip()
    verb=normalize(edge['relation']).strip()
    n=' '.join(normalize(answer).split())
    if edge['polarity']=='negative':
        patterns=[
            rf'\b{re.escape(source)}\b(?:\s+\w+){{0,3}}\s+(?:(?:does|do)\s+not|never|cannot)\s+use\s+(?:the\s+)?{re.escape(target)}\b',
            rf'\b{re.escape(source)}\b\s+not\s+uses?\s+(?:the\s+)?{re.escape(target)}\b'
        ]
    else:
        patterns=[rf'\b{re.escape(source)}\b\s+(?:{re.escape(verb)})\s+(?:the\s+)?{re.escape(target)}\b']
    for p in patterns:
        m=re.search(p,n)
        if m:return m.group()
    return None

def assess(native, oracle, kernel_sha):
    result=native.get('result',{}) if native.get('ok') else {}
    interpreted=result.get('provisionalSharedNativeSourceInterpretation') or {}
    answer=interpreted.get('answerText') or ''
    exact=[]
    for edge in oracle['requiredExactSourceRelations']:
        matched=exact_relation_witness(answer,edge)
        exact.append({'expected':edge,'explicitTypedRelationInNativeAnswer':matched,
                      'actualExactTypedRelationEstablished':matched is not None})
    # Explicit exclusion is distinct from an absent or inferred relation.
    neg=next(v for v in exact if v['expected']['polarity']=='negative')
    normalized=normalize(answer)
    boundary=any(x in normalized for x in ('not causal','no causal','does not establish caus','not establish caus','not necessarily causal','not prove caus','rather than caus'))
    return {'schema':'asterion.control.independent-complex-visual-meaning-assessment/1',
            'oracleFrozenBeforeExecution':True,'nativeKernelSha256':kernel_sha,
            'actualOriginalRgbSha256':oracle['decodedOriginalRgbSha256'],
            'originalObjective':oracle['ordinaryOriginalObjective'],
            'actualNativeResolutionReturned':bool(native.get('ok')),
            'actualObservationCount':result.get('nativeActualObservationCount',0),
            'originalNativeAnswerText':answer,'actualExpectedTypedRelationCount':len(exact),
            'actualConservativeExactTypedRelationCount':sum(x['actualExactTypedRelationEstablished'] for x in exact),
            'actualRelationResults':exact,
            'actualExplicitNegatedRelationshipPreserved':neg['actualExactTypedRelationEstablished'],
            'actualCausalBoundaryExplicitlyPreserved':boundary,
            'actualExactObjectivePass':all(x['actualExactTypedRelationEstablished'] for x in exact) and boundary,
            'sourceGraphOrOracleSubmitted':False,'externalOcrOrModelUsed':False,
            'sourceImageNativeMeaningAssessmentOnly':True,
            'actualNativeSourceObserverReceipts':result.get('actualNativeObservationReceipts',[]),
            'error':native.get('error')}

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('out',type=Path)
    parser.add_argument('--kernel',type=Path,help='Only run the expressly nominated newly built kernel.')
    args=parser.parse_args();args.out.mkdir(parents=True,exist_ok=True)
    q,oracle=prepare()
    request=args.out/'pixel-only-request.json'
    request.write_text(json.dumps(q,separators=(',',':'))+'\n')
    print('Frozen pixel-only request',request,'sha256',sha(request.read_bytes()))
    if args.kernel is None:return
    binary=args.kernel.resolve()
    start=time.monotonic()
    proc=subprocess.run([binary,'--host-continuation'],input=request.read_bytes(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=900)
    (args.out/'native-stdout.json').write_bytes(proc.stdout)
    (args.out/'native-stderr.txt').write_bytes(proc.stderr)
    native=json.loads(proc.stdout)
    report=assess(native,oracle,sha(binary.read_bytes()))
    report['actualNativeWallSeconds']=round(time.monotonic()-start,3)
    report['actualRequestSha256']=sha(request.read_bytes())
    (args.out/'assessment.json').write_text(json.dumps(report,indent=2))
    print(json.dumps({k:v for k,v in report.items() if k not in ('actualRelationResults','actualNativeSourceObserverReceipts')},indent=2))
if __name__=='__main__':main()
