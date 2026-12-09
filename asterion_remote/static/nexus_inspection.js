'use strict';
// The same authenticated dashboard and origin; no provider bearer, local
// runtime paths or private pixels are placed in GitHub or browser storage.
// Small originals retain independent browser digest verification. Large
// originals use a private, grant-bound HTTP range stream, not a full-size Blob.
const NEXUS_BROWSER_BLOB_BUDGET=268435456;
const nexusUi={generation:0,busy:false,roots:[],cursor:null,root:null,folder:'',retryUntil:0,
 record:null,stageItem:null,url:null,mode:'',expiry:null,retryTimer:null};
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
 if(nexusUi.url?.startsWith('blob:'))URL.revokeObjectURL(nexusUi.url);
 nexusUi.url=null;nexusUi.mode='';
 for(const id of ['video','audio']){
  const media=$('#nexus-'+id);media.onloadedmetadata=null;media.onerror=null;
  media.hidden=true;media.pause();media.removeAttribute('src');media.load();
 }
 $('#nexus-empty').hidden=false;
 $('#nexus-empty').textContent='Select an authorized original to inspect available content.';
 $('#nexus-pixel-info').textContent='Overview is scaled; native regions preserve decoded original pixel dimensions.';
}
function nexusClearRecord(){
 clearTimeout(nexusUi.expiry);nexusUi.expiry=null;
 nexusClearRaster();nexusUi.record=null;nexusUi.stageItem=null;
 $('#nexus-title').textContent='Choose an original';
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
 const raster=nexusUi.record?.preview_kind==='raster';
 const browserMaterializable=Number.isSafeInteger(nexusUi.record?.bytes)&&nexusUi.record.bytes>0&&
  (nexusUi.record.bytes<=NEXUS_BROWSER_BLOB_BUDGET||nexusUi.record.delivery_mode==='bounded_ranges');
 const playable=browserMaterializable&&['audio','video'].includes(nexusUi.record?.preview_kind);
 $('#nexus-overview').disabled=!ready||!raster;
 $('#nexus-detail').disabled=!ready||!raster;
 $('#nexus-pixel-actions').hidden=!raster;$('#nexus-region').hidden=!raster;
 $('#nexus-play').hidden=!playable;$('#nexus-play').disabled=!ready||!playable;
 $('#nexus-save').disabled=!ready||!browserMaterializable||nexusUi.record?.original_ready!==true;
 $('#nexus-stage').hidden=!nexusUi.stageItem;$('#nexus-stage').disabled=!ready||waiting||!nexusUi.stageItem;
 for(const id of ['left','top','width','height','frame'])$('#nexus-'+id).disabled=!ready||!raster;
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
 const old=nexusUi.record;
 if(old){nexusClearRecord();nexusRelease(old.inspection_id,state.token);}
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
  if(!next&&path!==nexusUi.folder&&nexusUi.record){
   const old=nexusUi.record;nexusClearRecord();
   await nexusRelease(old.inspection_id,token);
   if(!nexusCurrent(generation,token))return;
  }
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
    Number.isSafeInteger(item.size_bytes)?transferSize(item.size_bytes)+' · '+(item.mime||'Unknown type')+
     (item.preview_kind==='metadata'?' · Metadata only':''):'Original';
   button.append(label,meta);list.append(button);
   button.addEventListener('click',()=>item.folder?nexusList(false,item.path):nexusOpen(item,name));
  }
  if(!list.children.length)list.textContent=page.next_cursor?'No entries in this page; more entries are available.':'No originals or subfolders returned.';
  if(page.state==='rate_limited'){
   nexusDelay(page.retry_after_seconds||30);
   nexusMessage('Provider rate limited. Returned entries retained; continue with the same cursor after '+(page.retry_after_seconds||30)+' seconds.');
  }else nexusMessage('Live page received · '+page.items.length+' authorized entries'+(page.next_cursor?' · More available':' · End of listing'));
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
async function nexusOpen(item,name,large=false){
 return nexusOperation(async(generation,token)=>{
  if(nexusUi.retryUntil>Date.now())throw Error('Wait for the provider retry deadline.');
  if(!/^[a-f0-9]{64}$/.test(item.revision||'')||typeof item.asset_id!=='string')throw Error('Selected original has no valid pinned identity');
  nexusClearRecord();
  if(large)nexusUi.stageItem={item,name};
  nexusMessage(large?'Preparing a private temporary original and verifying all source ranges…':'Retrieving and verifying the selected original…');
  const body={account:item.account,path:item.path,asset_id:item.asset_id,revision:item.revision};
  let record,acquired=-1,pendingId=null;
  while(true){
   const response=await nexusRequest(large?'open-large':'open',body,token);
   record=await response.json();
   if(!nexusCurrent(generation,token)){await nexusRelease(record.inspection_id,token);return;}
   if(response.status!==202)break;
   if(!large||record.delivery_mode!=='acquiring'||record.original_ready!==false||
      record.asset_id!==item.asset_id||record.revision!==item.revision||record.bytes!==item.size_bytes||
      !/^[a-f0-9]{32}$/.test(record.inspection_id||'')||(pendingId!==null&&record.inspection_id!==pendingId)||
      !Number.isSafeInteger(record.acquired_bytes)||record.acquired_bytes<=acquired||record.acquired_bytes>=record.bytes||
      record.sha256!==null||record.phone_relay_used!==false||
      record.provider_checksum_verified!==false||record.registry_checksum_verified!==false){
    await nexusRelease(record.inspection_id,token);throw Error('Invalid private acquisition progress receipt');
   }
   acquired=record.acquired_bytes;pendingId=record.inspection_id;
   nexusMessage('Acquired privately: '+transferSize(acquired)+' of '+transferSize(record.bytes)+' · Whole original not yet verified.');
  }
  const raster=record.preview_kind==='raster',metadata=record.preview_kind==='metadata';
  const staged=record.delivery_mode==='bounded_ranges';
  if(!/^[a-f0-9]{32}$/.test(record.inspection_id||'')||record.asset_id!==item.asset_id||record.revision!==item.revision||
    !['raster','audio','video','attachment','metadata'].includes(record.preview_kind)||
    typeof record.mime!=='string'||record.original_ready!==!metadata||
    (raster&&(!Number.isSafeInteger(record.width)||!Number.isSafeInteger(record.height)||record.width<1||record.height<1))||
    !Number.isSafeInteger(record.bytes)||record.bytes<0||record.bytes!==item.size_bytes||
    (!metadata&&(record.bytes<1||(!staged&&record.bytes>33554432)))||
    (staged&&(!large||record.bytes<=33554432))||
    (metadata&&record.delivery_mode&&record.delivery_mode!=='metadata')||
    (!metadata&&!staged&&record.delivery_mode&&record.delivery_mode!=='inline')||
    (metadata?record.sha256!==null:!/^[a-f0-9]{64}$/.test(record.sha256||''))||record.phone_relay_used!==false||
    typeof record.provider_checksum_verified!=='boolean'||typeof record.registry_checksum_verified!=='boolean'||
    (metadata&&(record.provider_checksum_verified||record.registry_checksum_verified))){
   await nexusRelease(record.inspection_id,token);throw Error('Original verification receipt inconsistent');
  }
  nexusUi.record=record;
  nexusUi.stageItem=metadata&&record.staged_original_available===true&&record.bytes>33554432?{item,name}:null;
  $('#nexus-title').textContent=name;
  $('#nexus-evidence').textContent=(raster?record.width+' × '+record.height+' original':record.mime)+' · '+transferSize(record.bytes)+
   ' · Provider checksum '+(record.provider_checksum_verified?'verified':'not available')+
   ' · Registry checksum '+(record.registry_checksum_verified?'verified':'not available')+
   (Number.isSafeInteger(record.resumed_from_bytes)&&record.resumed_from_bytes>0?
     ' · Resumed verified source prefix: '+transferSize(record.resumed_from_bytes):'');
  $('#nexus-left').value='0';$('#nexus-top').value='0';
  $('#nexus-width').value=String(raster?Math.min(512,record.width):512);$('#nexus-height').value=String(raster?Math.min(512,record.height):512);
  $('#nexus-frame').value='0';
  nexusKnowledge(record);
  const ttl=Math.min(staged?600:180,Number(record.expires_in_seconds)||180);
  nexusUi.expiry=setTimeout(()=>{
   if(nexusUi.record?.inspection_id!==record.inspection_id)return;
   nexusUi.generation++;nexusUi.busy=false;nexusClearRecord();
   nexusMessage('Private original expired; choose it again to retrieve its current pinned revision.');nexusControls();
   nexusRelease(record.inspection_id,token);
  },ttl*1000);
  if(raster)await nexusRender(generation,token,'overview');
  else{
   $('#nexus-empty').textContent=metadata?(nexusUi.stageItem?'Choose Prepare large original to explicitly stage and verify this file in a private temporary handle.':'Metadata and authorized knowledge only; original exceeds the local inspection budget.'):
     (record.bytes>NEXUS_BROWSER_BLOB_BUDGET?'Verified large original ready for private streaming or download without loading the entire file into browser memory.':
       ['audio','video'].includes(record.preview_kind)?'Original retrieved. Choose Load media player for private local playback.':'Original retrieved. This type has no embedded decoder; use Save verified original.');
   $('#nexus-pixel-info').textContent=metadata?'No original bytes or independent checksum verified.':
     'Original bytes hashed locally. No claim of media decoding until a browser decoder succeeds.';
   nexusMessage(metadata?'Metadata read from the pinned asset. Original not retrieved.':'Pinned original retrieved privately; no file published.');
  }
 });
}
async function nexusRender(generation,token,mode){
 const record=nexusUi.record;if(!record||record.preview_kind!=='raster')return;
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
async function nexusStream(record,generation,token,save,media){
 const mode=save?'download':'media';
 const live=()=>nexusCurrent(generation,token)&&nexusUi.record?.inspection_id===record.inspection_id;
 const response=await nexusRequest('stream-open',{inspection_id:record.inspection_id,mode},token);
 const receipt=await response.json();
 if(!live())return;
 // Never accept a server-provided external URL or URL credential.
 if(receipt.inspection_id!==record.inspection_id||receipt.bytes!==record.bytes||
    receipt.sha256!==record.sha256||receipt.mode!==mode||
    !/^\/api\/v1\/nexus-inspection\/stream\/[a-f0-9]{32}$/.test(receipt.url||''))
   throw Error('Private stream identity differs from the verified original');
 // The host enforces its renewed idle lease on each range. Do not close an
 // active long-running stream at the original fixed client-side deadline.
 clearTimeout(nexusUi.expiry);nexusUi.expiry=null;
 const url=receipt.url;
 if(save){
  const link=document.createElement('a');link.href=url;
  link.download=($('#nexus-title').textContent||'original').replace(/[\\/\x00-\x1f]/g,'_').slice(0,180);
  link.referrerPolicy='no-referrer';document.body.append(link);link.click();link.remove();
  nexusMessage('Verified host original handed to the private download manager. Keep this workspace open until the download completes; destination checksum is not yet verified.');
  return;
 }
 nexusClearRaster();nexusUi.url=url;nexusUi.mode=record.preview_kind;
 media.onloadedmetadata=()=>{
  if(!live()||nexusUi.url!==url)return;
  $('#nexus-pixel-info').textContent='Browser decoder opened the verified host original'+
   (Number.isFinite(media.duration)?' · '+Math.round(media.duration)+' s':'')+
   (record.preview_kind==='video'&&media.videoWidth>0?' · '+media.videoWidth+' × '+media.videoHeight:'');
  nexusMessage('Private media stream ready. Seek and play locally; no public upload.');
 };
 media.onerror=()=>{
  if(!live()||nexusUi.url!==url)return;
  nexusClearRaster();
  nexusMessage('Private stream or media decoder unavailable. Reopen the original if its grant or idle lease expired.');
 };
 media.src=url;media.hidden=false;$('#nexus-empty').hidden=true;
 nexusMessage('Opening the private range stream…');
}

async function nexusOriginal(generation,token,save){
 const record=nexusUi.record;
 if(!record||record.original_ready!==true)return;
 const staged=record.delivery_mode==='bounded_ranges';
 if(!Number.isSafeInteger(record.bytes)||record.bytes<1||(!staged&&record.bytes>33554432))
  throw Error('Invalid original extent or delivery mode.');
 const live=()=>nexusCurrent(generation,token)&&nexusUi.record?.inspection_id===record.inspection_id;
 const kind=record.preview_kind;
 const media=!save&&['audio','video'].includes(kind)?$('#nexus-'+kind):null;
 if(!save&&(!media||!media.canPlayType(record.mime)))throw Error('Local browser does not support this media type; the original can still be saved.');
 if(staged&&record.bytes>NEXUS_BROWSER_BLOB_BUDGET){
  await nexusStream(record,generation,token,save,media);return;
 }
 if(!globalThis.crypto?.subtle)throw Error('Secure local browser required for original checksum validation.');
 let bytes;
 const hash=async data=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',data)),
  b=>b.toString(16).padStart(2,'0')).join('');
 const common=(response,length)=>response.headers.get('X-Nexus-Inspection')===record.inspection_id&&
    response.headers.get('X-Nexus-SHA256')===record.sha256&&
    response.headers.get('Content-Length')===String(length)&&
    (response.headers.get('Content-Type')||'').split(';')[0]==='application/octet-stream';
 if(staged){
  const destination=new Uint8Array(record.bytes);
  for(let offset=0;offset<record.bytes;){
   if(!live())return;
   const length=Math.min(8388608,record.bytes-offset);
   const response=await nexusRequest('original-range',{inspection_id:record.inspection_id,offset,length},token);
   if(!live())return;
   const digest=response.headers.get('X-Nexus-Range-SHA256');
   if(!common(response,length)||response.headers.get('X-Nexus-Range-Offset')!==String(offset)||!/^[a-f0-9]{64}$/.test(digest||''))
    throw Error('Staged range identity differs from inspection receipt.');
   const part=await response.arrayBuffer();
   if(!live())return;
   if(part.byteLength!==length||await hash(part)!==digest)throw Error('Staged range extent or checksum mismatch.');
   if(!live())return;
   destination.set(new Uint8Array(part),offset);offset+=length;
   nexusMessage('Verified private ranges: '+Math.round(100*offset/record.bytes)+'%');
  }
  bytes=destination.buffer;
 }else{
  const response=await nexusRequest('original',{inspection_id:record.inspection_id},token);
  if(!live())return;
  if(!common(response,record.bytes))throw Error('Original delivery identity differs from inspection receipt.');
  bytes=await response.arrayBuffer();
 }
 if(!live())return;
 if(bytes.byteLength!==record.bytes)throw Error('Original delivery extent differs from inspection receipt.');
 const digest=await hash(bytes);
 if(!live())return;
 if(digest!==record.sha256)throw Error('Original delivery checksum mismatch.');
 if(save){
  const url=URL.createObjectURL(new Blob([bytes],{type:'application/octet-stream'}));
  const link=document.createElement('a');link.href=url;
  link.download=($('#nexus-title').textContent||'original').replace(/[\\/\x00-\x1f]/g,'_').slice(0,180);
  document.body.append(link);link.click();link.remove();setTimeout(()=>URL.revokeObjectURL(url),1000);
  nexusMessage('Locally checksum-verified retrieved bytes handed to the browser download manager; saving is controlled by the owner.');
  return;
 }
 nexusClearRaster();
 const url=URL.createObjectURL(new Blob([bytes],{type:record.mime}));
 nexusUi.url=url;nexusUi.mode=kind;
 media.onloadedmetadata=()=>{
  if(!live()||nexusUi.url!==url)return;
  $('#nexus-pixel-info').textContent='Actual browser decoder opened the original container'+
   (Number.isFinite(media.duration)?' · '+Math.round(media.duration)+' s':'')+
   (kind==='video'&&media.videoWidth>0?' · '+media.videoWidth+' × '+media.videoHeight:'');
  nexusMessage('Private media player ready. Playback remains local and owner-controlled.');
 };
 media.onerror=()=>{
  if(!live()||nexusUi.url!==url)return;
  nexusClearRaster();
  nexusMessage('Browser could not decode this original. You can still save the checksum-verified bytes.');
 };
 media.src=url;media.hidden=false;$('#nexus-empty').hidden=true;
 nexusMessage('Original bytes verified by the local browser; opening its media decoder…');
}
$('#nexus-stage').addEventListener('click',()=>{
 const choice=nexusUi.stageItem;if(choice)nexusOpen(choice.item,choice.name,true);
});
$('#nexus-play').addEventListener('click',()=>nexusOperation((g,t)=>nexusOriginal(g,t,false)));
$('#nexus-save').addEventListener('click',()=>nexusOperation((g,t)=>nexusOriginal(g,t,true)));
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
