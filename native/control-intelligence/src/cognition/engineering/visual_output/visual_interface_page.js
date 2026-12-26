(()=>{
 const q=JSON.parse(document.getElementById('original').textContent),host=document.getElementById('art'),stateNode=document.getElementById('state');if(q.source.nativeStateInterfaceProjection||q.source.nativeDataflowInterfaceProjection)return;
 const h=(tag,text='',classes='')=>{const e=document.createElement(tag);if(text)e.textContent=text;if(classes)e.className=classes;return e;};
 const add=(parent,tag,text='',classes='')=>{const n=h(tag,text,classes);parent.append(n);return n;};
 const btn=(text,action,classes='')=>{const b=h('button',text,classes);b.type='button';b.onclick=action;return b;};
 const emit=(name,detail)=>document.dispatchEvent(new CustomEvent(name,{detail}));
 let model,runtime,editing=null,filters=new Map(),sessionError='',lastReceipt=null,designIdentity=null,layoutEvidence=null,lastLayoutKey='',designDensityOverride=null;
 try{model=CVInterfaceGoal.compile(q);if(!model.routes.length)throw Error(model.unresolved.map(x=>x.reason).join(' · '));runtime=CVInterfaceRuntime.create(model);}
 catch(e){stateNode.textContent=e.message;document.getElementById('note').textContent='No local interface objective was established.';emit('control-visual-unresolved',{reason:e.message});return;}
 const css=h('style');css.textContent=`
 body{background:#edf1ef;margin:0;color:#172d32;font:15px/1.48 system-ui,sans-serif}
 article{max-width:none;padding:0;margin:0}article>footer{display:none!important}figure{margin:0}
 .cvapp{--bg:#edf1ef;--surface:#fff;--ink:#172d32;--muted:#526660;--line:#cbd8d3;--accent:#175f55;--onaccent:#fff;--sub:#e1eeea;--warn:#923c2e;min-height:100vh;background:var(--bg);color:var(--ink)}
 .cvapp.dark{--bg:#141e25;--surface:#202f39;--ink:#eef5f1;--muted:#b3c9c5;--line:#50676e;--accent:#93e5c7;--onaccent:#15352e;--sub:#2c483f;--warn:#ffb6a4}
 .cvapp *{box-sizing:border-box}.cvapp h1,.cvapp h2,.cvapp h3,.cvapp p{margin:0}.cvapp button,.cvapp input,.cvapp select,.cvapp textarea{font:inherit;color:inherit}
 .cvapp button{cursor:pointer;min-height:38px;border:1px solid var(--line);border-radius:8px;padding:8px 13px;background:var(--surface);text-align:left;white-space:normal}
 .cvapp button:hover{border-color:var(--accent);background:var(--sub)}.cvapp button:focus-visible,.cvapp input:focus-visible,.cvapp select:focus-visible,.cvapp textarea:focus-visible{outline:2px solid var(--accent);outline-offset:3px}
 .cvapp button.primary{background:var(--accent);color:var(--onaccent);border-color:transparent;font-weight:650}.cvapp button.danger{color:var(--warn)}
 .cvapp button:disabled{opacity:.5;cursor:default}.cvapp .apphead{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:16px 26px;background:var(--surface);border-bottom:1px solid var(--line)}
 .cvapp .brand{display:grid;grid-template-columns:30px minmax(0,1fr);align-items:center;gap:12px;min-width:0}.cvapp .brand-mark{width:26px;height:26px;border:2px solid var(--accent);border-radius:9px;display:grid;place-items:center}
 .cvapp .brand-mark:before{content:"";width:12px;height:12px;background:var(--accent);border-radius:3px;transform:rotate(45deg)}.cvapp .brand-title{font-size:clamp(18px,2.2vw,24px);font-weight:680;overflow-wrap:anywhere;letter-spacing:-.02em}
 .cvapp .caption,.cvapp .muted{color:var(--muted);font-size:13px}.cvapp .frame{min-height:calc(100vh - 76px);display:grid;grid-template-columns:minmax(0,1fr)}
 .cvapp.side .frame{grid-template-columns:minmax(160px,220px) minmax(0,1fr)}.cvapp .nav{display:flex;gap:7px;align-items:center;flex-wrap:wrap;padding:12px 24px;border-bottom:1px solid var(--line);background:var(--surface)}
 .cvapp.side .nav{display:flex;flex-direction:column;align-items:stretch;padding:18px 12px;border-right:1px solid var(--line);border-bottom:none;justify-content:flex-start}
 .cvapp .nav button{border-color:transparent;background:transparent}.cvapp .nav button[aria-current=page]{background:var(--sub);color:var(--accent);font-weight:680;border-color:var(--line)}
 .cvapp .main{width:100%;max-width:1320px;padding:24px clamp(14px,3vw,34px);margin:0 auto;min-width:0}.cvapp .pagehead{display:flex;justify-content:space-between;align-items:flex-start;gap:16px;margin-bottom:18px}
 .cvapp .pagehead h2{font-size:clamp(24px,3vw,33px);font-weight:680;letter-spacing:-.025em;line-height:1.2}.cvapp .actions,.cvapp .tools{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
 .cvapp .tools{padding:10px 0 16px}.cvapp .tools label{display:flex;align-items:center;gap:5px;color:var(--muted);font-size:13px}.cvapp input:not([type=checkbox]),.cvapp textarea,.cvapp select{border:1px solid var(--line);border-radius:7px;background:var(--surface);min-width:0;max-width:100%;padding:9px 10px}
 .cvapp .work{display:grid;grid-template-columns:minmax(0,1fr);gap:18px;align-items:start}.cvapp .work.has-editor{grid-template-columns:minmax(0,1fr) minmax(265px,370px)}
 .cvapp .surface,.cvapp .editor,.cvapp .detail{background:var(--surface);border:1px solid var(--line);border-radius:12px;min-width:0}.cvapp .editor,.cvapp .detail{padding:18px}
 .cvapp .editor h3,.cvapp .detail h3{margin-bottom:13px;font-size:19px;font-weight:660;letter-spacing:-.01em}.cvapp .field{display:grid;gap:4px;margin-bottom:13px}.cvapp .field label{font-size:13px;font-weight:620}.cvapp .field textarea{min-height:88px;resize:vertical}.cvapp .field .error{font-size:13px;color:var(--warn);min-height:0}
 .cvapp .form-group h4{font-size:14px;color:var(--muted);margin:18px 0 10px}.cvapp .relation-surface{padding:16px;display:grid;gap:14px}.cvapp .related-group{border:1px solid var(--line);border-radius:8px;padding:12px;display:grid;gap:8px}.cvapp .related-header{display:flex;align-items:center;justify-content:space-between;gap:10px}.cvapp .field input[type=checkbox]{width:22px;height:22px;accent-color:var(--accent)}.cvapp .form-actions{display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin-top:18px}
 .cvapp .empty{padding:38px 22px;display:grid;gap:9px;justify-items:start}.cvapp .empty h3{font-size:20px;font-weight:650}.cvapp .tablewrap{overflow:auto;max-width:100%}.cvapp table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums;margin:0}
 .cvapp th,.cvapp td{text-align:left;padding:13px 15px;border-bottom:1px solid var(--line);vertical-align:top;overflow-wrap:anywhere}.cvapp th{color:var(--muted);font-size:12px;font-weight:650;white-space:nowrap}.cvapp tr:last-child td{border-bottom:0}
 .cvapp tr.selected,.cvapp .record.selected{background:var(--sub)}.cvapp .record{display:grid;gap:5px;align-items:start;border:0;border-bottom:1px solid var(--line);border-radius:0;padding:16px;text-align:left;width:100%;background:var(--surface)}
 .cvapp .record:last-child{border-bottom:0}.cvapp .record-name{font-weight:680;font-size:16px;overflow-wrap:anywhere}.cvapp .record-details{display:flex;flex-wrap:wrap;gap:6px 12px;font-size:13px;color:var(--muted)}
 .cvapp .board{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:10px;background:transparent;border:0}.cvapp .lane{min-width:0;background:var(--surface);border:1px solid var(--line);border-radius:10px;overflow:hidden}
 .cvapp .lane-title{padding:12px 14px;background:var(--sub);font-weight:650;display:flex;justify-content:space-between;gap:5px;align-items:baseline}.cvapp .lane-empty{padding:15px;color:var(--muted);font-size:13px}
 .cvapp .date-heading{padding:12px 15px;background:var(--sub);font-weight:650}.cvapp .summary{padding:20px;display:grid;gap:13px}.cvapp .measure{display:grid;grid-template-columns:1fr auto;align-items:center;gap:12px;border-bottom:1px solid var(--line);padding:10px 0}.cvapp .measure strong{font-size:22px;font-variant-numeric:tabular-nums}.cvapp .bars{display:grid;gap:8px}.cvapp .bar-row{display:grid;grid-template-columns:minmax(85px,1fr) minmax(0,2fr) 40px;gap:10px;align-items:center}.cvapp .bar{height:9px;border-radius:4px;background:var(--sub);overflow:hidden}.cvapp .bar>span{display:block;height:100%;background:var(--accent);border-radius:4px}
 .cvapp .receipt{min-height:20px;padding:8px 0;font-size:13px;color:var(--muted)}.cvapp .receipt.error{color:var(--warn)}.cvapp .evidence{margin-top:22px;padding:13px;background:var(--surface);border:1px solid var(--line);border-radius:10px;font-size:13px}
 .cvapp .evidence pre{white-space:pre-wrap;overflow-wrap:anywhere;font:12px/1.45 ui-monospace,monospace}.cvapp.compact .main{padding-top:16px}.cvapp.compact .record,.cvapp.compact td,.cvapp.compact th{padding-top:8px;padding-bottom:8px}
 @media(max-width:850px){.cvapp .work.has-editor{grid-template-columns:minmax(0,1fr)}.cvapp.side .frame{grid-template-columns:minmax(0,1fr)}.cvapp.side .nav{flex-direction:row;flex-wrap:wrap;border-right:0;border-bottom:1px solid var(--line);padding:10px 12px}}
 @media(max-width:480px){.cvapp .apphead{padding:12px 14px}.cvapp .brand{grid-template-columns:24px minmax(0,1fr);gap:8px}.cvapp .brand-mark{width:22px;height:22px}.cvapp .pagehead{flex-direction:column;gap:12px}.cvapp .main{padding:18px 12px}.cvapp .nav{padding:9px 12px}.cvapp button{min-height:42px}.cvapp .bar-row{grid-template-columns:minmax(70px,1fr) minmax(0,1fr) 30px}}
 @media(prefers-reduced-motion:reduce){.cvapp *{scroll-behavior:auto!important;transition:none!important}}
 `;document.head.append(css);const adaptiveStyle=h("style");adaptiveStyle.textContent=CVAdaptiveLayout.styles();document.head.append(adaptiveStyle);
 const app=h('div','','cvapp '+(model.style.theme==='dark'?'dark ':'')+(model.style.navigation==='side'?'side ':'')+(model.style.density==='compact'?'compact':''));host.replaceChildren(app);stateNode.style.display='none';
 function route(){return model.routes.find(r=>r.id===runtime.state.route)||model.routes[0];}
 function entity(){return model.entities.find(e=>e.id===route().entity);}
 function fieldValue(e,f,v){
  if(v===null||v===undefined||v==='')return'—';
  if(f.type==='boolean')return v?'Yes':'No';
  if(f.type==='reference'){const target=model.entities.find(x=>x.id===f.referenceEntity),r=runtime.state.records[f.referenceEntity]?.find(x=>x.id===v);return r?String(r.values[target.labelField]??r.id):'Reference unavailable';}
  return String(v);
 }
 function recordName(e,r){return fieldValue(e,e.fields.find(f=>f.id===e.labelField),r.values[e.labelField])==='—'?r.id:fieldValue(e,e.fields.find(f=>f.id===e.labelField),r.values[e.labelField]);}
 const permission=(e,op)=>runtime.permitted(e,op);
 function action(a,{renderNow=true}={}){const r=runtime.dispatch(a);lastReceipt=r.ok?r.receipt:null;sessionError=r.ok?'':r.reason;if(r.ok&&renderNow)render();emit('control-interface-action',{action:a.kind,entity:a.entity||null,accepted:r.ok,receipt:r.receipt||null,reason:r.reason||null,revision:runtime.state.revision});return r;}
 function navigate(r){editing=null;action({kind:'navigate',route:r.id});}
 function startEdit(e,r=null){const capture=!r&&model.routes.find(v=>v.entity===e.id&&v.role==='capture');if(capture&&route().id!==capture.id){navigate(capture);queueMicrotask(()=>app.querySelector('.editor input,.editor select,.editor textarea')?.focus());return;}editing={entity:e.id,id:r?.id||null};sessionError='';render();queueMicrotask(()=>app.querySelector('.editor input,.editor select,.editor textarea')?.focus());}
 function select(e,r){editing=null;action({kind:'select',entity:e.id,id:r.id});}
 function filter(e){if(!filters.has(e.id))filters.set(e.id,{query:'',filterField:null,filterValue:null,sortField:null});return filters.get(e.id);}
 function allowedFields(e,op){const rs=e.operations.filter(a=>a.op===op);return e.fields.filter(f=>rs.some(a=>a.fieldId===null||a.fieldId===f.id)&&runtime.fieldPermitted(e,op,f.id));}
 function toolbar(e,main){
  const f=filter(e),box=h('div','','tools'),append=(label,control)=>{const l=h('label',label+' ');l.append(control);box.append(l);};
  if(permission(e,'search')){const input=h('input');input.type='search';input.placeholder='Search '+e.plural.toLowerCase();input.value=f.query;input.setAttribute('aria-label','Search '+e.plural);input.oninput=()=>{f.query=input.value;renderWorkingSurface(e);};append('Search',input);}
  if(permission(e,'filter')){
   const fields=allowedFields(e,'filter'),pick=h('select'),value=h('select');
   const addOpt=(p,label,val)=>{const o=h('option',label);o.value=val;p.append(o);};
   addOpt(pick,'All fields','');for(const fd of fields)addOpt(pick,fd.label,fd.id);pick.value=f.filterField||'';
   const populate=()=>{value.replaceChildren();addOpt(value,'All values','');const fd=e.fields.find(x=>x.id===f.filterField);if(!fd)return;const values=fd.enumValues||[...new Set(runtime.state.records[e.id].map(r=>r.values[fd.id]).filter(v=>v!==null&&v!==undefined))];for(const v of values)addOpt(value,fieldValue(e,fd,v),String(v));value.value=f.filterValue??'';};
   pick.onchange=()=>{f.filterField=pick.value||null;f.filterValue=null;populate();renderWorkingSurface(e);};value.onchange=()=>{f.filterValue=value.value||null;renderWorkingSurface(e);};populate();append('Filter',pick);append('Value',value);
  }
  if(permission(e,'sort')){const pick=h('select'),o=h('option','Original order');o.value='';pick.append(o);for(const fd of allowedFields(e,'sort')){const x=h('option',fd.label);x.value=fd.id;pick.append(x);}pick.value=f.sortField||'';pick.onchange=()=>{f.sortField=pick.value||null;renderWorkingSurface(e);};append('Sort',pick);}
  if(box.childNodes.length)main.append(box);
 }
 function renderWorkingSurface(e){const target=app.querySelector('[data-working-surface]');if(!target)return;const r=route(),f={...filter(e)};if(f.filterValue===null)f.filterField=null;let rows=permission(e,'read')?runtime.view(e.id,f):[];
  target.replaceChildren();target.className='surface';target.dataset.layout=r.kind;
  if(!permission(e,'read')){const empty=add(target,'div','','empty');add(empty,'h3','Browsing is not part of this objective.');if(permission(e,'create'))empty.append(btn('New '+e.name.toLowerCase(),()=>startEdit(e),'primary'));return;}
  if(!rows.length&&r.kind!=='board'){const empty=add(target,'div','','empty');add(empty,'h3',runtime.state.records[e.id].length?'No matching items':'No '+e.plural.toLowerCase()+' yet');add(empty,'p',runtime.state.records[e.id].length?'Revise the search or filter.':'The local workspace starts empty. No example records were invented.','muted');if(permission(e,'create'))empty.append(btn('New '+e.name.toLowerCase(),()=>startEdit(e),'primary'));return;}
  const recordButton=r=>{const b=btn('',()=>select(e,r),'record'+(runtime.state.selected===r.id?' selected':''));b.dataset.recordId=r.id;add(b,'span',recordName(e,r),'record-name');const d=add(b,'div','','record-details');for(const fd of (model.taskComposition?.informationHierarchy[e.id]?.summaryFields||e.fields.filter(x=>x.id!==e.labelField).slice(0,3).map(x=>x.id)).map(id=>e.fields.find(x=>x.id===id)).filter(Boolean))add(d,'span',fd.label+': '+fieldValue(e,fd,r.values[fd.id]));return b;};
  if(r.kind==='board'){target.className='surface board';const fd=e.fields.find(f=>f.id===r.stageField),values=[...fd.enumValues,null];for(const value of values){const list=rows.filter(x=>x.values[fd.id]===value),lane=add(target,'section','','lane');lane.dataset.stage=String(value??'unassigned');const title=add(lane,'h3','','lane-title');add(title,'span',value??'Unassigned');add(title,'span',String(list.length),'muted');if(!list.length)add(lane,'p','No items in this group.','lane-empty');for(const record of list)lane.append(recordButton(record));}return;}
  if(r.kind==='timeline'){const fd=e.fields.find(f=>f.id===r.dateField);rows.sort((a,b)=>String(a.values[fd.id]||'9999').localeCompare(String(b.values[fd.id]||'9999')));let last=null;for(const row of rows){const date=fieldValue(e,fd,row.values[fd.id]);if(date!==last){add(target,'h3',date,'date-heading');last=date;}target.append(recordButton(row));}return;}
  if(r.kind==='table'){const wrap=add(target,'div','','tablewrap'),table=add(wrap,'table'),head=add(table,'thead'),hr=add(head,'tr');for(const fd of e.fields){const th=add(hr,'th',fd.label);th.scope='col';}const body=add(table,'tbody');for(const row of rows){const tr=add(body,'tr','',''+(runtime.state.selected===row.id?'selected':''));for(const fd of e.fields){const td=add(tr,'td');if(fd.id===e.labelField){const b=btn(fieldValue(e,fd,row.values[fd.id]),()=>select(e,row));b.dataset.recordId=row.id;td.append(b);}else td.textContent=fieldValue(e,fd,row.values[fd.id]);}}return;}
  for(const row of rows)target.append(recordButton(row));
 }
 function form(e,row){
  const panel=h('section','','editor');panel.dataset.editor=e.id;add(panel,'h3',(row?'Edit ':'New ')+e.name.toLowerCase());const form=add(panel,'form'),inputs=new Map(),errors=new Map();
  const groups=model.taskComposition?.informationHierarchy[e.id]?.editorGroups||[{label:'Information',fields:e.fields.map(f=>f.id)}];for(const g of groups){const section=add(form,'section','','form-group');section.dataset.fieldGroup=g.id||'all';if(groups.length>1)add(section,'h4',g.label);for(const f of g.fields.map(id=>e.fields.find(v=>v.id===id)).filter(Boolean)){
   const wrap=add(section,'div','','field'),label=add(wrap,'label',f.label+(f.required?' *':'')),id='field-'+e.id+'-'+f.id;label.htmlFor=id;
   let input;if(f.type==='enum'||f.type==='reference'){input=h('select');const o=h('option','Select '+f.label.toLowerCase());o.value='';input.append(o);const opts=f.type==='enum'?f.enumValues.map(v=>[v,v]):runtime.state.records[f.referenceEntity].map(r=>[r.id,recordName(model.entities.find(e=>e.id===f.referenceEntity),r)]);for(const[v,t]of opts){const o=h('option',t);o.value=v;input.append(o);}}
   else if(f.type==='textarea'){input=h('textarea');input.maxLength=8000;}
   else{input=h('input');input.type=f.type==='boolean'?'checkbox':f.type==='number'?'number':['date','time','email'].includes(f.type)?f.type:'text';if(f.type==='number'){input.step='any';if(f.limits){input.min=String(f.limits[0]);if(f.limits[1]!==null)input.max=String(f.limits[1]);}}else if(f.type==='text')input.maxLength=512;}
   input.id=id;input.name=f.id;if(row&&!runtime.fieldPermitted(e,'update',f.id))input.disabled=true;if(f.type==='boolean')input.checked=row?.values[f.id]===true;else input.value=row?.values[f.id]??'';
   wrap.append(input);const err=add(wrap,'p','','error');err.id=id+'-error';input.setAttribute('aria-describedby',err.id);errors.set(f.id,err);inputs.set(f.id,input);
  }}
  const global=add(form,'p','','error'),actions=add(form,'div','','form-actions'),submit=h('button',row?'Save changes':'Create '+e.name.toLowerCase(),'primary');submit.type='submit';actions.append(submit,btn('Cancel',()=>{editing=null;sessionError='';render();}));
  form.noValidate=true;form.onsubmit=event=>{event.preventDefault();const values={};for(const f of e.fields){const i=inputs.get(f.id);values[f.id]=f.type==='boolean'?i.checked:i.value;}
   const r=action({kind:row?'update':'create',entity:e.id,id:row?.id,values},{renderNow:false});
   for(const[id,err]of errors){err.textContent=r.fieldErrors?.[id]||'';inputs.get(id).setAttribute('aria-invalid',r.fieldErrors?.[id]?'true':'false');}
   if(!r.ok){global.textContent=r.fieldErrors?.form||r.reason;inputs.get(Object.keys(r.fieldErrors||{})[0])?.focus();return;}
   editing=null;render();
  };return panel;
 }
 function detail(e,row){const panel=h('section','','detail');add(panel,'h3',recordName(e,row));for(const f of e.fields){const block=add(panel,'div','','field');add(block,'label',f.label);add(block,'p',fieldValue(e,f,row.values[f.id]));}
  const actions=add(panel,'div','','form-actions');if(permission(e,'update'))actions.append(btn('Edit '+e.name.toLowerCase(),()=>startEdit(e,row),'primary'));
  if(permission(e,'remove'))actions.append(btn('Remove…',()=>{const confirm=add(panel,'div','','field');confirm.replaceChildren(h('p','Remove this local item? You can undo it.'));const yes=btn('Confirm removal',()=>action({kind:'remove',entity:e.id,id:row.id,confirmed:true}),'danger');confirm.append(yes,btn('Keep item',()=>confirm.remove()));yes.focus();},'danger'));
  return panel;
 }
 function openRecord(e,row){const target=model.routes.find(v=>v.entity===e.id&&v.role==='collection');if(!target||!permission(e,'read'))return;editing=null;const n=action({kind:'navigate',route:target.id},{renderNow:false});if(n.ok)action({kind:'select',entity:e.id,id:row.id});else render();}
 function relationSurface(r,main){const child=entity(),parent=model.entities.find(e=>e.id===r.parentEntity),surface=add(main,'section','','surface relation-surface');surface.dataset.taskSurface='relationship';if(!parent||!permission(child,'read')||!permission(parent,'read')){add(surface,'p','This relationship is outside the admitted read scope.');return;}const actual=CVInteractionPlan.relatedGroups(r,runtime.view(child.id),runtime.view(parent.id));surface.dataset.relatedRecordCount=String(actual.actualChildCount);surface.dataset.relatedIdentityPreserved=String(actual.exactLocalChildIdentityRetained);
  const rowButton=(e,record)=>{const b=btn(recordName(e,record),()=>openRecord(e,record),'record');b.dataset.recordId=record.id;return b;};
  for(const group of actual.groups){const box=add(surface,'section','','related-group'),header=add(box,'div','','related-header');header.append(rowButton(parent,group.parent));add(header,'span',String(group.children.length)+' '+child.plural.toLowerCase(),'muted');if(!group.children.length)add(box,'p','No related local entries.','muted');for(const row of group.children)box.append(rowButton(child,row));}
  if(actual.unassigned.length){const box=add(surface,'section','','related-group');add(box,'h3','Unassigned');for(const row of actual.unassigned)box.append(rowButton(child,row));}if(!actual.groups.length&&!actual.unassigned.length)add(surface,'p','No local '+parent.plural.toLowerCase()+' or '+child.plural.toLowerCase()+' yet.','muted');}
 function overview(e,main){const field=e.operations.find(a=>a.op==='aggregate')?.fieldId||e.fields.find(f=>f.type==='enum')?.id||null,result=runtime.aggregate(e.id,field),box=add(main,'section','','surface summary');box.dataset.taskSurface='aggregate';if(!result){add(box,'p','This aggregate operation is unavailable.');return;}
  const total=add(box,'div','','measure');add(total,'span',e.plural+' in this local workspace');add(total,'strong',String(result.recordCount));
  if(result.numericSum!==null){const x=add(box,'div','','measure');add(x,'span','Sum of '+e.fields.find(f=>f.id===field).label);add(x,'strong',String(result.numericSum));}
  if(result.groups.length){const bars=add(box,'div','','bars');for(const g of result.groups){const row=add(bars,'div','','bar-row');add(row,'span',g.value);const bar=add(row,'div','','bar');bar.setAttribute('aria-label',g.value+': '+g.count);const fill=add(bar,'span');fill.style.width=100*g.count/Math.max(1,result.recordCount)+'%';add(row,'strong',String(g.count));}}
 }
 function evidence(main){
  const d=add(main,'details','','evidence');add(d,'summary','Design and interaction evidence');add(d,'p',model.requirements.length+' source-linked / inferred requirements · '+model.routes.length+' derived views · '+model.unresolved.length+' unresolved requirements.');
  if(model.unresolved.length)add(d,'pre',JSON.stringify(model.unresolved,null,2));
  add(d,'pre',JSON.stringify({routes:model.routes,components:model.components,requirements:model.requirements,reference:model.style.appearance},null,2));
  const buttons=add(d,'div','','actions');
  const density=add(d,'select');density.setAttribute('aria-label','Presentation density');for(const[v,t]of [['auto','Objective-derived density'],['balanced','Balanced density'],['compact','Compact density'],['spacious','Spacious density']]){const n=add(density,'option',t);n.value=v;}density.value=designDensityOverride||'auto';density.onchange=()=>{const explicit=model.style.sourceAttributeConstraints?.find(r=>r.domain==='density'&&r.polarity==='require');if(explicit&&density.value!=='auto'&&density.value!==explicit.value){sessionError='This conflicts with the original explicit density objective.';density.value=designDensityOverride||'auto';return;}designDensityOverride=density.value==='auto'?null:density.value;lastLayoutKey='';inspect();};

  buttons.append(btn('Save design graph',()=>download(JSON.stringify({schema:'asterion.control.derived-local-interface/1',originalObjective:model.originalObjective,originalSource:model.source,graph:model,editableDesignIdentity:designIdentity,actualResponsiveLayoutEvidence:layoutEvidence},null,2),'application/json','control-interface-design.json')));
  buttons.append(btn('Export current interface review package',()=>CVRenderReviewPackage.save(q,'interaction-design',{dom:app,program:{originalDerivedModel:model,currentRoute:runtime.state.route,designIdentity,sourceControlSignature:layoutEvidence?.selectedActualLayout?.sourceControlSignaturePreserved},producerEvidence:layoutEvidence||{}}).catch(e=>{sessionError=e.message;})));
  if(model.entities.some(e=>permission(e,'export')))buttons.append(btn('Export permitted local data',()=>{const data=Object.fromEntries(model.entities.filter(e=>permission(e,'export')).map(e=>[e.id,runtime.state.records[e.id]]));download(JSON.stringify(data,null,2),'application/json','control-interface-data.json');}));
 }
 function download(text,type,name){const u=URL.createObjectURL(new Blob([text],{type})),a=h('a');a.href=u;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(u),1500);}
 function inspect(){
  const width=Math.floor(app.getBoundingClientRect().width),key=JSON.stringify([width,runtime.state.revision,runtime.state.route,editing,designDensityOverride]);if(lastLayoutKey!==key){lastLayoutKey=key;designIdentity=CVDesignIdentity.derive(q,{kind:'interface',title:model.title,dark:model.style.theme==='dark',density:model.style.density,densityOverride:designDensityOverride});layoutEvidence=CVAdaptiveLayout.optimize(app,model,designIdentity);}
  const boundary=app.getBoundingClientRect(),issues=[],controls=[...app.querySelectorAll('button,input,select,textarea')].filter(n=>n.getClientRects().length);
  for(const c of controls){const b=c.getBoundingClientRect();if(b.width<0.5||b.height<0.5)issues.push('Non-visible interactive control: '+(c.textContent||c.name));if(!c.textContent.trim()&&!c.name&&!c.getAttribute('aria-label')&&!c.placeholder)issues.push('Unlabelled interactive control');}
  const overflow=app.scrollWidth>Math.ceil(boundary.width)+2;
  const navBindings=[...app.querySelectorAll('.nav [data-route]')].map(n=>{const b=n.getBoundingClientRect();return{id:n.dataset.route,visible:b.width>0&&b.height>0&&b.right<=boundary.right+1,position:b.top*10000+b.left,prominence:n.getAttribute('aria-current')==='page'};});const presentation=model.presentation?CVSemanticPresentation.evaluate(model.presentation,navBindings):null;
  const taskCoverage=model.taskComposition?CVInteractionPlan.assess(model.taskComposition,{routeIds:navBindings.filter(v=>v.visible).map(v=>v.id),activeRoute:runtime.state.route,surfaceRole:app.querySelector('[data-task-surface]')?.dataset.taskSurface}):null;
  const report={kind:'objective-derived-local-interface',originalObjective:q.brief,originalSource:q.source.prose,intentInterpretation:model.state,
   requirements:model.requirements,unresolvedRequirements:model.unresolved,derivedEntities:model.entities,derivedRoutes:model.routes,derivedComponents:model.components,visualPolicy:model.style,editableDesignIdentity:designIdentity,actualResponsiveLayoutEvidence:layoutEvidence,semanticPresentationPlan:model.presentation,actualSemanticPresentationEvidence:presentation,objectiveTaskComposition:model.taskComposition,actualSemanticTaskCoverage:taskCoverage,
   actualDomObserved:true,viewport:[Math.round(boundary.width),innerHeight],interactiveControls:controls.length,layoutIssues:issues,horizontalOverflow:overflow,
   localStateRevision:runtime.state.revision,actualRecordCount:Object.values(runtime.state.records).reduce((n,r)=>n+r.length,0),latestLocalActionReceipt:lastReceipt,
   sourceRecordsSynthesized:0,externalEffectsExecuted:false,professionalQualityEstablished:false,passMeasuredConstraints:!overflow&&!issues.length&&(layoutEvidence?.selectedActualLayout?.passMeasuredConstraints??false)&&!designIdentity?.unresolvedStyleConflicts?.length,objectiveFulfillmentEstablished:false};
  emit('control-visual-rendered',report);
 }
 function render(){
  const r=route(),e=entity(),s=runtime.state;lastLayoutKey='';app.replaceChildren();
  const head=add(app,'header','','apphead'),brand=add(head,'div','','brand'),mark=add(brand,'div','','brand-mark');mark.setAttribute('aria-hidden','true');const title=add(brand,'div');add(title,'h1',model.title,'brand-title');add(title,'p','Local interactive workspace','caption');
  const top=add(head,'div','','actions');if(runtime.canBack)top.append(btn('Back',()=>{editing=null;action({kind:'back'});}));const undo=btn('Undo',()=>{editing=null;action({kind:'undo'});});undo.disabled=!runtime.canUndo;top.append(undo);
  const frame=add(app,'div','','frame'),nav=add(frame,'nav','','nav');nav.setAttribute('aria-label','Derived workspace views');for(const v of model.routes){const b=btn(v.label,()=>navigate(v));b.dataset.route=v.id;b.setAttribute('aria-current',v.id===r.id?'page':'false');nav.append(b);}
  const main=add(frame,'main','','main'),ph=add(main,'div','','pagehead'),heading=add(ph,'div');add(heading,'h2',r.label);add(heading,'p',r.role==='aggregate'?'Computed from local entries, not example metrics.':s.records[e.id].length+' local '+(s.records[e.id].length===1?e.name.toLowerCase():e.plural.toLowerCase()),'muted');
  if(r.role==='collection'&&permission(e,'create')){const a=add(ph,'div','','actions');a.append(btn('New '+e.name.toLowerCase(),()=>startEdit(e),'primary'));}
  const status=add(main,'p',sessionError||(!lastReceipt?'':lastReceipt.kind==='create'?'Local item created.':lastReceipt.kind==='update'?'Local changes saved.':lastReceipt.kind==='remove'?'Local item removed.':lastReceipt.kind==='undo'?'Previous local change restored.':''),'receipt'+(sessionError?' error':''));status.setAttribute('role','status');
  if(r.role==='aggregate')overview(e,main);else if(r.role==='relationship')relationSurface(r,main);else if(r.role==='capture'){const panel=form(e,null);panel.dataset.taskSurface='capture';main.append(panel);}else{
   toolbar(e,main);const row=s.records[e.id].find(v=>v.id===s.selected),edit=editing?.entity===e.id,showDetail=!!row&&!edit;
   const work=add(main,'div','','work'+(edit||showDetail?' has-editor':'')),surface=add(work,'section','','surface');surface.dataset.workingSurface=e.id;surface.dataset.taskSurface='collection';
   if(edit)work.append(form(e,editing.id?s.records[e.id].find(v=>v.id===editing.id):null));else if(showDetail)work.append(detail(e,row));
   renderWorkingSurface(e);
  }
  evidence(main);requestAnimationFrame(inspect);
 }
 render();new ResizeObserver(()=>requestAnimationFrame(inspect)).observe(app);
})();
