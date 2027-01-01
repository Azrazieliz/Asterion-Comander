'use strict';
const $ = (q) => document.querySelector(q);
const state = {token:'', page:'desktop', device:'', job:'', selectedFile:'', imageUrl:null, phoneUrl:null, desktopRight:false, busy:false, phoneInfo:null};
const embedded = new URLSearchParams(location.search).get('embedded')==='1';
if(embedded)document.body.classList.add('embedded');
state.embeddedScreenVisible=!embedded;
const api = '/api/v1';
let frameTimer;let live=null;let liveRetry=null;
let liveTarget=null,liveRequestId=0,liveStarted=0,screenEpoch=0;
let desktopMonitors=new Map(),desktopMonitorToken='',liveDesktopBinding=null,liveDesktopText=false;
let liveDesktopFloor=0,liveDesktopPostInput=false;
const FRAME_MAX_AGE=5000,STREAM_START_GRACE=10000;
const decodedQueues=new WeakMap();
const livePending=new Map();
const DESKTOP_TEXT_LIMIT=131072;
let desktopDraftRevision=0,phoneDraftRevision=0;
let desktopZoom={zoom:1,x:0,y:0};
let desktopRaster='';
function desktopZoomTransform(state,oldX,oldY,newX,newY,ratio,iw,ih,vw,vh){
 if(![oldX,oldY,newX,newY,ratio,iw,ih,vw,vh,state.zoom,state.x,state.y].every(Number.isFinite)||
    ratio<=0||iw<=0||ih<=0||vw<=0||vh<=0||state.zoom<1||state.zoom>5)return state;
 const zoom=Math.max(1,Math.min(5,state.zoom*ratio)),factor=zoom/state.zoom;
 const bound=(v,n)=>Math.max(-n,Math.min(n,v));
 return {zoom,x:bound(newX-(oldX-state.x)*factor,Math.max(0,(iw*zoom-vw)/2)),
              y:bound(newY-(oldY-state.y)*factor,Math.max(0,(ih*zoom-vh)/2))};
}
function applyDesktopZoom(){
 const img=$('#desktop-image'),label=$('#desktop-zoom-level');
 if(img)img.style.transform='translate('+desktopZoom.x+'px,'+desktopZoom.y+'px) scale('+desktopZoom.zoom+')';
 if(label)label.textContent=Math.round(desktopZoom.zoom*100)+'%';
}
function resetDesktopZoom(){desktopZoom={zoom:1,x:0,y:0};applyDesktopZoom();}
function updateDesktopDraft(){
 const field=$('#desktop-text'),count=$('#desktop-draft-count');
 if(!field||!count)return;
 count.textContent=Array.from(field.value).length+' characters';
}
function desktopDraftStatus(message){const label=$('#desktop-draft-status');if(label)label.textContent=message;}
function clearPendingInputs(error){
  for(const [id,entry] of livePending){clearTimeout(entry.timeout);entry.reject(error);}
  livePending.clear();
}
async function controlInput(source,payload,frameId=null){
  if(!screenVisible()||state.page!==(source==='desktop'?'desktop':'android'))
    throw new Error('Remote screen is not active. No input was sent.');
  const boundPhoneGesture=source==='phone'&&['tap','swipe','long_press'].includes(payload.action);
  const targetSocket=live&&live.readyState===WebSocket.OPEN&&liveTarget===source?live:null;
  if(source==='desktop'){
    const binding=desktopInputBinding(targetSocket,frameId);
    if(livePending.size)throw Error('Wait for the previous Windows input acknowledgement.');
    payload={...payload,monitor:binding.index};
  }
  if(boundPhoneGesture&&(!targetSocket||!Number.isSafeInteger(frameId)||frameId<1))
    throw new Error('Wait for a live Android preview before touching it. No input was sent.');
  // A coordinate gesture cannot fall back to a REST route without the
  // socket that authenticated the exact displayed frame.
  if(!targetSocket){
    return request('/phone/input',{method:'POST',body:payload});
  }
  const id=String(++liveRequestId);
  return new Promise((resolve,reject)=>{
    const started=performance.now();
    const timeout=setTimeout(()=>{
      livePending.delete(id);if(source==='desktop')targetSocket.close();reject(new Error('Live input outcome unknown; inspect the device before retrying'));
    },source==='phone'?14000:5000);
    livePending.set(id,{resolve,reject,timeout,started,frameId});
    try{targetSocket.send(JSON.stringify({type:'input',id,payload,...(boundPhoneGesture||source==='desktop'?{frame_id:frameId}:{})}));}
    catch(e){clearTimeout(timeout);livePending.delete(id);reject(e);}
  });
}

function friendlyError(error){
 const message=String(error?.message||error||'Connection unavailable');
 if(/503|screen.*unavailable|screen sharing|media.?projection|capture/i.test(message))
   return 'Phone screen sharing is paused. Open Control, tap Start screen sharing, and approve Android’s prompt.';
 if(/401|403|unauthorized|forbidden/i.test(message))return 'Authorization was rejected. Reconnect this device in Control.';
 if(/unreachable|timed out|network|failed to fetch/i.test(message))return 'The device is not reachable. Check its connection and retry.';
 return message.length>140?message.slice(0,137)+'…':message;
}
function phoneStatus(message,kind='warn'){
 const el=$('#android-status');
 if(el){el.textContent=message;el.className='device-status '+kind;}
}
function toast(message){const el=$('#toast');el.textContent=friendlyError(message);el.style.display='block';clearTimeout(toast.timer);toast.timer=setTimeout(()=>el.style.display='none',4200);}
async function request(path,options={}){
 const headers={Authorization:`Bearer ${state.token}`,...(options.headers||{})};
 if(options.body && !(options.body instanceof Blob) && !(options.body instanceof ArrayBuffer) && typeof options.body==='object'){
  options.body=JSON.stringify(options.body);headers['Content-Type']='application/json';
 }
 const r=await fetch(api+path,{...options,headers,cache:'no-store'});
 if(!r.ok){let detail='HTTP '+r.status;try{const j=await r.json();detail=j.detail||detail}catch{}throw new Error(detail);}
 if(options.blob)return await r.blob();
 const type=r.headers.get('content-type')||'';
 return type.includes('json')?r.json():r.text();
}
function qp(obj){return '?'+new URLSearchParams(obj).toString()}
let phoneDiscoveryGeneration=0,phoneDiscoveryPending=0,phoneDiscoveryAt=-Infinity;
function retainedPhoneSelection(probe){
 if(probe?.paired!==true)return null;
 return {device:'native',info:probe.reachable===true?(probe.info||{}):null,reachable:probe.reachable===true};
}
function showPage(name){ if(state.page!==name){phoneDiscoveryGeneration++;phoneDiscoveryPending=0;} if(state.page==='nexus'&&name!=='nexus'&&typeof nexusLeave==='function')nexusLeave(); if(state.page==='workflows'&&name!=='workflows'&&typeof wfLeave==='function')wfLeave(); state.page=name;document.querySelectorAll('.page').forEach(e=>e.classList.toggle('active',e.id===name));document.querySelectorAll('.tabs button').forEach(e=>e.classList.toggle('active',e.dataset.page===name)); if(name==='android')discover().catch(e=>toast(e.message));if(name==='files')files().catch(e=>toast(e.message));if(name==='processes')processes().catch(e=>toast(e.message));if(name==='system')system().catch(e=>toast(e.message));if(name==='diagnostics')loadDiagnostics().catch(e=>toast(e.message));if(name==='nexus'&&typeof nexusControls==='function')nexusControls();if(name==='workflows'&&typeof wfEnter==='function')wfEnter();if(name==='transfers')refreshTransfers();else {pauseTransferPolling();pauseFolderPolling();} startLive();}
async function connect(){
 const nextToken=$('#token').value.trim()||state.token;
 if(nextToken!==state.token&&typeof nexusLeave==='function')nexusLeave();
 if(nextToken!==state.token&&typeof wfLeave==='function')wfLeave();
 if(nextToken!==state.token){
  resetLiveScreen();$('#desktop-text').value='';$('#android-text').value='';
  desktopDraftRevision++;phoneDraftRevision++;updateDesktopDraft();
  desktopDraftStatus('Text clears after Windows acknowledges it.');
 }
 state.token=nextToken;
 if(!state.token){toast('Enter the Windows access key');return;}
 try{
   const h=await request('/health');
   $('#connection').textContent=h.host+' · Connected';
   $('#connection').classList.remove('off');
   document.body.classList.add('paired');
   $('#token').value='';
   if($('#health-body'))$('#health-body').textContent=JSON.stringify(h,null,2);
   if(state.page==='android')await discover();
   if(state.page==='diagnostics')await loadDiagnostics();
   if(state.page==='transfers')await refreshTransfers();
   if(state.page==='nexus'&&typeof nexusControls==='function')nexusControls();
   if(state.page==='workflows'&&typeof wfEnter==='function')wfEnter();
   await discoverMonitors();
   startLive();
 }catch(e){
   if(typeof nexusLeave==='function')nexusLeave();
   if(typeof wfLeave==='function')wfLeave();
   document.body.classList.remove('paired');
   $('#connection').textContent='Disconnected';
   $('#connection').classList.add('off');
   toast(e);
 }
}
// BEGIN authenticated frame admission
function screenVisible(){
 return !document.hidden&&state.embeddedScreenVisible!==false;
}
function frameQueue(img){
 let q=decodedQueues.get(img);
 if(!q){q={generation:0,active:false,pending:null,displayed:null,lastAt:-1};decodedQueues.set(img,q);}
 return q;
}
function freshFrame(img,now=performance.now()){
 if(!screenVisible())return false;
 const stamp=img.dataset.frameAt;
 if(typeof stamp!=='string'||stamp==='')return false;
 const age=now-Number(stamp);
 return Number.isFinite(age)&&age>=0&&age<=(img.id==='desktop-image'?1800:FRAME_MAX_AGE)&&img.complete&&img.naturalWidth>0&&img.naturalHeight>0&&img.classList.contains('shown');
}
function invalidateFrame(img,placeholder,key,message){
 if(img.id==='desktop-image'){desktopRaster='';resetDesktopZoom();}
 const q=frameQueue(img);q.generation++;q.lastAt=-1;
 if(q.pending){q.pending.resolve(false);q.pending=null;}
 if(q.displayed){URL.revokeObjectURL(q.displayed);q.displayed=null;}
 img.dataset.frameAt='';delete img.dataset.objectUrl;delete img.dataset.frameId;
 img.classList.remove('shown');img.removeAttribute('src');state[key]=null;
 const empty=$(placeholder);empty.style.display='flex';
 if(message){const label=empty.querySelector('span');if(label)label.textContent=message;}
}
function screenContext(target){
 return {epoch:screenEpoch,token:state.token,page:state.page,device:state.device,
  target,monitor:target==='desktop'?String($('#desktop-monitor').value):null};
}
function contextCurrent(ctx){
 return screenVisible()&&ctx.epoch===screenEpoch&&ctx.token===state.token&&!!ctx.token&&ctx.page===state.page&&
  ctx.device===state.device&&(ctx.target!=='desktop'||ctx.monitor===String($('#desktop-monitor').value));
}
async function decodeWithinBudget(img){
 let timeout;
 try{await Promise.race([img.decode(),new Promise((_,reject)=>{timeout=setTimeout(()=>reject(Error('Frame decoding timed out')),3000);})]);}
 finally{clearTimeout(timeout);}
}
async function drainFrameQueue(img,q){
 if(q.active)return;
 q.active=true;
 try{
  while(q.pending){
   const task=q.pending;q.pending=null;
   let object=null;
   try{
    if(q.generation!==task.generation||!task.current()||task.at<q.lastAt||performance.now()-task.at>FRAME_MAX_AGE){
     task.resolve(false);continue;
    }
    // Decode away from the visible element. A newer incoming frame can
    // replace only the single pending frame, not interrupt this decode.
    object=URL.createObjectURL(task.blob);
    const decoder=new Image();decoder.src=object;await decodeWithinBudget(decoder);
    if(q.generation!==task.generation||!task.current()||task.at<q.lastAt||
       performance.now()-task.at>FRAME_MAX_AGE||!decoder.naturalWidth||!decoder.naturalHeight||
       task.expectedRaster&&(decoder.naturalWidth!==task.expectedRaster.width||decoder.naturalHeight!==task.expectedRaster.height)){
     task.resolve(false);continue;
    }
    img.dataset.frameAt='';delete img.dataset.frameId; // neither old timing nor its ticket authorizes new pixels
    img.src=object;await decodeWithinBudget(img);
    if(q.generation!==task.generation||!task.current()||performance.now()-task.at>FRAME_MAX_AGE||
       !img.naturalWidth||!img.naturalHeight||img.src!==object||
       task.expectedRaster&&(img.naturalWidth!==task.expectedRaster.width||img.naturalHeight!==task.expectedRaster.height)){
     if(img.src===object){img.removeAttribute('src');img.dataset.frameAt='';img.classList.remove('shown');}
     task.resolve(false);continue;
    }
    const previous=q.displayed;q.displayed=object;object=null;q.lastAt=task.at;
    if(previous&&previous!==q.displayed)URL.revokeObjectURL(previous);
    state[task.key]=q.displayed;img.dataset.objectUrl=q.displayed;img.dataset.frameAt=String(task.at);
    if(task.frameId!==null)img.dataset.frameId=String(task.frameId);
    img.classList.add('shown');
    if(img.id==='desktop-image'){
      const raster=img.naturalWidth+'x'+img.naturalHeight;
      if(raster!==desktopRaster){desktopRaster=raster;resetDesktopZoom();}
    }
    $(task.placeholder).style.display='none';task.resolve(true);
   }catch(error){
    if(object&&img.src===object){
     img.dataset.frameAt='';img.classList.remove('shown');img.removeAttribute('src');
     $(task.placeholder).style.display='flex';
    }
    task.resolve(false);
   }finally{if(object)URL.revokeObjectURL(object);}
  }
 }finally{q.active=false;}
}
function showDecodedFrame(img,blob,placeholder,key,current,at=performance.now(),frameId=null,expectedRaster=null){
 if(!current()||!Number.isFinite(at)||at<0||at>performance.now()||!blob||typeof blob.size!=='number'||blob.size<4||blob.size>4_000_000||
    (blob.type&&blob.type!=='image/jpeg'&&blob.type!=='image/png'))return Promise.resolve(false);
 const q=frameQueue(img);
 if(at<q.lastAt||q.pending&&at<q.pending.at)return Promise.resolve(false);
 return new Promise(resolve=>{
  if(q.pending)q.pending.resolve(false);
  q.pending={blob,placeholder,key,current,at,frameId,expectedRaster,generation:q.generation,resolve};
  drainFrameQueue(img,q);
 });
}
async function shot(url,img,placeholder,key){
 if(!screenVisible()||!state.token)return false;
 const ctx=screenContext(key==='imageUrl'?'desktop':'phone'),at=performance.now();
 const generation=frameQueue(img).generation;
 const current=()=>contextCurrent(ctx)&&frameQueue(img).generation===generation;
 const blob=await request(url,{blob:true});
 if(!current())return false;
 return showDecodedFrame(img,blob,placeholder,key,current,at);
}
// END authenticated frame admission
async function screen(){
 if(!screenVisible()||!state.token||state.busy)return;
 state.busy=true;
 try{
   if(state.page==='android'&&state.device==='native'&&state.phoneInfo?.capture===false){
     const route=screenContext('phone');
     // A cached paused flag must not permanently suppress capture after
     // the owner accepts Android's normal screen-sharing consent.
     const current=await request('/phone/health');
     if(!contextCurrent(route))return;
     state.phoneInfo=current;
     if(!current.capture){phoneStatus('Phone connected · Screen sharing is paused. Start it in Control.');return;}
     if(!live)startLive();
   }
   if(state.page==='desktop'){if(!live){if(!desktopMonitors.size||desktopMonitorToken!==state.token)await discoverMonitors();startLive();}}
   else if(state.page==='android'&&state.device)await shot(state.device==='native'?'/phone/screen':'/android/'+encodeURIComponent(state.device)+'/screen',$('#android-image'),'#android-empty','phoneUrl');
 }catch(e){
   if(state.page==='android')phoneStatus(friendlyError(e));
   else toast(e);
 }finally{state.busy=false;}
}
// Read-only diagnosis is deliberately not an inferred live phone status.
function diagnosticRecord(parent,title,detail,severity='neutral'){
 const item=document.createElement('article');
 item.className='diagnostic-record '+(severity==='warning'?'diagnostic-warning':'');
 const heading=document.createElement('strong');heading.textContent=title;
 const body=document.createElement('p');body.textContent=detail;
 item.append(heading,body);parent.append(item);
}
function readableDiagnosticIssue(finding){
 const code=String(finding.code||'');
 switch(code){
  case 'http_403':
   return ['A website or server refused a request (HTTP 403)',
    'Open that app and check which provider, URL stage, and authorization failed. HTTP 403 alone does not show a geographical block.'];
  case 'stale_operations':
   return ['Some work stopped reporting progress',
    'Open the affected app and check the current queue and worker state. A historical queued entry does not prove the job is still waiting.'];
  case 'crash_or_anr_reported':
   return ['An application crash or freeze was reported',
    'Check the matching crash stack or Android exit record and the build version; the recorded event alone does not identify the cause.'];
  default:
   return ['A failure was reported',
    'Inspect the originating app and its related request trace. Cause has not been verified.'];
 }
}
function readableDiagnosticEvent(event){
 const code=String(event.symptom||event.kind||'');
 if(code==='http_403_observed_not_root_cause'||event.status_code===403)
  return ['Server refused a request (403)','Open this app to check provider and authentication. This is not proof of a regional block.'];
 if(code.includes('crash')||code.includes('anr'))
  return ['App crash or freeze reported','A matching stack trace is needed to confirm the cause.'];
 if(code.includes('stalled')||code.includes('worker_dead'))
  return ['Worker progress stopped being reported','Check the worker in the originating application.'];
 return ['A failure event was recorded','The app-specific engine trace is needed to investigate.'];
}
function diagnosticAppAction(parent,app){
 if(!app||typeof app!=='string')return;
 const button=document.createElement('button');
 button.type='button';button.className='diagnostic-app-action';
 button.textContent='Investigate '+app;
 button.addEventListener('click',()=>{
  $('#diagnostic-app').value=app;
  loadDiagnostics().catch(e=>toast(e.message));
 });
 parent.append(button);
}
function readableExitState(code){
 const meanings={
  0:'Exit reason not reported by Android',
  1:'App closed itself',
  2:'App received a process signal',
  3:'Android stopped the app under memory pressure',
  4:'Java application crash',
  5:'Native-code application crash',
  6:'App stopped responding (ANR)',
  7:'App failed while starting',
  8:'Permissions changed',
  9:'Android reported excessive resource use',
  10:'User requested app exit',
  11:'User stopped the application',
  12:'An app dependency stopped',
  13:'Other operating-system exit'
 };
 return meanings[code]||'Android did not provide a recognized exit classification';
}
async function loadPhoneDiagnosticEvidence(){
 const panel=$('#diagnostic-phone');
 if(!panel)return;
 panel.replaceChildren();
 if(!state.token){
  diagnosticRecord(panel,'Connection required','Connect to Windows to read Control’s own Android event history.');
  return;
 }
 diagnosticRecord(panel,'Reading Control connection history','Checking the existing paired phone listener…');
 try{
  const head=await request('/phone/diagnostics/events'+qp({since:0,limit:1}));
  if(head.scope!=='asterion_control_process_only')throw new Error('Unexpected journal scope');
  const latest=Number(head.latest_sequence||0);
  const start=Math.max(0,latest-25);
  const page=await request('/phone/diagnostics/events'+qp({since:start,limit:25}));
  if(page.scope!=='asterion_control_process_only')throw new Error('Unexpected journal scope');
  panel.replaceChildren();
  const data=page.events||[];
  if(!data.length){
   diagnosticRecord(panel,'No Control connection events found',
    'Only Control’s own events can appear here. This does not tell us whether other apps are healthy.');
   return;
  }
  // Group repeated WSS/lifecycle messages. Rendering 15 identical cards hid
  // real app failures behind connection noise on the owner's phone.
  const grouped=new Map();
  for(const event of data.slice().reverse().slice(0,25)){
   const kind=String(event.kind||''),state=String(event.state||'');
   const stage=String(event.stage||'');
   const key=[kind,state,stage].join('|');
   if(!grouped.has(key))grouped.set(key,{kind,state,stage,count:0});
   grouped.get(key).count++;
  }
  const ordered=[...grouped.values()].sort((a,b)=>
   (a.state==='failed'?0:1)-(b.state==='failed'?0:1));
  for(const event of ordered.slice(0,6)){
   const {kind,state,stage,count}=event;
   let title=kind.replaceAll('_',' ');
   let detail='Historical Control event';
   if(kind.includes('transport')||kind.includes('wss')){
    title=state==='failed'?'Control connection problem':'Control connection activity';
    detail=state==='failed'?
     'A connection problem was recorded. Check the current live status.':
     'The phone and Windows exchanged a connection event.';
   }else if(kind.includes('service')){
    title='Control background service';
    detail='Android recorded a service lifecycle change.';
   }else if(state==='failed'||state==='error'){
    title='Control recorded an error';
    detail='Check current permissions and connection status.';
   }
   detail+=' '+count+' similar event'+(count===1?'':'s')+' recorded.';
   if(stage)detail+=' Area: '+stage.replaceAll('_',' ')+'.';
   diagnosticRecord(panel,title,detail,state==='failed'?'warning':'neutral');
  }
  diagnosticRecord(panel,'Scope of these records',
   'Only Control’s own process is visible. Other applications must send their own diagnostic evidence.');
 }catch(err){
  panel.replaceChildren();
  diagnosticRecord(panel,'Connection history unavailable',
   friendlyError(err)+' · No conclusion about app health can be drawn.','warning');
 }
}

