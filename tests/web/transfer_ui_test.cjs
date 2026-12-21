// Run actual transfer workspace functions without an external UI dependency.
// The server-side suite exercises real filesystem publication independently.
const test=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const path=require('node:path');
const root=path.resolve(__dirname,'../..');
const app=fs.readFileSync(path.join(root,'asterion_remote/static/app.js'),'utf8');
const html=fs.readFileSync(path.join(root,'asterion_remote/static/index.html'),'utf8');
const region=app.split('// BEGIN paired transfer workspace')[1].split('// END paired transfer workspace')[0];
const ID='1'.repeat(32),JOB='2'.repeat(32),SHA='a'.repeat(64);
const offer={id:ID,name:'sample.bin',state:'ready',size:1024,sha256:SHA,expires_at_ms:1893456000000};
function fixture(handler){
 const nodes=new Map(),storage=new Map(),calls=[];
 function node(){
  return {value:'',textContent:'',disabled:false,hidden:false,dataset:{},children:[],listeners:{},open:false,
    append(...args){this.children.push(...args);},replaceChildren(...args){this.children=args;},
    addEventListener(name,fn){this.listeners[name]=fn;},removeAttribute(name){delete this[name];},
    showModal(){this.open=true;},close(){this.open=false;}};
 }
 function $(key){if(!nodes.has(key))nodes.set(key,node());return nodes.get(key);}
 const state={token:'fixture',page:'transfers'};
 const context=vm.createContext({$,state,document:{createElement:node},human:n=>n+' B',
  qp:obj=>'?'+new URLSearchParams(obj).toString(),request:async(url,options={})=>{
   calls.push({url,method:options.method||'GET',body:options.body});return handler(url,options);
  },sessionStorage:{getItem:k=>storage.get(k),setItem:(k,v)=>storage.set(k,v),removeItem:k=>storage.delete(k)},
  crypto:{getRandomValues:array=>array.fill(0x22)},
  setTimeout:()=>1,clearTimeout:()=>{},confirm:()=>true,bind:(key,fn)=>$(key).addEventListener('click',fn)});
 vm.runInContext(region+'\n globalThis.ui={transferUi,folderUi,startFolderOperation,pollFolderOperation,usePreparedFolder,refreshFolderOperation,folderVerified,refreshTransfers,submitTransfer,submitBatch,pollTransfer,renderTransfer,transferRemember,transferVerified,transferControls,clearTransferMonitor,selectTransferFolder,browseTransferFolder,transferParent,transferJoin,cancelMonitoredTransfer,bindTransferUi};',context);
 context.ui.bindTransferUi();
 return {ui:context.ui,$,calls,storage};
}
function receipt(extra={}){
 return {id:JOB,direction:'phone_to_pc',pc_name:'sample.bin',export_id:ID,size:1024,bytes_sent:1024,sha256:SHA,
   state:'completed',worker_active:false,result:{verified:true,direction:'phone_to_pc',name:'sample.bin',size:1024,sha256:SHA},...extra};
}
test('visible transfer workspace has every bound control',()=>{
 assert.match(html,/<section id="transfers" class="page"/);
 assert.match(html,/data-page="transfers"/);
 for(const match of region.matchAll(/['"]#(transfer-[a-z-]+)['"]/g))
   assert.equal((html.match(new RegExp('id="'+match[1]+'"','g'))||[]).length,1,match[1]);
});
test('receive uses authorized export and verifies durable completion',async()=>{
 const f=fixture((url)=>{
   if(url==='/phone/exports')return {ok:true,exports:[offer]};
   if(url==='/phone/exports/receive')return {id:JOB,direction:'phone_to_pc'};
   if(url==='/phone/transfers/'+JOB)return receipt();
   throw Error('unexpected '+url);
 });
 await f.ui.refreshTransfers();
 assert.match(f.$('#transfer-offer').textContent,/sample\.bin/);
 assert.equal(f.$('#transfer-destination').value,'Downloads/sample.bin');
 assert.equal(f.$('#transfer-receive').disabled,false);
 f.$('#transfer-destination').value='D:/chosen/sample.bin';
 await f.ui.submitTransfer('phone_to_pc');
 assert.equal(f.$('#transfer-phase').textContent,'Verified');
 assert.equal(f.$('#transfer-progress').value,100);
 assert.match(f.$('#transfer-checksum').textContent,new RegExp(SHA));
 assert.equal(f.storage.get('asterion_transfer_receipt'),JOB);
 const writes=f.calls.filter(c=>c.method==='POST');
 assert.equal(writes.length,1);
 assert.equal(writes[0].url,'/phone/exports/receive');
 assert.equal(writes[0].body.export_id,ID);
 assert.equal(writes[0].body.pc_path,'D:/chosen/sample.bin');
});
test('explicit resume uses retained identity endpoint, not new receive',async()=>{
 const f=fixture((url)=>{
   if(url==='/phone/exports')return {ok:true,exports:[offer]};
   if(url==='/phone/exports/'+JOB+'/resume')return {id:JOB,direction:'phone_to_pc'};
   if(url==='/phone/transfers/'+JOB)return receipt();
   throw Error('unexpected '+url);
 });
 await f.ui.refreshTransfers();f.ui.transferRemember(JOB);
 f.ui.renderTransfer(receipt({state:'outcome_unknown',bytes_sent:512,result:null}));
 f.$('#transfer-destination').value='D:/original/sample.bin';
 await f.ui.submitTransfer('phone_to_pc',true);
 assert.equal(f.calls.filter(c=>c.method==='POST').length,1);
 assert.equal(f.calls.find(c=>c.method==='POST').url,'/phone/exports/'+JOB+'/resume');
 assert.equal(f.$('#transfer-phase').textContent,'Verified');
});
test('forward submission has correct path and inconsistent receipt is not a success',async()=>{
 const f=fixture((url)=>{
   if(url==='/phone/transfers')return {id:JOB};
   if(url==='/phone/transfers/'+JOB)return receipt({direction:'pc_to_phone',result:{
     verified:true,name:'sample.bin',size:1024,sha256:'b'.repeat(64),
     location:'Downloads/Asterion Control/sample.bin',android_uri:'content://media/1'}});
   throw Error('unexpected '+url);
 });
 f.$('#transfer-source').value='D:/chosen/sample.bin';
 await f.ui.submitTransfer('pc_to_phone');
 assert.equal(f.calls[0].url,'/phone/transfers');
 assert.equal(f.calls[0].body.pc_path,'D:/chosen/sample.bin');
 assert.equal(f.calls[0].body.request_id,JOB);
 assert.equal(f.$('#transfer-phase').textContent,'Unverified receipt');
 assert.equal(f.$('#transfer-checksum').hidden,true);
});
test('uncertain submission blocks automatic replay until explicit review',async()=>{
 const f=fixture(()=>{throw Error('connection lost');});
 f.$('#transfer-source').value='original.bin';
 await f.ui.submitTransfer('pc_to_phone');
 await f.ui.submitTransfer('pc_to_phone');
 assert.equal(f.calls.length,1);
 assert.equal(f.$('#transfer-send').disabled,true);
 assert.equal(f.storage.get('asterion_transfer_receipt'),JOB);
 assert.equal(f.$('#transfer-receipt').value,JOB);
 assert.match(f.$('#transfer-status').textContent,/No automatic resend/);
 f.ui.clearTransferMonitor();
 assert.equal(f.$('#transfer-send').disabled,false);
 assert.equal(f.calls.length,1);
});
test('browse uses only authorized directory entries and preserves path',async()=>{
 const f=fixture((url)=>{
   if(url.startsWith('/files?'))return {path:'D:/folder',items:[
    {name:'inside',path:'D:/folder/inside',directory:true},
    {name:'<sample>.bin',path:'D:/folder/<sample>.bin',directory:false,size:32}]};
   throw Error('unexpected '+url);
 });
 await f.ui.browseTransferFolder('D:/folder');
 assert.equal(f.$('#transfer-folder-items').children.length,2);
 const file=f.$('#transfer-folder-items').children[1];
 assert.equal(file.children[0].textContent,'<sample>.bin');
 file.listeners.click();
 assert.equal(f.$('#transfer-source').value,'D:/folder/<sample>.bin');
 assert.equal(f.ui.transferParent('D:/folder'),'D:/');
 assert.equal(f.ui.transferParent('D:/'),'D:/');
 assert.equal(f.ui.transferJoin('D:/','sample.bin'),'D:/sample.bin');
});
test('cancellation is requested once and terminal receipt is read',async()=>{
 const f=fixture((url)=>{
   if(url==='/phone/transfers/'+JOB+'/cancel')return {ok:true};
   if(url==='/phone/transfers/'+JOB)return receipt({state:'cancelled',worker_active:false,result:null,bytes_sent:10});
   throw Error('unexpected '+url);
 });
 f.ui.transferRemember(JOB);
 f.ui.renderTransfer(receipt({state:'transferring',worker_active:true,bytes_sent:10,result:null}));
 await f.ui.cancelMonitoredTransfer();
 assert.equal(f.calls.filter(c=>c.method==='POST').length,1);
 assert.equal(f.$('#transfer-phase').textContent,'Cancelled');
 assert.equal(f.$('#transfer-cancel').disabled,true);
});
test('choose the second prepared file without submitting the first',async()=>{
 const second={...offer,id:'3'.repeat(32),name:'second.bin'};
 const f=fixture(url=>url==='/phone/exports'?{ok:true,exports:[offer,second]}:Promise.reject(Error(url)));
 await f.ui.refreshTransfers();
 const picker=f.$('#transfer-files-choice');
 assert.equal(picker.hidden,false);
 picker.listeners.change({target:{value:second.id}});
 assert.equal(f.ui.transferUi.offer.id,second.id);
 assert.equal(f.$('#transfer-destination').value,'Downloads/second.bin');
 assert.equal(f.calls.filter(c=>c.method==='POST').length,0);
});


test('lost forward submission retains exact receipt before dispatch and recovers by GET',async()=>{
 let f;
 f=fixture((url,options)=>{
   if(url==='/phone/transfers'&&options.method==='POST'){
    assert.equal(f.storage.get('asterion_transfer_receipt'),JOB);
    assert.equal(options.body.request_id,JOB);
    throw Error('ack lost after admission');
   }
   if(url==='/phone/transfers/'+JOB)return receipt({direction:'pc_to_phone',state:'outcome_unknown',
      bytes_sent:0,phone_transfer_id:JOB,result:null});
   if(url==='/phone/exports')return {ok:true,exports:[]};
   throw Error('unexpected '+url);
 });
 f.$('#transfer-source').value='D:/original/sample.bin';
 await f.ui.submitTransfer('pc_to_phone');
 assert.equal(f.$('#transfer-send').disabled,true);
 await f.ui.refreshTransfers();
 assert.equal(f.ui.transferUi.id,JOB);
 assert.equal(f.$('#transfer-phase').textContent,'Needs review');
 assert.equal(f.$('#transfer-resume').disabled,false);
 assert.equal(f.calls.filter(c=>c.method==='POST').length,1);
});


const BATCH_CHILD='4'.repeat(32);
function batchReceipt(extra={}){
 const child={id:BATCH_CHILD,name:'sample.bin',state:'completed',size:1024,bytes_sent:1024,
  verified:true,sha256:SHA,result:{verified:true,name:'sample.bin',size:1024,sha256:SHA,
   location:'Downloads/Asterion Control/sample.bin',android_uri:'content://media/1'}};
 return {id:JOB,kind:'batch',direction:'pc_to_phone',state:'completed',worker_active:false,
  files_total:1,files_verified:1,size:1024,bytes_sent:1024,children:[child],...extra};
}
test('batch receipt retained before dispatch and each child checked',async()=>{
 let f;
 f=fixture((url,options)=>{
  if(url==='/phone/transfer-batches'){
   assert.equal(f.storage.get('asterion_transfer_receipt'),JOB);
   assert.equal(options.body.request_id,JOB);
   assert.deepEqual(Array.from(options.body.paths),['D:/sample.bin']);
   return {id:JOB,kind:'batch',direction:'pc_to_phone'};
  }
  if(url==='/phone/transfers/'+JOB)return batchReceipt();
  if(url==='/phone/transfers/'+BATCH_CHILD)return receipt({id:BATCH_CHILD,direction:'pc_to_phone',
   result:batchReceipt().children[0].result});
  throw Error(url);
 });
 f.$('#transfer-batch-source').value='D:/sample.bin';
 await f.ui.submitBatch('pc_to_phone');
 assert.equal(f.$('#transfer-phase').textContent,'Verified');
 assert.match(f.$('#transfer-count').textContent,/1 \/ 1 files verified/);
 assert.equal(f.$('#transfer-batch-children').hidden,false);
 const panel=f.$('#transfer-batch-children').children[0];
 await panel.children[panel.children.length-1].listeners.click();
 assert.equal(f.ui.transferUi.id,BATCH_CHILD);
 assert.equal(f.$('#transfer-phase').textContent,'Verified');
 assert.equal(f.calls.filter(c=>c.method==='POST').length,1);
});
test('batch lost acknowledgement never resends',async()=>{
 let f;
 f=fixture((url)=>{
  if(url==='/phone/transfer-batches')throw Error('response lost');
  if(url==='/phone/transfers/'+JOB)return batchReceipt({state:'outcome_unknown',files_verified:0,bytes_sent:0,
   children:[{id:BATCH_CHILD,name:'sample.bin',state:'outcome_unknown',size:1024,bytes_sent:0,verified:false}]});
  if(url==='/phone/exports')return {ok:true,exports:[]};
  throw Error(url);
 });
 f.$('#transfer-batch-source').value='D:/sample.bin';
 await f.ui.submitBatch('pc_to_phone');
 assert.equal(f.$('#transfer-batch-send').disabled,true);
 await f.ui.refreshTransfers();
 assert.equal(f.$('#transfer-phase').textContent,'Needs review');
 assert.equal(f.$('#transfer-resume').disabled,true);
 assert.equal(f.calls.filter(c=>c.method==='POST').length,1);
});
test('prepared files selected together into explicit Windows folder',async()=>{
 const second={...offer,id:'3'.repeat(32),name:'second.bin'};
 const f=fixture((url,options)=>{
  if(url==='/phone/exports')return {ok:true,exports:[offer,second]};
  if(url==='/phone/transfer-batches'){
   assert.deepEqual(Array.from(options.body.export_ids),[ID,second.id]);
   assert.equal(options.body.destination_folder,'D:/received');
   return {id:JOB,kind:'batch',direction:'phone_to_pc'};
  }
  if(url==='/phone/transfers/'+JOB)return {id:JOB,kind:'batch',direction:'phone_to_pc',
   state:'queued',worker_active:true,files_total:2,files_verified:0,size:2048,bytes_sent:0,
   children:[{id:BATCH_CHILD,name:offer.name,state:'pending',size:1024,bytes_sent:0,verified:false},
    {id:'5'.repeat(32),name:second.name,state:'pending',size:1024,bytes_sent:0,verified:false}]};
  throw Error(url);
 });
 await f.ui.refreshTransfers();
 for(const label of f.$('#transfer-batch-export-list').children){
  label.children[0].checked=true;label.children[0].listeners.change();
 }
 f.$('#transfer-batch-folder').value='D:/received';
 await f.ui.submitBatch('phone_to_pc');
 assert.equal(f.$('#transfer-phase').textContent,'Queued');
 assert.equal(f.$('#transfer-batch-receive').disabled,true);
 assert.equal(f.calls.filter(c=>c.method==='POST').length,1);
});
test('inconsistent aggregate or child checksum cannot report batch completion',async()=>{
 const wrong=batchReceipt();wrong.children[0].result.sha256='b'.repeat(64);
 const f=fixture(url=>url==='/phone/transfers/'+JOB?wrong:Promise.reject(Error(url)));
 f.ui.transferRemember(JOB);await f.ui.pollTransfer(JOB);
 assert.equal(f.ui.transferUi.unresolved,true);
 assert.notEqual(f.$('#transfer-phase').textContent,'Verified');
 assert.match(f.$('#transfer-status').textContent,/Unverified completed child/);
});


function folderReceipt(action='prepare',extra={}){
 return {id:JOB,action,state:'completed',worker_active:false,phase_bytes:128,
  result:{root:'Source',files:2,directories:3,bytes:128,verified:true,...(action==='prepare'?
    {bundle_path:'D:/staging/Control-'+JOB+'.control-folder.zip',bundle_bytes:2048}:{restored_path:'D:/restored/Source'})},...extra};
}
test('folder preparation retains original operation ID and feeds verified bundle into existing transfer source',async()=>{
 let f;
 f=fixture((url,options)=>{
  if(url==='/phone/folder-operations'){
   assert.equal(options.method,'POST');
   assert.equal(f.storage.get('asterion_folder_operation_receipt'),JOB);
   assert.equal(options.body.source_path,'D:/original/Source');
   assert.equal(options.body.destination_folder,'D:/staging');
   assert.equal(options.body.action,'prepare');
   return folderReceipt();
  }
  if(url==='/phone/folder-operations/'+JOB)return folderReceipt();
  throw Error(url);
 });
 f.$('#transfer-folder-operation-source').value='D:/original/Source';
 f.$('#transfer-folder-operation-destination').value='D:/staging';
 await f.ui.startFolderOperation();
 assert.equal(f.$('#transfer-folder-operation-phase').textContent,'Verified');
 assert.equal(f.$('#transfer-folder-operation-use').disabled,false);
 f.ui.usePreparedFolder();
 assert.equal(f.$('#transfer-source').value,folderReceipt().result.bundle_path);
 assert.equal(f.calls.filter(c=>c.method==='POST').length,1); // no automatic send
});
test('folder restore uses explicit destination and verified result, never implies transfer from prep',async()=>{
 const f=fixture((url,options)=>{
  if(url==='/phone/folder-operations'){
   assert.equal(options.body.action,'restore');
   assert.equal(options.body.source_path,'D:/received/source.control-folder.zip');
   assert.equal(options.body.destination_folder,'D:/restored');
   return folderReceipt('restore');
  }
  if(url==='/phone/folder-operations/'+JOB)return folderReceipt('restore');
  throw Error(url);
 });
 f.$('#transfer-folder-operation-action').value='restore';
 f.$('#transfer-folder-operation-source').value='D:/received/source.control-folder.zip';
 f.$('#transfer-folder-operation-destination').value='D:/restored';
 await f.ui.startFolderOperation();
 assert.equal(f.$('#transfer-folder-operation-phase').textContent,'Verified');
 assert.match(f.$('#transfer-folder-operation-status').textContent,/Restored and read back/);
 assert.equal(f.$('#transfer-folder-operation-use').disabled,true);
});
test('lost folder submission acknowledgement uses only read-only recovery',async()=>{
 const f=fixture((url,options)=>{
  if(url==='/phone/folder-operations')throw Error('response lost');
  if(url==='/phone/folder-operations/'+JOB)return folderReceipt('prepare',{state:'outcome_unknown',result:null});
  throw Error(url);
 });
 f.$('#transfer-folder-operation-source').value='D:/original';
 f.$('#transfer-folder-operation-destination').value='D:/staging';
 await f.ui.startFolderOperation();
 assert.equal(f.ui.folderUi.unresolved,true);
 assert.equal(f.$('#transfer-folder-operation-start').disabled,true);
 await f.ui.refreshFolderOperation();
 assert.equal(f.$('#transfer-folder-operation-phase').textContent,'outcome_unknown');
 assert.equal(f.$('#transfer-folder-operation-use').disabled,true);
 assert.equal(f.calls.filter(c=>c.method==='POST').length,1);
});
test('unverified or unavailable folder result cannot be offered as a transfer source',async()=>{
 const row=folderReceipt();
 row.result.verified=false;
 const f=fixture(url=>url==='/phone/folder-operations/'+JOB?row:Promise.reject(Error(url)));
 f.storage.set('asterion_folder_operation_receipt',JOB);
 await f.ui.refreshFolderOperation();
 assert.equal(f.$('#transfer-folder-operation-phase').textContent,'Result unavailable');
 assert.equal(f.$('#transfer-folder-operation-use').disabled,true);
 f.ui.usePreparedFolder();
 assert.equal(f.$('#transfer-source').value,'');
});
test('lost receive acknowledgement performs one exact receipt-only lookup',async()=>{
 const p='D:/chosen/sample.bin';
 const f=fixture((url)=>{
  if(url==='/phone/exports')return {ok:true,exports:[offer]};
  if(url==='/phone/exports/receive'){
   f.ui.transferUi.offer={...offer,id:'8'.repeat(32)};
   throw Error('ack lost after dispatch');
  }
  if(url==='/phone/exports/receipt')return {id:JOB,direction:'phone_to_pc',receipt_only:true};
  if(url==='/phone/transfers/'+JOB)return receipt();
  throw Error('unexpected '+url);
 });
 await f.ui.refreshTransfers();
 f.$('#transfer-destination').value=p;
 await f.ui.submitTransfer('phone_to_pc');
 const posts=f.calls.filter(c=>c.method==='POST');
 assert.deepEqual(posts.map(c=>[c.url,c.body.export_id,c.body.pc_path]),[
  ['/phone/exports/receive',ID,p],['/phone/exports/receipt',ID,p]]);
 assert.equal(f.$('#transfer-phase').textContent,'Verified');
});
test('lost resume acknowledgement does not treat an older receipt as the new resume',async()=>{
 const f=fixture((url)=>{
  if(url==='/phone/exports')return {ok:true,exports:[offer]};
  if(url==='/phone/exports/'+JOB+'/resume')throw Error('ack lost');
  throw Error('unexpected '+url);
 });
 await f.ui.refreshTransfers();f.ui.transferRemember(JOB);
 f.ui.renderTransfer(receipt({state:'outcome_unknown',bytes_sent:512,result:null}));
 f.$('#transfer-destination').value='D:/original/sample.bin';
 await f.ui.submitTransfer('phone_to_pc',true);
 assert.deepEqual(f.calls.filter(c=>c.method==='POST').map(c=>c.url),['/phone/exports/'+JOB+'/resume']);
 assert.equal(f.ui.transferUi.unresolved,true);
});
