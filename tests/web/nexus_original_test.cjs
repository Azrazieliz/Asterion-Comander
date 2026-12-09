// Actual private Nexus dashboard admission, with an isolated media element
// and real Web Crypto checksum. No owner's grant, media or device involved.
const test=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const path=require('node:path');
const {webcrypto,createHash}=require('node:crypto');
const source=fs.readFileSync(path.join(__dirname,'../../asterion_remote/static/nexus_inspection.js'),'utf8');
function fixture(bytes=Buffer.from('fixture source bytes')){
 const sha=createHash('sha256').update(bytes).digest('hex');
 const record={inspection_id:'a'.repeat(32),bytes:bytes.length,sha256:sha,
  original_ready:true,preview_kind:'video',mime:'video/mp4'};
 const state={token:'owner-fixture',page:'nexus'};
 const nodes=new Map(),urls=new Map(),downloads=[],revoked=[],requests=[];
 let seq=0,reply=bytes,declared=bytes.length,headerId=record.inspection_id,onRead=null,streamUrl='/api/v1/nexus-inspection/stream/'+'b'.repeat(32);
 function node(){
  return {hidden:false,value:'',dataset:{},children:[],src:'',textContent:'movie.mp4',
   addEventListener(){},replaceChildren(){this.children=[];},append(x){this.children.push(x);},
   remove(){},removeAttribute(n){delete this[n];},pause(){this.paused=true;},load(){},
   canPlayType(){return 'maybe';},click(){downloads.push({href:this.href,name:this.download});}};
 }
 const $=key=>{if(!nodes.has(key))nodes.set(key,node());return nodes.get(key);};
 const context=vm.createContext({$,state,api:'/api/v1',crypto:webcrypto,Uint8Array,Blob,
  URL:{createObjectURL:blob=>{const url='blob:'+(++seq);urls.set(url,blob);return url;},
       revokeObjectURL:url=>{revoked.push(url);urls.delete(url);}},
  document:{addEventListener(){},createElement:()=>node(),body:node()},
  setTimeout:()=>1,clearTimeout(){},
  fetch:async(url,options)=>{
   requests.push({url,options});
   if(url.endsWith('/stream-open')){
    const {mode}=JSON.parse(options.body);
    return {ok:true,json:async()=>({inspection_id:record.inspection_id,bytes:record.bytes,sha256:record.sha256,mode,url:streamUrl})};
   }
   let data=reply;
   const headers=new Headers({'X-Nexus-Inspection':headerId,'X-Nexus-SHA256':sha,
    'Content-Type':'application/octet-stream','Content-Length':String(declared)});
   if(url.endsWith('/original-range')){
    const {offset,length}=JSON.parse(options.body);
    data=reply.subarray(offset,offset+length);
    headers.set('Content-Length',String(data.length));
    headers.set('X-Nexus-Range-Offset',String(offset));
    headers.set('X-Nexus-Range-SHA256',createHash('sha256').update(data).digest('hex'));
   }
   return {ok:true,headers,arrayBuffer:async()=>{
    if(onRead)onRead();
    return data.buffer.slice(data.byteOffset,data.byteOffset+data.byteLength);
   }};
  }});
 vm.runInContext(source+'\n;globalThis.testUi={nexusUi,nexusOriginal,nexusClearRecord,nexusRootSelection};',context);
 context.testUi.nexusUi.record=record;
 return {$,record,state,urls,downloads,revoked,requests,ui:context.testUi,
  deliver:save=>context.testUi.nexusOriginal(context.testUi.nexusUi.generation,state.token,save),
  changeBytes:x=>{reply=Buffer.from(x);},changeHeaderId:x=>{headerId=x;},
  changeExtent:x=>{declared=x;},onRead:f=>{onRead=f;},streamUrl:x=>{streamUrl=x;}};
}
test('exact verified original bytes are admitted to private local media element',async()=>{
 const f=fixture();await f.deliver(false);
 assert.equal(f.requests.length,1);
 assert.equal(f.requests[0].options.headers.Authorization,'Bearer owner-fixture');
 assert.equal(f.requests[0].options.cache,'no-store');
 assert.equal(f.$('#nexus-video').hidden,false);
 const blob=f.urls.get(f.$('#nexus-video').src);
 assert.equal(blob.type,'video/mp4');
 assert.equal(Buffer.from(await blob.arrayBuffer()).toString(),'fixture source bytes');
 f.ui.nexusClearRecord();
 assert.equal(f.urls.size,0);
 assert.equal(f.$('#nexus-video').hidden,true);
 assert.equal(f.$('#nexus-video').paused,true);
});
test('wrong identity, extent or payload cannot create browser media or download',async()=>{
 for(const kind of ['identity','extent','payload']){
  const f=fixture();
  if(kind==='identity')f.changeHeaderId('b'.repeat(32));
  if(kind==='extent')f.changeExtent(f.record.bytes+1);
  if(kind==='payload')f.changeBytes('x'.repeat(f.record.bytes));
  await assert.rejects(f.deliver(true));
  assert.equal(f.downloads.length,0);assert.equal(f.urls.size,0);
 }
});
test('token replacement during binary fetch cannot expose old media',async()=>{
 const f=fixture();f.onRead(()=>{f.state.token='changed';});
 await f.deliver(false);
 assert.equal(f.urls.size,0);assert.equal(f.downloads.length,0);
});
test('explicit download uses inert blob even when provider type is active content',async()=>{
 const f=fixture();f.record.mime='text/html';f.record.preview_kind='attachment';
 await f.deliver(true);
 assert.equal(f.downloads.length,1);
 const blob=f.urls.get(f.downloads[0].href);
 assert.equal(blob.type,'application/octet-stream');
 assert.equal(Buffer.from(await blob.arrayBuffer()).toString(),'fixture source bytes');
});
test('folder root switch revokes prior media and requests release of exact original',async()=>{
 const f=fixture();await f.deliver(false);
 f.ui.nexusUi.roots=[{account:'fixture',path:'/new'}];f.$('#nexus-root').value='0';
 f.ui.nexusRootSelection();
 assert.equal(f.ui.nexusUi.record,null);assert.equal(f.urls.size,0);
 const last=f.requests.at(-1);
 assert.equal(last.url,'/api/v1/nexus-inspection/close');
 assert.equal(JSON.parse(last.options.body).inspection_id,f.record.inspection_id);
});

