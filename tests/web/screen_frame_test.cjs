// Run the actual dashboard frame admission code with controlled decode timing.
const test=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const path=require('node:path');
const source=fs.readFileSync(path.join(__dirname,'../../asterion_remote/static/app.js'),'utf8');
const frames=source.split('// BEGIN authenticated frame admission')[1].split('// END authenticated frame admission')[0];
const control=source.slice(source.indexOf('async function controlInput('),source.indexOf('function friendlyError('));
const bindingHelpers=source.slice(source.indexOf('function validDesktopBinding('),source.indexOf('async function discoverMonitors('));
const live=source.slice(source.indexOf('function resetLiveScreen(){'),source.indexOf('function screenCoords('));
function fixture(){
 let now=1000,serial=0;const deferred=[],nodes=new Map(),urls=new Map(),revoked=[],sockets=[];
 function image(detached=false){
  const classes=new Set();
  return {src:'',dataset:{},style:{},naturalWidth:0,naturalHeight:0,complete:false,
   classList:{contains:x=>classes.has(x),add:x=>classes.add(x),remove:x=>classes.delete(x)},
   querySelector:()=>null,removeAttribute(name){if(name==='src'){this.src='';this.complete=false;this.naturalWidth=0;this.naturalHeight=0;}},
   decode(){
    const blob=urls.get(this.src);
    if(!blob)return Promise.reject(Error('invalid image'));
    if(blob.reject)return Promise.reject(Error('corrupt frame'));
    if(detached&&blob.hold)return new Promise(resolve=>deferred.push(()=>{this.naturalWidth=blob.width;this.naturalHeight=blob.height;this.complete=true;resolve();}));
    this.naturalWidth=blob.width;this.naturalHeight=blob.height;this.complete=true;
    return Promise.resolve();
   }};
 }
 const $=key=>{if(!nodes.has(key))nodes.set(key,image());return nodes.get(key);};
 $('#desktop-monitor').value='1';$('#desktop-fps').value='12';
 const state={token:'owner-key',page:'desktop',device:'',imageUrl:null,phoneUrl:null};
 class Socket{
  constructor(url){this.url=url;this.readyState=0;this.closed=false;this.sent=[];sockets.push(this);}
  close(){this.closed=true;this.readyState=3;}
  send(body){this.sent.push(JSON.parse(body));}
 }
 Socket.OPEN=1;
 const context=vm.createContext({$,state,Image:function(){return image(true);},ArrayBuffer,DataView,Uint8Array,Blob:class {constructor(parts,options){this.size=parts[0].byteLength;this.type=options.type;this.width=640;this.height=480;}} ,
  URL:{createObjectURL:blob=>{const url='blob:'+(++serial);urls.set(url,blob);return url;},revokeObjectURL:url=>{revoked.push(url);urls.delete(url);}},
  performance:{now:()=>now},setTimeout:()=>1,clearTimeout:()=>{},setInterval:()=>1,clearInterval:()=>{},
  WebSocket:Socket,location:{protocol:'http:',host:'localhost:8765'},clearPendingInputs:()=>{},phoneStatus:()=>{},
  document:{querySelector:()=>null},toast:()=>{},screen:()=>{},friendlyError:e=>String(e)});
 vm.runInContext('let live=null,liveTarget=null,liveStarted=0,liveRetry=null,screenEpoch=0,frameTimer,liveRequestId=0;const livePending=new Map();let desktopMonitorToken=state.token,desktopMonitors=new Map([["1",{index:1,left:-100,top:0,width:640,height:480}]]),liveDesktopBinding=null,liveDesktopText=false;const FRAME_MAX_AGE=5000,STREAM_START_GRACE=10000,decodedQueues=new WeakMap();let desktopRaster="";function resetDesktopZoom(){};'+frames+bindingHelpers+live+control+
  ';globalThis.ui={showDecodedFrame,invalidateFrame,freshFrame,screenContext,contextCurrent,startLive,checkScreenRefresh,resetLiveScreen,setEmbeddedScreenVisible,decodeDesktopEnvelope,desktopInputBinding,controlInput};',context);
 function blob(width=640,height=480,extra={}){return {size:200,type:'image/jpeg',width,height,...extra};}
 const img=$('#desktop-image');img.id='desktop-image';
 function submit(data,at=now,current=()=>true){return context.ui.showDecodedFrame(img,data,'#desktop-empty','imageUrl',current,at);}
 return {ui:context.ui,$,state,img,submit,blob,deferred,urls,revoked,sockets,
  advance:ms=>{now+=ms;},now:()=>now};
}
test('faster incoming frames do not starve one actual decode and only latest pending is retained',async()=>{
 const f=fixture();
 const first=f.submit(f.blob(640,480,{hold:true}));
 f.advance(1);const middle=f.submit(f.blob(800,600));
 f.advance(1);const latest=f.submit(f.blob(1024,768));
 assert.equal(await middle,false);
 assert.equal(f.deferred.length,1);
 f.deferred.shift()();
 assert.equal(await first,true);
 assert.equal(await latest,true);
 assert.equal(f.img.naturalWidth,1024);
 assert.equal(f.img.dataset.frameAt,String(f.now()));
 assert.equal(f.urls.size,1);
 assert.equal(f.ui.freshFrame(f.img),true);
});
test('revoked or replaced display cannot publish a formerly authorized in-flight frame',async()=>{
 const f=fixture();
 const ctx=f.ui.screenContext('desktop');
 const first=f.submit(f.blob(640,480,{hold:true}),f.now(),()=>f.ui.contextCurrent(ctx));
 f.state.token='changed';
 f.ui.invalidateFrame(f.img,'#desktop-empty','imageUrl');
 f.deferred.shift()();
 assert.equal(await first,false);
 assert.equal(f.img.classList.contains('shown'),false);
 assert.equal(f.urls.size,0);
 assert.equal(f.ui.freshFrame(f.img),false);
});
test('slow decode and out-of-order snapshot never manufacture freshness',async()=>{
 const f=fixture();
 const stalled=f.submit(f.blob(640,480,{hold:true}));
 f.advance(6000);f.deferred.shift()();
 assert.equal(await stalled,false);
 assert.equal(await f.submit(f.blob(1024,768)),true);
 assert.equal(await f.submit(f.blob(320,200),f.now()-100),false);
 assert.equal(f.img.naturalWidth,1024);
 f.advance(5001);
 assert.equal(f.ui.freshFrame(f.img),false);
});
test('malformed binary response cannot enable input or replace valid decoded pixels',async()=>{
 const f=fixture();
 assert.equal(await f.submit(f.blob()),true);
 const original=f.img.src;
 assert.equal(await f.submit(f.blob(640,480,{reject:true})),false);
 assert.equal(f.img.src,original);
 assert.equal(await f.submit({size:512,type:'text/html'}),false);
 assert.equal(f.urls.size,1);
});
test('an OPEN but stalled stream loses displayed pixels and reconnects without replay',async()=>{
 const f=fixture();
 f.ui.startLive();
 const first=f.sockets[0];first.readyState=1;
 assert.equal(await f.submit(f.blob()),true);
 f.advance(11000);
 f.ui.checkScreenRefresh();
 assert.equal(first.closed,true);
 assert.equal(f.sockets.length,2);
 assert.equal(f.img.classList.contains('shown'),false);
 assert.equal(f.ui.freshFrame(f.img),false);
 assert.equal(f.urls.size,0);
});

