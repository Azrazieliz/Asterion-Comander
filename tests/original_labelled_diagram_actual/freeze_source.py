"""One distinct, pre-existing original source-labelled workflow image.
The native source observer receives only full-resolution RGB and ordinary
objective; original source assessment/visible reference labels remain withheld.
"""
from pathlib import Path
from PIL import Image
import hashlib,json,argparse
HERE=Path(__file__).resolve().parent;ROOT=HERE.parents[1]
P=ROOT/'docs/intelligence/visual-output-20261225/field-relations-desktop.png'
REF=P.with_name('source-linked-assessment.json')
sha=lambda v:hashlib.sha256(v).hexdigest()
a=argparse.ArgumentParser();a.add_argument('out',type=Path);args=a.parse_args();d=args.out;d.mkdir(parents=True,exist_ok=True)
raw=P.read_bytes();ref=json.loads(REF.read_text())['cases']['field-relations-desktop'];assert sha(raw)==ref['pngSha256'];im=Image.open(P).convert('RGB');pixels=im.tobytes()
objective='Read this field observation workflow from its original image. Trace the visible connection from River gauge through Resolve position toward Combine evidence, identify the feedback relation involving Reviewer decision, and distinguish an arrow-supported path from an ambiguous crossing.'
q={'objective':objective,'width':im.width,'height':im.height,'firstFrame':{'ordinal':0,'rgb':pixels.hex(),'rgbSha256':sha(pixels)},'grant':{'memoryBytes':512<<20,'sourceGlyphRegionLimit':24}}
(d/'pixel-only-input.json').write_text(json.dumps(q,separators=(',',':'))+'\n')
oracle={'originalSource':'docs/intelligence/visual-output-20261225/field-relations-desktop.png','originalPngSha256':sha(raw),'originalRgbSha256':sha(pixels),'actualOriginalRasterDimensions':list(im.size),'withheldPreexistingSourceAssessmentSha256':sha(REF.read_bytes()),'originalSourceNodeCount':ref['sourceEvidence']['sourceRows'],'originalSourceDirectedRelationshipCount':ref['sourceEvidence']['sourceRelationships'],'originalSourceFeedbackGroupCount':ref['sourceEvidence']['cyclicGroups'],'visibleOriginalLabels':['Weather observation','River gauge','Normalize units','Resolve position','Combine evidence','Reviewer decision','Published record'],'ordinaryObjective':objective,'sourceOracleOrLabelsSuppliedToNative':False,'originalPixelsFrozenBeforeExecution':True}
(d/'withheld-oracle.json').write_text(json.dumps(oracle,indent=2)+'\n');print('input',sha((d/'pixel-only-input.json').read_bytes()),'oracle',sha((d/'withheld-oracle.json').read_bytes()))
