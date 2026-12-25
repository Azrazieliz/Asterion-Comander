"""One reproducible active-perception control (no private file or PDF engine).
Both synthetic original pages are exactly identical at low resolution, but
their independently seeded subpixel texture differs. No expected candidate
is passed to the reader; the response includes *both* competing originals.
Call: python verify_revisit.py /absolute/path/to/actual/kernel
"""
import hashlib,json,subprocess,sys,random
import numpy as np
from PIL import Image,ImageDraw
from pathlib import Path
kernel=Path(sys.argv[1]).resolve();rng=random.Random(437123);w,h=196,228
im=Image.new('L',(w,h),181);pen=ImageDraw.Draw(im)
for _ in range(84):
 x=rng.randrange(4,w-26);y=rng.randrange(4,h-16);tone=rng.choice([59,91,117,142,163,198]);pen.rectangle((x,y,x+rng.randrange(5,35),y+rng.randrange(2,10)),fill=tone)
for i in range(7):pen.text((8+(i%3)*15,18+i*24),f'Field {i} / section {i*i+17}',fill=86)
low=np.array(im,dtype=np.uint8);x,y=19,48;vw,vh=136,105
def detail(seed):
 rand=np.random.default_rng(seed);sig=rand.choice([-1,1],(h,w)).astype(np.int16);base=low.astype(np.int16);amp=38*sig;hi=np.empty((2*h,2*w),np.uint8)
 for dy,dx,k in [(0,0,1),(1,1,1),(0,1,-1),(1,0,-1)]:hi[dy::2,dx::2]=(base+k*amp).clip(0,255)
 return hi
def obs(s):
 s=np.ascontiguousarray(s,dtype=np.uint8);raw=s.tobytes();return {'gray':raw.hex(),'graySha256':hashlib.sha256(raw).hexdigest(),'width':s.shape[1],'height':s.shape[0]}
def call(q):
 v=json.loads(subprocess.check_output([kernel,'--host-continuation'],input=(json.dumps(q)+'\n').encode(),timeout=100));assert v['ok'],v.get('error');return v['result']
a,b=detail(5567),detail(1245);doc={'format':'original-pdf-render-and-text-layer-v1','documentSha256':hashlib.sha256(a.tobytes()+b.tobytes()).hexdigest(),'pageCount':2,'pages':[obs(low)|{'page':i,'textLines':[]}for i in [1,2]]}
q={'operation':'cognition.vision.document_viewport','document':doc,'frames':[obs(low[y:y+vh,x:x+vw])|{'ordinal':1}],'readOnlySessionId':'synthetic-active-resolution-transfer','grant':{'memoryBytes':240<<20,'sampleComparisons':2900000000}}
frame=call(q)['frames'][0];assert not frame.get('registeredOriginalPage') and frame['status']=='ambiguous-or-unsupported';req=frame['requestedIndependentDetail'];assert {p['page']for p in req['candidates']}=={1,2}
high=call(q|{'detailResponse':{'challengeSha256':req['challengeSha256'],'originalPageDetails':[obs(a)|{'page':1},obs(b)|{'page':2}],'originalFrameDetail':obs(b[2*y:2*(y+vh),2*x:2*(x+vw)])|{'ordinal':1}}});f=high['independentDetailOutcome'];assert f['registeredOriginalPage']==2 and high['usedEveryRecomputedOriginalCandidate'],f
print('PASS: identical coarse page pair unresolved; native active request kept both, independent finer pixels identified the correct source')
