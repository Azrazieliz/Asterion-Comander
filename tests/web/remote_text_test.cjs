const test=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const app=fs.readFileSync(path.resolve(__dirname,'../../asterion_remote/static/app.js'),'utf8');
const region=app.split('// BEGIN acknowledged remote text submission')[1].split('// END acknowledged remote text submission')[0];
function fixture(send,page='desktop'){
 const field={value:'entered text'},button={disabled:false},calls=[],status={},counter={};
 const state={token:'authorized',device:'native',page};
 const els={'#desktop-text':field,'#android-text':field,'#desktop-type':button,'#android-type':button,
   '#desktop-draft-status':status,'#desktop-draft-count':counter};
 const ctx=vm.createContext({state,screenVisible:()=>state.visible!==false,$:key=>els[key],
   controlInput:async(...args)=>{calls.push(args);return send(...args);},
   request:async(...args)=>{calls.push(args);return send(...args);}});
 const draftDecl=app.slice(app.indexOf('const DESKTOP_TEXT_LIMIT='),app.indexOf('let desktopZoom='));
 const draftFunctions=app.slice(app.indexOf('function updateDesktopDraft('),app.indexOf('function clearPendingInputs('));
 vm.runInContext(draftDecl+draftFunctions+region+'\nsubmitDesktopBoundText=async draft=>controlInput("desktop",{action:"verified_text",text:draft});globalThis.submit=submitRemoteText;',ctx);
 return {field,button,calls,state,status,submit:ctx.submit,editDesktop:text=>{
   field.value=text;vm.runInContext('desktopDraftRevision++;updateDesktopDraft()',ctx);
 }};
}
test('exact acknowledged desktop draft is consumed once',async()=>{
 const f=fixture(()=>({ok:true}));
 assert.equal(await f.submit('desktop'),true);
 assert.equal(f.field.value,'');
 assert.equal(await f.submit('desktop'),false);
 assert.equal(f.calls.length,1);
});
test('unknown outcome keeps draft and permits inspection, never automatically repeats',async()=>{
 const f=fixture(()=>{throw Error('outcome unknown');});
 await assert.rejects(f.submit('desktop'),/outcome unknown/);
 assert.equal(f.field.value,'entered text');
 assert.equal(f.calls.length,1);
 assert.equal(f.button.disabled,false);
});
test('unverified acknowledgement does not consume draft',async()=>{
 const f=fixture(()=>({ok:false}),'android');
 await assert.rejects(f.submit('phone'),/not acknowledged/);
 assert.equal(f.field.value,'entered text');
});
test('no overlap and edited text survives late acknowledgement',async()=>{
 let finish;const f=fixture(()=>new Promise(r=>finish=r),'android');
 const first=f.submit('phone');
 assert.equal(await f.submit('phone'),false);
 f.field.value='new draft';finish({ok:true});
 await first;assert.equal(f.field.value,'new draft');assert.equal(f.calls.length,1);
});
test('changed pairing does not consume a new context draft',async()=>{
 let finish;const f=fixture(()=>new Promise(r=>finish=r));
 const first=f.submit('desktop');f.state.token='different';finish({ok:true});
 await first;assert.equal(f.field.value,'entered text');
});

test('a hidden screen cannot send or consume the preserved draft',async()=>{
 const f=fixture(()=>({ok:true}));
 f.state.visible=false;
 await assert.rejects(f.submit('desktop'),/No input was sent/);
 assert.equal(f.calls.length,0);
 assert.equal(f.field.value,'entered text');
});

test('an acknowledged draft is consumed across view changes without sending twice',async()=>{
 let finish;const f=fixture(()=>new Promise(r=>finish=r));
 const first=f.submit('desktop');f.state.page='diagnostics';finish({ok:true});
 await first;assert.equal(f.field.value,'');
 f.state.page='desktop';assert.equal(await f.submit('desktop'),false);
 assert.equal(f.calls.length,1);
});
test('a same-text edit is a new draft and is not reported as sent',async()=>{
 let finish;const f=fixture(()=>new Promise(r=>finish=r));
 const first=f.submit('desktop');f.editDesktop('entered text');finish({ok:true});
 await first;assert.equal(f.field.value,'entered text');
 assert.match(f.status.textContent,/new draft retained/i);
});

test('actual bound desktop text stages >128K exact Unicode bytes and checks the independent receipt',async()=>{
 const crypto=require('node:crypto'),field={dataset:{frameId:'12'}},messages=[],pending=new Map();
 const text='! § café\n😀'.repeat(14000),expected=Buffer.from(text,'utf8'),digest=crypto.createHash('sha256').update(expected).digest('hex');
 const binding={index:1,left:0,top:0,width:3840,height:2160};
 let badDigest=false;
 const socket={readyState:1,bufferedAmount:0,closed:false,close(){this.closed=true;this.readyState=3;},send(raw){
  const msg=JSON.parse(raw);messages.push(msg);
  if(msg.payload.action==='text_apply'){
   const parts=messages.filter(m=>m.payload.action==='text_part').map(m=>Buffer.from(m.payload.data,'base64'));
   assert.deepEqual(Buffer.concat(parts),expected);
   pending.get(msg.id).resolve({ok:true,text_bytes:expected.length,requested_characters:Array.from(text).length,
     text_sha256:badDigest?'0'.repeat(64):digest});
  }
 }};
 const context=vm.createContext({TextEncoder,TextDecoder,Uint8Array,crypto:crypto.webcrypto,btoa,Array,
  livePending:pending,live:socket,liveDesktopText:true,liveDesktopBinding:binding,liveRequestId:0,
  state:{page:'desktop',token:'original'},screenVisible:()=>true,WebSocket:{OPEN:1},
  desktopInputBinding:(sock,id)=>{assert.equal(sock,socket);assert.equal(id,12);return binding;},
  sameDesktopBinding:(x,y)=>x===y,$:()=>field,setTimeout,clearTimeout,performance});
 vm.runInContext(region+'\nglobalThis.send=submitDesktopBoundText;',context);
 const result=await context.send(text);
 assert.equal(result.ok,true);
 assert.equal(messages[0].payload.action,'text_stage');
 assert.equal(messages[0].payload.sha256,digest);
 assert.equal(messages[0].payload.bytes,expected.length);
 assert.equal(messages.at(-1).payload.action,'text_apply');
 assert.equal(messages.at(-1).frame_id,12);
 assert.equal(pending.size,0);
 messages.length=0;badDigest=true;
 await assert.rejects(context.send(text),/checksum or extent/);
 assert.equal(socket.closed,true);
});