async function loadIntegrationCoverage(){
 const panel=$('#diagnostic-coverage');
 if(!panel)return;
 panel.replaceChildren();
 if(!state.token){
  diagnosticRecord(panel,'Connection required',
   'Connect to Windows to see which apps have opted into Control.');
  return;
 }
 diagnosticRecord(panel,'Checking your Asterion applications',
  'Reading actual installed apps and native bridge support…');
 try{
  const data=await request('/diagnostics/coverage'+qp({
   lookback_minutes:Number($('#diagnostic-window').value),limit:1200}));
  if(!data.ok)throw new Error('Coverage response unverified');
  panel.replaceChildren();
  const count=data.native_partner_count;
  diagnosticRecord(panel,'Connected app evidence',
   'Apps that sent recent events: '+String(data.recent_event_source_count||0)+
   '. Apps exposing a native bridge: '+(count===null||count===undefined?
    'not checked':String(count))+'. These are separate capabilities.');
  if(!data.phone_app_catalog_available)
   diagnosticRecord(panel,'App list could not be read',
    'The phone list is unavailable at this moment. It does not mean your apps were removed.','warning');
  if(!data.partner_bridge_catalog_available)
   diagnosticRecord(panel,'Native integrations could not be checked',
    'An app’s bridge status must be checked on the phone.','warning');
  const apps=data.apps||[];
  if(!apps.length&&data.phone_app_catalog_available)
   diagnosticRecord(panel,'No matching Asterion apps in this sample',
    'Select a recorded source in the app filter above, or use Tools > Add an app on Android.');
  for(const app of apps.slice(0,50)){
   const title=String(app.name||app.package||'Asterion app');
   const bridge=app.partner_bridge_discovered?
    (app.partner_bridge_approved?'Connected with owner approval':
      'Native bridge exists; approve it in Control > Tools > Add an app'):
    'Native bridge not available in this installed version';
   const evidence=app.recent_instrumented_event_observed?
    'Events were recorded in this window':
    'No events from this app were recorded in this window';
   const item=document.createElement('div');
   item.className='diagnostic-coverage-item';
   diagnosticRecord(item,title,bridge+' · '+evidence);
   if(app.recent_instrumented_event_observed)
    diagnosticAppAction(item,app.package);
   panel.append(item);
  }
  if(data.events_window_may_be_truncated)
   diagnosticRecord(panel,'Only the newest events were inspected',
    'Use a narrower app filter to investigate a specific application.','warning');
 }catch(err){
  panel.replaceChildren();
  diagnosticRecord(panel,'App coverage could not be checked',
   friendlyError(err)+' · App installations and approvals have not been changed.','warning');
 }
}