test('Android route recovery retires old frame decoding on the same socket',async()=>{
 const f=fixture();f.state.page='android';f.state.device='native';
 const img=f.$('#android-image');
 f.ui.startLive();const socket=f.sockets[0];
 socket.onmessage({data:JSON.stringify({type:'stream_transport',transport:'authenticated_snapshot_rpc',continuous:false})});
 socket.onmessage({data:f.blob(640,480,{hold:true})});
 assert.equal(f.deferred.length,1);
 socket.onmessage({data:JSON.stringify({type:'stream_transport',transport:'private_lan_mjpeg',continuous:true})});
 f.advance(1);
 socket.onmessage({data:f.blob(1920,1080)});
 f.deferred.shift()();
 await new Promise(resolve=>setImmediate(resolve));
 assert.equal(socket.closed,false);
 assert.equal(f.sockets.length,1);
 assert.equal(img.naturalWidth,1920);
 assert.equal(f.ui.freshFrame(img),true);
 assert.equal(f.urls.size,1);
});


test('only the decoded Android preview owns its ticket and route changes retire it',async()=>{
 const f=fixture();f.state.page='android';f.state.device='native';
 const img=f.$('#android-image');
 f.ui.startLive();const socket=f.sockets[0];
 socket.onmessage({data:JSON.stringify({type:'stream_transport',transport:'authenticated_snapshot_rpc',continuous:false})});
 socket.onmessage({data:JSON.stringify({type:'stream_frame',frame_id:21})});
 socket.onmessage({data:f.blob(640,480,{hold:true})});
 assert.equal(img.dataset.frameId,undefined);
 f.deferred.shift()();
 await new Promise(resolve=>setImmediate(resolve));
 assert.equal(img.dataset.frameId,'21');
 socket.onmessage({data:JSON.stringify({type:'stream_transport',transport:'authenticated_snapshot_rpc',continuous:false})});
 assert.equal(img.dataset.frameId,undefined);
 socket.onmessage({data:f.blob(640,480)});
 await new Promise(resolve=>setImmediate(resolve));
 assert.equal(img.dataset.frameId,undefined);
 assert.equal(f.ui.freshFrame(img),true); // an unbound fallback image is read-only
 socket.onmessage({data:JSON.stringify({type:'stream_frame',frame_id:21})});
 socket.onmessage({data:f.blob(640,480)});
 await new Promise(resolve=>setImmediate(resolve));
 assert.equal(img.dataset.frameId,undefined); // a duplicated ticket is never re-admitted
 socket.onmessage({data:JSON.stringify({type:'stream_frame',frame_id:22})});
 socket.onmessage({data:f.blob(480,640)});
 await new Promise(resolve=>setImmediate(resolve));
 assert.equal(img.dataset.frameId,'22');
 assert.equal(img.naturalHeight,640);
});


