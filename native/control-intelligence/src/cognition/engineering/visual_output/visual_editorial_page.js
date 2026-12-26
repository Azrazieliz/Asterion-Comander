(()=>{
 const q=JSON.parse(document.getElementById('original').textContent),art=document.getElementById('art'),state=document.getElementById('state'),note=document.getElementById('note'),save=document.getElementById('save');
 let current=null,changes={},history=[],serial=0,w0=0,timer;
 const h=(tag,text='')=>{const e=document.createElement(tag);e.textContent=text;return e;};
 const field=h('fieldset'),legend=h('legend','Refine the original visual hierarchy'),pick=h('select'),levels=h('select'),style=h('select'),apply=h('button','Apply design revision'),undo=h('button','Undo revision'),status=h('p');
 field.append(legend);pick.id='editorial-component';levels.id='editorial-priority';style.id='editorial-tone';apply.id='editorial-apply';undo.id='editorial-undo';status.id='editorial-status';status.setAttribute('role','status');
 const label=(title,input)=>{const a=h('label',title+' ');a.append(input);field.append(a);};
 for(const [v,t]of [['auto','Keep inferred priority'],['.2','Supporting detail'],['.55','Normal emphasis'],['.93','Primary emphasis']]){const e=h('option',t);e.value=v;levels.append(e);}
 for(const [v,t]of [['auto','Keep inferred theme'],['calm','Calm / spacious'],['urgent','Urgent / high hierarchy'],['balanced','Balanced / information-first']]){const e=h('option',t);e.value=v;style.append(e);}
 label('Component',pick);label('Priority',levels);label('Tone',style);field.append(apply,undo,status);document.querySelector('article').append(field);apply.disabled=undo.disabled=true;
 function restoreFields(result){
  const before=pick.value;pick.replaceChildren();
  for(const g of result.model.groups){const o=h('option',g.heading||g.content.slice(0,55));o.value=g.id;pick.append(o);}
  if(result.model.groups.some(g=>g.id===before))pick.value=before;
  apply.disabled=!result.report.passMeasuredConstraints;undo.disabled=!history.length;
 }
 function present(result,stage){
  art.replaceChildren(...stage.childNodes);current=result;restoreFields(result);save.disabled=!result.report.passMeasuredConstraints;
  state.style.display='none';note.textContent=result.report.passMeasuredConstraints?'Original copy · measured type and composition · local SVG':'A visual was formed, but one or more measured constraints remain unresolved.';
  const proof=h('details'),sum=h('summary','Inspect composition and source witnesses'),text=h('p',result.report.sourceLinesRepresented+' of '+result.report.sourceLineCount+' original text lines represented. The layout selected '+result.report.chosenLayout.rows+' measured rows from '+result.report.generatedLayoutCandidates.length+' independently composed candidates.');
  proof.append(sum,text);
  for(const t of result.report.derivedComponents){const p=h('p',t.id+' · '+t.kind+' · '+Math.round(t.importance*100)+'% relative hierarchy · '+t.sourceLineIds.join(', '));p.dataset.sourceBlock=t.id;proof.append(p);}
  const cap=h('figcaption');cap.append(proof);art.append(cap);
  for(const n of result.svg.querySelectorAll('[data-block-id]')){const select=()=>{pick.value=n.dataset.blockId;proof.open=true;for(const e of proof.querySelectorAll('[data-source-block]'))e.style.fontWeight=e.dataset.sourceBlock===pick.value?'700':'400';};n.addEventListener('click',select);n.addEventListener('keydown',e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();select();}});}
  document.dispatchEvent(new CustomEvent('control-visual-rendered',{detail:result.report}));
 }
 async function render(next,action='initial'){
  const version=++serial,width=Math.floor(art.getBoundingClientRect().width);
  if(!width)return false;
  const stage=h('div');Object.assign(stage.style,{position:'absolute',top:'0',left:'0',visibility:'hidden',pointerEvents:'none',width:width+'px'});document.body.append(stage);
  apply.disabled=undo.disabled=true;
  try{const r=await CVEditorial.compose(q,stage,{width,changes:next});if(version!==serial)return false;
   if(action==='edit'&&!r.report.passMeasuredConstraints)throw Error('The revision did not satisfy measured readability; the previous editorial design is retained.');
   r.report.revision={kind:action,originalCopyUnchanged:true,retainedEdits:next};
   changes=next;w0=width;present(r,stage);return true;
  }catch(e){if(version!==serial)return false;if(current){status.textContent=e.message;apply.disabled=false;undo.disabled=!history.length;}
   else{state.style.display='';state.textContent=e.message;note.textContent='No editorial render established.';}
   document.dispatchEvent(new CustomEvent('control-visual-unresolved',{detail:{reason:e.message,priorCompositionPreserved:!!current}}));return false;
  }finally{stage.remove();}
 }
 apply.onclick=async()=>{if(!current)return;const next={priority:{...changes.priority},policy:{...changes.policy}};
  if(levels.value==='auto')delete next.priority[pick.value];else next.priority[pick.value]=+levels.value;
  if(style.value==='auto'){delete next.policy.tone;delete next.policy.density;}else{next.policy.tone=style.value;next.policy.density=style.value==='calm'?-.8:style.value==='urgent'?-.2:.5;}
  const old=changes;history.push(old);if(await render(next,'edit'))status.textContent='Hierarchy revised; no original text was changed.';else history.pop();undo.disabled=!history.length;
 };
 undo.onclick=async()=>{const previous=history.pop();if(!previous)return;if(await render(previous,'undo'))status.textContent='Previous visual hierarchy restored.';else history.push(previous);undo.disabled=!history.length;};
 save.onclick=()=>{if(!current||save.disabled)return;const u=URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(current.svg)],{type:'image/svg+xml;charset=utf-8'})),a=h('a');a.href=u;a.download='control-editorial.svg';a.click();setTimeout(()=>URL.revokeObjectURL(u),1500);};
 const schedule=()=>{clearTimeout(timer);timer=setTimeout(()=>{if(Math.abs(Math.floor(art.getBoundingClientRect().width)-w0)>2)render(changes,'resize');},90);};new ResizeObserver(schedule).observe(art);render(changes);
})();