function renderDiagnosticResources(resources){
 const panel=$('#diagnostic-resources');
 panel.replaceChildren();
 if(!resources||resources.observed!==true){
  diagnosticRecord(panel,'Windows resource measurements unavailable',
    'No current memory or storage pressure is inferred.');
  return;
 }
 const gib=1024**3;
 const show=(label,m)=>{
  if(!m||m.available!==true||!Number.isSafeInteger(m.available_bytes)||
     !Number.isSafeInteger(m.total_bytes)||m.total_bytes<=0||
     m.available_bytes<0||m.available_bytes>m.total_bytes){
   diagnosticRecord(panel,label,'Measurement unavailable.');return;
  }
  const band=m.pressure_band;
  const suffix=band==='critical'?' · Critical pressure':band==='low'?' · Low capacity':
    band==='above_low_threshold'?' · Above advisory low-capacity threshold':' · Pressure unclassified';
  diagnosticRecord(panel,label,(m.available_bytes/gib).toFixed(2)+' GiB available of '+
   (m.total_bytes/gib).toFixed(2)+' GiB'+suffix,band==='critical'||band==='low'?'warning':'neutral');
 };
 show('Available Windows memory',resources.memory);
 for(const volume of (Array.isArray(resources.volumes)?resources.volumes:[]).slice(0,32)){
  if(volume&&typeof volume==='object')show('Storage '+String(volume.volume||'Volume'),volume);
 }
 for(const finding of (Array.isArray(resources.findings)?resources.findings:[]).slice(0,33)){
  if(finding&&typeof finding.next_step==='string'){
   diagnosticRecord(panel,'Recommended check'+(finding.volume?' · '+finding.volume:''),finding.next_step,'warning');
  }
 }
 diagnosticRecord(panel,'Evidence scope',
  'These are fresh capacity measurements, not proof of a fault’s cause or of suitability for a particular workload.');
}
let diagnosticGeneration=0;
function renderIncidentSnapshot(parent,identity,snapshot,digest,title){
 if(!snapshot||snapshot.incident_id!==identity||!Array.isArray(snapshot.events)||
    typeof digest!=='string'||!/^[a-f0-9]{64}$/.test(digest))
  throw new Error('Invalid retained incident evidence');
 const panel=document.createElement('section');
 diagnosticRecord(panel,title,'Recorded trigger #'+snapshot.trigger_seq+
  ' · '+String(snapshot.correlation_scope||'Original app-level context')+
  ' · '+snapshot.events.length+' retained events. SHA-256: '+digest);
 for(const event of snapshot.events.slice(-30)){
  const a=event.attributes||{};
  const metadata=[['Stage',a.stage],['Reason',a.reason],['Error',a.error_class||a.error_code],
   ['HTTP',a.status_code],['Provider',a.provider],['Transport',a.transport],
   ['Operation',event.operation_id],['Trace',event.trace_id]];
  const detail=metadata.filter(([,v])=>v!==undefined&&v!==null&&v!=='unspecified'&&v!=='')
   .map(([k,v])=>k+': '+String(v)).join(' · ');
  diagnosticRecord(panel,'#'+event.seq+' · '+String(event.component)+' · '+String(event.kind),
    String(event.state)+' · '+new Date(event.recorded_utc_ms).toLocaleString()+
    (detail?' · '+detail:''));
 }
 parent.append(panel);
}
async function inspectDiagnosticIncident(identity,body,button,generation){
 if(!/^[a-f0-9]{32}$/.test(identity))return;
 button.disabled=true;body.replaceChildren();
 const token=state.token;
 const current=()=>generation===diagnosticGeneration&&token===state.token&&body.isConnected;
 try{
  const bundle=await request('/diagnostics/incidents/'+identity+'/bundle');
  if(!current())return;
  if(bundle?.ok!==true||bundle.immutable_snapshot!==true)throw new Error('Incident evidence unavailable');
  renderIncidentSnapshot(body,identity,bundle.evidence,bundle.evidence_sha256,'First occurrence');
  if(bundle.occurrences>1){
   if(bundle.latest_evidence_available===true)
    renderIncidentSnapshot(body,identity,bundle.latest_evidence,bundle.latest_evidence_sha256,'Latest occurrence');
   else diagnosticRecord(body,'Latest occurrence unavailable','This historical incident has only its original evidence retained.');
  }
  for(const occurrence of ['first',...(bundle.occurrences>1&&bundle.latest_evidence_available===true?['latest']:[])]){
   const download=document.createElement('button');download.type='button';
   download.textContent='Export '+occurrence+' evidence';
   download.addEventListener('click',async()=>{
    download.disabled=true;
    try{
     if(!current())return;
     const expected_sha256=occurrence==='first'?bundle.evidence_sha256:bundle.latest_evidence_sha256;
     const blob=await request('/diagnostics/incidents/'+identity+'/export'+qp({occurrence,expected_sha256}),{blob:true});
     if(!current())return;
     // Server verifies the exact retained content; the download is not
     // generated from the dashboard's shortened display.
     const url=URL.createObjectURL(blob),link=document.createElement('a');
     link.href=url;link.download='asterion-incident-'+identity+(occurrence==='latest'?'-latest':'')+'.json';
     document.body.append(link);link.click();link.remove();setTimeout(()=>URL.revokeObjectURL(url),1000);
    }catch(error){if(current())toast(error);}
    finally{download.disabled=false;}
   });
   body.append(download);
  }
  button.textContent='Refresh retained evidence';
 }catch(error){if(current())diagnosticRecord(body,'Evidence read failed',friendlyError(error),'warning');}
 finally{if(current())button.disabled=false;}
}
function renderDiagnosticIncidents(data,generation,cutoff){
 const panel=$('#diagnostic-incidents');
 if(!panel)return;
 panel.replaceChildren();
 const rows=data?.ok===true&&Array.isArray(data.incidents)?
   data.incidents.filter(row=>row&&Number.isFinite(row.last_seen_ms)&&row.last_seen_ms>=cutoff&&
    /^[a-f0-9]{32}$/.test(row.incident_id||'')):[];
 if(data?.ok!==true){
  diagnosticRecord(panel,'Incident inventory unavailable','The connected worker did not provide a retained incident inventory.','warning');return;
 }
 if(!rows.length){
  diagnosticRecord(panel,'No retained incidents in this window','Other uninstrumented failures may still exist.');return;
 }
 for(const row of rows.slice(0,100)){
  const item=document.createElement('div');
  diagnosticRecord(item,String(row.app)+' · '+String(row.component)+' · '+String(row.kind),
    String(row.count)+' occurrence(s) · Latest '+new Date(row.last_seen_ms).toLocaleString()+
    (row.reason?' · '+String(row.reason):''),'warning');
  const button=document.createElement('button');button.type='button';button.textContent='Inspect retained evidence';
  const evidence=document.createElement('div');
  button.addEventListener('click',()=>inspectDiagnosticIncident(row.incident_id,evidence,button,generation));
  item.append(button,evidence);panel.append(item);
 }
 if(data.truncated===true)diagnosticRecord(panel,'Incident limit reached','Use a narrower app or time filter to inspect more.');
}
async function loadDiagnostics(){
 const generation=++diagnosticGeneration;
 if(!state.token){
  $('#diagnostic-state').textContent='Connect to Windows to check your Asterion apps.';
  renderDiagnosticResources(null);
  return;
 }
 const status=$('#diagnostic-state');
 const guidance=$('#diagnostic-guidance');
 status.textContent='Checking recorded events…';
 guidance.textContent='Only diagnostic events that an app has actually reported can be inspected.';
 loadPhoneDiagnosticEvidence().catch(e=>toast(e.message));
 loadIntegrationCoverage().catch(e=>toast(e.message));
 const filter=$('#diagnostic-app').value.trim();
 const minutes=Number($('#diagnostic-window').value);
 try{
  const query={lookback_minutes:minutes,limit:1200,stale_after_seconds:300};
  if(filter)query.app=filter;
  let data,resources,incidents;
  const cutoff=Math.max(0,Date.now()-minutes*60000);
  try{
   const snapshotQuery={lookback_minutes:minutes,limit:1200,phone:false};
   if(filter)snapshotQuery.app=filter;
   const snapshot=await request('/diagnostics/snapshot'+qp(snapshotQuery));
   if(!snapshot||snapshot.ok!==true||!snapshot.pc_instrumented_events)
    throw new Error('Unverified diagnostic snapshot');
   data=snapshot.pc_instrumented_events;
   resources=snapshot.pc_resources;
   incidents=snapshot.pc_incidents;
  }catch(snapshotError){
   // Older paired workers still provide event triage; never fake resources.
   data=await request('/diagnostics/triage'+qp(query));
  }
  if(!incidents){
   try{
    incidents=await request('/diagnostics/incidents'+qp({limit:100,since_ms:cutoff,...(filter?{app:filter}:{})}));
   }catch(error){incidents=null;}
  }
  if(generation!==diagnosticGeneration)return;
  renderDiagnosticResources(resources);
  renderDiagnosticIncidents(incidents,generation,
   Number.isFinite(incidents?.since_ms)?incidents.since_ms:cutoff);
  const count=data.events_examined||0;
  const operations=data.operations||[];
  const needs=data.needs_fresh_state||[];
  const records=data.findings||[];
  const affected=data.observed_apps||[];
  status.className='device-status';
  if(count===0){
   status.textContent='No diagnostic events recorded in the selected period.';
   guidance.textContent='This does not prove any app is working. Use Tools > Add an app on Android to inspect native integration support, and instrument app engines for detailed failures.';
  }else if(records.length){
   status.textContent=records.length+' type(s) of recorded problem across '+affected.length+
    ' event source(s).';
   guidance.textContent='Select a problem to see what is known and the next useful check. These records do not identify root causes on their own.';
  }else{
   status.textContent=count+' events recorded from '+affected.length+
    ' source(s), with no classified failures in this sample.';
   guidance.textContent='This is not a clean bill of health. Many Asterion apps do not yet send detailed engine traces.';
  }
  const metrics=$('#diagnostic-metrics');metrics.replaceChildren();
  for(const [title,value] of [
    ['Recorded events',String(count)],
    ['Apps reporting events',String(affected.length)],
    ['Jobs with recorded IDs',String(operations.length)],
    ['Jobs needing a fresh check',String(needs.length)],
  ]){
   const card=document.createElement('article');card.className='diagnostic-metric';
   const number=document.createElement('strong');number.textContent=value;
   const label=document.createElement('span');label.textContent=title;
   card.append(number,label);metrics.append(card);
  }
  const findings=$('#diagnostic-findings');findings.replaceChildren();
  // Empty datasets are not actionable. Collapse their panels rather than
  // filling the small Android screen with success-looking placeholders.
  findings.closest('.diagnostic-panel').hidden=records.length===0;
  for(const f of records.slice(0,20)){
   const [title,next]=readableDiagnosticIssue(f);
   const item=document.createElement('div');
   diagnosticRecord(item,title,(f.meaning||'')+'\nNext useful check: '+next,'warning');
   findings.append(item);
  }
  const ops=$('#diagnostic-operations');ops.replaceChildren();
  const review=operations.filter(o=>o.review_reason);
  ops.closest('.diagnostic-panel').hidden=review.length===0;
  for(const op of review.slice(0,35)){
   const observedAge=op.seconds_since_last_state_observation??op.seconds_since_last_observation;
   const age=Number.isFinite(observedAge)?Math.max(0,Math.round(observedAge)):null;
   const last=String(op.last_state||'not reported').replaceAll('_',' ');
   const cause=op.review_reason==='stale_nonterminal_observation'?
     'No recent update in this journal. Check the app’s current queue; the job may have finished since.':
     'A failure was reported. Check this job’s engine logs for the actual cause.';
   const item=document.createElement('div');
   const attempt=op.attempts_observed>1?(op.trace_id&&op.trace_id!=='unspecified'?
    ' · Trace '+op.trace_id:' · Unattributed attempt'):'';
   diagnosticRecord(item,(op.app||'App')+' · Job '+(op.operation_id||'not identified')+attempt,
    'Last recorded state: '+last+(age===null?'':', '+age+' seconds before this snapshot')+'. '+cause,'warning');
   diagnosticAppAction(item,op.app);
   ops.append(item);
  }
  const timeline=$('#diagnostic-timeline');timeline.replaceChildren();
  const notable=data.notable_events||[];
  timeline.closest('.diagnostic-panel').hidden=notable.length===0;
  for(const e of notable.slice().reverse().slice(0,25)){
   const [title,detail]=readableDiagnosticEvent(e);
   const item=document.createElement('div');
   const when=e.recorded_utc_ms?
    new Date(e.recorded_utc_ms).toLocaleString():'Recorded time unavailable';
   diagnosticRecord(item,title,'App: '+String(e.app||'Not identified')+
    ' · '+when+'. '+detail,'warning');
   diagnosticAppAction(item,e.app);
   timeline.append(item);
  }
  const limits=$('#diagnostic-limits');
  limits.textContent='What this view cannot check: other apps’ private logs, current engine queue status, the cause of an HTTP 403, or a model’s correctness. These need the respective app’s diagnostic bridge and real traces.'+
    (data.window_may_be_truncated||data.operations_truncated?
     ' The event limit was reached, so older records may be missing.':'');
 }catch(err){
  if(generation!==diagnosticGeneration)return;
  renderDiagnosticResources(null);
  status.textContent='Could not read diagnostic events: '+friendlyError(err);
  status.className='device-status warn';
  guidance.textContent='The connection or diagnostic API needs checking. This is not proof of an app failure or successful operation.';
  for(const sel of ['#diagnostic-metrics','#diagnostic-findings',
                    '#diagnostic-operations','#diagnostic-timeline','#diagnostic-incidents'])
   $(sel).replaceChildren();
 }
}
function validDesktopBinding(row){
 return row&&Object.keys(row).length===5&&['index','left','top','width','height'].every(k=>Number.isSafeInteger(row[k]))&&
  row.index>=0&&row.index<=16&&row.width>0&&row.height>0&&row.width<=16384&&row.height<=16384&&row.width*row.height<=32000000;
}
function sameDesktopBinding(a,b){
 return validDesktopBinding(a)&&validDesktopBinding(b)&&['index','left','top','width','height'].every(k=>a[k]===b[k]);
}
function desktopInputBinding(socket,frameId){
 const img=$('#desktop-image'),displayed=Number(img.dataset.frameId);
 if(!socket||socket!==live||socket.readyState!==WebSocket.OPEN||liveTarget!=='desktop'||
    !liveDesktopBinding||desktopMonitorToken!==state.token||!sameDesktopBinding(liveDesktopBinding,desktopMonitors.get($('#desktop-monitor').value))||
    !freshFrame(img)||!Number.isSafeInteger(frameId)||frameId<=liveDesktopFloor||frameId>displayed||!Number.isSafeInteger(displayed)||
    img.naturalWidth!==liveDesktopBinding.width||img.naturalHeight!==liveDesktopBinding.height)
  throw Error('Wait for a current authenticated Windows display. No input was sent.');
 return liveDesktopBinding;
}
function decodeDesktopEnvelope(buffer,binding,last){
 if(!binding||!(buffer instanceof ArrayBuffer)||buffer.byteLength<12||buffer.byteLength>4000008)return null;
 const view=new DataView(buffer);
 const id=view.getBigUint64(0,false);
 if(id<1n||id>BigInt(Number.MAX_SAFE_INTEGER)||Number(id)<=last||view.getUint16(8)!==0xffd8||
    view.getUint16(buffer.byteLength-2)!==0xffd9)return null;
 return {id:Number(id),blob:new Blob([buffer.slice(8)],{type:'image/jpeg'})};
}
async function discoverMonitors(){
 const token=state.token,select=$('#desktop-monitor');
 const prior=desktopMonitorToken===token?desktopMonitors.get(select.value):null;
 const hadInventory=desktopMonitorToken===token&&desktopMonitors.size>0;
 try{
  const data=await request('/monitors');
  if(token!==state.token)return false;
  if(!Array.isArray(data.items)||!data.items.length||data.items.length>17||!data.items.every(validDesktopBinding)||
    new Set(data.items.map(m=>m.index)).size!==data.items.length)throw Error('Windows monitor inventory invalid');
  desktopMonitorToken=token;desktopMonitors=new Map(data.items.map(m=>[String(m.index),m]));
  select.replaceChildren();
  const blank=document.createElement('option');blank.value='';blank.textContent='Select display';select.append(blank);
  for(const m of data.items){
   const o=document.createElement('option');o.value=m.index;
   o.textContent=(m.index===0?'All monitors':'Monitor '+m.index)+' · '+m.width+' × '+m.height;select.append(o);
  }
  select.value=prior&&sameDesktopBinding(prior,desktopMonitors.get(String(prior.index)))?String(prior.index):
   hadInventory?'':String(data.items.find(m=>m.index===1)?.index??data.items[0].index);
  return true;
 }catch(e){if(token===state.token)toast(e.message);return false;}
}
function resetLiveScreen(){
 screenEpoch++;
 clearTimeout(liveRetry);clearPendingInputs(new Error('Live stream replaced; inspect the device before retrying'));
 if(live){live.onclose=null;live.close();live=null;}liveTarget=null;liveDesktopBinding=null;liveDesktopText=false;liveDesktopFloor=0;liveDesktopPostInput=false;
 invalidateFrame($('#desktop-image'),'#desktop-empty','imageUrl','Waiting for fresh authorized Windows pixels.');
 invalidateFrame($('#android-image'),'#android-empty','phoneUrl','Waiting for fresh authorized phone pixels.');
}
function setEmbeddedScreenVisible(active){
 if(state.embeddedScreenVisible===active)return true;
 state.embeddedScreenVisible=active===true;
 if(screenVisible())startLive();else resetLiveScreen();
 return true;
}
function checkScreenRefresh(){
 if(!screenVisible()||!state.token)return;
 if(state.page==='android'&&!state.device&&!phoneDiscoveryPending&&performance.now()-phoneDiscoveryAt>=10000)
   discover().catch(e=>phoneStatus(friendlyError(e)));
 const target=state.page==='desktop'?'desktop':state.page==='android'&&state.device?'phone':null;
 if(!target)return;
 const img=target==='desktop'?$('#desktop-image'):$('#android-image');
 const placeholder=target==='desktop'?'#desktop-empty':'#android-empty',key=target==='desktop'?'imageUrl':'phoneUrl';
 const now=performance.now();
 if(img.classList.contains('shown')&&!freshFrame(img,now)){
  invalidateFrame(img,placeholder,key,'Screen updates stopped. Reconnecting; coordinate input is disabled.');
  if(target==='phone')phoneStatus('Phone display updates stopped · waiting for fresh pixels');
 }
 if(live&&liveTarget===target){
  if(freshFrame(img,now))return;
  if(now-liveStarted<=STREAM_START_GRACE)return;
  // A socket can remain OPEN indefinitely while producing no decodable
  // frames. Tear down only that transport, never resend pending actions.
  startLive();
 }
 if(!live)screen();
}
function startScreenRefresh(){clearInterval(frameTimer);frameTimer=setInterval(checkScreenRefresh,1600);}
function startLive(){
 resetLiveScreen();
 if(!screenVisible()||!state.token)return;
 if(state.page==='android'&&state.device==='native'&&state.phoneInfo?.capture===false)return;
 const target=state.page==='desktop'?'desktop':state.page==='android'&&state.device==='native'?'phone':null;
 if(!target)return;
 const selected=target==='desktop'&&desktopMonitorToken===state.token?desktopMonitors.get($('#desktop-monitor').value):null;
 if(target==='desktop'&&!selected)return;
 const protocol=location.protocol==='https:'?'wss:':'ws:';
 const ws=new WebSocket(protocol+'//'+location.host+'/api/v1/stream/'+target);
 live=ws;liveTarget=target;liveStarted=performance.now();ws.binaryType=target==='desktop'?'arraybuffer':'blob';
 const ctx=screenContext(target),current=()=>live===ws&&contextCurrent(ctx);
 ws.onopen=()=>{if(current())ws.send(JSON.stringify({token:ctx.token,monitor:Number($('#desktop-monitor').value),
   fps:Number($('#desktop-fps').value),...(target==='phone'?{frame_input_v1:true}:{monitor_binding:selected})}));};
 let continuous=true,pendingFrameId=null,lastFrameId=0;
 ws.onmessage=e=>{
   if(!current())return;
   if(typeof e.data==='string'){
     try{
       const data=JSON.parse(e.data);
       if(data.type==='stream_binding'&&target==='desktop'){
         if(liveDesktopBinding||!sameDesktopBinding(selected,data.monitor)){ws.close();return;}
         liveDesktopBinding=selected;liveDesktopText=data.text_stream_v1===true;liveDesktopPostInput=data.post_input_frame_v1===true;
       }else if(data.type==='input_ack'){
         const entry=livePending.get(data.id);
         if(entry){
           livePending.delete(data.id);clearTimeout(entry.timeout);
           if(data.ok===true){
             if(target==='desktop'){
               if(liveDesktopPostInput&&(!Number.isSafeInteger(data.after_frame_id)||data.after_frame_id!==lastFrameId||data.after_frame_id<entry.frameId)){
                 entry.reject(Error('Windows post-input frame receipt not verified; inspect the device before retrying'));ws.close();return;
               }
               // Even a legacy worker acknowledgement must not immediately
               // reauthorize an already displayed frame. New workers provide
               // the exact causal post-acknowledgement capture fence.
               liveDesktopFloor=lastFrameId;
             }
             const rtt=Math.round(performance.now()-entry.started);
             const signal=document.querySelector('.signal');
             if(signal)signal.textContent=(target==='desktop'?'INPUT ACK · WAITING FOR REFRESHED DISPLAY':freshFrame($('#android-image'))?
               (continuous?'● LIVE':'● AUTHENTICATED SCREEN READS'):'INPUT ACK · DISPLAY UNVERIFIED')+' · input '+rtt+' ms';
             entry.resolve({ok:true,rtt_ms:rtt,device_ms:data.device_ms,text_bytes:data.text_bytes,text_sha256:data.text_sha256,requested_characters:data.requested_characters});
           }else {entry.reject(new Error(data.error||'Input refused'));if(target==='desktop')ws.close();}
         }
       }else if(data.type==='stream_frame'&&target==='phone'){
         pendingFrameId=null;
         if(Number.isSafeInteger(data.frame_id)&&data.frame_id>lastFrameId)
           pendingFrameId=lastFrameId=data.frame_id;
       }else if(data.type==='stream_transport'){
         if(target==='phone'){
           pendingFrameId=null;
           // Preserve the live socket and pending input receipts, but no
           // old decoded or in-flight pixels may authorize a new gesture.
           invalidateFrame($('#android-image'),'#android-empty','phoneUrl','Phone screen route changed. Waiting for verified fresh pixels.');
         }
         continuous=data.continuous===true;
       }else if(data.type==='error'){
         pendingFrameId=null;
         invalidateFrame(target==='desktop'?$('#desktop-image'):$('#android-image'),
           target==='desktop'?'#desktop-empty':'#android-empty',target==='desktop'?'imageUrl':'phoneUrl','Display unavailable. Waiting for verified fresh pixels.');
         if(target==='phone')phoneStatus(friendlyError(data.error||'Live phone stream unavailable'));
         else toast(data.error||'Live stream error');
       }else if(data.error){if(target==='phone')phoneStatus(friendlyError(data.error));else toast(data.error);}
     }catch(ex){toast('Invalid stream response');}
     return;
   }
   if(state.page!==(target==='desktop'?'desktop':'android'))return;
   const img=target==='desktop'?$('#desktop-image'):$('#android-image');
   let frameId=pendingFrameId,pixels=e.data,raster=null;pendingFrameId=null;
   if(target==='desktop'){
     const decoded=decodeDesktopEnvelope(e.data,liveDesktopBinding,lastFrameId);
     if(!decoded){ws.close();return;}
     frameId=lastFrameId=decoded.id;pixels=decoded.blob;raster=liveDesktopBinding;
   }
   showDecodedFrame(img,pixels,target==='desktop'?'#desktop-empty':'#android-empty',
     target==='desktop'?'imageUrl':'phoneUrl',current,performance.now(),frameId,raster).then(shown=>{
       if(shown&&current()){
         liveStarted=performance.now();
         if(target==='phone')phoneStatus(continuous?'Phone connected · Continuous screen sharing':'Phone connected · Authenticated screen updates','good');
         else if(!livePending.size&&Number(img.dataset.frameId)>liveDesktopFloor){const signal=document.querySelector('.signal');if(signal)signal.textContent='● LIVE';}
       }
     });
 };
 ws.onclose=()=>{if(live===ws){
   resetLiveScreen();liveRetry=setTimeout(async()=>{if(target==='desktop')await discoverMonitors();startLive();},2500);
 }};
 ws.onerror=()=>{};
}
function screenCoords(img,ev){
 if(img.id==='desktop-image'){
  const area=$('#desktop-viewport').getBoundingClientRect();
  if(ev.clientX<area.left||ev.clientY<area.top||ev.clientX>=area.right||ev.clientY>=area.bottom)return null;
 }
 const r=img.getBoundingClientRect(),width=img.naturalWidth,height=img.naturalHeight;
 if(!img.complete||!width||!height||r.width<=0||r.height<=0)return null;
 const scale=Math.min(r.width/width,r.height/height);
 const offsetX=(r.width-width*scale)/2,offsetY=(r.height-height*scale)/2;
 const x=Math.floor((ev.clientX-r.left-offsetX)/scale),y=Math.floor((ev.clientY-r.top-offsetY)/scale);
 if(!Number.isFinite(x)||!Number.isFinite(y)||x<0||y<0||x>=width||y>=height)return null;
 return {x,y};
}
function previewGesture(action,begin,end,elapsed,width,height,info){
 const duration_ms=Math.max(200,Math.min(5000,elapsed));
 if(info?.screen_preview_input_v1===true)
   return {action,x:begin.x,y:begin.y,x2:end.x,y2:end.y,duration_ms,preview_width:width,preview_height:height};
 // Compatibility with the installed older phone: use only fresh measured
 // dimensions from the legacy API, and reject letterboxed/rotated geometry.
 const sw=Number(info?.screen_width),sh=Number(info?.screen_height);
 if(!info?.capture||info.frame_width!==width||info.frame_height!==height||
    !Number.isInteger(sw)||!Number.isInteger(sh)||sw<1||sh<1||
    Math.abs(height-sh*width/sw)>1)
   throw Error('Phone capture geometry changed; refresh the screen before touching it');
 const map=(n,src,dst)=>Math.max(0,Math.min(dst-1,Math.round((n+.5)*dst/src-.5)));
 return {action,x:map(begin.x,width,sw),y:map(begin.y,height,sh),
    x2:map(end.x,width,sw),y2:map(end.y,height,sh),duration_ms};
}
function bindPointer(img,mode){
 let pressed=null;
 const fresh=()=>freshFrame(img),pointers=new Map();
 let multi=false,previousPinch=null;
 const pinch=()=>{
   if(pointers.size!==2)return null;
   const [a,b]=Array.from(pointers.values()),view=$('#desktop-viewport'),r=view.getBoundingClientRect();
   const cx=r.left+view.clientLeft+view.clientWidth/2,cy=r.top+view.clientTop+view.clientHeight/2;
   return {x:(a.x+b.x)/2-cx,y:(a.y+b.y)/2-cy,span:Math.hypot(a.x-b.x,a.y-b.y)};
 };
 img.addEventListener('pointerdown',ev=>{
   if(mode==='desktop'){
     if(!fresh())return;
     pointers.set(ev.pointerId,{x:ev.clientX,y:ev.clientY});
     img.setPointerCapture(ev.pointerId);
     if(pointers.size>1||multi||!ev.isPrimary){
       multi=true;pressed=null;previousPinch=pinch();return;
     }
   }
   const point=screenCoords(img,ev);
   if(!point||!fresh()||!ev.isPrimary){pressed=null;return;}
   const frameId=Number(img.dataset.frameId);
   if((mode==='desktop'||state.device==='native')&&(!Number.isSafeInteger(frameId)||frameId<1)){pressed=null;return;}
   pressed={...point,time:performance.now(),epoch:screenEpoch,frameGeneration:frameQueue(img).generation,frameId,
     pointer:ev.pointerId,w:img.naturalWidth,h:img.naturalHeight,
     monitor:Number($('#desktop-monitor').value),device:state.device,page:state.page};
   img.setPointerCapture(ev.pointerId);
 });
 img.addEventListener('pointermove',ev=>{
   if(mode!=='desktop'||!pointers.has(ev.pointerId))return;
   pointers.set(ev.pointerId,{x:ev.clientX,y:ev.clientY});
   if(!multi)return;
   const next=pinch();
   if(next&&previousPinch&&previousPinch.span>4&&next.span>4&&fresh()){
     const view=$('#desktop-viewport');
     desktopZoom=desktopZoomTransform(desktopZoom,previousPinch.x,previousPinch.y,next.x,next.y,next.span/previousPinch.span,
       img.offsetWidth,img.offsetHeight,view.clientWidth,view.clientHeight);
     applyDesktopZoom();
   }
   previousPinch=next;
 });
 const cancelPointer=ev=>{
   pressed=null;pointers.delete(ev.pointerId);previousPinch=null;
   if(pointers.size===0)multi=false;
 };
 img.addEventListener('pointercancel',cancelPointer);
 img.addEventListener('lostpointercapture',ev=>{if(pointers.has(ev.pointerId)||pressed?.pointer===ev.pointerId)cancelPointer(ev);});
 img.addEventListener('pointerup',async ev=>{
   if(mode==='desktop'){
     pointers.delete(ev.pointerId);
     if(multi){pressed=null;previousPinch=null;if(pointers.size===0)multi=false;return;}
   }
   if(!pressed||pressed.pointer!==ev.pointerId)return;
   const begin=pressed;pressed=null;
   const end=screenCoords(img,ev);
   if(!end||!fresh()||begin.w!==img.naturalWidth||begin.h!==img.naturalHeight||
      begin.epoch!==screenEpoch||begin.frameGeneration!==frameQueue(img).generation||
      begin.page!==state.page||begin.device!==state.device)return;
   const elapsed=performance.now()-begin.time,distance=Math.hypot(end.x-begin.x,end.y-begin.y);
   try{
     if(mode==='desktop'){
       if(begin.monitor!==Number($('#desktop-monitor').value)||elapsed>1800)return;
       if(distance>18)await controlInput('desktop',{action:'drag',monitor:begin.monitor,x:begin.x,y:begin.y,to_x:end.x,to_y:end.y,seconds:Math.max(.2,Math.min(3,elapsed/1000))},begin.frameId);
       else await controlInput('desktop',{action:state.desktopRight?'right_click':'click',monitor:begin.monitor,...end},begin.frameId);
     }else if(state.device==='native'){
       const action=distance>30?'swipe':elapsed>600?'long_press':'tap';
       let info=state.phoneInfo;
       if(info?.screen_preview_input_v1!==true){
         info=await request('/phone/health');
         if(begin.epoch!==screenEpoch||begin.frameGeneration!==frameQueue(img).generation||
            state.page!==begin.page||state.device!==begin.device||begin.w!==img.naturalWidth||begin.h!==img.naturalHeight||!fresh())return;
         state.phoneInfo=info;
       }
       await androidAction(previewGesture(action,begin,end,elapsed,begin.w,begin.h,info),begin.frameId);
     }
     if(!live)setTimeout(screen,250);
   }catch(e){toast(e.message);}
 });
 img.addEventListener('contextmenu',ev=>ev.preventDefault());
}
async function discover(){
 if(state.page!=='android'||!state.token||phoneDiscoveryPending)return;
 const requestId=++phoneDiscoveryGeneration,token=state.token;
 phoneDiscoveryPending=requestId;phoneDiscoveryAt=performance.now();
 const current=()=>requestId===phoneDiscoveryGeneration&&state.token===token&&state.page==='android';
 let native=null,failure=null;
 try{native=await request('/phone');}
 catch(e){failure=e;}
 finally{if(phoneDiscoveryPending===requestId)phoneDiscoveryPending=0;}
 if(!current())return;
 // A transient probe failure does not retire an already admitted selection.
 // A definitive unpaired reply does, and cannot leave old pixels usable.
 if(failure){phoneStatus(friendlyError(failure));return;}
 const select=$('#device-select');select.replaceChildren();
 const detail=$('#android-detail');
 if(detail)detail.hidden=true;
 const paired=retainedPhoneSelection(native);
 if(paired){
   const opt=document.createElement('option');opt.value=paired.device;
   opt.textContent=(native.device||'Android')+' · Native';select.append(opt);
   state.device=paired.device;state.phoneInfo=paired.info;
   if(!paired.reachable){
     phoneStatus('Phone paired · Reconnecting display and control.');
   }else if(paired.info?.capture===false){
     phoneStatus('Phone connected · Start screen sharing in Control to see the display.');
   }else if(paired.info?.accessible===false){
     phoneStatus('Phone connected · Accessibility input not authorized.');
   }else{
     phoneStatus('Phone connected · Waiting for fresh screen pixels.');
   }
 }else{
   state.device='';state.phoneInfo=null;
   phoneStatus('Phone not registered with Windows. Use Force activate connection in Control.');
 }
 select.value=state.device;
 startLive();
}
function formatPhoneInfo(info){
 const transport=info.remote_transport||{};
 const wss=transport.direct_mcp||{};
 const net=transport.network||'Unavailable';
 const screen=info.capture?'Active':'Off — start screen sharing in Control';
 const input=info.accessible?'Authorized':'Not authorized — enable Accessibility';
 const live=wss.connected===true?'Connected':wss.phase||'Unavailable';
 return ['Device: '+(info.device||'Android'),
   'Android: '+(info.android||'Unknown'),
   'Screen sharing: '+screen,
   'Touch input: '+input,
   'Network: '+net,
   'Direct WebSocket: '+live
 ].join('\n');
}