test('a gesture sends the captured ticket once and never falls back to REST',async()=>{
 const code=source.slice(source.indexOf('async function controlInput('),source.indexOf('function friendlyError('));
 const requests=[],sent=[],pending=new Map();
 const scope=vm.createContext({state:{page:'android'},screenVisible:()=>true,live:null,
  liveTarget:'phone',liveRequestId:0,livePending:pending,WebSocket:{OPEN:1},
  performance:{now:()=>1000},setTimeout:()=>1,clearTimeout:()=>{},
  request:(...args)=>{requests.push(args);return {ok:true};}});
 vm.runInContext(code+'globalThis.dispatch=controlInput;',scope);
 const action={action:'tap',x:3,y:4};
 await assert.rejects(scope.dispatch('phone',action,17),/No input was sent/);
 scope.live={readyState:1,send:body=>sent.push(JSON.parse(body))};
 await assert.rejects(scope.dispatch('phone',action),/No input was sent/);
 assert.equal(requests.length,0);
 const result=scope.dispatch('phone',action,17);
 assert.deepEqual(sent,[{type:'input',id:'1',payload:action,frame_id:17}]);
 pending.get('1').resolve({ok:true});
 assert.equal((await result).ok,true);
 assert.equal(requests.length,0);
});


test('a paired but temporarily unreachable phone remains eligible for display recovery',()=>{
 const context=vm.createContext({});
 const selection=source.slice(source.indexOf('function retainedPhoneSelection('),source.indexOf('function showPage('));
 vm.runInContext(selection+'globalThis.selectPhone=retainedPhoneSelection;',context);
 const pending=context.selectPhone({paired:true,reachable:false});
 assert.equal(pending.device,'native');
 assert.equal(pending.info,null);
 assert.equal(pending.reachable,false);
 assert.equal(context.selectPhone({paired:false,reachable:false}),null);
});

test('hiding the embedded viewer drops its socket and delayed decode, then opens a fresh lane',async()=>{
 const f=fixture();f.ui.startLive();
 const first=f.sockets[0];
 const ctx=f.ui.screenContext('desktop');
 const late=f.submit(f.blob(640,480,{hold:true}),f.now(),()=>f.ui.contextCurrent(ctx));
 f.ui.setEmbeddedScreenVisible(false);
 f.ui.checkScreenRefresh();
 f.deferred.shift()();
 assert.equal(await late,false);
 assert.equal(first.closed,true);
 assert.equal(f.sockets.length,1);
 assert.equal(f.ui.freshFrame(f.img),false);
 f.ui.setEmbeddedScreenVisible(true);
 assert.equal(f.sockets.length,2);
 assert.equal(f.ui.contextCurrent(ctx),false);
});