test('staged media is assembled from distinct bounded ranges and whole digest verified',async()=>{
 const data=Buffer.alloc(8388608+23,37);data[data.length-1]=91;
 const f=fixture(data);f.record.delivery_mode='bounded_ranges';
 await f.deliver(false);
 assert.equal(f.requests.length,2);
 assert.deepEqual(f.requests.map(r=>JSON.parse(r.options.body).offset),[0,8388608]);
 const blob=f.urls.get(f.$('#nexus-video').src);
 assert.equal(createHash('sha256').update(Buffer.from(await blob.arrayBuffer())).digest('hex'),f.record.sha256);
});
test('staged per-range self hashes cannot replace the admitted whole digest',async()=>{
 const f=fixture(Buffer.alloc(8388608+17,37));f.record.delivery_mode='bounded_ranges';
 f.changeBytes(Buffer.alloc(f.record.bytes,38));
 await assert.rejects(f.deliver(true),/checksum mismatch/);
 assert.equal(f.downloads.length,0);assert.equal(f.urls.size,0);
});


test('large verified original uses the local stream without a whole-size Blob',async()=>{
 const f=fixture();f.record.bytes=8000000000;f.record.delivery_mode='bounded_ranges';
 await f.deliver(false);
 assert.equal(f.requests.length,1);
 assert.equal(f.requests[0].url,'/api/v1/nexus-inspection/stream-open');
 assert.equal(JSON.parse(f.requests[0].options.body).mode,'media');
 assert.equal(f.$('#nexus-video').src,'/api/v1/nexus-inspection/stream/'+'b'.repeat(32));
 assert.equal(f.urls.size,0);
 await f.deliver(true);
 assert.equal(f.downloads.length,1);assert.equal(f.urls.size,0);
 assert.equal(JSON.parse(f.requests[1].options.body).mode,'download');
 f.ui.nexusClearRecord();
 assert.equal(f.$('#nexus-video').paused,true);
 assert.equal(f.revoked.length,0);
});

test('large original stream cannot redirect media or downloads to another origin',async()=>{
 const f=fixture();f.record.bytes=300000000;f.record.delivery_mode='bounded_ranges';
 f.streamUrl('https://unrelated.example/original');
 await assert.rejects(f.deliver(false),/identity/);
 await assert.rejects(f.deliver(true),/identity/);
 assert.equal(f.downloads.length,0);assert.equal(f.urls.size,0);
});