// BEGIN acknowledged remote text submission
// A successful input acknowledgement consumes only the exact submitted draft.
// An uncertain or rejected operation retains the text and is never replayed.
async function desktopTextDigest(bytes){
 // The original LAN dashboard may be HTTP, where SubtleCrypto is not
 // available. Reuse the bundled incremental SHA-256 engine rather than
 // dropping digest validation or transmitting the draft elsewhere.
 if(globalThis.crypto?.subtle){
  const digest=await globalThis.crypto.subtle.digest('SHA-256',bytes);
  return Array.from(new Uint8Array(digest),n=>n.toString(16).padStart(2,'0')).join('');
 }
 if(typeof NexusSha256!=='function')throw Error('Local text checksum unavailable');
 const digest=new NexusSha256();digest.update(bytes);return digest.hex();
}
function desktopTextBase64(bytes){
 let text='';
 for(let i=0;i<bytes.length;i+=8192)text+=String.fromCharCode(...bytes.subarray(i,i+8192));
 return btoa(text);
}
async function submitDesktopBoundText(draft){
 const bytes=new TextEncoder().encode(draft);
 if(new TextDecoder('utf-8',{fatal:true}).decode(bytes)!==draft)
  throw Error('Text contains an invalid Unicode surrogate');
 const socket=live,img=$('#desktop-image'),token=state.token,frame=()=>Number(img.dataset.frameId);
 let binding=desktopInputBinding(socket,frame());
 if(!liveDesktopText)throw Error('The paired Windows worker does not support verified text streaming');
 const digest=await desktopTextDigest(bytes);
 binding=desktopInputBinding(socket,frame());
 if(state.token!==token||livePending.size)throw Error('Wait for a current display and confirmed previous input');
 const requestId=String(++liveRequestId),initial=frame();
 const current=()=>live===socket&&socket.readyState===WebSocket.OPEN&&state.token===token&&state.page==='desktop'&&
  screenVisible()&&sameDesktopBinding(binding,liveDesktopBinding);
 let timer;
 const acknowledged=new Promise((resolve,reject)=>{
  timer=setTimeout(()=>{
   livePending.delete(requestId);socket.close();
   reject(Error('Windows text outcome unknown; inspect the device before retrying'));
  },Math.max(7000,7000+draft.length/2));
  livePending.set(requestId,{resolve,reject,timeout:timer,started:performance.now(),frameId:initial});
 });
 // An upload rejection can arrive while there are still staged parts.
 acknowledged.catch(()=>{});
 const send=(ticket,payload)=>{
  if(!current()||!livePending.has(requestId))throw Error('Windows session changed during text staging');
  socket.send(JSON.stringify({type:'input',id:requestId,frame_id:ticket,payload:{...payload,monitor:binding.index}}));
 };
 try{
  send(initial,{action:'text_stage',bytes:bytes.length,sha256:digest});
  for(let offset=0,sequence=0;offset<bytes.length;offset+=65536,sequence++){
   while(socket.bufferedAmount>512*1024){
    if(!current()||!livePending.has(requestId))throw Error('Windows session changed during text staging');
    await new Promise(resolve=>setTimeout(resolve,10));
   }
   send(initial,{action:'text_part',sequence,data:desktopTextBase64(bytes.subarray(offset,offset+65536))});
   // Allow display updates, acknowledgements and disconnect events to run.
   await new Promise(resolve=>setTimeout(resolve,0));
  }
  const ticket=frame();
  desktopInputBinding(socket,ticket);
  livePending.get(requestId).frameId=ticket;
  send(ticket,{action:'text_apply'});
  const result=await acknowledged;
  if(result?.ok!==true||result.text_sha256!==digest||result.text_bytes!==bytes.length||
      result.requested_characters!==Array.from(draft).length)
   throw Error('Windows text checksum or extent was not acknowledged');
  return result;
 }catch(error){
  if(live===socket)socket.close();
  throw error;
 }finally{clearTimeout(timer);livePending.delete(requestId);}
}
async function submitRemoteText(source){
 const field=$(source==='desktop'?'#desktop-text':'#android-text');
 const button=$(source==='desktop'?'#desktop-type':'#android-type');
 if(button.disabled)return false;
 if(!screenVisible())throw Error('Remote screen is not active. No input was sent.');
 const draft=field.value;
 if(!draft)return false;

 const revision=source==='desktop'?desktopDraftRevision:phoneDraftRevision;
 const context={token:state.token,device:state.device,page:state.page};
 if(!context.token||context.page!==(source==='desktop'?'desktop':'android')||
    source==='phone'&&context.device!=='native')throw Error('Connect the selected device first');
 const sameTarget=()=>state.token===context.token&&(source==='desktop'||state.device===context.device);
 button.disabled=true;
 if(source==='desktop')desktopDraftStatus('Sending · awaiting Windows acknowledgement…');
 try{
  let result;
  if(source==='desktop'){
   result=await submitDesktopBoundText(draft);
  }else result=await controlInput(source,{action:'type',text:draft});
  if(result?.ok!==true)throw Error('Input was not acknowledged; inspect the device before retrying');
  // A tab switch neither changes the already-dispatched target nor makes
  // its acknowledgement reusable. Only consume this exact draft revision.
  if(sameTarget()){
   const exact=field.value===draft&&(source==='desktop'?revision===desktopDraftRevision:revision===phoneDraftRevision);
   if(exact){
    field.value='';
    if(source==='desktop'){desktopDraftRevision++;updateDesktopDraft();}
    else phoneDraftRevision++;
   }
   if(source==='desktop')desktopDraftStatus(exact?'Windows acknowledged the text.':'Windows acknowledged the previous text. New draft retained.');
  }
  return true;
 }catch(error){
  if(source==='desktop'&&sameTarget())desktopDraftStatus('Input unconfirmed · draft retained. Inspect Windows before retrying.');
  throw error;
 }finally{button.disabled=false;}
}
// END acknowledged remote text submission
async function androidAction(action,frameId=null){
 if(state.device!=='native')throw Error('Android agent not paired');
 const a={...action};
 if(a.action==='key'){const map={KEYCODE_BACK:'back',KEYCODE_HOME:'home',KEYCODE_APP_SWITCH:'recents'};if(!map[a.key])throw Error('Unsupported key');a.action=map[a.key];delete a.key;}
 if(a.action==='text')a.action='type';
 await controlInput('phone',a,frameId);
}
function human(n){if(n==null)return '—';const a=['B','KB','MB','GB','TB'];let i=0;while(n>1024&&i<4){n/=1024;i++}return n.toFixed(i?1:0)+' '+a[i]}
async function files(){const path=$('#path').value.trim()||'.';const data=await request('/files'+qp({path}));const list=$('#file-list');list.replaceChildren();for(const f of data.items){const b=document.createElement('button');b.className='fileitem';const lhs=document.createElement('span');lhs.textContent=(f.directory?'▣ ':'▤ ')+f.name;const rhs=document.createElement('span');rhs.className='muted';rhs.textContent=f.directory?'Folder':human(f.size);b.append(lhs,rhs);b.addEventListener('click',async()=>{if(f.directory){$('#path').value=f.path;await files();}else{state.selectedFile=f.path;$('#file-title').textContent=f.path;try{const data=await request('/files/read'+qp({path:f.path}));$('#file-content').value=data.content;}catch(e){$('#file-content').value='';toast(e.message)}}});list.append(b);}if(!data.items.length)list.textContent='Directory is empty.';}
async function runCommand(){const text=$('#command').value.trim();if(!text)return;try{const r=await request('/commands',{method:'POST',body:{command:text,cwd:$('#cwd').value||'.'}});state.job=r.id;$('#job-meta').textContent='Job '+r.id.slice(0,8)+' · PID '+r.pid;await readJob();toast('Started '+r.id.slice(0,8));}catch(e){toast(e.message)}}
async function readJob(){if(!state.job)return;const d=await request('/commands/'+state.job);$('#terminal-output').textContent=d.output||'(No output yet)';$('#job-meta').textContent=d.status+' · PID '+d.pid+(d.exit_code==null?'':' · exit '+d.exit_code);if(d.status==='running')setTimeout(()=>{if(state.page==='terminal')readJob().catch(e=>toast(e.message))},1300)}
async function processes(){const r=await request('/processes?limit=160');const body=$('#process-body');body.replaceChildren();for(const p of r.items){const tr=document.createElement('tr');for(const v of [p.pid,p.name,human(p.memory),p.status]){const td=document.createElement('td');td.textContent=String(v);tr.append(td);}const td=document.createElement('td'),b=document.createElement('button');b.textContent='Terminate';b.addEventListener('click',async()=>{if(!confirm('Terminate process '+p.pid+' ('+p.name+')?'))return;try{await request('/processes/'+p.pid+'/terminate',{method:'POST'});await processes();}catch(e){toast(e.message)}});td.append(b);tr.append(td);body.append(tr)}}
async function system(){
 const d=await request('/device-health');const box=$('#system-body');box.replaceChildren();
 const metrics=[['Host',d.host],['CPU load',d.cpu_percent.toFixed(1)+'%'],
 ['RAM pressure',d.memory.percent+'% · '+human(d.memory.available)+' available'],
 ['Battery',d.battery ? d.battery.percent+'% · '+(d.battery.plugged?'charging':'on battery') : 'Not exposed by OS'],
 ['Thermal sensors',d.thermals.available ? d.thermals.sensors.map(x=>x.label+': '+x.celsius+'°C').join(' · ') : 'Not exposed by OS'],
 ['Thermal pressure',d.thermals.thermal_pressure],['GPU sensors',d.gpu.available?'Available':'Not exposed by OS']];
 for(const disk of d.disks)metrics.push(['Storage '+disk.mount,human(disk.free)+' free · '+disk.percent_used+'% used']);
 for(const [name,value] of metrics){const node=document.createElement('article');node.className='stat';const l=document.createElement('label');l.textContent=name;const v=document.createElement('div');v.className='metric';v.textContent=value;node.append(l,v);box.append(node)}
}
// BEGIN paired transfer workspace
// A single visible receipt, backed by the existing durable Windows job ledger.
// Never replay a mutating submission automatically. Only read-only status polls
// and exact-range export reads are repeatable.
const transferUi={offer:null,offers:[],row:null,id:'',busy:false,poll:null,generation:0,
 pickerMode:'source',folder:'.',folderRevision:0,offerRevision:0,unresolved:false,batchExports:new Set(),batchId:''};
