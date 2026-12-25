"""Bounded original public DAVIS image/mask ZIP random-access reads. Only
selected JPEG/PNG entries, no full archive, audio, or repository publication.
Set CONTROL_DAVIS_WORK to a separate private scratch directory."""
import io,zipfile,urllib.request,pathlib,json,sys,hashlib,re,collections,os
URL='https://data.vision.ee.ethz.ch/csergi/share/davis/DAVIS-2017-trainval-480p.zip';SIZE=832766765;MEM=1<<20;MAX=32<<20
D=pathlib.Path(os.environ['CONTROL_DAVIS_WORK']).resolve();D.mkdir(parents=True,exist_ok=True)
class RandomAccess(io.RawIOBase):
 def __init__(self):self.p=0;self.cache={};self.bytes=0
 def readable(self):return True
 def seekable(self):return True
 def tell(self):return self.p
 def seek(self,off,whence=0):
  pos=off+(0 if whence==0 else self.p if whence==1 else SIZE);assert 0<=pos<=SIZE;self.p=pos;return pos
 def block(self,k):
  if k in self.cache:return self.cache[k]
  start=k*MEM;stop=min(SIZE-1,(k+1)*MEM-1);name=D/f'block-{k}.bin';want=stop-start+1
  if name.exists() and name.stat().st_size==want:b=name.read_bytes()
  else:
   if self.bytes+want>MAX:raise OSError('bounded sample acquisition exhausted')
   for k2 in range(3):
    try:
     with urllib.request.urlopen(urllib.request.Request(URL,headers={'Range':f'bytes={start}-{stop}','Accept-Encoding':'identity'}),timeout=30)as req:
      assert req.status==206 and req.headers.get('Content-Range')==f'bytes {start}-{stop}/{SIZE}',(req.status,req.headers.get('Content-Range'));b=req.read(want+1);assert len(b)==want;break
    except Exception:
     if k2==2:raise
   self.bytes+=len(b);name.write_bytes(b);print('read exact archive range',start,stop,'networkTotal',self.bytes,flush=True)
  if len(self.cache)>=8:self.cache.pop(next(iter(self.cache)))
  self.cache[k]=b;return b
 def read(self,n=-1):
  n=SIZE-self.p if n<0 else min(n,SIZE-self.p);parts=[]
  while n:
   i=self.p//MEM;off=self.p%MEM;data=self.block(i);v=data[off:off+n];parts.append(v);self.p+=len(v);n-=len(v)
  return b''.join(parts)
z=zipfile.ZipFile(RandomAccess());names=z.namelist();images=collections.Counter();rx=re.compile(r'(?:^|/)JPEGImages/480p/([^/]+)/([0-9]+)\.jpg$')
for v in names:
 m=rx.search(v)
 if m:images[m.group(1)]+=1
print('official image sequence catalogue:',dict(sorted(images.items())),flush=True)
if len(sys.argv)==1:sys.exit(0)
out=[]
for spec in sys.argv[1:]:
 seq,stop,step=spec.split(':');stop,step=int(stop),int(step);assert seq in images and 0<stop<=100 and 0<step<=20
 root=D/'samples'/seq;root.mkdir(parents=True,exist_ok=True);rows=[]
 for t in range(0,min(stop,images[seq]),step):
  jj=[v for v in names if v.endswith(f'/JPEGImages/480p/{seq}/{t:05d}.jpg')or v==f'JPEGImages/480p/{seq}/{t:05d}.jpg'];aa=[v for v in names if v.endswith(f'/Annotations/480p/{seq}/{t:05d}.png')or v==f'Annotations/480p/{seq}/{t:05d}.png'];assert len(jj)==len(aa)==1
  row={'ordinal':t}
  for label,seg,ext in [('originalFrame',jj[0],'jpg'),('independentAnnotation',aa[0],'png')]:
   fn=root/f'{t:05d}.{ext}';data=z.read(seg);assert len(data)<3<<20;fn.write_bytes(data);row[label]={'archiveEntry':seg,'sha256':hashlib.sha256(data).hexdigest(),'bytes':len(data)}
  rows.append(row)
 out.append({'sequence':seq,'frames':rows})
(D/'acquisition.json').write_text(json.dumps({'sourcePublisher':URL,'officialDatasetPage':'https://davischallenge.org/davis2017/code.html','archiveBytes':SIZE,'sourceFramesAndAnnotationsNotRepublished':True,'sequences':out},indent=2));print('qualified source file pins',[(x['sequence'],len(x['frames']))for x in out])
