'use strict';
// The same authenticated dashboard and origin; no provider bearer, local
// runtime paths or private pixels are placed in GitHub or browser storage.
const nexusUi={generation:0,busy:false,roots:[],cursor:null,root:null,folder:'',retryUntil:0,
 record:null,url:null,mode:'',expiry:null,retryTimer:null};
function nexusMessage(text){$('#nexus-state').textContent=text;}
function nexusCurrent(generation,token){return state.page==='nexus'&&generation===nexusUi.generation&&token===state.token;}
async function nexusRequest(path,body,token){
 const response=await fetch(api+'/nexus-inspection/'+path,{method:'POST',
  headers:{Authorization:'Bearer '+token,'Content-Type':'application/json'},
  body:JSON.stringify(body),cache:'no-store',credentials:'same-origin'});
 if(!response.ok){
  let reason='HTTP '+response.status;
  try{const row=await response.json();if(typeof row.detail==='string')reason=row.detail;}catch{}
  const error=new Error(reason);error.status=response.status;
  const delay=Number(response.headers.get('Retry-After'));
  if(Number.isFinite(delay)&&delay>0)error.retryAfter=delay;
  throw error;
 }
 return response;
}
function nexusClearRaster(){
 const img=$('#nexus-image');
 img.hidden=true;img.removeAttribute('src');delete img.dataset.mode;
 if(nexusUi.url)URL.revokeObjectURL(nexusUi.url);
 nexusUi.url=null;nexusUi.mode='';
 $('#nexus-empty').hidden=false;
 $('#nexus-pixel-info').textContent='Overview is scaled; native regions preserve decoded original pixel dimensions.';
}
function nexusClearRecord(){
 clearTimeout(nexusUi.expiry);nexusUi.expiry=null;
 nexusClearRaster();nexusUi.record=null;
 $('#nexus-title').textContent='Choose an image';
 $('#nexus-evidence').textContent='No original selected.';
 $('#nexus-knowledge').textContent='Knowledge access is independent of original retrieval.';
 $('#nexus-metadata').textContent='';
}
async function nexusRelease(id,token){
 if(!id||!token)return;
 try{await nexusRequest('close',{inspection_id:id},token);}catch{/* server expires its in-memory original */}
}
function nexusLeave(){
 const old=nexusUi.record,token=state.token;
 nexusUi.generation++;nexusUi.busy=false;
 clearTimeout(nexusUi.retryTimer);nexusUi.retryTimer=null;nexusUi.retryUntil=0;
 nexusClearRecord();nexusUi.roots=[];nexusUi.cursor=null;nexusUi.root=null;nexusUi.folder='';
 $('#nexus-root').replaceChildren();$('#nexus-folder').value='';$('#nexus-items').replaceChildren();
 nexusMessage('Check the existing grant to choose a folder.');
 nexusControls();
 if(old)nexusRelease(old.inspection_id,token);
}
function nexusControls(){
 const busy=nexusUi.busy,ready=!!state.token&&!busy;
 const waiting=Date.now()<nexusUi.retryUntil;
 $('#nexus-refresh').disabled=!ready||waiting;
 $('#nexus-root').disabled=!ready||!nexusUi.roots.length||waiting;
 $('#nexus-list').disabled=!ready||!nexusUi.root||waiting;
 $('#nexus-up').disabled=!ready||!nexusUi.root||waiting||nexusUi.folder===nexusUi.root.path;
 $('#nexus-next').disabled=!ready||!nexusUi.cursor||waiting;
 $('#nexus-close').disabled=!ready||!nexusUi.record;
 $('#nexus-overview').disabled=!ready||!nexusUi.record;
 $('#nexus-detail').disabled=!ready||!nexusUi.record;
 for(const id of ['left','top','width','height','frame'])$('#nexus-'+id).disabled=!ready||!nexusUi.record;
 if(nexusUi.record&&!nexusUi.record.animated)$('#nexus-frame').disabled=true;
}
function nexusDelay(seconds){
 if(!Number.isFinite(seconds)||seconds<=0)return;
 nexusUi.retryUntil=Math.max(nexusUi.retryUntil,Date.now()+seconds*1000);
 clearTimeout(nexusUi.retryTimer);
 nexusUi.retryTimer=setTimeout(()=>{nexusUi.retryUntil=0;nexusControls();},Math.min(86400000,Math.max(1,nexusUi.retryUntil-Date.now())));
}
async function nexusOperation(action){
 if(!state.token||nexusUi.busy||state.page!=='nexus')return;
 const generation=nexusUi.generation,token=state.token;
 nexusUi.busy=true;nexusControls();
 try{await action(generation,token);}
 catch(error){
  if(!nexusCurrent(generation,token))return;
  nexusClearRaster();
  if([401,403,404].includes(error.status))nexusClearRecord();
  if(error.retryAfter)nexusDelay(error.retryAfter);
  nexusMessage('Nexus: '+String(error.message||'Operation unavailable').slice(0,200)+
   (error.retryAfter?' · Retry after '+error.retryAfter+' seconds.':''));
 }finally{
  if(nexusCurrent(generation,token)){nexusUi.busy=false;nexusControls();}
 }
}
function nexusRootSelection(){
 const index=Number($('#nexus-root').value);
 const root=nexusUi.roots[index];
 if(!root)return;
 nexusUi.root=root;nexusUi.folder=root.path;nexusUi.cursor=null;
 $('#nexus-folder').value=root.path;$('#nexus-items').replaceChildren();nexusControls();
}
async function nexusRefresh(){
 return nexusOperation(async(generation,token)=>{
  const old=nexusUi.record;nexusClearRecord();
  if(old)await nexusRelease(old.inspection_id,token);
  const response=await nexusRequest('scopes',{},token),row=await response.json();
  if(!nexusCurrent(generation,token))return;
  if(!Array.isArray(row.roots)||row.read_only!==true)throw Error('Invalid read-scope response');
  nexusUi.roots=row.roots.filter(v=>typeof v.account==='string'&&typeof v.path==='string'&&
   Array.isArray(v.permissions)&&v.permissions.includes('read'));
  const root=$('#nexus-root');root.replaceChildren();
  nexusUi.root=null;nexusUi.folder='';nexusUi.cursor=null;$('#nexus-items').replaceChildren();$('#nexus-folder').value='';
  for(const [index,binding] of nexusUi.roots.entries()){
   const option=document.createElement('option');option.value=String(index);
   option.textContent=binding.path+(binding.permissions.includes('knowledge')?' · read + knowledge':' · original read');root.append(option);
  }
  if(nexusUi.roots.length){root.value='0';nexusRootSelection();}
  nexusMessage(nexusUi.roots.length+' authorized read scope(s) · Knowledge revision: '+
   (typeof row.knowledge_revision==='string'?row.knowledge_revision:'not exposed by current grant/publication'));
 });
}
async function nexusList(next=false,folder=null){
 return nexusOperation(async(generation,token)=>{
  if(!nexusUi.root)return;
  const path=next?nexusUi.folder:(folder??$('#nexus-folder').value.trim());
  if(!path||path.length>2048)return;
  const cursor=next?nexusUi.cursor:null;
  if(next&&!cursor)return;
  nexusMessage('Reading the authorized live folder…');
  const response=await nexusRequest('list',{account:nexusUi.root.account,root:path,recursive:false,
   limit:30,...(cursor?{cursor}:{})},token),page=await response.json();
  if(!nexusCurrent(generation,token))return;
  if(!Array.isArray(page.items)||!(page.next_cursor===null||typeof page.next_cursor==='string'))
   throw Error('Invalid live listing');
  nexusUi.folder=path;nexusUi.cursor=page.next_cursor;$('#nexus-folder').value=path;
  const list=$('#nexus-items');
  if(!next)list.replaceChildren();
  for(const item of page.items){
   if(typeof item.path!=='string'||item.account!==nexusUi.root.account||typeof item.folder!=='boolean')continue;
   const name=item.path.split('/').filter(Boolean).pop()||item.path;
   const button=document.createElement('button');button.type='button';button.className='nexus-item';
   const label=document.createElement('span');label.textContent=name;
   const meta=document.createElement('small');meta.textContent=item.folder?'Folder':
    Number.isSafeInteger(item.size_bytes)?transferSize(item.size_bytes)+' · '+item.mime:'Original image';
   button.append(label,meta);list.append(button);
   button.addEventListener('click',()=>item.folder?nexusList(false,item.path):nexusOpen(item,name));
  }
  if(!list.children.length)list.textContent=page.next_cursor?'No supported images in this page; more entries are available.':'No supported images or subfolders returned.';
  if(page.state==='rate_limited'){
   nexusDelay(page.retry_after_seconds||30);
   nexusMessage('Provider rate limited. Returned entries retained; continue with the same cursor after '+(page.retry_after_seconds||30)+' seconds.');
  }else nexusMessage('Live page received · '+page.items.length+' supported entries'+(page.next_cursor?' · More available':' · End of listing'));
 });
}
function nexusKnowledge(record){
 const panel=$('#nexus-knowledge');panel.replaceChildren();
 const k=record.knowledge||{},status=document.createElement('p');
 status.textContent='Knowledge: '+String(k.knowledge_status||'unavailable').replaceAll('_',' ');panel.append(status);
 if(typeof k.knowledge_revision==='string'){
  const revision=document.createElement('small');revision.textContent='Revision '+k.knowledge_revision;panel.append(revision);
 }
 const ratings=k.ratings;
 if(ratings&&typeof ratings==='object'){
  const p=document.createElement('p'),owner=ratings.owner;
  p.textContent='Owner rating: '+(owner&&Number.isInteger(owner.score)&&owner.score>=0&&owner.score<=100?
   owner.score+'/100 · '+String(owner.source||'source unavailable'):String(ratings.status||'unknown').replaceAll('_',' '));
  panel.append(p);
 }
 if(Array.isArray(k.canonical_tags)){
  const heading=document.createElement('strong');heading.textContent='Canonical tags · '+k.canonical_tags.length;panel.append(heading);
  const tags=document.createElement('div');tags.className='nexus-tags';
  for(const row of k.canonical_tags.slice(0,160)){
   const tag=document.createElement('span');tag.textContent=String(row.tag_name||row.tag_id);tag.title=String(row.source||'Source unavailable');tags.append(tag);
  }
  panel.append(tags);
  if(k.canonical_tags.length>160){const rest=document.createElement('small');rest.textContent='All returned tags and provenance are available in exact evidence.';panel.append(rest);}
 }
 $('#nexus-metadata').textContent=JSON.stringify(record,null,2);
}
async function nexusOpen(item,name){
 return nexusOperation(async(generation,token)=>{
  if(nexusUi.retryUntil>Date.now())throw Error('Wait for the provider retry deadline.');
  if(!/^[a-f0-9]{64}$/.test(item.revision||'')||typeof item.asset_id!=='string')throw Error('Selected original has no valid pinned identity');
  nexusClearRecord();nexusMessage('Retrieving and verifying the selected original…');
  const response=await nexusRequest('open',{account:item.account,path:item.path,asset_id:item.asset_id,revision:item.revision},token);
  const record=await response.json();
  if(!nexusCurrent(generation,token)){await nexusRelease(record.inspection_id,token);return;}
  if(!/^[a-f0-9]{32}$/.test(record.inspection_id||'')||record.asset_id!==item.asset_id||record.revision!==item.revision||
    !Number.isSafeInteger(record.width)||!Number.isSafeInteger(record.height)||record.width<1||record.height<1||
    !Number.isSafeInteger(record.bytes)||record.bytes!==item.size_bytes||
    !/^[a-f0-9]{64}$/.test(record.sha256||'')||record.phone_relay_used!==false||
    typeof record.provider_checksum_verified!=='boolean'||typeof record.registry_checksum_verified!=='boolean'){
   await nexusRelease(record.inspection_id,token);throw Error('Original verification receipt inconsistent');
  }
  nexusUi.record=record;
  $('#nexus-title').textContent=name;
  $('#nexus-evidence').textContent=record.width+' × '+record.height+' original · '+transferSize(record.bytes)+
   ' · Provider checksum '+(record.provider_checksum_verified?'verified':'not available')+
   ' · Registry checksum '+(record.registry_checksum_verified?'verified':'not available')+
   (Number.isSafeInteger(record.resumed_from_bytes)&&record.resumed_from_bytes>0?
     ' · Resumed verified source prefix: '+transferSize(record.resumed_from_bytes):'');
  $('#nexus-left').value='0';$('#nexus-top').value='0';
  $('#nexus-width').value=String(Math.min(512,record.width));$('#nexus-height').value=String(Math.min(512,record.height));
  $('#nexus-frame').value='0';
  nexusKnowledge(record);
  const ttl=Math.min(180,Number(record.expires_in_seconds)||180);
  nexusUi.expiry=setTimeout(()=>{
   if(nexusUi.record?.inspection_id!==record.inspection_id)return;
   nexusUi.generation++;nexusUi.busy=false;nexusClearRecord();
   nexusMessage('Private original expired; choose it again to retrieve its current pinned revision.');nexusControls();
   nexusRelease(record.inspection_id,token);
  },ttl*1000);
  await nexusRender(generation,token,'overview');
 });
}
async function nexusRender(generation,token,mode){
 const record=nexusUi.record;if(!record)return;
 const frame=Number($('#nexus-frame').value);
 if(!Number.isSafeInteger(frame)||frame<0||frame>63||(!record.animated&&frame!==0))throw Error('Invalid original frame index');
 const body={inspection_id:record.inspection_id,mode,frame};
 if(mode==='detail'){
  for(const k of ['left','top','width','height']){
   body[k]=Number($('#nexus-'+k).value);
   if(!Number.isSafeInteger(body[k])||body[k]<(k==='left'||k==='top'?0:1))throw Error('Invalid native region');
  }
  if(body.width*body.height>1048576||body.left+body.width>record.width||body.top+body.height>record.height)
   throw Error('Region must be within the original and at most 1,048,576 pixels');
 }
 nexusClearRaster();
 const response=await nexusRequest('pixels',body,token);
 if(!nexusCurrent(generation,token)||nexusUi.record?.inspection_id!==record.inspection_id)return;
 const width=Number(response.headers.get('X-Nexus-Pixel-Width')),height=Number(response.headers.get('X-Nexus-Pixel-Height'));
 if(response.headers.get('X-Nexus-Inspection')!==record.inspection_id||
   response.headers.get('X-Nexus-Pixel-Mode')!==mode||
   response.headers.get('X-Nexus-Frame')!==String(frame)||
   !Number.isSafeInteger(width)||!Number.isSafeInteger(height)||width<1||height<1||
   (mode==='detail'&&(width!==body.width||height!==body.height))||
   (mode==='overview'&&(width>1200||height>1200))||
   (response.headers.get('Content-Type')||'').split(';')[0]!=='image/png')throw Error('Pixel response identity or dimensions differ from request');
 const blob=await response.blob();
 if(!nexusCurrent(generation,token)||nexusUi.record?.inspection_id!==record.inspection_id)return;
 const url=URL.createObjectURL(blob),img=$('#nexus-image');nexusUi.url=url;img.src=url;
 try{await img.decode();}
 catch(error){if(nexusUi.url===url)nexusClearRaster();throw Error('Original pixels could not be decoded by the viewer');}
 if(!nexusCurrent(generation,token)||nexusUi.url!==url||nexusUi.record?.inspection_id!==record.inspection_id)return;
 if(img.naturalWidth!==width||img.naturalHeight!==height){nexusClearRaster();throw Error('Decoded image dimensions do not match receipt');}
 img.dataset.mode=mode;img.hidden=false;$('#nexus-empty').hidden=true;nexusUi.mode=mode;
 $('#nexus-pixel-info').textContent=(mode==='detail'?'Exact decoded region · '+body.left+', '+body.top:'Scaled overview')+
  ' · '+width+' × '+height+' pixels · frame '+frame;
 nexusMessage('Actual original-derived pixels decoded in the private viewer.');
}
$('#nexus-refresh').addEventListener('click',nexusRefresh);
$('#nexus-root').addEventListener('change',nexusRootSelection);
$('#nexus-list').addEventListener('click',()=>nexusList());
$('#nexus-next').addEventListener('click',()=>nexusList(true));
$('#nexus-up').addEventListener('click',()=>{
 if(!nexusUi.root||nexusUi.folder===nexusUi.root.path)return;
 const parent=nexusUi.folder.replace(/\/$/,'').split('/').slice(0,-1).join('/')||'/';
 nexusList(false,parent);
});
$('#nexus-overview').addEventListener('click',()=>nexusOperation((g,t)=>nexusRender(g,t,'overview')));
$('#nexus-detail').addEventListener('click',()=>nexusOperation((g,t)=>nexusRender(g,t,'detail')));
$('#nexus-close').addEventListener('click',()=>{
 if(nexusUi.busy||!nexusUi.record)return;
 const id=nexusUi.record.inspection_id;const token=state.token;
 nexusUi.generation++;nexusClearRecord();nexusControls();nexusRelease(id,token);
});
$('#nexus-image').addEventListener('click',event=>{
 if(nexusUi.busy||!nexusUi.record||nexusUi.mode!=='overview')return;
 const box=event.currentTarget.getBoundingClientRect(),r=nexusUi.record;
 const w=Math.min(512,r.width),h=Math.min(512,r.height);
 $('#nexus-width').value=String(w);$('#nexus-height').value=String(h);
 $('#nexus-left').value=String(Math.max(0,Math.min(r.width-w,Math.floor((event.clientX-box.left)*r.width/box.width-w/2))));
 $('#nexus-top').value=String(Math.max(0,Math.min(r.height-h,Math.floor((event.clientY-box.top)*r.height/box.height-h/2))));
 nexusOperation((g,t)=>nexusRender(g,t,'detail'));
});
document.addEventListener('visibilitychange',()=>{if(document.hidden&&state.page==='nexus')nexusLeave();});
nexusControls();
