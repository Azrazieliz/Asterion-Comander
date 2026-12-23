from pathlib import Path
from PIL import Image,ImageFont,ImageDraw
import struct,hashlib,collections,json
import argparse
parser=argparse.ArgumentParser(description='Rasterize exact official source artwork, no pretrained model')
parser.add_argument('source_directory',type=Path)
root=parser.parse_args().source_directory.resolve()
rev='10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7'
manifest=Path(__file__).resolve().parents[1]/"android/app/src/main/assets/models/control-material-icons-source.json"
receipt=json.loads(manifest.read_text())
assert receipt["revision"]==rev
for name,expected in receipt["sourceSha256"].items():
 if hashlib.sha256((root/name).read_bytes()).hexdigest()!=expected:
  raise ValueError(f"Original source bytes changed: {name}")

styles=[('MaterialIcons-Regular.ttf','MaterialIcons-Regular.codepoints',40,'fit'),('MaterialIconsOutlined-Regular.otf','MaterialIconsOutlined-Regular.codepoints',44,'fit'),('MaterialIconsRound-Regular.otf','MaterialIconsRound-Regular.codepoints',37,'selection'),('MaterialIconsSharp-Regular.otf','MaterialIconsSharp-Regular.codepoints',48,'evaluation')]
mapping=[]
for font,cp,_,part in styles:
 mapping.append({k:int(v,16) for k,v in (line.split() for line in (root/cp).read_text().splitlines())})
labels=set.intersection(*(set(m) for m in mapping))
# Alias groups are determined by exact official codepoint mappings across
# every variant, rather than picking one arbitrary synonym.
aliases=collections.defaultdict(list)
for label in sorted(labels):aliases[tuple(m[label] for m in mapping)].append(label)
def putstr(f,s):
 b=s.encode('utf8');f.write(struct.pack('>H',len(b)));f.write(b)
counts={}
for idx,(font,cp,size,part) in enumerate(styles):
 fp=root/font; source=f'google/material-design-icons@{rev}:{font}:{hashlib.sha256(fp.read_bytes()).hexdigest()}'
 fnt=ImageFont.truetype(str(fp),size)
 with open(root/f'{part}-{idx}.bin','wb') as f:
  count=0
  for codes,names in sorted(aliases.items()):
   ch=chr(codes[idx]);mask=fnt.getmask(ch,mode='L');bbox=mask.getbbox()
   if not bbox:continue
   img=Image.new('L',mask.size);img.putdata(list(mask));img=img.crop(bbox);w,h=img.size
   if not w or not h:continue
   # ASCII official labels; a group preserves all exact source aliases.
   putstr(f,'|'.join(names));putstr(f,source);f.write(struct.pack('>HH',w,h));f.write(img.tobytes());count+=1
  counts[part+'-'+str(idx)]=count
print(json.dumps({'sourceRevision':rev,'license':'Apache-2.0','exactAliasGroups':len(aliases),'counts':counts},indent=2))
