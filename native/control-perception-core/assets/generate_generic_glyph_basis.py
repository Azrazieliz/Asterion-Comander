"""Generate owned raster-shape examples from generic locally installed open fonts.
No document/image labels, words, expected task outputs, or external OCR models
are used. Font outlines are not embedded in production; only area features."""
from pathlib import Path
import hashlib, json, math, struct
from PIL import Image,ImageDraw,ImageFont
HERE=Path(__file__).resolve().parent
FONTS=[
'/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',
'/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',
'/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf',
'/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf',
'/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf',
'/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf',
]
CHARS='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-−.:,·/()&'
SIZES=[9,11,13,16,20,27]
G=12
def feature(im,t):
    mask=im.point(lambda v:255 if v>=t else 0)
    box=mask.getbbox()
    if not box:return None
    mask=mask.crop(box);w,h=mask.size
    area=mask.resize((G,G),Image.Resampling.BOX).tobytes()
    aspect=round(127.5+127.5*math.tanh(math.log(w/h)))
    return bytes([aspect])+area
def samples(fontpath,sizes):
    for size in sizes:
        font=ImageFont.truetype(fontpath,size)
        for label in CHARS:
            im=Image.new('L',(80,80));ImageDraw.Draw(im).text((12,12),label,font=font,fill=255)
            for threshold in (54,128):
                f=feature(im,threshold)
                if f:yield label,f
def distance(a,b):
    return sum((x-y)**2 for x,y in zip(a[1:],b[1:]))/(255**2*G*G)+.16*((a[0]-b[0])/127.5)**2
records=sorted(set((label,f) for path in FONTS for label,f in samples(path,SIZES)))
data=b'ASTGLYPH1'+struct.pack('<I',len(records))+b''.join(struct.pack('<H',ord(c))+f for c,f in records)
(HERE/'generic-glyph-basis.bin').write_bytes(data)
# Independent source holdout (not used as templates).
held='/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf';n=correct=0
for label,f in samples(held,[12,18]):
    # Case-sensitive exact only; visually ambiguous glyphs remain candidates.
    ranked=sorted((distance(f,g),c)for c,g in records)
    n+=1;correct+=ranked[0][1]==label
meta={'schema':'asterion.control.generic-open-font-raster-glyph-shape-basis/1','originalGenericFontSources':[{'filename':Path(p).name,'originalFontSha256':hashlib.sha256(Path(p).read_bytes()).hexdigest(),'license':'DejaVu font license, SIL Open Font License, or Liberation fonts SIL Open Font License; no original font bytes distributed'}for p in FONTS],'genericCharacterClasses':CHARS,'normalizedAreaGrid':G,'actualOwnedFeatureCount':len(records),'basisSha256':hashlib.sha256(data).hexdigest(),'independentHoldoutFont':Path(held).name,'independentHoldoutGlyphCount':n,'independentHoldoutExactTop1Correct':correct,'broadOcrQualificationEstablished':False,'fixtureTextOrPixelsUsed':False,'externalModelUsed':False}
(HERE/'generic-glyph-basis.json').write_text(json.dumps(meta,indent=2)+'\n')
print(meta['actualOwnedFeatureCount'],len(data),correct,n)
