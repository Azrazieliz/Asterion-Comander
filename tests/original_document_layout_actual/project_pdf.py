"""Private host adapter for a user-selected PDF. No rendering, labels, or
document contents are published. Project only original text-layer observations
plus actual rendered grayscale page samples, not given tables or answers."""
import argparse,pathlib,fitz,hashlib,json
p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);p.add_argument('--width',type=int,default=300);p.add_argument('--page',action='append',type=int);a=p.parse_args();raw=a.source.read_bytes();sha=lambda b:hashlib.sha256(b).hexdigest();root=sha(raw);assert 24<=a.width<=768 and len(raw)<=32<<20
d=fitz.open(stream=raw,filetype='pdf');pages=list(range(len(d)))if a.page is None else [x-1 for x in a.page];assert len(pages)<=120 and len(pages)==len(set(pages));out=[]
for idx in pages:
 assert 0<=idx<len(d);p=d[idx];pix=p.get_pixmap(matrix=fitz.Matrix(a.width/p.rect.width,a.width/p.rect.width),colorspace=fitz.csGRAY,alpha=False);assert pix.n==1 and pix.stride==pix.width;obs=[]
 for b in p.get_text('dict',flags=fitz.TEXT_PRESERVE_LIGATURES|fitz.TEXT_PRESERVE_WHITESPACE)['blocks']:
  for l in b.get('lines',[]):
   text=''.join(s['text'] for s in l['spans']).strip()
   if not text:continue
   visual_box=fitz.Rect(l['bbox'])*p.rotation_matrix;geom=[round(10000*x/z)for x,z in zip(visual_box,[p.rect.width,p.rect.height]*2)]
   if len(text)>4096 or not (0<=geom[0]<geom[2]<=10000 and 0<=geom[1]<geom[3]<=10000):continue
   obs.append({'text':text,'b':geom})
 out.append({'page':idx+1,'width':pix.width,'height':pix.height,'gray':pix.samples.hex(),'graySha256':sha(pix.samples),'textLines':obs})
a.output.write_text(json.dumps({'format':'original-pdf-render-and-text-layer-v1','documentSha256':root,'pageCount':len(d),'pages':out},separators=(',',':'),ensure_ascii=False));print(len(out),'original pages;',sum(len(p['textLines'])for p in out),'unclassified lines;',a.output.stat().st_size,'bytes; source SHA',root)
