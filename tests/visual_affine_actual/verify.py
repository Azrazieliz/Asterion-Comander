"""Independent original raster transform and independently moved region.
No transform, camera identity, motion labels or source region are sent native."""
from PIL import Image,ImageDraw,ImageFont
import json,pathlib,subprocess,sys,random,math,hashlib
kernel=pathlib.Path(sys.argv[1]).resolve();out=pathlib.Path(sys.argv[2]);out.mkdir(exist_ok=True,parents=True)
W,H=640,480
rng=random.Random(47931);base=Image.new("RGB",(W,H),(233,240,245));draw=ImageDraw.Draw(base)
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',17)
for y in range(20,H-70,75):
 for x in range(20,W-75,80):
  color=tuple(rng.randrange(35,235) for _ in range(3));draw.rounded_rectangle((x,y,x+62,y+54),radius=5,outline=color,width=3,fill=(245,244,240))
  draw.text((x+4,y+4),str(rng.randrange(100,999)),font=font,fill=color)
  for _ in range(8):
   px=x+rng.randrange(5,55);py=y+rng.randrange(24,48);draw.rectangle((px,py,px+4,py+4),fill=tuple(rng.randrange(256) for _ in range(3)))
panel=Image.new("RGB",(104,88),(32,64,92));p=ImageDraw.Draw(panel)
for i in range(45):
 x=rng.randrange(4,96);y=rng.randrange(4,80);p.rectangle((x,y,x+5,y+5),fill=tuple(rng.randrange(256) for _ in range(3)))
p.rectangle((4,4,99,83),outline="white",width=3)
first=base.copy();first.paste(panel,(130,165))
second=base.copy();second.paste(panel,(171,185))
# Independent present raster transform: 7 degree rotation, 1.05 scale, center
# and translation. PIL expects inverse coefficients; derive analytically.
theta=math.radians(7);scale=1.05;a=scale*math.cos(theta);b=-scale*math.sin(theta);c=scale*math.sin(theta);d=scale*math.cos(theta)
cx,cy=W/2,H/2;tx=cx-a*cx-b*cy+8;ty=cy-c*cx-d*cy-6;det=a*d-b*c
inv=(d/det,-b/det,(-d*tx+b*ty)/det,-c/det,a/det,(c*tx-a*ty)/det)
second=second.transform((W,H),Image.Transform.AFFINE,inv,resample=Image.Resampling.BILINEAR,fillcolor=(233,240,245))
first.save(out/'original-before.png');second.save(out/'original-after.png')
q={"operation":"cognition.vision.temporal.compare","frames":[{"width":im.width,"height":im.height,"rgb":list(im.tobytes())} for im in [first,second]],"grant":{"memoryBytes":768<<20,"patchSearchRadius":18,"patchComparisons":2800000}}
proc=subprocess.run([kernel,"--host-continuation"],input=json.dumps(q,separators=(',',':'))+"\n",text=True,capture_output=True,check=True)
raw=json.loads(proc.stdout);assert raw["ok"],raw;result=raw["result"];pair=result["pairComparisons"][0]
(out/"assessment.json").write_text(json.dumps({"actualOriginalFrames":2,"originalAffineIsIndependentEvaluationOnly":[a,b,c,d,tx,ty],"actualNativeResult":result},indent=2))
assert result["state"]=="compared" and pair["globalAlignmentEstablished"]
g=pair["globalRasterAlignment"];assert g["kind"]=="robust-affine-raster-alignment",g
coef=g["normalizedCoordinateOffsetCoefficients"];gw,gh=g["sourceGridExtent"]
# Grid-coordinate affine coefficients reflect aspect ratio; map back to
# source pixel coordinate normalized transform, tolerating grid quantization.
actual=[1+coef[0]/(gw-1),coef[1]/(gh-1)*(W/gw)/(H/gh),coef[3]/(gw-1)*(H/gh)/(W/gw),1+coef[4]/(gh-1)]
assert max(abs(x-y) for x,y in zip(actual,[a,b,c,d]))<0.065,(actual,[a,b,c,d])
assert pair["localMotionHypotheses"] and not pair["physicalObjectIdentityEstablished"] and not g["physicalCameraTransformEstablished"]
print(json.dumps({"actualAffineMatrix":actual,"priorIndependentMatrix":[a,b,c,d],"inlierPatches":g["distinctiveInlierPatches"],"localMotionHypotheses":len(pair["localMotionHypotheses"]),"cameraIdentityEstablished":False}))
