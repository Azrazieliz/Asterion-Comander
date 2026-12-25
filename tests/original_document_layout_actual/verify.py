"""Privately assess the actual independent PDF and a disclosed independently
drawn synthetic transfer challenge. The reader receives only original pixels
and text-layer rectangles; assertions/geometry/answers are not its inputs."""
from pathlib import Path
import json,sys,subprocess,hashlib,copy,random,fitz
from reportlab.pdfgen.canvas import Canvas
from reportlab.lib.colors import HexColor
import argparse
parser=argparse.ArgumentParser();parser.add_argument("kernel",type=Path);parser.add_argument("out",type=Path);args=parser.parse_args();D=args.out.resolve();D.mkdir(parents=True,exist_ok=True);TOOLS=Path(__file__).resolve().parent
def run(doc,qs):
 q={"operation":"cognition.vision.document_layout","document":doc,"objectives":qs}
 return json.loads(subprocess.check_output([args.kernel.resolve(),"--host-continuation"],input=(json.dumps(q)+"\n").encode(),timeout=90))
def fixture(path,duplicate=False,retro=False):
 w,h=580,440;c=Canvas(str(path),pagesize=(w,h),invariant=True);c.setFont('Helvetica-Bold',19);c.drawString(26,385,'Mountain station observing sequence')
 names=['Lens inspection','Dark exposure','Lamp calibration','Sky exposure'];xs=[24,160,296,432];labels=list(enumerate(names,1));labels=labels[::-1]if retro else labels
 # Paint text *before* some other logically earlier elements; native only sees
 # rendered geometry, and the original text-line observations are later shuffled.
 for k in [3,0,2,1]:
  n,name=labels[k];x=xs[k];c.setFillColor(HexColor('#d9e3ed')if n<4 else HexColor('#3b536d'));c.rect(x,210,121,68,fill=1,stroke=0);c.setFillColor(HexColor('#192230')if n<4 else HexColor('#ffffff'));c.setFont('Helvetica-Bold',13);c.drawString(x+7,251,f'{n:02}');c.setFont('Helvetica',10);c.drawString(x+7,225,name)
 c.showPage()
 def table(data,title):
  c.setFillColor(HexColor('#202632'));c.setFont('Helvetica-Bold',19);c.drawString(25,395,title);x=[29,217,402];wid=520;cols=['Stage','Observer','Minutes'];start=310
  c.setFillColor(HexColor('#313f52'));c.rect(23,start,wid,25,fill=1,stroke=0);c.setFillColor(HexColor('#ffffff'));c.setFont('Helvetica-Bold',13)
  for j in [2,0,1]:c.drawString(x[j],start+7,cols[j])
  for i,row in enumerate(data):
   yy=start-(i+1)*32
   if i%2==0:c.setFillColor(HexColor('#e1e9ed'));c.rect(23,yy,wid,32,fill=1,stroke=0)
   c.setFillColor(HexColor('#20262f'));c.setFont('Helvetica',12)
   for j in [1,2,0]:c.drawString(x[j],yy+11,row[j])
  c.showPage()
 table([('Sky exposure','Alix','7.25'),('Lamp calibration','Tess','12.50'),('Lens inspection','Remy','3.00'),('Dark exposure','Owen','4.75')],'Assignment register')
 if duplicate:table([('Sky exposure','Kai','15.50'),('Lamp calibration','Mina','21.00'),('Dark exposure','Otis','9.00')],'Independent second station')
 c.save()
def project(p):
 out=p.with_suffix('.private.json');subprocess.run([sys.executable,str(TOOLS/'project_pdf.py'),str(p),str(out)],check=True,stdout=subprocess.DEVNULL);doc=json.loads(out.read_text());rng=random.Random(3109);[rng.shuffle(p['textLines'])for p in doc['pages']];return doc
for scenario,dup,retro in [('independent',False,False),('rtl',False,True),('ambiguous',True,False)]:
 pdf=D/(scenario+'.pdf');fixture(pdf,dup,retro);proj=project(pdf);vs=run(proj,['Which Observer is responsible for the step after Dark exposure?','What Minutes are reported for the step before Lamp calibration?','Compare Minutes for Lamp calibration and Dark exposure.']);assert vs['ok'];s=vs['result']['objectiveEvidence'];(D/(scenario+'-actual.json')).write_text(json.dumps(s))
 if not dup:
  for i,expected in [(0,'Tess'),(1,'4.75')]:
   row=s[i]['uniqueDiagramToTableEvidence'];assert len(row)==1 and row[0]['selectedCells'][0]['value']['text']==expected and s[i]['distinctOriginalPages']==[1,2],(scenario,i,s[i])
  assert s[2]['derivedNumericRelationships'][0]['absoluteDifference']=='7.75'
 else:assert s[0]['state']=='ambiguous-source-matches' and len(s[0]['alternativeCrossReferences'])==2 and not s[0]['uniqueDiagramToTableEvidence']
proj=project(D/'independent.pdf');bad=copy.deepcopy(proj);bad['pages'][0]['graySha256']='0'*64;assert not run(bad,['read'])['ok'];blank=copy.deepcopy(proj)
for p in blank['pages']:w=bytes([255])*p['width']*p['height'];p['gray']=w.hex();p['graySha256']=hashlib.sha256(w).hexdigest()
raw=run(blank,['Which Observer is responsible for the step after Dark exposure?']);assert raw['ok'] and raw['result']['objectiveEvidence'][0]['state']=='unresolved';assert not any(p['tableCandidates']or p['numberedDiagramCandidates']for p in raw['result']['projectedPages'])
print("PASS: actual integrated host on left-to-right, right-to-left, ambiguity, retained source and raster ablation")
