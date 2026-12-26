"""Owned baseline-aware glyph and segmentation classifier, source-independent.
Train from locally installed open font rasters, not a document, screenshot,
answer dictionary or third-party OCR model. Held-out font families measure
candidate classifier transfer; separate actual-source qualification is needed."""
from pathlib import Path
import math, json, hashlib, struct, random, os
os.environ.setdefault('OPENBLAS_NUM_THREADS','1');os.environ.setdefault('OMP_NUM_THREADS','1')
import numpy as np
from PIL import Image,ImageDraw,ImageFont
HERE=Path(__file__).resolve().parent
RNG=np.random.default_rng(20261226)
CHARS='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-−.:,·/()&%!?'
CLASSES=CHARS+'\0'
G=12;D=G*G+5;HIDDEN=112
TRAIN=[
'/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',
'/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',
'/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf',
'/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf',
'/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf',
'/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf',
'/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf',
'/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf',
]
HELD=['/usr/share/fonts/truetype/dejavu/DejaVuSansCondensed.ttf','/usr/share/fonts/truetype/noto/NotoSerif-Regular.ttf']
def area(m,g=G):
    h,w=m.shape
    # Match the native exact area-resampling convention, including upsampling.
    xx=np.maximum(0,np.minimum(np.arange(g)[:,None]*w/g+w/g,np.arange(w)[None,:]+1)-np.maximum(np.arange(g)[:,None]*w/g,np.arange(w)[None,:]))
    yy=np.maximum(0,np.minimum(np.arange(g)[:,None]*h/g+h/g,np.arange(h)[None,:]+1)-np.maximum(np.arange(g)[:,None]*h/g,np.arange(h)[None,:]))
    return (yy@m@xx.T)/(max(1e-8,h*w/g**2))
def feature(observed, y, lineh):
    pts=np.argwhere(observed>.10)
    if not len(pts):return None
    y0,x0=pts.min(0);y1,x1=pts.max(0)+1
    m=observed[y0:y1,x0:x1];h,w=m.shape
    return np.concatenate([area(m).flatten(),[math.tanh(math.log(w/h)),h/lineh,w/lineh,(y+y0)/lineh,(y+y1)/lineh]]).astype(np.float32)
def glyph_sample(font,c, bad=False):
    # A full generically composed source line supplies ascender, descender,
    # baseline and neighboring geometry independent of the target class.
    left=RNG.choice(list('AgjyWMNabgqp19'));right=RNG.choice(list('AgjyWMNabgqp19'))
    if bad:
        c=''.join(RNG.choice(list(CHARS[:62]),size=2))
    seq=left+' '+c+' '+right;im=Image.new('L',(180,90));d=ImageDraw.Draw(im);d.text((12,45),seq,font=font,fill=255,anchor='ls')
    a=np.asarray(im,dtype=np.float32)/255
    # Original rendered glyph span (not a source screenshot): use actual ink
    # and font advances, not labels to infer normalized test features.
    ys,xs=np.where(a>.15)
    ly,hy=ys.min(),ys.max()+1;lineh=hy-ly
    start=12+font.getlength(left+' ');end=12+font.getlength(left+' '+c)
    bb=font.getbbox(c,anchor='ls')
    x0=max(0,math.floor(start+min(0,bb[0])));x1=min(a.shape[1],math.ceil(max(end,start+bb[2])))
    if x1<=x0:return None
    patch=a[ly:hy,x0:x1].copy()
    draw=int(RNG.integers(0,4))
    if draw==1:patch=(patch>.28).astype(np.float32)
    elif draw==2:patch=(patch>.52).astype(np.float32)
    elif draw==3:patch=np.clip(patch*float(RNG.uniform(.75,1.3)),0,1)
    if bad and RNG.random()<.30 and patch.shape[1]>2:
        # Fragments and malformed boundaries must not be forced into letters.
        patch=patch[:,:int(RNG.integers(1,patch.shape[1]))]
    return feature(patch,0,lineh)
def dataset(paths, n, invalid_ratio=.30):
    xs=[];ys=[];cache={}
    for i in range(n):
        invalid=RNG.random()<invalid_ratio
        c='?' if invalid else CHARS[i%len(CHARS)]
        fontpath=paths[int(RNG.integers(len(paths)))];size=int(RNG.integers(7,31));k=(fontpath,size)
        if k not in cache:cache[k]=ImageFont.truetype(fontpath,size)
        f=glyph_sample(cache[k],c,invalid)
        if f is not None:xs.append(f);ys.append(len(CHARS) if invalid else CHARS.index(c))
    return np.asarray(xs,np.float32),np.asarray(ys,np.int64)