const folderUi={id:'',row:null,busy:false,unresolved:false,poll:null,generation:0};
function transferMessage(message){$('#transfer-status').textContent=message;}
function transferError(err){
 const message=String(err?.message||err||'Connection unavailable');
 return message.length>240?message.slice(0,237)+'…':message;
}
function transferIdentity(value){return typeof value==='string'&&/^[a-f0-9]{32}$/.test(value);}
function transferSize(value){
 if(!Number.isSafeInteger(value)||value<0)return 'Unknown size';
 return value.toLocaleString()+' bytes'+(value>=1024?' ('+human(value)+')':'');
}
function transferPhase(row){
 const names={queued:'Queued',hashing:'Reading source',starting:'Opening transfer',transferring:'Transferring',
   verifying:'Verifying',publishing:'Saving verified file',completed:'Completed',
   failed:'Failed',cancelled:'Cancelled',cancelling:'Cancelling',outcome_unknown:'Needs review',
   pending:'Waiting',dispatching:'Submitting file',not_submitted:'Not submitted'};
 return names[row?.state]||'Status unverified';
}
function transferVerified(row){
 const result=row?.result;
 return row?.state==='completed'&&result?.verified===true&&
  Number.isSafeInteger(row.size)&&row.size>=0&&row.bytes_sent===row.size&&result.size===row.size&&
  /^[a-f0-9]{64}$/i.test(result.sha256||'')&&result.sha256===row.sha256&&
  (row.direction==='phone_to_pc'?result.direction==='phone_to_pc'&&typeof result.name==='string'&&result.name.length>0:
   typeof result.android_uri==='string'&&result.android_uri.startsWith('content://')&&
   typeof result.location==='string'&&result.location.startsWith('Downloads/Asterion Control/'));
}
function transferActive(){return transferUi.row?.worker_active===true;}
function transferControls(){
 const ready=!!state.token&&!transferUi.busy&&!transferActive()&&!transferUi.unresolved;
 $('#transfer-send').disabled=!ready||!$('#transfer-source').value.trim();
 $('#transfer-receive').disabled=!ready||!transferUi.offer||!$('#transfer-destination').value.trim();
 $('#transfer-cancel').disabled=transferUi.busy||!transferActive();
 $('#transfer-check').disabled=!state.token||transferUi.busy;
 $('#transfer-clear').disabled=transferUi.busy||transferActive()||(!transferUi.id&&!transferUi.unresolved);
 const row=transferUi.row;
 $('#transfer-resume').disabled=!ready||row?.state!=='outcome_unknown'||
   (row.direction==='phone_to_pc'?
    !transferUi.offer||transferUi.offer.id!==row.export_id||!$('#transfer-destination').value.trim():
    !row.phone_transfer_id||!$('#transfer-source').value.trim());
 $('#transfer-refresh').disabled=!state.token||transferUi.busy;
 const paths=batchPaths();
 $('#transfer-batch-send').disabled=!ready||paths.length<1||paths.length>64||paths.some(p=>p.length>2048);
 $('#transfer-batch-receive').disabled=!ready||!transferUi.batchExports.size||
   !$('#transfer-batch-folder').value.trim();
}
function transferRemember(id){
 if(!transferIdentity(id))throw Error('Invalid transfer receipt identity');
 transferUi.id=id;transferUi.unresolved=true;$('#transfer-receipt').value=id;
 try{sessionStorage.setItem('asterion_transfer_receipt',id);}catch{}
}
function pauseTransferPolling(){
 clearTimeout(transferUi.poll);transferUi.poll=null;transferUi.generation++;
}
function batchPaths(){
 return $('#transfer-batch-source').value.split(/\r?\n/).map(x=>x.trim()).filter(Boolean);
}
function renderBatchOffers(){
 const list=$('#transfer-batch-export-list');list.replaceChildren();
 const current=new Set(transferUi.offers.map(x=>x.id));
 transferUi.batchExports=new Set([...transferUi.batchExports].filter(id=>current.has(id)));
 if(!current.size){list.textContent='No prepared phone files available.';return;}
 for(const offer of transferUi.offers){
  const label=document.createElement('label');
  const box=document.createElement('input');box.type='checkbox';box.checked=transferUi.batchExports.has(offer.id);
  box.addEventListener('change',()=>{
   if(box.checked)transferUi.batchExports.add(offer.id);else transferUi.batchExports.delete(offer.id);
   transferControls();
  });
  const title=document.createElement('span');title.textContent=offer.name+' · '+transferSize(offer.size);
  label.append(box,title);list.append(label);
 }
}
function renderBatch(row){
 if(!Array.isArray(row.children)||row.children.length<1||row.children.length>64||
    row.files_total!==row.children.length||!['pc_to_phone','phone_to_pc'].includes(row.direction)||
    typeof row.worker_active!=='boolean')throw Error('Invalid multi-file receipt');
 const ids=new Set();let total=0,sent=0,verified=0;
 for(const child of row.children){
  if(!child||!transferIdentity(child.id)||ids.has(child.id)||typeof child.name!=='string'||
    !Number.isSafeInteger(child.size)||child.size<0||!Number.isSafeInteger(child.bytes_sent)||
    child.bytes_sent<0||child.bytes_sent>child.size)throw Error('Invalid individual file receipt');
  ids.add(child.id);total+=child.size;sent+=child.bytes_sent;
  if(child.verified===true){
   if(!transferVerified({...child,direction:row.direction}))throw Error('Unverified completed child');
   verified++;
  }else if(child.state==='completed')throw Error('Missing verification for completed child');
 }
 if(!Number.isSafeInteger(total)||!Number.isSafeInteger(sent)||total!==row.size||sent!==row.bytes_sent||
    verified!==row.files_verified||(row.state==='completed')!==(verified===row.children.length))
   throw Error('Inconsistent multi-file totals');
 transferUi.row=row;transferUi.unresolved=false;transferUi.batchId=row.id;
 $('#transfer-title').textContent=(row.direction==='phone_to_pc'?'Phone to Windows':'Windows to phone')+' · '+row.files_total+' files';
 $('#transfer-phase').textContent=row.state==='completed'?'Verified':transferPhase(row);
 $('#transfer-phase').dataset.kind=row.state==='completed'?'success':row.worker_active?'neutral':'warning';
 $('#transfer-progress').value=total>0?100*sent/total:(row.state==='completed'?100:0);
 $('#transfer-count').textContent=verified+' / '+row.files_total+' files verified · '+transferSize(sent)+' / '+transferSize(total);
 $('#transfer-checksum').hidden=true;$('#transfer-checksum').textContent='';
 const list=$('#transfer-batch-children');list.replaceChildren();list.hidden=false;
 for(const child of row.children){
  const panel=document.createElement('div');
  const name=document.createElement('strong');name.textContent=child.name;
  const detail=document.createElement('div');detail.textContent=transferPhase(child)+' · '+transferSize(child.bytes_sent)+' / '+transferSize(child.size);
  panel.append(name,detail);
  if(child.verified===true){
   const evidence=document.createElement('div');evidence.textContent='SHA-256 · '+child.sha256;panel.append(evidence);
  }
  if(!row.worker_active&&!['pending','not_submitted'].includes(child.state)){
   const button=document.createElement('button');button.type='button';button.textContent='Inspect file receipt';
   button.addEventListener('click',async()=>{
    if(transferActive()||transferUi.busy)return;
    transferRemember(child.id);transferUi.row=null;transferControls();await pollTransfer(child.id);
   });
   panel.append(button);
  }
  list.append(panel);
 }
 transferMessage(row.state==='completed'?'Every file has an independently verified destination receipt.':
  row.worker_active?'Files are dispatched individually. Cancellation stops further submissions.':
  'Batch stopped before full verification. Inspect individual receipts. Files marked Not submitted were not started; no automatic replay.');
 transferControls();
}
function renderTransfer(row){
 if(row.id!==transferUi.id)throw Error('A different transfer receipt was returned');
 if(row.kind==='batch'){renderBatch(row);return;}
 const batchList=$('#transfer-batch-children');batchList.replaceChildren();batchList.hidden=true;
 if(transferIdentity(transferUi.batchId)&&transferUi.batchId!==row.id){
  const back=document.createElement('button');back.type='button';back.textContent='Return to multi-file receipt';
  back.addEventListener('click',async()=>{
   if(transferActive()||transferUi.busy)return;
   transferRemember(transferUi.batchId);transferUi.row=null;await pollTransfer(transferUi.id);
  });
  batchList.append(back);batchList.hidden=false;
 }
 transferUi.row=row;transferUi.unresolved=false;
 const reverse=row.direction==='phone_to_pc';
 const verified=transferVerified(row);
 const completed=row.state==='completed';
 const title=(reverse?'Phone to Windows':'Windows to phone')+' · '+String(reverse?row.pc_name||'File':row.android_name||row.pc_name||'File');
 $('#transfer-title').textContent=title;
 const phase=$('#transfer-phase');
 phase.textContent=completed?(verified?'Verified':'Unverified receipt'):transferPhase(row);
 phase.dataset.kind=verified?'success':(completed||['failed','cancelled','outcome_unknown'].includes(row.state))?'warning':'neutral';
 const total=Number.isSafeInteger(row.size)&&row.size>=0?row.size:null;
 const sent=Number.isSafeInteger(row.bytes_sent)&&row.bytes_sent>=0?row.bytes_sent:null;
 const progress=$('#transfer-progress');
 if(total>0&&sent!==null)progress.value=Math.min(100,Math.max(0,100*sent/total));
 else if(verified)progress.value=100;
 else if(transferActive())progress.removeAttribute('value');
 else progress.value=0;
 $('#transfer-count').textContent=sent===null?'Transfer progress unavailable':
  transferSize(sent)+(total===null?' transferred':' / '+transferSize(total))+
  (row.transport?' · '+(row.transport==='native-wss'?'Native WSS':row.transport==='private-wifi'?'Paired Wi-Fi':String(row.transport)):'');
 const hash=$('#transfer-checksum');
 hash.hidden=!verified;hash.textContent=verified?'SHA-256 · '+row.result.sha256:'';
 if(verified){
  transferMessage(reverse?'Verified file saved on Windows as '+row.result.name+'.':
   'Verified file saved on Android: '+row.result.location+'.');
 }else if(completed){
  transferMessage('The completion receipt is incomplete or inconsistent. Do not treat the file as verified.');
 }else if(row.state==='outcome_unknown'&&!row.worker_active){
  transferMessage(reverse?
    'Receive interrupted. The partial file and receipt are retained. Select the same prepared phone file and the original Windows destination, then resume.':
    row.phone_transfer_id?
    'Transfer outcome is uncertain. Use the original Windows source and retained transfer identity to resume. No new transfer will be started by Resume.':
    'The Android transfer identity was not confirmed. Inspect the original phone before submitting another file.');
 }else if(row.state==='failed'||row.state==='cancelled'){
  transferMessage('Transfer '+row.state+'. '+(row.error||'No verified completion receipt.'));
 }else if(row.state==='verifying'||row.state==='publishing'){
  transferMessage('All available bytes received. Checking the destination checksum and publication; not completed yet.');
 }else if(row.state==='hashing'||row.state==='starting'||row.state==='queued'){
  transferMessage('Preparing the existing paired transfer. Waiting for verified progress.');
 }else{
  transferMessage(row.worker_active?'Transfer in progress. You can leave this page and check the same receipt later.':'Awaiting confirmed transfer status.');
 }
 transferControls();
}
async function pollTransfer(id){
 pauseTransferPolling();
 const generation=transferUi.generation;
 try{
  const row=await request('/phone/transfers/'+encodeURIComponent(id));
  if(generation!==transferUi.generation||id!==transferUi.id)return;
  renderTransfer(row);
  if(row.worker_active===true&&state.page==='transfers'){
   transferUi.poll=setTimeout(()=>pollTransfer(id),850);
  }
 }catch(err){
  if(generation!==transferUi.generation||id!==transferUi.id)return;
  transferUi.unresolved=true;
  transferMessage('Could not check the retained receipt. '+transferError(err)+
    '. No transfer was repeated. Use Check receipt to retry.');
  transferControls();
 }
}
function selectTransferOffer(id){
 const previous=transferUi.offer;
 const offer=transferUi.offers.find(row=>row.id===id);
 transferUi.offer=offer||null;
 if(offer){
  $('#transfer-files-choice').value=offer.id;
  $('#transfer-offer').textContent=offer.name+'\n'+transferSize(offer.size)+' · Expires '+new Date(offer.expires_at_ms).toLocaleString();
  const field=$('#transfer-destination');
  if(!field.value.trim()||field.value==='Downloads/'+previous?.name)field.value='Downloads/'+offer.name;
 }
 transferControls();
}
async function refreshTransferOffer(){
 const generation=++transferUi.offerRevision;
 const previous=transferUi.offer?.id;
 transferUi.offers=[];transferUi.offer=null;transferControls();
 $('#transfer-batch-export-list').textContent='Checking prepared files…';
 const selector=$('#transfer-files-choice');
 selector.replaceChildren();selector.hidden=true;$('#transfer-choice-label').hidden=true;
 $('#transfer-offer').textContent='Checking prepared phone files…';
 try{
  const response=await request('/phone/exports');
  if(generation!==transferUi.offerRevision)return;
  if(response?.ok!==true||!Array.isArray(response.exports)||response.exports.length>64)throw Error('Invalid export response');
  const ids=new Set();
  for(const offer of response.exports){
   if(!offer||!transferIdentity(offer.id)||ids.has(offer.id)||offer.state!=='ready'||typeof offer.name!=='string'||
     !offer.name.trim()||offer.name.length>180||!Number.isSafeInteger(offer.size)||offer.size<0||
     !/^[a-f0-9]{64}$/.test(offer.sha256||'')||!Number.isSafeInteger(offer.expires_at_ms))throw Error('Invalid prepared file receipt');
   ids.add(offer.id);
  }
  if(!ids.size){$('#transfer-offer').textContent='Choose files in Control on your phone to make them available here.';return;}
  transferUi.offers=response.exports;
  for(const offer of transferUi.offers){
   const option=document.createElement('option');option.value=offer.id;option.textContent=offer.name+' · '+transferSize(offer.size);
   selector.append(option);
  }
  selector.hidden=ids.size<2;$('#transfer-choice-label').hidden=selector.hidden;
  selectTransferOffer(ids.has(previous)?previous:ids.has(transferUi.row?.export_id)?transferUi.row.export_id:response.exports[0].id);
 }catch(err){
  if(generation!==transferUi.offerRevision)return;
  $('#transfer-offer').textContent='Prepared phone files unavailable. '+transferError(err);
 }finally{if(generation===transferUi.offerRevision){renderBatchOffers();transferControls();}}
}
async function refreshTransfers(){
 if(!state.token){
  transferMessage('Connect to your Windows agent before sending or receiving files.');
  transferControls();return;
 }
 if(!transferUi.id){
  try{const id=sessionStorage.getItem('asterion_transfer_receipt');if(transferIdentity(id))transferRemember(id);}catch{}
 }
 await Promise.all([refreshTransferOffer(),transferUi.id?pollTransfer(transferUi.id):Promise.resolve(),refreshFolderOperation()]);
 transferControls();
}
async function submitTransfer(direction,resume=false){
 if(!state.token||transferUi.busy||transferActive()||transferUi.unresolved)return;
 const reverse=direction==='phone_to_pc';
 const row=transferUi.row;
 const exportId=reverse?transferUi.offer?.id:null;
 const windowsBearer=state.token;
 const path=$(reverse?'#transfer-destination':'#transfer-source').value.trim();
 if(!path)return;
 if(reverse&&!exportId)return;
 if(resume&&(row?.state!=='outcome_unknown'||row.direction!=='phone_to_pc'&&reverse||
  (reverse&&row.export_id!==exportId)||(!reverse&&!row.phone_transfer_id)))return;
 transferUi.busy=true;transferControls();pauseTransferPolling();
 transferMessage(resume?'Requesting resume of the retained identity…':'Submitting the selected file once…');
 try{
  const endpoint=reverse?(resume?'/phone/exports/'+row.id+'/resume':'/phone/exports/receive'):
   resume?'/phone/transfers/'+row.id+'/resume':'/phone/transfers';
  const body=reverse?{export_id:exportId,pc_path:path}:{pc_path:path};
  let submittedId=null;
  if(!reverse&&!resume){
   // The receipt is known and retained BEFORE dispatch, including on HTTP
   // response loss or a dashboard reload. getRandomValues is supported
   // on the existing authenticated private-LAN HTTP dashboard too.
   submittedId=Array.from(crypto.getRandomValues(new Uint8Array(16)),
    b=>b.toString(16).padStart(2,'0')).join('');
   body.request_id=submittedId;
   transferRemember(submittedId);
   transferUi.row=null;
  }
  const result=await request(endpoint,{method:'POST',body});
  if(!transferIdentity(result.id)||(reverse&&result.direction!=='phone_to_pc')||
     (submittedId&&result.id!==submittedId)||(resume&&result.id!==row.id))
   throw Error('Submission returned an invalid identity');
  transferRemember(result.id);
  transferUi.row=null;
  transferMessage('Receipt accepted. Checking actual file progress…');
  await pollTransfer(result.id);
 }catch(err){
  if(reverse&&!resume&&windowsBearer===state.token){
   // A previous receipt cannot prove that a new resume happened. Reconcile
   // only the original receive, using the exact offer and Windows filename.
   try{
    const found=await request('/phone/exports/receipt',{method:'POST',body:{export_id:exportId,pc_path:path}});
    if(windowsBearer===state.token&&found.receipt_only===true&&found.direction==='phone_to_pc'&&transferIdentity(found.id)){
     transferRemember(found.id);transferUi.row=null;
     transferMessage('Found the original Windows receipt. Checking status without sending again…');
     await pollTransfer(found.id);return;
    }
   }catch(unavailable){}
  }
  transferUi.unresolved=true;
  transferMessage('Submission not confirmed. '+transferError(err)+'. No automatic resend. '+
    (reverse?'Check the original Windows destination before clearing the monitor.':'Check the retained receipt or the phone before clearing the monitor or starting another transfer.'));
 }finally{transferUi.busy=false;transferControls();}
}
async function submitBatch(direction){
 if(!state.token||transferUi.busy||transferActive()||transferUi.unresolved)return;
 const reverse=direction==='phone_to_pc';
 const paths=batchPaths();
 const export_ids=transferUi.offers.filter(o=>transferUi.batchExports.has(o.id)).map(o=>o.id);
 const folder=$('#transfer-batch-folder').value.trim();
 const count=reverse?export_ids.length:paths.length;
 if(count<1||count>64||(reverse&&!folder)||(!reverse&&paths.some(p=>p.length>2048)))return;
 if(!confirm((reverse?'Receive ':'Send ')+count+' selected file(s)? Every file is checked separately. No automatic replay.'))return;
 const id=Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,'0')).join('');
 // A new multi-file operation is not dispatched until its caller receipt
 // can survive reload of this private dashboard.
 try{sessionStorage.setItem('asterion_transfer_receipt',id);}
 catch(error){transferMessage('Cannot retain the batch receipt in this browser. Nothing submitted.');return;}
 transferUi.busy=true;pauseTransferPolling();transferRemember(id);transferUi.row=null;transferControls();
 transferMessage('Checking all selected files before submitting the batch…');
 try{
  const result=await request('/phone/transfer-batches',{method:'POST',body:reverse?
   {request_id:id,direction,export_ids,destination_folder:folder}:{request_id:id,direction,paths}});
  if(result?.id!==id||result.kind!=='batch'||result.direction!==direction)throw Error('Different batch receipt returned');
  await pollTransfer(id);
 }catch(error){
  transferUi.unresolved=true;transferMessage('Batch submission not confirmed. '+transferError(error)+'. Check the retained receipt; nothing will be repeated automatically.');
 }finally{transferUi.busy=false;transferControls();}
}
async function cancelMonitoredTransfer(){
 if(!transferUi.id||!transferActive()||transferUi.busy)return;
 transferUi.busy=true;transferControls();pauseTransferPolling();
 try{
  const response=await request('/phone/transfers/'+transferUi.id+'/cancel',{method:'POST'});
  transferMessage(response.ok===true?'Cancellation requested. Checking the retained outcome…':'Cancellation not confirmed; checking the retained receipt.');
 }catch(err){transferMessage('Cancellation outcome uncertain. '+transferError(err)+'. Checking the retained receipt without repeating cancellation.');}
 finally{transferUi.busy=false;await pollTransfer(transferUi.id);transferControls();}
}
function transferJoin(folder,name){return folder==='.'?name:folder.replace(/[\\/]+$/,'')+'/'+name;}
function transferParent(folder){
 const value=folder.replace(/\\/g,'/');
 if(value==='.'||value==='/'||/^[a-zA-Z]:\/?$/.test(value))return folder;
 const trimmed=value.replace(/\/+$/,'');const at=trimmed.lastIndexOf('/');
 if(at<0)return '.';
 if(at===0)return '/';
 if(at===2&&/^[a-zA-Z]:/.test(trimmed))return trimmed.slice(0,3);
 return trimmed.slice(0,at);
}
async function browseTransferFolder(path){
 if(!state.token)return;
 const generation=++transferUi.folderRevision;
 const list=$('#transfer-folder-items');
 list.replaceChildren();$('#transfer-folder-state').textContent='Reading authorized folder…';
 $('#transfer-folder-select').disabled=true;
 try{
  const response=await request('/files'+qp({path:path||'.'}));
  if(generation!==transferUi.folderRevision)return;
  if(typeof response.path!=='string'||!Array.isArray(response.items))throw Error('Invalid directory response');
  transferUi.folder=response.path||'.';$('#transfer-folder').value=transferUi.folder;
  const entries=response.items.filter(item=>item&&typeof item.name==='string'&&typeof item.path==='string'&&
    (item.directory===true||(['source','batch-source','folder-op-bundle'].includes(transferUi.pickerMode)&&item.directory===false)));
  $('#transfer-folder-state').textContent=entries.length?entries.length+' available entries':'No selectable files or folders here.';
  for(const entry of entries){
   const b=document.createElement('button');b.type='button';
   const label=document.createElement('span');label.textContent=entry.name;
   const info=document.createElement('span');info.textContent=entry.directory?'Folder':transferSize(entry.size);
   b.append(label,info);
   b.addEventListener('click',()=>{
    if(entry.directory)browseTransferFolder(entry.path);
    else if(transferUi.pickerMode==='source'){
     $('#transfer-source').value=entry.path;$('#transfer-picker').close();transferControls();
    }else if(transferUi.pickerMode==='folder-op-bundle'){
     $('#transfer-folder-operation-source').value=entry.path;$('#transfer-picker').close();folderControls();
    }else if(transferUi.pickerMode==='batch-source'){
     const paths=batchPaths();
     if(paths.includes(entry.path)){$('#transfer-folder-state').textContent='Already selected';return;}
     if(paths.length>=64){$('#transfer-folder-state').textContent='Selection limit: 64 files';return;}
     $('#transfer-batch-source').value=[...paths,entry.path].join('\n');
     $('#transfer-folder-state').textContent=(paths.length+1)+' files selected. Add more or close the chooser.';
     transferControls();
    }
   });
   list.append(b);
  }
  $('#transfer-folder-select').disabled=false;
 }catch(err){
  if(generation===transferUi.folderRevision)$('#transfer-folder-state').textContent='Folder unavailable: '+transferError(err);
 }
}
function openTransferPicker(mode){
 if(!state.token){transferMessage('Connect to Windows first.');return;}
 transferUi.pickerMode=mode;
 $('#transfer-picker-title').textContent=mode==='source'?'Choose a Windows file':
   mode==='batch-source'?'Add Windows files to selection':
   mode==='folder-op-bundle'?'Choose a received Control folder bundle':
   mode==='folder-op-source'?'Choose source folder':'Choose destination folder';
 $('#transfer-folder-select').hidden=['source','batch-source','folder-op-bundle'].includes(mode);
 const dialog=$('#transfer-picker');
 if(!dialog.open)dialog.showModal();
 browseTransferFolder(transferUi.folder);
}
function selectTransferFolder(){
 if($('#transfer-folder-select').disabled)return;
 if(transferUi.pickerMode==='batch-destination'){
  $('#transfer-batch-folder').value=transferUi.folder;$('#transfer-picker').close();transferControls();return;
 }
 if(['folder-op-source','folder-op-destination'].includes(transferUi.pickerMode)){
  const field=transferUi.pickerMode==='folder-op-source'?'#transfer-folder-operation-source':'#transfer-folder-operation-destination';
  $(field).value=transferUi.folder;$('#transfer-picker').close();folderControls();return;
 }
 if(transferUi.pickerMode!=='destination'||!transferUi.offer)return;
 $('#transfer-destination').value=transferJoin(transferUi.folder,transferUi.offer.name);
 $('#transfer-picker').close();transferControls();
}
function clearTransferMonitor(){
 if(transferUi.busy||transferActive())return;
 if(transferUi.unresolved&&!confirm('The previous outcome is not confirmed. Clear only the local monitor? This will not cancel or repeat any transfer.'))return;
 pauseTransferPolling();transferUi.id='';transferUi.row=null;transferUi.unresolved=false;
 try{sessionStorage.removeItem('asterion_transfer_receipt');}catch{}
 $('#transfer-receipt').value='';$('#transfer-title').textContent='No transfer selected';
 $('#transfer-phase').textContent='Idle';$('#transfer-phase').dataset.kind='neutral';
 $('#transfer-progress').value=0;$('#transfer-count').textContent='No verified transfer selected';
 $('#transfer-checksum').hidden=true;$('#transfer-checksum').textContent='';
 $('#transfer-batch-children').replaceChildren();$('#transfer-batch-children').hidden=true;
 transferUi.batchId='';
 transferMessage('Monitor cleared. Existing files and server receipts are unchanged.');
 transferControls();
}
function folderAction(){return $('#transfer-folder-operation-action').value==='restore'?'restore':'prepare';}
function folderMessage(message){$('#transfer-folder-operation-status').textContent=message;}
function folderVerified(row){
 const r=row?.result;
 return row?.state==='completed'&&row.worker_active===false&&r?.verified===true&&
  typeof r.root==='string'&&r.root.length>0&&Number.isSafeInteger(r.files)&&r.files>=0&&
  Number.isSafeInteger(r.directories)&&r.directories>=1&&r.files+r.directories<=4097&&
  Number.isSafeInteger(r.bytes)&&r.bytes>=0&&
  (row.action==='prepare'?typeof r.bundle_path==='string'&&r.bundle_path.endsWith('.control-folder.zip')&&
    Number.isSafeInteger(r.bundle_bytes)&&r.bundle_bytes>0:row.action==='restore'&&typeof r.restored_path==='string'&&r.restored_path.length>0);
}
function folderControls(){
 const active=folderUi.row?.worker_active===true;
 const ready=!!state.token&&!folderUi.busy&&!active&&!folderUi.unresolved;
 $('#transfer-folder-operation-source-label').textContent=folderAction()==='prepare'?'Source folder':'Received folder bundle';
 $('#transfer-folder-operation-start').disabled=!ready||!$('#transfer-folder-operation-source').value.trim()||
  !$('#transfer-folder-operation-destination').value.trim();
 $('#transfer-folder-operation-check').disabled=!state.token||folderUi.busy;
 $('#transfer-folder-operation-clear').disabled=folderUi.busy||active||!folderUi.id;
 $('#transfer-folder-operation-cancel').disabled=folderUi.busy||!active;
 $('#transfer-folder-operation-use').disabled=!ready||!folderVerified(folderUi.row)||folderUi.row.action!=='prepare';
}
function pauseFolderPolling(){
 clearTimeout(folderUi.poll);folderUi.poll=null;folderUi.generation++;
}
function retainFolderOperation(id){
 if(!transferIdentity(id))throw Error('Invalid folder operation ID');
 sessionStorage.setItem('asterion_folder_operation_receipt',id);
 folderUi.id=id;folderUi.unresolved=true;$('#transfer-folder-operation-id').value=id;
}
function renderFolderOperation(row){
 if(row?.id!==folderUi.id||!['prepare','restore'].includes(row.action)||
   typeof row.worker_active!=='boolean'||!Number.isSafeInteger(row.phase_bytes)||row.phase_bytes<0)
  throw Error('Invalid folder operation receipt');
 folderUi.row=row;folderUi.unresolved=false;
 const verified=folderVerified(row),phase=$('#transfer-folder-operation-phase');
 phase.textContent=verified?'Verified':row.state==='completed'?'Result unavailable':String(row.state);
 phase.dataset.kind=verified?'success':row.worker_active?'neutral':'warning';
 if(verified){
  const r=row.result;
  folderMessage(r.root+' · '+r.files+' files · '+r.directories+' folders · '+transferSize(r.bytes)+
   (row.action==='prepare'?'. Bundle verified and saved: '+r.bundle_path+'. Use it as the transfer source.':
    '. Restored and read back: '+r.restored_path));
 }else if(row.worker_active)folderMessage(String(row.state)+' · '+transferSize(row.phase_bytes)+' in this phase');
 else folderMessage(row.error||'No verified folder result. Inspect the selected destination; no operation was replayed.');
 folderControls();
}
async function pollFolderOperation(id){
 pauseFolderPolling();const generation=folderUi.generation;
 try{
  const row=await request('/phone/folder-operations/'+encodeURIComponent(id));
  if(generation!==folderUi.generation||id!==folderUi.id)return;
  renderFolderOperation(row);
  if(row.worker_active&&state.page==='transfers')folderUi.poll=setTimeout(()=>pollFolderOperation(id),1000);
 }catch(error){
  if(generation!==folderUi.generation||id!==folderUi.id)return;
  folderUi.unresolved=true;folderMessage('Retained folder receipt unavailable. '+transferError(error)+'. Nothing was repeated.');folderControls();
 }
}
async function refreshFolderOperation(){
 if(!state.token){folderControls();return;}
 if(!folderUi.id){
  try{
   const id=sessionStorage.getItem('asterion_folder_operation_receipt');
   if(transferIdentity(id))retainFolderOperation(id);
  }catch{}
 }
 if(folderUi.id)await pollFolderOperation(folderUi.id);
 folderControls();
}
async function startFolderOperation(){
 if(!state.token||folderUi.busy||folderUi.unresolved||folderUi.row?.worker_active)return;
 const action=folderAction(),source_path=$('#transfer-folder-operation-source').value.trim(),
  destination_folder=$('#transfer-folder-operation-destination').value.trim();
 if(!source_path||!destination_folder||source_path.length>2048||destination_folder.length>2048)return;
 if(!confirm(action==='prepare'?'Prepare every file and subfolder in the selected authorized source?':
  'Validate the entire bundle and restore a new root? Existing folders will not be overwritten.'))return;
 const id=Array.from(crypto.getRandomValues(new Uint8Array(16)),b=>b.toString(16).padStart(2,'0')).join('');
 try{retainFolderOperation(id);}catch{folderMessage('Cannot retain the receipt; nothing submitted.');return;}
 folderUi.busy=true;folderUi.row=null;pauseFolderPolling();folderControls();folderMessage('Submitting authorized folder operation…');
 try{
  const row=await request('/phone/folder-operations',{method:'POST',body:{request_id:id,action,source_path,destination_folder}});
  if(row?.id!==id||row.action!==action)throw Error('Unexpected folder operation identity');
  await pollFolderOperation(id);
 }catch(error){folderUi.unresolved=true;folderMessage('Submission unconfirmed. '+transferError(error)+'. Check the retained receipt; no automatic replay.');}
 finally{folderUi.busy=false;folderControls();}
}
async function cancelFolderOperation(){
 if(!folderUi.id||!folderUi.row?.worker_active||folderUi.busy)return;
 folderUi.busy=true;pauseFolderPolling();folderControls();
 try{await request('/phone/folder-operations/'+folderUi.id+'/cancel',{method:'POST'});}
 catch(error){folderMessage('Cancellation unconfirmed. Checking original receipt.');}
 finally{folderUi.busy=false;await pollFolderOperation(folderUi.id);folderControls();}
}
function clearFolderMonitor(){
 if(folderUi.busy||folderUi.row?.worker_active)return;
 if(folderUi.unresolved&&!confirm('Clear the local monitor only? This does not cancel or repeat the operation.'))return;
 pauseFolderPolling();folderUi.id='';folderUi.row=null;folderUi.unresolved=false;
 try{sessionStorage.removeItem('asterion_folder_operation_receipt');}catch{}
 $('#transfer-folder-operation-id').value='';$('#transfer-folder-operation-phase').textContent='Idle';
 folderMessage('Monitor cleared. Existing files and receipts are unchanged.');folderControls();
}
function usePreparedFolder(){
 if(!folderVerified(folderUi.row)||folderUi.row.action!=='prepare'||folderUi.busy)return;
 $('#transfer-source').value=folderUi.row.result.bundle_path;transferControls();
 folderMessage('Verified bundle selected in Windows to phone. Submit the ordinary file transfer, then restore the received bundle on Android.');
}
function bindTransferUi(){
 $('#transfer-files-choice').addEventListener('change',e=>selectTransferOffer(e.target.value));
 $('#transfer-source').addEventListener('input',transferControls);
 $('#transfer-destination').addEventListener('input',transferControls);
 $('#transfer-batch-source').addEventListener('input',transferControls);
 $('#transfer-batch-folder').addEventListener('input',transferControls);
 bind('#transfer-batch-browse',()=>openTransferPicker('batch-source'));
 bind('#transfer-batch-folder-browse',()=>openTransferPicker('batch-destination'));
 bind('#transfer-batch-send',()=>submitBatch('pc_to_phone'));
 bind('#transfer-batch-receive',()=>submitBatch('phone_to_pc'));
 for(const field of ['#transfer-folder-operation-source','#transfer-folder-operation-destination'])
  $(field).addEventListener('input',folderControls);
 $('#transfer-folder-operation-action').addEventListener('change',folderControls);
 bind('#transfer-folder-operation-source-browse',()=>openTransferPicker(folderAction()==='prepare'?'folder-op-source':'folder-op-bundle'));
 bind('#transfer-folder-operation-destination-browse',()=>openTransferPicker('folder-op-destination'));
 bind('#transfer-folder-operation-start',startFolderOperation);
 bind('#transfer-folder-operation-cancel',cancelFolderOperation);
 bind('#transfer-folder-operation-use',usePreparedFolder);
 bind('#transfer-folder-operation-clear',clearFolderMonitor);
 bind('#transfer-folder-operation-check',async()=>{
  if(folderUi.busy)return;
  const id=$('#transfer-folder-operation-id').value.trim();
  if(!transferIdentity(id)){folderMessage('Enter the retained 32-character folder receipt ID.');return;}
  if(folderUi.row?.worker_active&&id!==folderUi.id){folderMessage('Finish or cancel the active folder operation before switching receipts.');return;}
  try{retainFolderOperation(id);}catch{folderMessage('Cannot retain receipt.');return;}
  folderUi.row=null;await pollFolderOperation(id);
 });
 folderControls();
 bind('#transfer-refresh',refreshTransfers);
 bind('#transfer-send',()=>submitTransfer('pc_to_phone'));
 bind('#transfer-receive',()=>submitTransfer('phone_to_pc'));
 bind('#transfer-check',async()=>{
   const id=$('#transfer-receipt').value.trim();
   if(!transferIdentity(id)){transferMessage('Enter the 32-character retained transfer ID.');return;}
   transferRemember(id);transferUi.row=null;transferControls();await pollTransfer(id);
 });
 bind('#transfer-clear',clearTransferMonitor);
 bind('#transfer-resume',()=>submitTransfer(transferUi.row?.direction==='phone_to_pc'?'phone_to_pc':'pc_to_phone',true));
 bind('#transfer-cancel',cancelMonitoredTransfer);
 bind('#transfer-choose-source',()=>openTransferPicker('source'));
 bind('#transfer-choose-destination',()=>openTransferPicker('destination'));
 bind('#transfer-picker-close',()=>$('#transfer-picker').close());
 bind('#transfer-folder-open',()=>browseTransferFolder($('#transfer-folder').value.trim()));
 bind('#transfer-folder-up',()=>browseTransferFolder(transferParent(transferUi.folder)));
 bind('#transfer-folder-select',selectTransferFolder);
 $('#transfer-folder').addEventListener('keydown',event=>{if(event.key==='Enter'){event.preventDefault();browseTransferFolder(event.target.value.trim());}});
 transferControls();
}
// END paired transfer workspace