test('Windows LAN viewer binds actual decoded monitor frames and sends only ticketed input',async()=>{
 const f=fixture();f.ui.startLive();const socket=f.sockets[0];socket.readyState=1;socket.onopen();
 const monitor={index:1,left:-100,top:0,width:640,height:480};
 assert.deepEqual(socket.sent[0].monitor_binding,monitor);
 await assert.rejects(f.ui.controlInput('desktop',{action:'press',keys:['enter']},1),/No input was sent/);
 socket.onmessage({data:JSON.stringify({type:'stream_binding',monitor,text_stream_v1:true})});
 const binary=new ArrayBuffer(16),view=new DataView(binary);
 view.setBigUint64(0,7n);view.setUint16(8,0xffd8);view.setUint16(14,0xffd9);
 socket.onmessage({data:binary});await new Promise(resolve=>setImmediate(resolve));
 assert.equal(f.img.dataset.frameId,'7');
 const pending=f.ui.controlInput('desktop',{action:'click',x:13,y:14},7);
 assert.deepEqual(socket.sent[1],{type:'input',id:'1',payload:{action:'click',x:13,y:14,monitor:1},frame_id:7});
 await assert.rejects(f.ui.controlInput('desktop',{action:'press',keys:['enter']},7),/previous Windows input/);
 socket.onmessage({data:JSON.stringify({type:'input_ack',id:'1',ok:true})});
 assert.equal((await pending).ok,true);
 f.advance(1801);
 await assert.rejects(f.ui.controlInput('desktop',{action:'press',keys:['enter']},7),/No input was sent/);
 assert.equal(socket.sent.length,2);
 socket.onmessage({data:binary});assert.equal(socket.closed,true); // duplicate ticket
});

test('wrong monitor binding cannot publish or authorize a desktop gesture',async()=>{
 const f=fixture();f.ui.startLive();const socket=f.sockets[0];socket.readyState=1;
 socket.onmessage({data:JSON.stringify({type:'stream_binding',monitor:{index:1,left:0,top:0,width:640,height:480}})});
 assert.equal(socket.closed,true);
 await assert.rejects(f.ui.controlInput('desktop',{action:'click',x:10,y:10},1),/No input was sent/);
});

test('Windows input receipt retires pre-acknowledgement decoded frames until the exact next frame is displayed',async()=>{
 const f=fixture();f.ui.startLive();const socket=f.sockets[0];socket.readyState=1;socket.onopen();
 const monitor={index:1,left:-100,top:0,width:640,height:480};
 socket.onmessage({data:JSON.stringify({type:'stream_binding',monitor,post_input_frame_v1:true,text_stream_v1:true})});
 const frame=id=>{const binary=new ArrayBuffer(16),view=new DataView(binary);view.setBigUint64(0,BigInt(id));view.setUint16(8,0xffd8);view.setUint16(14,0xffd9);return binary;};
 socket.onmessage({data:frame(1)});await new Promise(resolve=>setImmediate(resolve));
 const pending=f.ui.controlInput('desktop',{action:'click',x:13,y:14},1);
 socket.onmessage({data:frame(2)});await new Promise(resolve=>setImmediate(resolve)); // pixels during OS input
 socket.onmessage({data:JSON.stringify({type:'input_ack',id:'1',ok:true,after_frame_id:2})});
 assert.equal((await pending).ok,true);
 await assert.rejects(f.ui.controlInput('desktop',{action:'click',x:13,y:14},2),/No input was sent/);
 assert.equal(socket.sent.length,2);
 socket.onmessage({data:frame(3)});await new Promise(resolve=>setImmediate(resolve));
 await assert.rejects(f.ui.controlInput('desktop',{action:'click',x:13,y:14},2),/No input was sent/);
 const following=f.ui.controlInput('desktop',{action:'click',x:13,y:14},3);
 assert.equal(socket.sent.at(-1).frame_id,3);
 socket.onmessage({data:JSON.stringify({type:'input_ack',id:'2',ok:true,after_frame_id:2})}); // impossible causal floor
 await assert.rejects(following,/post-input frame receipt not verified/);
 assert.equal(socket.closed,true);
});
