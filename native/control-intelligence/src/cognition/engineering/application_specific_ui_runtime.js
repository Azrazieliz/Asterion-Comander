/* Low-level behavior primitives for the generated source-specific component
 * tree. The original component placement, inputs, source process and result
 * views are compiled into this application, not selected from a domain UI. */
const initialResponse=await fetch('/plan');
if(!initialResponse.ok)throw Error('Original application interface unavailable');
const {plan,token}=parseExactSourceJson(await initialResponse.text());
const composition=plan.actualSourceSpecificComposition;
if(!composition||plan.actualSourceSpecificCompositionIdentity!==expectedCompositionIdentity)throw Error('Original generated application layout identity changed');
let snapshot=null,job=null,busy=false,editVersion=0,submittedVersion=-1;
const mode=plan.runtimeMode, sourceForm=$('#source-specific-form'), statusNode=$('#status'), submitButton=$('#source-specific-submit'), formError=$('#source-form-error');
const sourceEditors=[];
function textValue(value){if(value===undefined)return 'Not present';if(value===null)return 'None';if(typeof value==='boolean')return value?'Yes':'No';return typeof value==='object'?JSON.stringify(value,null,2):String(value);}
function actualValue(value){const p=el('p',textValue(value));p.className=value===undefined?'source-value source-value-empty':'source-value';return p;}
function empty(message){const p=el('p',message);p.className='source-empty';return p;}
function scopedButton(title,fn,disabled=false){const button=el('button',title);button.type='button';button.disabled=disabled;button.addEventListener('click',async()=>{if(!busy){try{await fn();}catch(e){showError(e);}}});return button;}
function showError(error){statusNode.textContent='Original computation unavailable';formError.textContent=error?.message||String(error);}
function editChanged(){editVersion++;if(snapshot){$('#source-result-freshness').textContent=mode==='async'?'Edited values are not applied to the saved computation.':'Current edits have not been computed.';}}
function editableRecordTable(spec,name){
 const item=spec.items,columns=Object.entries(item.fields),box=el('div'),scroll=el('div'),table=el('table'),head=el('thead'),header=el('tr'),body=el('tbody'),entries=[];
 scroll.className='source-table-scroll';table.className='source-table source-editor-table';
 for(const [key] of columns){const th=el('th',label(key));th.scope='col';header.append(th);}
 const fixed=spec.length!==undefined;if(!fixed){const th=el('th','');th.scope='col';header.append(th);}head.append(header);table.append(head,body);scroll.append(table);box.append(scroll);
 const caption=el('caption',name);table.prepend(caption);
 function add(){const tr=el('tr'),controls=[];for(const [key,shape] of columns){const td=el('td'),control=field(shape,key);td.append(control.node);tr.append(td);controls.push([key,control]);}
  const itemEntry={tr,controls};entries.push(itemEntry);if(!fixed){const td=el('td'),remove=scopedButton('Remove row',async()=>{const at=entries.indexOf(itemEntry);if(at>=0)entries.splice(at,1);tr.remove();editChanged();});td.append(remove);tr.append(td);}body.append(tr);}
 if(fixed)for(let i=0;i<spec.length;i++)add();else{const plus=scopedButton('Add '+name.toLowerCase()+' row',async()=>{add();editChanged();});box.append(plus);}
 return {node:box,value:()=>entries.map(r=>({fields:Object.fromEntries(r.controls.map(([k,c])=>[k,c.value()]))}))};
}
function sourceEditor(spec,name){
 if(spec.kind==='array'&&spec.items?.kind==='record'&&!spec.items.additional&&!(spec.items.optionalFields||[]).length&&Object.keys(spec.items.fields||{}).length&&Object.values(spec.items.fields).every(s=>['integer','unsignedInteger','number','boolean','string','null'].includes(s.kind)))return editableRecordTable(spec,name);
 return field(spec,name);
}
for(const group of composition.actualOriginalInputEditGroups){for(const role of group.roles){
 const slot=document.getElementById(role.id);if(!slot)throw Error('Generated original input component missing');
 const editor=sourceEditor(role.shape,role.label);
 let include=null;if(role.optional){const wrapper=el('label','Provide '+role.label),checkbox=el('input');wrapper.className='source-optional';checkbox.type='checkbox';wrapper.prepend(checkbox);slot.append(wrapper);const region=el('fieldset');region.disabled=true;region.hidden=true;region.append(editor.node);slot.append(region);checkbox.onchange=()=>{region.disabled=!checkbox.checked;region.hidden=!checkbox.checked;editChanged();};include=checkbox;}else slot.append(editor.node);
 sourceEditors.push({role,editor,include});
}}
sourceForm.addEventListener('input',editChanged);
function typedInput(){
 if(plan.publicInput.kind!=='record'){if(sourceEditors.length!==1)throw Error('Exact original scalar source boundary changed');return sourceEditors[0].editor.value();}
 const fields=Object.fromEntries(sourceEditors.filter(e=>!e.include||e.include.checked).map(e=>[e.role.key,e.editor.value()]));
 return plan.publicInput.additional?{fields,additional:$('#source-additional-fields').value}:{fields};
}
function compareActual(a,z,shape){
 if(a===undefined||a===null)return z===undefined||z===null?0:1;if(z===undefined||z===null)return -1;
 if(shape?.kind==='integer'||shape?.kind==='unsignedInteger'){try{const x=BigInt(a),y=BigInt(z);return x<y?-1:x>y?1:0;}catch{}}
 if(shape?.kind==='number'){const x=Number(a),y=Number(z);if(Number.isFinite(x)&&Number.isFinite(y))return x<y?-1:x>y?1:0;}
 return textValue(a).localeCompare(textValue(z));
}
function actualRecordDetail(value,shape,depth=0){
 const box=el('section');if(depth>=10){const pre=el('pre',textValue(value));box.append(pre);return box;}
 if(value===null||typeof value!=='object'||Array.isArray(value)){box.append(renderSourceValue(value,shape,depth+1));return box;}
 const declared=shape?.fields||{},keys=[...new Set([...Object.keys(declared),...Object.keys(value)])],facts=el('dl');facts.className='source-facts';
 for(const key of keys){if(!Object.hasOwn(value,key))continue;const x=value[key],t=declared[key];
  if(x===null||typeof x!=='object'){const row=el('div');row.append(el('dt',label(key)),el('dd',textValue(x)));facts.append(row);}
  else{const details=el('details');details.append(el('summary',label(key)),renderSourceValue(x,t,depth+1));facts.append(details);}
 }box.append(facts);if(!keys.length)box.append(empty('Empty original record.'));return box;
}
function recordExplorer(values,shape){
 const container=el('section'),toolbar=el('div'),search=el('input'),count=el('span'),scroller=el('div'),table=el('table'),head=el('thead'),body=el('tbody'),pager=el('div'),detail=el('section');
 toolbar.className='source-table-controls';pager.className='source-table-controls';scroller.className='source-table-scroll';table.className='source-table';detail.className='source-detail';
 search.placeholder='Find in returned records';search.setAttribute('aria-label','Find in returned records');search.type='search';toolbar.append(search,count);
 const declared=shape?.items?.fields||{},cols=[...new Set([...Object.keys(declared),...values.flatMap(r=>Object.keys(r))])];let order=null,direction=1,page=0;const pageSize=50;
 const rowHead=el('tr');for(const key of cols){const th=el('th'),sort=scopedButton(label(key),async()=>{direction=order===key?-direction:1;order=key;page=0;update();});th.scope='col';th.append(sort);rowHead.append(th);}const detailHead=el('th','Details');detailHead.scope='col';rowHead.append(detailHead);head.append(rowHead);table.append(head,body);scroller.append(table);container.append(toolbar,scroller,pager,detail);
 function update(){const term=search.value.trim().toLocaleLowerCase();let filtered=values.map((value,index)=>({value,index})).filter(r=>!term||cols.some(k=>textValue(r.value[k]).toLocaleLowerCase().includes(term)));if(order!==null)filtered=filtered.sort((a,z)=>direction*compareActual(a.value[order],z.value[order],declared[order])||a.index-z.index);
  const pages=Math.max(1,Math.ceil(filtered.length/pageSize));page=Math.max(0,Math.min(page,pages-1));count.textContent=filtered.length+' of '+values.length+' records';body.replaceChildren();
  for(const entry of filtered.slice(page*pageSize,(page+1)*pageSize)){const tr=el('tr');for(const key of cols){const td=el('td');const x=entry.value[key];td.textContent=x!==null&&typeof x==='object'?(Array.isArray(x)?x.length+' items':'Structured value'):textValue(x);tr.append(td);}const td=el('td'),open=scopedButton('Inspect',async()=>{detail.replaceChildren(actualRecordDetail(entry.value,shape?.items));detail.setAttribute('aria-label','Selected actual source record '+(entry.index+1));detail.setAttribute('tabindex','-1');detail.focus();});td.append(open);tr.append(td);body.append(tr);}
  pager.replaceChildren(scopedButton('Previous',async()=>{page--;update();},page===0),el('span','Page '+(page+1)+' of '+pages),scopedButton('Next',async()=>{page++;update();},page+1===pages));
  if(!filtered.length){const tr=el('tr'),td=el('td','No matching records.');td.colSpan=cols.length+1;tr.append(td);body.append(tr);}
 }
 search.oninput=()=>{page=0;update();};update();return container;
}
function orderedValues(values,shape,depth=0){
 const box=el('div'),area=el('ol'),pager=el('div');pager.className='source-table-controls';const pageSize=50;let page=0;
 function render(){const pages=Math.max(1,Math.ceil(values.length/pageSize));page=Math.min(pages-1,Math.max(0,page));area.start=page*pageSize+1;area.replaceChildren();for(const x of values.slice(page*pageSize,(page+1)*pageSize)){const li=el('li');li.append(renderSourceValue(x,shape?.items,depth+1));area.append(li);}pager.replaceChildren(scopedButton('Previous',async()=>{page--;render();},page===0),el('span',values.length+' entries · '+(page+1)+' / '+pages),scopedButton('Next',async()=>{page++;render();},page+1===pages));}
 box.append(area,pager);render();return box;
}
function renderSourceValue(value,shape,depth=0){
 if(value===undefined||value===null||typeof value!=='object')return actualValue(value);
 if(depth>=10){const details=el('details');details.append(el('summary','Expand exact structured result'),el('pre',textValue(value)));return details;}
 if(Array.isArray(value)){if(!value.length)return empty('No returned entries.');if(value.every(r=>r!==null&&typeof r==='object'&&!Array.isArray(r)))return recordExplorer(value,shape);return orderedValues(value,shape,depth);}
 return actualRecordDetail(value,shape,depth+1);
}
const SVG_NS='http://www.w3.org/2000/svg';
function svg(tag,attrs={},text){const node=document.createElementNS(SVG_NS,tag);for(const [key,val]of Object.entries(attrs))node.setAttribute(key,String(val));if(text!==undefined)node.textContent=text;return node;}
function numericVisual(values,shape){
 const box=el('section');if(!values.length){box.append(empty('No numeric values returned.'));return box;}
 let minimum=Infinity,maximum=-Infinity,valid=true,approximate=false;const numbers=values.map(v=>{const x=Number(v);if(!Number.isFinite(x))valid=false;if(typeof v==='string'&&/^-?\d+$/.test(v)&&!Number.isSafeInteger(x))approximate=true;minimum=Math.min(minimum,x);maximum=Math.max(maximum,x);return x;});
 if(valid){const picture=svg('svg',{viewBox:'0 0 640 230',class:'source-chart',role:'img','aria-label':'Ordered original numeric result values'});picture.append(svg('line',{x1:42,y1:195,x2:612,y2:195,stroke:'currentColor','stroke-opacity':'.35'}),svg('line',{x1:42,y1:20,x2:42,y2:195,stroke:'currentColor','stroke-opacity':'.35'}));const span=maximum-minimum||1;
  if(Number.isFinite(span)){const step=Math.max(1,Math.ceil(numbers.length/1200)),points=[];for(let i=0;i<numbers.length;i+=step){const px=42+570*i/Math.max(1,numbers.length-1),py=195-165*(numbers[i]-minimum)/span;points.push(px+','+py);}if((numbers.length-1)%step!==0){points.push('612,'+(195-165*(numbers[numbers.length-1]-minimum)/span));}if(points.length===1){const [x,y]=points[0].split(',');picture.append(svg('circle',{cx:x,cy:y,r:4,fill:'var(--workspace-accent)'}));}else picture.append(svg('polyline',{points:points.join(' '),fill:'none',stroke:'var(--workspace-accent)','stroke-width':2.5,'stroke-linejoin':'round','stroke-linecap':'round'}));picture.append(svg('text',{x:42,y:12,fill:'currentColor','font-size':11},'Max '+String(maximum)),svg('text',{x:42,y:212,fill:'currentColor','font-size':11},'Min '+String(minimum)));box.append(picture);if(step>1||approximate)box.append(empty('Visual scale is approximate'+(step>1?'; showing sampled positions':'')+'. Exact source values are available below.'));}
  else box.append(empty('Visual scale exceeds finite display precision. Exact values are retained.'));
 }else box.append(empty('The result cannot be mapped to a finite numeric display. Exact source data is retained.'));
 const detail=el('details');detail.append(el('summary','Inspect exact ordered values'),orderedValues(values,shape));box.append(detail);return box;
}
function relationGraph(value,spec){
 const area=el('div'),nodes=value?.[spec.nodeCollection],edges=value?.[spec.edgeCollection];
 if(!Array.isArray(nodes)||!Array.isArray(edges)){area.append(empty('Original relationship collections were not returned.'));return area;}
 const ids=new Map(),identity=x=>typeof x==='string'||typeof x==='number'&&Number.isFinite(x)?JSON.stringify(x):null;for(const n of nodes){if(!n||!Object.hasOwn(n,spec.identityField)){area.append(empty('Original node identity is unresolved; exact records remain available.'));return area;}const key=identity(n[spec.identityField]);if(key===null||ids.has(key)){area.append(empty('Competing node identities prevent a reliable relationship diagram.'));return area;}ids.set(key,n);}
 const forward=new Map(),reverse=new Map();for(const key of ids.keys()){forward.set(key,[]);reverse.set(key,[]);}const links=[];
 for(const e of edges){if(!e||!Object.hasOwn(e,spec.sourceField)||!Object.hasOwn(e,spec.targetField)){area.append(empty('A returned relationship has no complete endpoint.'));return area;}const a=identity(e[spec.sourceField]),z=identity(e[spec.targetField]);if(!ids.has(a)||!ids.has(z)){area.append(empty('A relationship refers to an unavailable original node. Exact edge data remains available.'));return area;}forward.get(a).push(z);reverse.get(z).push(a);links.push([a,z]);}
 // Iterative SCC condensation: preserve directed cycles and compute an
 // ordering for the actual returned relation, not the lexical names alone.
 const seen=new Set(),finish=[];for(const key of ids.keys()){if(seen.has(key))continue;seen.add(key);const stack=[[key,0]];while(stack.length){const top=stack[stack.length-1],out=forward.get(top[0]);if(top[1]<out.length){const z=out[top[1]++];if(!seen.has(z)){seen.add(z);stack.push([z,0]);}}else{finish.push(top[0]);stack.pop();}}}
 const component=new Map(),members=[];for(const key of finish.reverse()){if(component.has(key))continue;const i=members.length,group=[],stack=[key];component.set(key,i);while(stack.length){const n=stack.pop();group.push(n);for(const z of reverse.get(n))if(!component.has(z)){component.set(z,i);stack.push(z);}}members.push(group);}
 const dag=members.map(()=>new Set()),degree=members.map(()=>0),layers=members.map(()=>0);for(const [a,z]of links){const x=component.get(a),y=component.get(z);if(x!==y&&!dag[x].has(y)){dag[x].add(y);degree[y]++;}}
 let pending=degree.map((n,i)=>n===0?i:null).filter(n=>n!==null);for(let at=0;at<pending.length;at++){const x=pending[at];for(const y of dag[x]){layers[y]=Math.max(layers[y],layers[x]+1);if(--degree[y]===0)pending.push(y);}}
 const bands=new Map();members.forEach((g,i)=>{const level=layers[i];if(!bands.has(level))bands.set(level,[]);for(const key of g)bands.get(level).push(key);});const position=new Map();let height=120,width=300;for(const [level,keys]of bands){keys.forEach((key,i)=>position.set(key,{x:32+level*220,y:32+i*64}));height=Math.max(height,80+keys.length*64);width=Math.max(width,220*(level+1)+36);}
 const picture=svg('svg',{class:'source-graph',width,height,viewBox:'0 0 '+width+' '+height,role:'img','aria-label':'Actual original node and relationship graph'}),defs=svg('defs'),arrow=svg('marker',{id:'source-graph-arrow',viewBox:'0 0 10 10',refX:9,refY:5,markerWidth:6,markerHeight:6,orient:'auto-start-reverse'});arrow.append(svg('path',{d:'M 0 0 L 10 5 L 0 10 z',class:'arrow'}));defs.append(arrow);picture.append(defs);
 for(const [a,z]of links){const x=position.get(a),y=position.get(z);let d;if(a===z)d='M '+(x.x+170)+' '+(x.y+20)+' c 55 -40 55 40 0 15';else if(x.x===y.x)d='M '+(x.x+170)+' '+(x.y+20)+' C '+(x.x+198)+' '+(x.y+20)+', '+(y.x+198)+' '+(y.y+20)+', '+(y.x+170)+' '+(y.y+20);else d='M '+(x.x+170)+' '+(x.y+20)+' C '+(x.x+190)+' '+(x.y+20)+', '+(y.x-20)+' '+(y.y+20)+', '+y.x+' '+(y.y+20);picture.append(svg('path',{d,class:'edge','marker-end':'url(#source-graph-arrow)'}));}
 for(const [key,p]of position){const data=ids.get(key),title=textValue(data[spec.displayField]??data[spec.identityField]),group=svg('g');group.append(svg('title',{},title+' · '+textValue(data[spec.identityField])),svg('rect',{x:p.x,y:p.y,width:170,height:40,rx:7,class:'node'}),svg('text',{x:p.x+9,y:p.y+25},title.length>25?title.slice(0,24)+'…':title));picture.append(group);}
 const scroll=el('div');scroll.className='source-graph-scroll';scroll.append(picture);area.append(el('p',ids.size+' original nodes · '+links.length+' original relationships'),scroll);return area;
}
function renderResults(){
 const info=$('#source-document-actions'),extra=$('#source-extra-results');info.replaceChildren();if(extra){extra.hidden=true;$('#source-extra-result-content').replaceChildren();}
 if(!snapshot||!Object.hasOwn(snapshot,'result')||(mode==='async'&&snapshot.jobStatus!=='completed')){
  for(const role of composition.actualOriginalResultComponents){const slot=document.getElementById(role.id);slot.className='source-empty';slot.replaceChildren(empty(mode==='async'?'Awaiting completion of this actual computation.':'Not computed yet.'));}
  const relation=$('#source-relationship-graph');if(relation)relation.replaceChildren(empty('Relationship view awaits the actual result.'));
  return;
 }
 const value=snapshot.result;
 for(const role of composition.actualOriginalResultComponents){const slot=document.getElementById(role.id);const actual=role.rootValue?value:value?.[role.key];slot.className='';slot.replaceChildren();if(role.presentation==='ordered-numeric-visual'&&Array.isArray(actual))slot.append(numericVisual(actual,role.shape));else slot.append(renderSourceValue(actual,role.shape));}
 if(extra&&value&&typeof value==='object'&&!Array.isArray(value)){const declared=new Set(Object.keys(plan.publicOutput.fields||{})),additional=Object.fromEntries(Object.entries(value).filter(([key])=>!declared.has(key)));if(Object.keys(additional).length){$('#source-extra-result-content').append(actualRecordDetail(additional,null));extra.hidden=false;}}
 const relation=composition.actualSourceDerivedRelationshipVisual;if(relation?.nodeCollection){$('#source-relationship-graph').replaceChildren(relationGraph(value,relation));}
 if(plan.actualSourceResultDocumentExport?.enabled&&typeof renderDocumentArtifactAction==='function')renderDocumentArtifactAction(info);
 $('#source-result-freshness').textContent=editVersion===submittedVersion?'Current computed result':'Result uses the submitted values.';
}
function setBusy(next){busy=next;submitButton.disabled=next;sourceForm.setAttribute('aria-busy',String(next));statusNode.textContent=next?'Computing original source…':statusNode.textContent;const actions=$('#source-job-actions');if(actions)for(const button of actions.querySelectorAll('button'))button.disabled=next||button.dataset.sourceDisabled==='true';}
async function request(action,data){
 setBusy(true);formError.textContent='';
 try{const response=await fetch('/operation/'+action,{method:'POST',headers:{'Content-Type':'application/json','X-Local-Application-Token':token},body:JSON.stringify(data)});const result=parseExactSourceJson(await response.text());if(!response.ok)throw Error(result.error||'Original source operation failed');snapshot=result;job=result.job||result.state?.job||(action==='inspect'?data.job:job);if(job&&mode==='async')localStorage.setItem('application-job-'+plan.identity,job);statusNode.textContent=result.jobStatus||result.status||'Source result available';return result;}
 finally{setBusy(false);}
}
function renderJob(){
 if(mode!=='async')return;const region=$('#source-job-actions'),id=$('#source-job-identity');if(!region||!id)return;region.replaceChildren();
 if(!snapshot||!job){id.textContent='No saved computation selected.';return;}
 id.textContent='Job '+job+' · revision '+textValue(snapshot.state?.revision);
 $('#source-job-id').value=job;
 const tasks=snapshot.state?.tasks||[];
 for(const stage of composition.actualOriginalCausalStageComponents){const spot=document.getElementById(stage.id);if(!spot)continue;const task=tasks.find(t=>String(t.stage)===String(stage.stage))||tasks[stage.stage];spot.textContent=task?label(task.phase)+(task.error?': '+textValue(task.error):''):'Waiting';spot.dataset.completed=String(task?.phase==='succeeded');}
 const ready=(snapshot.readyStages||[]).length>0,rev=String(snapshot.state?.revision);
 function action(title,run,disabled=false){const b=scopedButton(title,run,disabled);b.dataset.sourceDisabled=String(disabled);region.append(b);return b;}
 action('Refresh saved job',async()=>{await request('inspect',{job});renderJob();renderResults();});
 action('Process next ready step',async()=>{await request('run',{job,revision:rev});renderJob();renderResults();},!ready);
 if(plan.cancelAvailable){const cancel=action('Cancel saved job',async()=>{if(window.confirm('Cancel this computation job? Existing recorded state will remain available.')){await request('cancel',{job,revision:rev});renderJob();renderResults();}},snapshot.jobStatus!=='active');cancel.className='source-cancel';}
 if(snapshot.jobStatus!=='completed')$('#source-result-freshness').textContent='Awaiting actual completion of this saved job.';
}
sourceForm.addEventListener('submit',async event=>{event.preventDefault();if(busy||!sourceForm.reportValidity())return;const version=editVersion;try{await request('submit',{input:typedInput()});submittedVersion=version;renderJob();renderResults();}catch(error){showError(error);if(snapshot)$('#source-result-freshness').textContent='Previous successful output retained.';}});
if(mode==='async'){
 $('#source-job-reopen')?.addEventListener('submit',async event=>{event.preventDefault();if(busy)return;const requested=$('#source-job-id').value.trim();if(!requested)return;try{await request('inspect',{job:requested});job=snapshot.job||snapshot.state?.job||requested;submittedVersion=-1;renderJob();renderResults();}catch(error){showError(error);}});
 const saved=localStorage.getItem('application-job-'+plan.identity);if(saved){try{await request('inspect',{job:saved});job=snapshot.job||snapshot.state?.job||saved;renderJob();renderResults();}catch(error){job=null;showError(error);}}else renderJob();
}
