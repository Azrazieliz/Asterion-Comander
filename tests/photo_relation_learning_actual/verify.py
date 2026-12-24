"""Actual native pixel-conditioned relation learning from independent original photos.
Run with: verify.py KERNEL DATA_DIR fit|held
DATA_DIR holds separately acquired original licensed source metadata and JPEGs.
The held partition must not be acquired/opened until the fit receipt is sealed.
"""
import collections,concurrent.futures,hashlib,json,pathlib,subprocess,sys,threading,time
from PIL import Image,ImageOps
kernel=pathlib.Path(sys.argv[1]).resolve(); data=pathlib.Path(sys.argv[2]).resolve(); phase=sys.argv[3]
local=threading.local(); processes=[]; lock=threading.Lock()
def call(q):
    p=getattr(local,'p',None)
    if p is None or p.poll() is not None:
        p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
        local.p=p
        with lock:processes.append(p)
    p.stdin.write(json.dumps(q,separators=(',',':'))+'\n');p.stdin.flush()
    reply=json.loads(p.stdout.readline());assert reply['ok'],reply.get('error');return reply['result']
def extract(item):
    row,annotation=item
    q={k:annotation[k] for k in ('subjectClassId','objectClassId','subjectBox','objectBox')}
    token=hashlib.sha256(json.dumps(q,sort_keys=True).encode()).hexdigest()
    dest=data/f'features-{row["id"]}-{token}.json'
    f=None
    if dest.exists():
        try: f=json.loads(dest.read_text())
        except (ValueError,OSError): pass
    if f is None:
        p=data/'images'/f'{row["id"]}.jpg'; assert hashlib.sha256(p.read_bytes()).hexdigest()==row['samplePhotoSha256']
        im=ImageOps.exif_transpose(Image.open(p)).convert('RGB'); raw=im.tobytes()
        f=call({'operation':'cognition.vision.relation_grounding.extract','width':im.width,'height':im.height,'rgb':list(raw),**q,'grant':{'memoryBytes':512<<20}})
        assert f['features']['sourcePhotoSha256']==hashlib.sha256(raw).hexdigest() and not f['features']['relationAnnotationSupplied']
        tmp=dest.with_name(dest.name+f'.{threading.get_ident()}.tmp')
        tmp.write_text(json.dumps(f,separators=(',',':')));tmp.replace(dest)
    return {'sourceGroup':row['id'],'originalRelation':annotation['relation'],'extraction':f}
def read(part,rows,labels=None):
    rows=[row for row in rows if row['partition']==part and 'error' not in row]
    items=[]; seen=set()
    for row in rows:
        for a in row['originalRelations']:
            key=(row['id'],json.dumps(a,sort_keys=True))
            if key in seen or labels is not None and a['relation'] not in labels:continue
            seen.add(key);items.append((row,a))
    start=time.monotonic();result=[]
    print(part,len(rows),'original photos,',len(items),'annotated source pairs',flush=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        for idx,r in enumerate(pool.map(extract,items)):
            result.append(r)
            if (idx+1)%25==0 or idx+1==len(items):print(part,idx+1,'/',len(items),round(time.monotonic()-start),'sec',flush=True)
    (data/f'{part}-native-feature-evidence.json').write_text(json.dumps(result,separators=(',',':')))
    return result
try:
    if phase=='fit':
        rows=json.loads((data/'fit-selection-acquired.json').read_text())
        fit=read('fit',rows);classes={r['originalRelation'] for r in fit}
        selection=read('selection',rows,classes)
        model=call({'operation':'cognition.vision.relation_grounding.fit','fit':fit,'selection':selection,'grant':{'memoryBytes':768<<20,'epochs':30}})
        assert not model['heldOpened'];(data/'fit-result.json').write_text(json.dumps(model,indent=2));print('FROZEN',model['modelDigest'],model['selectionMetrics'],flush=True)
    elif phase=='held':
        model=json.loads((data/'fit-result.json').read_text());rows=json.loads((data/'held-acquired.json').read_text())
        h=read('held',rows,set(model['model']['classes']))
        result=call({'operation':'cognition.vision.relation_grounding.assess','model':model['model'],'modelDigest':model['modelDigest'],'held':h,'grant':{'memoryBytes':768<<20}})
        assert not result['heldParametersUpdated'];(data/'held-assessment.json').write_text(json.dumps(result,indent=2));print('HELD',json.dumps(result),flush=True)
    else:raise ValueError(phase)
finally:
    for p in processes:
        if p.poll() is None:p.stdin.close();p.wait(timeout=15)