document.addEventListener('visibilitychange',()=>{
 if(screenVisible())startLive();else resetLiveScreen();
});
function desktopKey(key){
 if(!screenVisible()||state.page!=='desktop')throw Error('Remote screen is not active. No input was sent.');
 return controlInput('desktop',{action:'press',keys:[key]},Number($('#desktop-image').dataset.frameId));
}
function bind(id,fn){$(id).addEventListener('click',async()=>{try{await fn()}catch(e){toast(e.message)}})}
document.querySelectorAll('.tabs button').forEach(b=>b.addEventListener('click',()=>showPage(b.dataset.page)));
bind('#connect',connect);bind('#reconnect',connect);$('#token').addEventListener('keydown',e=>{if(e.key==='Enter')connect()});
bind('#desktop-shot',async()=>{if(await discoverMonitors())startLive();});$('#desktop-monitor').addEventListener('change',startLive);bind('#android-shot',screen);bind('#refresh-devices',discover);
$('#device-select').addEventListener('change',e=>{state.device=e.target.value;startLive();if(!live)screen()});
$('#desktop-fps').addEventListener('change',startLive);
bind('#desktop-backspace',()=>desktopKey('backspace'));
bind('#desktop-enter',()=>desktopKey('enter'));
bind('#desktop-escape',()=>desktopKey('esc'));
bind('#desktop-right',()=>{state.desktopRight=!state.desktopRight;$('#desktop-right').textContent='Right-click mode: '+(state.desktopRight?'ON':'OFF')});
bind('#desktop-type',()=>submitRemoteText('desktop'));
bind('#desktop-zoom-reset',resetDesktopZoom);
$('#desktop-text').addEventListener('input',()=>{desktopDraftRevision++;updateDesktopDraft();});
window.addEventListener('resize',resetDesktopZoom);
updateDesktopDraft();
document.querySelectorAll('[data-android-key]').forEach(b=>b.addEventListener('click',()=>androidAction({action:'key',key:b.dataset.androidKey}).catch(e=>toast(e.message))));
bind('#android-type',()=>submitRemoteText('phone'));
$('#android-text').addEventListener('input',()=>{phoneDraftRevision++;});
bind('#android-pair',async()=>{const address=prompt('Wireless debugging pairing address (IP:pairing-port):');if(!address)return;const code=prompt('Six-digit pairing code shown on your phone:');if(!code)return;const result=await request('/android/pair',{method:'POST',body:{address,code}});toast(result.output);await discover();});
bind('#android-connect',async()=>{const address=prompt('Wireless debugging connection address (IP:connection-port):');if(!address)return;const result=await request('/android/connect',{method:'POST',body:{address}});toast(result.output);await discover();});
bind('#android-info',async()=>{
 if(!state.device){phoneStatus('Phone not connected. Use Force activate connection in Control.');return;}
 const detail=$('#android-detail');
 if(!detail.hidden){detail.hidden=true;return;}
 const info=await request(state.device==='native'?'/phone/health':'/android/'+encodeURIComponent(state.device)+'/info');
 detail.textContent=formatPhoneInfo(info);
 detail.hidden=false;
});
bind('#android-ui',async()=>{const v=await request(state.device==='native'?'/phone/ui':'/android/'+encodeURIComponent(state.device)+'/ui');$('#android-detail').textContent=(typeof v==='string'?v:JSON.stringify(v,null,2)).slice(0,30000)});
bind('#terminal-run',runCommand);bind('#terminal-refresh',readJob);bind('#terminal-stop',async()=>{if(state.job)await request('/commands/'+state.job+'/stop',{method:'POST'})});
bind('#terminal-list',async()=>{$('#terminal-output').textContent=JSON.stringify(await request('/commands'),null,2)});
bind('#android-run-command',async()=>{if(!state.device)throw Error('Select a phone');const d=await request('/android/'+encodeURIComponent(state.device)+'/shell',{method:'POST',body:{command:$('#android-command').value}});$('#android-shell-output').textContent=d.output});
bind('#open-dir',files);bind('#file-refresh',files);bind('#file-up',()=>{const p=$('#path').value.split(/[\\/]/).filter(Boolean);p.pop();$('#path').value=p.join('/')||'.';return files()});
bind('#file-mkdir',async()=>{const name=prompt('Folder path relative to root:',$('#path').value==='.'?'':$('#path').value+'/');if(name){await request('/files/mkdir',{method:'POST',body:{path:name}});await files()}});
bind('#file-new',async()=>{const name=prompt('New file path:',$('#path').value==='.'?'':$('#path').value+'/');if(name){await request('/files/write',{method:'PUT',body:{path:name,content:'',overwrite:false}});await files()}});
bind('#file-save',async()=>{if(!state.selectedFile)throw Error('Select a file');await request('/files/write',{method:'PUT',body:{path:state.selectedFile,content:$('#file-content').value,overwrite:true}});toast('Saved '+state.selectedFile)});
bind('#file-delete',async()=>{if(!state.selectedFile)return;if(!confirm('Delete '+state.selectedFile+'?'))return;await request('/files'+qp({path:state.selectedFile}),{method:'DELETE'});state.selectedFile='';$('#file-content').value='';await files()});
bind('#file-rename',async()=>{if(!state.selectedFile)return;const dest=prompt('New path:',state.selectedFile);if(dest&&dest!==state.selectedFile){await request('/files/move',{method:'POST',body:{source:state.selectedFile,destination:dest}});state.selectedFile=dest;await files()}});
bind('#file-search',async()=>{const q=prompt('Find filename containing:');if(q){const r=await request('/files/search'+qp({path:$('#path').value,q}));const list=$('#file-list');list.replaceChildren();for(const item of r.items){const b=document.createElement('button');b.className='fileitem';b.textContent=item.path;b.addEventListener('click',()=>{state.selectedFile=item.path;$('#file-title').textContent=item.path;request('/files/read'+qp({path:item.path})).then(v=>$('#file-content').value=v.content).catch(e=>toast(e.message))});list.append(b)}}});
bind('#file-download',async()=>{if(!state.selectedFile)return;const blob=await request('/files/download'+qp({path:state.selectedFile}),{blob:true});const url=URL.createObjectURL(blob);const a=document.createElement('a');a.href=url;a.download=state.selectedFile.split('/').pop();a.click();setTimeout(()=>URL.revokeObjectURL(url),2000)});
$('#file-upload').addEventListener('change',async e=>{const file=e.target.files[0];if(!file)return;let path=($('#path').value==='.'?'':$('#path').value.replace(/\/$/,'')+'/')+file.name;try{await request('/files/upload'+qp({path}),{method:'PUT',body:file,headers:{'Content-Type':'application/octet-stream'}});toast('Uploaded '+file.name);await files()}catch(err){toast(err.message)}e.target.value=''});
bind('#process-refresh',processes);bind('#system-refresh',system);
bind('#diagnostic-refresh',loadDiagnostics);$('#diagnostic-app').addEventListener('keydown',e=>{if(e.key==='Enter')loadDiagnostics()});
bindTransferUi();
bindPointer($('#desktop-image'),'desktop');bindPointer($('#android-image'),'android');
startScreenRefresh();
