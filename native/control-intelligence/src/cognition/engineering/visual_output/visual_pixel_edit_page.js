(()=>{
 const q=JSON.parse(document.getElementById('original').textContent),host=document.getElementById('art'),state=document.getElementById('state'),note=document.getElementById('note'),save=document.getElementById('save');
 const h=(tag,text='')=>{const e=document.createElement(tag);e.textContent=text;return e;};
 let original=null,current=null,recipe=q.source.prose,seeds={},history=[],generation=0,ambiguous=null,sourceCanvas=null;
 const fs=h('fieldset'),file=h('input'),run=h('button','Apply original objective'),edit=h('textarea'),revise=h('button','Apply precise revision'),undo=h('button','Undo revision'),manifest=h('button','Save editable recipe'),status=h('p');
 fs.append(h('legend','Select the exact original image and apply the source-bound edit.'));file.type='file';file.accept='image/png,image/jpeg,image/webp';file.id='pixel-edit-original';edit.id='pixel-edit-revision';edit.placeholder='Add a specific edit or preserve a named component.';edit.rows=3;edit.style.width='100%';
 run.id='pixel-edit-apply';revise.id='pixel-edit-revise';undo.id='pixel-edit-undo';status.id='pixel-edit-status';status.setAttribute('role','status');
 const lbl=h('label','Original image ');lbl.append(file);fs.append(lbl,run,h('p','Subsequent revisions remain local. The original source file is never overwritten.'),edit,revise,undo,manifest,status);document.querySelector('article').prepend(fs);run.disabled=revise.disabled=undo.disabled=manifest.disabled=save.disabled=true;
 const css=h('style');css.textContent=`[data-pixel-editor]{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;padding:12px;background:#fff;border-radius:4px}[data-pixel-editor] figure{min-width:0;margin:0}[data-pixel-editor] canvas{display:block;width:100%;height:auto;max-height:70vh;object-fit:contain;background:repeating-conic-gradient(#d9e1df 0% 25%,#edf1ee 0% 50%) 0 0/24px 24px}[data-pixel-editor] figcaption{padding:9px;font-size:13px;font-weight:650}[data-pixel-editor] .source-click{cursor:crosshair}@media(max-width:650px){[data-pixel-editor]{grid-template-columns:1fr}}`;document.head.append(css);
 function deliver(blob,name){const u=URL.createObjectURL(blob),a=h('a');a.href=u;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(u),1500);}
 function download(text,type,name){deliver(new Blob([text],{type}),name);}
 function relationOverlay(v,graph,originalView){const c=CVPixelEdit.canvas(v),ctx=c.getContext('2d'),scale=Math.max(1,Math.min(v.w,v.h)/220),nodes=new Map();ctx.lineWidth=2*scale;ctx.font=Math.max(10,12*scale)+'px sans-serif';for(const n of graph.originalRegionNodes){const g=originalView?n.originalGeometry:n.actualCurrentGeometry;if(!g)continue;nodes.set(n.id,g);const [x,y,x1,y1]=g.bounds;ctx.strokeStyle='#00e0ff';ctx.strokeRect(x,y,x1-x,y1-y);ctx.fillStyle='#13202a';ctx.fillRect(x,y,Math.min(v.w-x,ctx.measureText(n.originalSubjects[0]).width+8),15*scale);ctx.fillStyle='#fff';ctx.fillText(n.originalSubjects[0],x+3,y+11*scale);}
  for(const r of graph.relations){const a=nodes.get(r.a),b=nodes.get(r.b);if(!a||!b)continue;ctx.strokeStyle=originalView?'#ffcd57':r.established?'#42e66c':'#ff5858';ctx.beginPath();ctx.moveTo(...a.center);ctx.lineTo(...b.center);ctx.stroke();const x=(a.center[0]+b.center[0])/2,y=(a.center[1]+b.center[1])/2;ctx.fillStyle='#13202a';ctx.fillRect(x,y-12*scale,ctx.measureText(r.kind).width+8,15*scale);ctx.fillStyle='#fff';ctx.fillText(r.kind,x+3,y);}
  return c;}
 function showSource(result=null){
  host.replaceChildren();if(!original)return;const wrap=h('div');wrap.dataset.pixelEditor='true';const a=h('figure'),b=h('figure'),source=CVPixelEdit.canvas(ambiguous?.intermediateRaster||original);source.className='source-click';source.id='pixel-edit-original-preview';sourceCanvas=source;
  a.append(source,h('figcaption',ambiguous?.intermediateRevision?'Intermediate local copy · select exact target':'Exact decoded original · unchanged'));wrap.append(a);
  if(result){const output=CVPixelEdit.canvas(result.raster);output.id='pixel-edit-output-preview';b.append(output,h('figcaption','New local edited image'));wrap.append(b);}
  else{b.append(h('p','Select Apply original objective. If target binding is ambiguous, click the exact original connected region.'));wrap.append(b);}
  host.append(wrap);const graph=result?.report.actualSourceMaskRelationshipGraph;if(graph?.relations.length){const details=h('details'),panel=h('div');panel.dataset.pixelEditor='true';const left=h('figure'),right=h('figure');left.append(relationOverlay(original,graph,true),h('figcaption','Original region relationship geometry'));right.append(relationOverlay(result.raster,graph,false),h('figcaption','Current relation geometry · green established / red unresolved'));panel.append(left,right);details.append(h('summary','Inspect editable source relationship graph'),panel);host.append(details);}
  source.onclick=async e=>{if(!ambiguous)return;const selection=ambiguous,rect=source.getBoundingClientRect(),w=source.width,h=source.height,scale=Math.min(rect.width/w,rect.height/h),left=rect.left+(rect.width-w*scale)/2,top=rect.top+(rect.height-h*scale)/2,x=Math.floor((e.clientX-left)/scale),y=Math.floor((e.clientY-top)/scale);if(x<0||y<0||x>=w||y>=h)return;
   const pending=selection.recipe||recipe,isRevision=pending!==recipe,oldSeeds={...seeds};if(isRevision)history.push({recipe,seeds:oldSeeds});
   seeds[selection.operationId]=y*w+x;status.textContent='Original source component explicitly selected. Re-evaluating the exact pending authored edit…';ambiguous=null;
   if(!await execute(pending,isRevision?'revision':'explicit-seed')&&isRevision)history.pop();undo.disabled=!history.length;};
 }
 async function execute(next,action='original'){
  if(!original)return false;const n=++generation;run.disabled=revise.disabled=undo.disabled=true;
  const source={...q.source,baseObjective:q.source.prose,prose:next};
  try{const r=await CVPixelEdit.execute(original,source,{seeds});if(n!==generation)return false;if(action==='revision'&&!r.report.passMeasuredConstraints)throw Error('The revised operator outcome could not be established; prior output retained.');
   current=r;recipe=next;r.report.revision={kind:action,localRevisionText:next===q.source.prose?null:next.slice(q.source.prose.length),originalObjectivePreserved:next.startsWith(q.source.prose),localOwnerSeedChoices:{...seeds},notAuthenticatedPersistentAuthorPreference:true};
   showSource(r);state.style.display='none';save.disabled=!r.report.passMeasuredConstraints;manifest.disabled=false;
   note.textContent=r.report.passMeasuredConstraints?'New local image · actual edited pixels measured · original unchanged; semantic/artistic quality unverified':'Local edit candidate formed, but one or more measured operator constraints remain unresolved.';
   status.textContent=r.report.passMeasuredConstraints?'Outside-target pixel preservation verified.':'Review measured operator evidence before saving.';
   const cap=h('details');cap.append(h('summary','Inspect original objective and exact pixel evidence'),h('pre',JSON.stringify(r.report,null,2)));host.append(cap);
   document.dispatchEvent(new CustomEvent('control-visual-rendered',{detail:r.report}));return true;
  }catch(e){if(n!==generation)return false;status.textContent=e.message;
   if(e.ambiguousCandidates){ambiguous={operationId:e.operationId,candidates:e.ambiguousCandidates,intermediateRaster:e.intermediateRaster,intermediateRevision:e.intermediateRevision,recipe:next};showSource(current);status.textContent=e.message+' Click the precise original component.';const d=h('details');d.append(h('summary','Competing original component bounds'),h('pre',JSON.stringify(e.ambiguousCandidates,null,2)));host.append(d);}
   else if(!current)showSource(null);
   document.dispatchEvent(new CustomEvent('control-visual-unresolved',{detail:{reason:e.message,competingSourceMasks:e.ambiguousCandidates||null,priorOutputPreserved:!!current}}));return false;
  }finally{if(n===generation){run.disabled=revise.disabled=false;undo.disabled=!history.length;}}
 }
 file.onchange=async()=>{const n=++generation,f=file.files[0];if(!f)return;run.disabled=revise.disabled=save.disabled=manifest.disabled=true;state.style.display='';state.textContent='Verifying original raster and reviewed source pin…';
  try{const v=await CVPixelEdit.load(f,q.source.reference||null);if(n!==generation)return;original=v;current=null;recipe=q.source.prose;seeds={};history=[];ambiguous=null;showSource();state.style.display='none';status.textContent='Original selected'+(v.proof.established?' and reviewed raster pin verified.':'; exact local pixel observation established.');run.disabled=revise.disabled=false;await execute(recipe);}
  catch(e){if(n!==generation)return;original=null;current=null;state.style.display='';state.textContent=e.message;status.textContent=e.message;}
 };
 run.onclick=()=>execute(recipe);
 revise.onclick=async()=>{if(!original||!edit.value.trim())return;const old=recipe;history.push({recipe:old,seeds:{...seeds}});const next=old+'\n'+edit.value.trim();if(await execute(next,'revision'))edit.value='';else history.pop();undo.disabled=!history.length;};
 undo.onclick=async()=>{const p=history.pop();if(!p)return;const old=seeds;seeds=p.seeds;if(!await execute(p.recipe,'undo')){history.push(p);seeds=old;}undo.disabled=!history.length;};
 save.onclick=()=>{if(!current||save.disabled)return;CVPixelEdit.canvas(current.raster).toBlob(blob=>{if(blob)deliver(blob,'control-edited-image.png');},'image/png');};
 manifest.onclick=()=>{if(current)download(JSON.stringify({schema:'asterion.control.source-bound-image-edit-recipe/1',originalObjective:q.source.prose,localRecipe:recipe,originalFileSha256:original.fileSha256,originalDecodedPixelSha256:original.decodedPixelSha256,localSeedSelections:seeds,actualEditEvidence:current.report,originalImageIncluded:false,originalFileModified:false},null,2),'application/json','control-image-edit-recipe.json');};
 state.textContent='Choose the original image file. Reviewed visual evidence will be used only if its decoded raster pin matches.';
})();
