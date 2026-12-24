"""Independent actual original rendered frame sequences. Native receives only
the original raster bytes and order, no motion labels, regions or offsets."""
from PIL import Image,ImageDraw,ImageFont
import json,pathlib,subprocess,sys,hashlib,random
k=pathlib.Path(sys.argv[1]).resolve();out=pathlib.Path(sys.argv[2]);out.mkdir(exist_ok=True,parents=True)
W,H=640,480
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',18)
world=Image.new('RGB',(W+80,H+80),(242,245,248));d=ImageDraw.Draw(world);rng=random.Random(92173)
# A visually distinctive original dashboard with independent repeated and
# unique features; background is separate from moving textured panel.
for row in range(3):
 for col in range(4):
  x=24+col*165;y=24+row*145
  color=(80+rng.randrange(100),90+rng.randrange(95),110+rng.randrange(100))
  d.rounded_rectangle((x,y,x+125,y+88),radius=8,outline=color,width=3,fill=(227,235,242))
  d.text((x+8,y+7),f'P{row+1}-{col+1}',font=font,fill=(20,28,47))
  for i in range(6):
   v=rng.randint(10,40);d.rectangle((x+10+i*17,y+75-v,x+19+i*17,y+75),fill=color)
obj=Image.new('RGB',(100,85),(49,73,102));p=ImageDraw.Draw(obj)
for i in range(12):
 x=rng.randint(4,86);y=rng.randint(4,71);p.rectangle((x,y,x+8,y+8),fill=(rng.randrange(256),rng.randrange(256),rng.randrange(256)))
p.rectangle((4,4,95,80),outline='white',width=3);p.text((10,26),'MOVE',font=font,fill='white')
frames=[]
for i in range(3):
 original=world.copy();original.paste(obj,(110+i*55,125+i*22))
 if i==2:
  p=ImageDraw.Draw(original);p.rounded_rectangle((435,250,570,285),radius=7,fill=(179,42,36));p.text((442,254),'UPDATE',font=font,fill='white')
 # Independent original global raster shift (world moves right and down).
 frame=original.crop((24-i*12,18-i*6,24-i*12+W,18-i*6+H))
 frame.save(out/f'original-frame-{i}.png');frames.append(frame)
def call(ims):
 q={'operation':'cognition.vision.temporal.compare','frames':[{'width':im.width,'height':im.height,'rgb':list(im.tobytes())} for im in ims],'grant':{'memoryBytes':768<<20,'patchSearchRadius':18,'patchComparisons':1800000}}
 p=subprocess.run([k,'--host-continuation'],input=json.dumps(q,separators=(',',':'))+'\n',text=True,capture_output=True,check=True)
 res=json.loads(p.stdout);assert res['ok'],res.get('error');return res['result']
v=call(frames);assert v['state']=='compared' and v['allFramePairsCompared'] and not v['semanticWorldEventEstablished'];assert v['sourceFrameHashes']==[hashlib.sha256(im.tobytes()).hexdigest() for im in frames]
for pair in v['pairComparisons']:
 assert pair['globalAlignmentEstablished'],pair
 dx,dy=pair['globalRasterTranslationGrid'];assert abs(dx-2)<=1 and abs(dy-1)<=1,pair
 assert pair['localizedChangeComponents'] and pair['changedGridCells']>0
 assert not pair['physicalObjectIdentityEstablished']
 # The actual original motion is 55px right,22px down beyond global
 # translation. A successful candidate must have measured patch evidence.
 assert any(abs(t['normalizedResidualMovement'][0]-55/W)<.06 and abs(t['normalizedResidualMovement'][1]-22/H)<.06 and t['actualDistinctivePatchCount']>=2 for t in pair['localMotionHypotheses']),pair
blank=call([Image.new('RGB',(W,H),(20,20,20)),Image.new('RGB',(W,H),(80,80,80))])
p=blank['pairComparisons'][0];assert not p['globalAlignmentEstablished'] and p['globalUniformColorChangeCandidate'] and not p['localMotionHypotheses']
(out/'assessment.json').write_text(json.dumps({'actualOriginalFrames':3,'nativeTemporalResult':v,'independentUniformChangeNegativeControl':blank,'originalMotionLabelsSuppliedToNative':False,'externalModel':False},indent=2));print(json.dumps({'pairs':len(v['pairComparisons']),'globalTranslations':[p['globalRasterTranslationGrid'] for p in v['pairComparisons']],'localMotionCandidates':[len(p['localMotionHypotheses']) for p in v['pairComparisons']],'patchComparisons':v['actualPatchComparisonWork']},indent=2))