X,Y=dataset(TRAIN,36000);Z,T=dataset(HELD,8500)
mean=X.mean(0);std=np.maximum(X.std(0),.04);X=(X-mean)/std;Z=(Z-mean)/std
W1=(RNG.standard_normal((D,HIDDEN))*math.sqrt(2/D)).astype(np.float32);b1=np.zeros(HIDDEN,np.float32);W2=(RNG.standard_normal((HIDDEN,len(CLASSES)))*math.sqrt(2/HIDDEN)).astype(np.float32);b2=np.zeros(len(CLASSES),np.float32)
params=[W1,b1,W2,b2];mom=[np.zeros_like(p) for p in params];var=[np.zeros_like(p) for p in params];step=0
for epoch in range(34):
    for ids in np.array_split(RNG.permutation(len(X)),max(1,len(X)//256)):
        x=X[ids];y=Y[ids];h=np.maximum(x@W1+b1,0);logits=h@W2+b2
        logits-=logits.max(1,keepdims=True);p=np.exp(logits);p/=p.sum(1,keepdims=True)
        p[np.arange(len(y)),y]-=1;p/=len(y);dh=(p@W2.T)*(h>0)
        grads=[x.T@dh,dh.sum(0),h.T@p,p.sum(0)]
        step+=1;lr=.0018 if epoch<25 else .0007
        for v,g,m,s in zip(params,grads,mom,var):
            m*=.9;m+=.1*g;s*=.999;s+=.001*g*g;v-=lr*(m/(1-.9**step))/(np.sqrt(s/(1-.999**step))+1.e-7)
    if epoch%8==0:print(epoch,round(float(((np.maximum(Z@W1+b1,0)@W2+b2).argmax(1)==T).mean()),4),flush=True)
pred=np.maximum(Z@W1+b1,0)@W2+b2;guess=pred.argmax(1);valid=T!=len(CHARS);bad=~valid
# Generic character transition statistics, sourced only from the repository's
# existing pronunciation lexicon, not from target documents. Open vocabulary:
# a conditional char sequence score never replaces a glyph candidate.
repo=HERE.parents[2];dicts=sorted((repo/'native/control-intelligence/assets/pronunciation-en').glob('cmudict.dict.*'))
N=27;counts=np.full((N,N,N),.5,dtype=np.float64);word_count=0
for p in dicts:
    for line in p.read_text(errors='ignore').splitlines():
        if not line or line.startswith(';;;'):continue
        word=line.split()[0].split('(')[0].lower()
        if not word.isalpha() or not word.isascii():continue
        seq=[26,26]+[ord(c)-97 for c in word]+[26];word_count+=1
        for a,b,c in zip(seq,seq[1:],seq[2:]):counts[a,b,c]+=1
probs=-np.log(counts/counts.sum(2,keepdims=True)).astype(np.float32)
# Use an exact portable little-endian owner-trained data format.
buf=bytearray(b'ASTOCRSEQ1');buf+=struct.pack('<III',D,HIDDEN,len(CLASSES));buf+=b''.join(struct.pack('<I',ord(c))for c in CLASSES)
for ar in [mean,std,W1,b1,W2,b2,probs]:buf+=np.asarray(ar,dtype='<f4').tobytes()
(HERE/'generic-glyph-sequence.bin').write_bytes(buf)
meta={'schema':'asterion.control.owned-generic-glyph-sequence-classifier/1','originalGenericFontSources':[{'filename':Path(p).name,'sha256':hashlib.sha256(Path(p).read_bytes()).hexdigest()}for p in TRAIN],'independentHeldOutGenericFonts':[{'filename':Path(p).name,'sha256':hashlib.sha256(Path(p).read_bytes()).hexdigest()}for p in HELD],'actualTrainingExamples':len(X),'actualIndependentHeldOutExamples':len(Z),'actualHeldOutValidGlyphs':int(valid.sum()),'actualHeldOutExactValidGlyphClassifications':int((guess[valid]==T[valid]).sum()),'actualHeldOutInvalidSegments':int(bad.sum()),'actualHeldOutInvalidSegmentsRejected':int((guess[bad]==T[bad]).sum()),'architecture':[D,HIDDEN,len(CLASSES)],'glyphSourceGeometryFeatures':['normalized ink area','aspect','line-relative glyph height','line-relative glyph width','line-relative top','line-relative bottom'],'genericCharacterTransitionSourceWords':word_count,'originalGenericCharacterTransitionSources':[{'filename':p.name,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}for p in dicts],'modelSha256':hashlib.sha256(buf).hexdigest(),'externalModelUsed':False,'targetDocumentPixelsOrWordsUsed':False,'broadOcrQualificationEstablished':False}
(HERE/'generic-glyph-sequence.json').write_text(json.dumps(meta,indent=2)+'\n');print('finished',meta,flush=True)
