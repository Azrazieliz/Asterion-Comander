"""Actual owned perception crate integration: original photo + embedded
native fitted candidate + learned candidate region to scene graph machinery.
This is source evidence and candidate scenes, NOT object detection accuracy."""
import hashlib,json,pathlib,subprocess,sys
from PIL import Image
kernel=pathlib.Path(sys.argv[1]).resolve();held=pathlib.Path(sys.argv[2]).resolve();assessment=pathlib.Path(sys.argv[3]).resolve();out=pathlib.Path(sys.argv[4]);out.mkdir(exist_ok=True,parents=True)
source=json.loads((held/'acquired.json').read_text());pin=json.loads(assessment.read_text())['sourceCandidateOriginalSha256']
sha=lambda x:hashlib.sha256(x).hexdigest()
r=next(x for x in source if 'error'not in x)
path=held/'images'/(r['id']+'.jpg');assert sha(path.read_bytes())==r['sourceSha256']
with Image.open(path)as im:
 im=im.convert('RGB');scale=384/max(im.size);dims=tuple(max(1,round(n*scale))for n in im.size);rgb=im.resize(dims,Image.Resampling.BILINEAR).tobytes()
def request(q):
 q.update(width=dims[0],height=dims[1],rgb=list(rgb))
 p=subprocess.run([kernel],input=json.dumps(q,separators=(',',':'))+'\n',text=True,capture_output=True,check=True)
 a=json.loads(p.stdout);assert a['ok'],a;v=a['result'];assert v['originalRasterSha256']==sha(rgb);return v
local=request({'operation':'cognition.vision.localization.infer','regionLimit':48,'proposalWeight':.75,'grant':{'memoryBytes':512<<20}})
assert local['embeddedSourceCandidateSha256']==pin and not local['targetAnnotationSupplied'] and not local['objectDetectionEstablished']
scene=request({'operation':'cognition.vision.embedded_scene_graph','sourceRelativeLocalization':True,'regionLimit':16,'graphNodeLimit':8,'graphEdgeLimit':8,'classChoices':3,'grant':{'memoryBytes':192<<20}})
assert not scene['objectDetectionEstablished'] and not scene['verifiedSceneTruthEstablished'];assert scene['state']=='ranked',scene
assert scene['proposalProfile']['sourceRelativeLocalization'] is True
nodes=[n for n in scene['nodes'] if n['proposalEvidence'].get('sourceRelativeProposalModelSha256')==pin]
assert nodes and all(n['proposalEvidence']['candidateOnly']for n in nodes)
summary={'schema':'asterion.control.owned-perception-core-original-source-integration/1','originalPhotoSha256':r['sourceSha256'],'rasterSha256':sha(rgb),'embeddedSourceModelSha256':pin,'actualLearnedProposals':len(local['regions']),'actualSceneCandidateNodesFromLearnedProposals':len(nodes),'actualSceneCandidateEdges':len(scene['edges']),'actualGrantBytes':192<<20,'objectDetectionEstablished':False,'verifiedSceneTruthEstablished':False,'sourceAnnotationPassedToInference':False,'fullControlIntegratedBuild':False,'androidExecuted':False}
(out/'assessment.json').write_text(json.dumps(summary,indent=2));(out/'localization.json').write_text(json.dumps(local,indent=2));(out/'scene.json').write_text(json.dumps(scene,indent=2));print(json.dumps(summary),flush=True)
