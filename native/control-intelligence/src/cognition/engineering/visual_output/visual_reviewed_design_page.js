(()=>{
 const q=JSON.parse(document.getElementById('original').textContent),art=document.getElementById('art'),state=document.getElementById('state'),note=document.getElementById('note'),save=document.getElementById('save');
 const h=(tag,text='')=>{const e=document.createElement(tag);e.textContent=text;return e;};
 let current=null,changes={},history=[],serial=0,w0=0,timer;
 const fs=h('fieldset'),pick=h('select'),importance=h('select'),theme=h('select'),apply=h('button','Revise composition'),undo=h('button','Undo revision'),download=h('button','Save component evidence'),status=h('p');
 fs.append(h('legend','Edit the derived visual components; original evidence is retained.'));
 pick.id='reviewed-design-component';importance.id='reviewed-design-priority';theme.id='reviewed-design-theme';apply.id='reviewed-design-apply';undo.id='reviewed-design-undo';status.id='reviewed-design-status';status.setAttribute('role','status');
 const mount=(title,input,options)=>{const label=h('label',title+' ');for(const[v,t]of options){const o=h('option',t);o.value=v;input.append(o);}label.append(input);fs.append(label);};
 mount('Component',pick,[]);mount('Hierarchy',importance,[['auto','Derived importance'],['.2','Supporting'],['.55','Normal'],['.95','Primary']]);mount('Background',theme,[['auto','From objective'],['light','Light'],['dark','Dark']]);fs.append(apply,undo,download,status);document.querySelector('article').append(fs);apply.disabled=undo.disabled=download.disabled=true;
 function deliver(text,type,name){const u=URL.createObjectURL(new Blob([text],{type})),a=h('a');a.href=u;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(u),1500);}
 function show(r,stage){
  art.replaceChildren(...stage.childNodes);current=r;const old=pick.value;pick.replaceChildren();
  for(const c of r.model.components){const o=h('option',c.labels.map(l=>l.text).join(' ').slice(0,80)||'Unlabelled framed region');o.value=c.id;pick.append(o);}
  if(r.model.components.some(c=>c.id===old))pick.value=old;
  const cap=h('figcaption'),proof=h('details'),rows=h('div');proof.append(h('summary','Inspect original source component lineage'));
  for(const c of r.model.components){const detail=h('p',c.id+' · '+c.sourceNodeIds.length+' source region(s) · '+c.sourceFactIds.length+' exact witness IDs · '+c.kind);detail.dataset.componentEvidence=c.id;
   const pins=h('pre',JSON.stringify({sourceGroup:c.sourceGroup.id,sourceNodeIds:c.sourceNodeIds,originalBounds:c.box,labels:c.labels,sourceFactIds:c.sourceFactIds},null,2));rows.append(detail,pins);}
  proof.append(rows);cap.append(proof,h('p',r.report.originalSourceNodesRepresented+' original candidate regions represented. '+r.report.unresolvedSourceElements.length+' unresolved source elements retained as evidence, not invented content.'));
  if(r.report.unresolvedSourceElements.length){const d=h('details');d.append(h('summary','Inspect unresolved original elements'),h('pre',JSON.stringify(r.report.unresolvedSourceElements,null,2)));cap.append(d);}
  art.append(cap);
  for(const g of r.svg.querySelectorAll('[data-component-id]')){const select=()=>{pick.value=g.dataset.componentId;proof.open=true;for(const x of rows.querySelectorAll('[data-component-evidence]'))x.style.fontWeight=x.dataset.componentEvidence===pick.value?'700':'400';};g.addEventListener('click',select);g.addEventListener('keydown',e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();select();}});}
  apply.disabled=save.disabled=!r.report.passMeasuredConstraints;undo.disabled=!history.length;download.disabled=false;state.style.display='none';
  note.textContent=r.report.passMeasuredConstraints?'Source-linked editable design · measured local SVG · artistic quality unverified':'Source-linked candidates formed; one or more measured design constraints remain unresolved.';
  document.dispatchEvent(new CustomEvent('control-visual-rendered',{detail:r.report}));
 }
 async function render(next,action='initial'){
  const version=++serial,width=Math.floor(art.getBoundingClientRect().width);if(!width)return false;
  const stage=h('div');Object.assign(stage.style,{position:'absolute',top:'0',left:'0',visibility:'hidden',pointerEvents:'none',width:width+'px'});document.body.append(stage);apply.disabled=undo.disabled=true;
  try{const r=await CVReviewedDesign.compose(q,stage,{width,changes:next});if(version!==serial)return false;
   if(action==='edit'&&!r.report.passMeasuredConstraints)throw Error('The revised measured design could not qualify; the prior composition remains.');
   r.report.revision={kind:action,retainedEdits:next,originalEvidenceUnchanged:true};changes=next;w0=width;show(r,stage);return true;
  }catch(e){if(version!==serial)return false;if(current){status.textContent=e.message;apply.disabled=false;undo.disabled=!history.length;}else{state.style.display='';state.textContent=e.message;note.textContent='No reviewed visual render established.';}
   document.dispatchEvent(new CustomEvent('control-visual-unresolved',{detail:{reason:e.message,priorCompositionPreserved:!!current}}));return false;
  }finally{stage.remove();}
 }
 apply.onclick=async()=>{if(!current)return;const next={priority:{...changes.priority},policy:{...changes.policy}};
  if(importance.value==='auto')delete next.priority[pick.value];else next.priority[pick.value]=+importance.value;
  if(theme.value==='auto')delete next.policy.ground;else next.policy.ground=theme.value;
  history.push(changes);if(await render(next,'edit'))status.textContent='The visual hierarchy changed; original source relations and labels remain.';else history.pop();undo.disabled=!history.length;
 };
 undo.onclick=async()=>{const p=history.pop();if(!p)return;if(await render(p,'undo'))status.textContent='Prior visual composition restored.';else history.push(p);undo.disabled=!history.length;};
 save.onclick=()=>{if(current&&!save.disabled)deliver(new XMLSerializer().serializeToString(current.svg),'image/svg+xml;charset=utf-8','control-reviewed-design.svg');};
 download.onclick=()=>{if(current)deliver(JSON.stringify({schema:'asterion.control.reviewed-editable-design/1',originalSource:q.source,originalObjective:q.brief,revision:changes,compositionEvidence:current.report},null,2),'application/json','control-reviewed-design-evidence.json');};
 const schedule=()=>{clearTimeout(timer);timer=setTimeout(()=>{if(Math.abs(Math.floor(art.getBoundingClientRect().width)-w0)>2)render(changes,'resize');},90);};new ResizeObserver(schedule).observe(art);render(changes);
})();
