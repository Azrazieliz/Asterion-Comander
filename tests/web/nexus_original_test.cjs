// Actual private Nexus dashboard admission, with an isolated media element
// and real Web Crypto checksum. No owner's grant, media or device involved.
const test=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const path=require('node:path');
const os=require('node:os');
const {webcrypto,createHash}=require('node:crypto');
const source=fs.readFileSync(path.join(__dirname,'../../asterion_remote/static/nexus_inspection.js'),'utf8');
function fixture(bytes=Buffer.from('fixture source bytes')){
 const sha=createHash('sha256').update(bytes).digest('hex');
 const record={inspection_id:'a'.repeat(32),bytes:bytes.length,sha256:sha,revision:'c'.repeat(64),
  original_ready:true,preview_kind:'video',mime:'video/mp4'};
 const state={token:'owner-fixture',page:'nexus'};
 const nodes=new Map(),urls=new Map(),downloads=[],revoked=[],requests=[];
 let replyRevision=record.revision;
 let seq=0,reply=bytes,declared=bytes.length,headerId=record.inspection_id,onRead=null,streamUrl='/api/v1/nexus-inspection/stream/'+'b'.repeat(32);
 function node(){
  return {hidden:false,value:'',dataset:{},children:[],src:'',textContent:'movie.mp4',
   addEventListener(event,fn){this[event+'Handler']=fn;},replaceChildren(){this.children=[];},append(x){this.children.push(x);},
   remove(){},removeAttribute(n){delete this[n];},pause(){this.paused=true;},load(){},
   canPlayType(){return 'maybe';},click(){downloads.push({href:this.href,name:this.download});}};
 }
 const $=key=>{if(!nodes.has(key))nodes.set(key,node());return nodes.get(key);};
 const context=vm.createContext({$,state,api:'/api/v1',crypto:webcrypto,Uint8Array,Blob,AbortController,
  URL:{createObjectURL:blob=>{const url='blob:'+(++seq);urls.set(url,blob);return url;},
       revokeObjectURL:url=>{revoked.push(url);urls.delete(url);}},
  document:{addEventListener(){},createElement:()=>node(),body:node()},
  setTimeout:()=>1,clearTimeout(){},
  fetch:async(url,options)=>{
   requests.push({url,options});
   if(url.endsWith('/stream-open')){
    const {mode}=JSON.parse(options.body);
    return {ok:true,json:async()=>({inspection_id:record.inspection_id,bytes:record.bytes,sha256:record.sha256,revision:replyRevision,mode,url:streamUrl})};
   }
   let data=reply;
   const headers=new Headers({'X-Nexus-Inspection':headerId,'X-Nexus-SHA256':sha,
    'Content-Type':'application/octet-stream','Content-Length':String(declared)});
   if(replyRevision!==undefined)headers.set('X-Nexus-Source-Revision',replyRevision);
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
 vm.runInContext(source+'\n;globalThis.testUi={nexusUi,nexusOriginal,nexusClearRecord,nexusRootSelection,NexusSha256};',context);
 context.testUi.nexusUi.record=record;
 return {$,record,state,urls,downloads,revoked,requests,ui:context.testUi,
  deliver:save=>context.testUi.nexusOriginal(context.testUi.nexusUi.generation,state.token,save),
  picker:fn=>{context.showSaveFilePicker=fn;},
  changeBytes:x=>{reply=Buffer.from(x);},changeHeaderId:x=>{headerId=x;},
  changeRevision:x=>{replyRevision=x;},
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

async function localSaveFixture(t,f,{corruptAfterCommit=false}={}){
 const dir=await fs.promises.mkdtemp(path.join(os.tmpdir(),'asterion-nexus-save-'));
 t.after(()=>fs.promises.rm(dir,{recursive:true,force:true}));
 const target=path.join(dir,'owner-selection.bin'),temp=target+'.partial';
 const counters={picked:0,writes:[],reads:[],aborted:false,committed:false};
 await fs.promises.writeFile(target,'existing owner target');
 f.picker(async({suggestedName})=>{
  counters.picked++;assert.equal(suggestedName,'movie.mp4');assert.equal(f.requests.length,0);
  return {
   async createWritable(options){
    assert.equal(options.keepExistingData,false);
    const fd=await fs.promises.open(temp,'wx');
    return {
     async write(bytes){counters.writes.push(bytes.byteLength);await fd.writeFile(Buffer.from(bytes));},
     async close(){
      await fd.close();await fs.promises.rename(temp,target);counters.committed=true;
      if(corruptAfterCommit){
       const changed=await fs.promises.open(target,'r+');
       try{await changed.write(Buffer.from([0]),0,1,0);}finally{await changed.close();}
      }
     },
     async abort(){counters.aborted=true;await fd.close();await fs.promises.unlink(temp);}
    };
   },
   async getFile(){
    assert.equal(counters.committed,true);
    return {size:(await fs.promises.stat(target)).size,slice:(start,end)=>({arrayBuffer:async()=>{
     counters.reads.push([start,end]);
     const fd=await fs.promises.open(target,'r');
     try{
      const buffer=new Uint8Array(end-start),{bytesRead}=await fd.read(buffer,0,buffer.length,start);
      return buffer.buffer.slice(0,bytesRead);
     }finally{await fd.close();}
    }})};
   }
  };
 });
 return {target,temp,counters};
}

test('bounded SHA-256 agrees with Node and SubtleCrypto across splits and padding boundaries',async()=>{
 const {NexusSha256}=fixture().ui;
 for(const length of [0,1,55,56,63,64,65,127,128,4099]){
  const data=Buffer.from(Array.from({length},(_,i)=>(i*221+89)%256));
  const expected=createHash('sha256').update(data).digest('hex');
  for(const window of [1,17,64,123]){
   const digest=new NexusSha256();
   for(let i=0;i<length;i+=window)digest.update(data.subarray(i,i+window));
   assert.equal(digest.hex(),expected);
  }
  assert.equal(Buffer.from(await webcrypto.subtle.digest('SHA-256',data)).toString('hex'),expected);
 }
});

test('owner-selected destination uses bounded authenticated writes and independently reads back the file',async t=>{
 const window=2097152,data=Buffer.alloc(window+37,87);
 const f=fixture(data);f.record.delivery_mode='bounded_ranges';
 const {target,counters}=await localSaveFixture(t,f);
 await f.$('#nexus-save').clickHandler();
 assert.deepEqual(f.requests.map(r=>JSON.parse(r.options.body).offset),[0,window]);
 assert.ok(f.requests.every(r=>r.options.headers.Authorization==='Bearer owner-fixture'&&r.options.cache==='no-store'));
 assert.deepEqual(counters.writes,[window,37]);
 assert.deepEqual(counters.reads,[[0,window],[window,window+37]]);
 assert.equal((await fs.promises.readFile(target)).equals(data),true);
 assert.match(f.$('#nexus-state').textContent,/independently verified the selected destination/);
 assert.equal(f.urls.size+f.downloads.length,0);
});

test('per-range matching hashes never allow incorrect whole staged bytes to replace the owner file',async t=>{
 const f=fixture(Buffer.alloc(2097152+1,19));f.record.delivery_mode='bounded_ranges';
 const {target,temp,counters}=await localSaveFixture(t,f);
 f.changeBytes(Buffer.alloc(f.record.bytes,28));
 await assert.rejects(f.deliver(true),/whole checksum mismatch/);
 assert.equal(counters.aborted,true);assert.equal(counters.committed,false);
 assert.equal(await fs.promises.readFile(target,'utf8'),'existing owner target');
 await assert.rejects(fs.promises.stat(temp),{code:'ENOENT'});
});

test('post-close readback mismatch does not claim destination verified',async t=>{
 const f=fixture();
 const {counters}=await localSaveFixture(t,f,{corruptAfterCommit:true});
 await assert.rejects(f.deliver(true),/was saved, but destination verification failed/);
 assert.equal(counters.committed,true);
 assert.ok(counters.reads.length>0);
 assert.doesNotMatch(f.$('#nexus-state').textContent,/independently verified/);
});

test('picker dismissal never fetches original or hands it to a download manager',async()=>{
 const f=fixture();f.picker(async()=>{const e=Error('dismissed');e.name='AbortError';throw e;});
 await f.deliver(true);
 assert.equal(f.requests.length+f.downloads.length,0);
 assert.match(f.$('#nexus-state').textContent,/cancelled before publication/);
});

test('owner cancel during authenticated range read aborts temporary file and preserves existing destination',async t=>{
 const f=fixture(Buffer.alloc(2097152+1,19));f.record.delivery_mode='bounded_ranges';
 const {target,temp,counters}=await localSaveFixture(t,f);
 f.onRead(()=>f.$('#nexus-close').clickHandler());
 await f.deliver(true);
 assert.equal(counters.aborted,true);assert.equal(counters.committed,false);
 assert.equal(await fs.promises.readFile(target,'utf8'),'existing owner target');
 assert.match(f.$('#nexus-state').textContent,/cancelled before publication/);
 await assert.rejects(fs.promises.stat(temp),{code:'ENOENT'});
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
 assert.match(f.$('#nexus-state').textContent,/destination has not been verified/);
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

test('same-byte originals require the selected revision on every inline, range and stream delivery',async()=>{
 for(const mode of ['inline','bounded_ranges','stream']){
  for(const revision of ['d'.repeat(64),undefined]){
   const f=fixture();
   if(mode!=='inline')f.record.delivery_mode='bounded_ranges';
   if(mode==='stream')f.record.bytes=8000000000;
   f.changeRevision(revision);
   let reads=0;f.onRead(()=>reads++);
   await assert.rejects(f.deliver(false),/identity/);
   await assert.rejects(f.deliver(true),/identity/);
   assert.equal(reads,0);
   assert.equal(f.downloads.length+f.urls.size,0);
   assert.equal(f.$('#nexus-video').src,'');
  }
 }
});

test('same bytes with a stale revision partway through saving abort before publication',async t=>{
 const f=fixture(Buffer.alloc(2097152+1,19));f.record.delivery_mode='bounded_ranges';
 const {target,temp,counters}=await localSaveFixture(t,f);
 f.onRead(()=>f.changeRevision('d'.repeat(64)));
 await assert.rejects(f.deliver(true),/different identity/);
 assert.equal(counters.aborted,true);assert.equal(counters.committed,false);
 assert.deepEqual(counters.writes,[2097152]);
 assert.equal(await fs.promises.readFile(target,'utf8'),'existing owner target');
 await assert.rejects(fs.promises.stat(temp),{code:'ENOENT'});
});

test('invalid local revision cannot reach the file picker, resolver or media element',async()=>{
 for(const revision of [undefined,['c'.repeat(64)],'c'.repeat(63),'C'.repeat(64)]){
  const f=fixture();f.record.revision=revision;
  let picked=false;f.picker(()=>{picked=true;throw Error('unexpected picker');});
  await assert.rejects(f.deliver(true),/revision/);
  await assert.rejects(f.deliver(false),/revision/);
  assert.equal(picked,false);
  assert.equal(f.requests.length+f.downloads.length+f.urls.size,0);
 }
});
