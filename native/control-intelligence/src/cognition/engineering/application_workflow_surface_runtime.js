/* Reusable rendering primitives. Per-application component functions and
 * the state/navigation structure are compiled by the native source planner.
 * A primitive never directly executes a source command. */
const surfaceSelections=new Map(),surfaceFilters=new Map();
function localSurfaceButton(text,action){const b=el('button',text);b.type='button';b.onclick=action;return b;}
function resultPointer(value,path){if(typeof path!=='string')return undefined;if(path==='')return value;if(!path.startsWith('/'))return undefined;let v=value;for(const raw of path.slice(1).split('/')){const key=raw.replaceAll('~1','/').replaceAll('~0','~');if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))return undefined;v=v[key];}return v;}

function sourcePretty(value){
 if(value===null)return 'None';
 if(value===undefined)return 'Not available';
 if(typeof value==='boolean')return value?'Yes':'No';
 if(typeof value==='string')return value;
 if(typeof value==='object')return Array.isArray(value)?String(value.length)+' entries':String(Object.keys(value).length)+' fields';
 return String(value);
}
function rowTitle(row,surface){const field=surface.displayRoles?.titleField;return field&&row&&Object.hasOwn(row,field)?sourcePretty(row[field]):'Record';}
function rowIdentity(row,surface,index){return surface.identityField&&row&&Object.hasOwn(row,surface.identityField)?JSON.stringify(row[surface.identityField]):'record-index-'+index;}
function sourcePrimaryRoute(){const id=typeof compiledStateWorkspace!=='undefined'?compiledStateWorkspace.actualPrimaryWorkspaceRoute:compiledStateNavigation?.actualPrimaryStateRoute;return routes.some(r=>r.id===id)?id:'state';}
function visibleSourceRoutes(){
 if(plan.runtimeMode!=='state'||!compiledStateNavigation?.actualOrderedPrimaryStateRoutes?.length)return routes;
 const order=['input',...compiledStateNavigation.actualOrderedPrimaryStateRoutes,'source-action-library','history','goal-preview','state'];
 const visible=[];
 for(const id of order){const r=routes.find(x=>x.id===id);if(r&&!visible.includes(r))visible.push(r);}
 // Unassociated source routes are retained, but contextual command routes
 // are reached from object actions or the action library.
 for(const r of routes){if(!r.command&&!visible.includes(r))visible.push(r);}
 return visible;
}
function openSourceCommand(command,fields=null){
 const route=routes.find(r=>r.command===command);if(!route)return;
 rowPrefill=fields&&Object.keys(fields).length?{route:route.id,fields}:null;
 navigate(route.id);
}
function currentSourceRowArgs(action,row){
 const pairs=[];
 for(const b of action.actualSourceRowArgumentBindings||[]){
  if(row&&Object.hasOwn(row,b.selectedOriginalField))pairs.push([b.argument,row[b.selectedOriginalField]]);
 }
 return Object.fromEntries(pairs);
}
function sourceActionButton(action,row){
 const button=btn(action.title||label(action.command),()=>openSourceCommand(action.command,currentSourceRowArgs(action,row)));
 button.classList.add('surface-action');return button;
}
function contextualActions(surface,row,container){
 const actions=(surface.actions||[]).filter(a=>a.kind!=='collection-bulk'&&a.actualSourceRowArgumentBindings?.length);
 if(!actions.length)return;
 const category=surface.actualLifecycleModel?.actualLifecycleCategoryField;
 const observed=(a)=>category&&Array.isArray(a.actualObservedPreTransitionCategories)&&a.actualObservedPreTransitionCategories.some(v=>JSON.stringify(v)===JSON.stringify(row?.[category]));
 const preferred=actions.filter(observed),remaining=actions.filter(a=>!observed(a));
 const wrap=el('div');wrap.className='surface-actions';
 for(const a of preferred.length?preferred:remaining)wrap.append(sourceActionButton(a,row));
 if(preferred.length&&remaining.length){const other=el('details');other.append(el('summary','Other source actions'));const group=el('div');group.className='surface-actions';for(const a of remaining)group.append(sourceActionButton(a,row));other.append(group);wrap.append(other);}
 container.append(wrap);
}
function collectionActions(surface,container){
 const actions=surface.actions||[];
 const preferred=actions.filter(a=>a.kind==='create-record'||a.kind==='collection-bulk');
 const others=actions.filter(a=>!preferred.includes(a)&&!a.actualSourceRowArgumentBindings?.length);
 const bar=el('div');bar.className='surface-collection-actions';
 for(const a of preferred){const b=sourceActionButton(a,null);if(a.kind==='create-record')b.classList.add('surface-primary');bar.append(b);}
 if(others.length){const detail=el('details');detail.append(el('summary','Other available actions'));const group=el('div');group.className='surface-actions';for(const a of others)group.append(sourceActionButton(a,null));detail.append(group);bar.append(detail);}
 if(bar.childElementCount)container.append(bar);
}
function fieldCards(row,fields){
 const out=el('dl');out.className='surface-fields';
 for(const key of fields){if(!row||!Object.hasOwn(row,key))continue;const dt=el('dt',label(key)),dd=el('dd',sourcePretty(row[key]));out.append(dt,dd);}
 return out;
}
function sourceDetailCard(view,row,surface){
 const detail=el('article');detail.className='surface-detail';
 detail.append(el('h3',rowTitle(row,surface)));
 detail.append(fieldCards(row,surface.displayRoles?.detailFields||Object.keys(row||{})));
 for(const key of surface.displayRoles?.detailFields||[]){const value=row?.[key];if(value&&typeof value==='object'){
  const nested=el('details');nested.append(el('summary','View '+label(key)),show(key,value));detail.append(nested);
 }}
 contextualActions(surface,row,detail);return detail;
}
function sourceSummaryCard(view,row,surface,index,openDetails){
 const card=el('article');card.className='surface-record';
 const h=el('h3',rowTitle(row,surface));card.append(h);
 const fields=(surface.displayRoles?.summaryFields||[]).filter(k=>k!==surface.displayRoles?.titleField);
 card.append(fieldCards(row,fields));
 if(openDetails){const details=localSurfaceButton('Details',()=>openDetails(row,index));details.classList.add('surface-secondary');card.append(details);}
 contextualActions(surface,row,card);return card;
}
function searchableRows(view,state,content,onChange){
 const key=view.viewId||view.actualStateSlot,initial=surfaceFilters.get(key)||'';
 const input=el('input');input.type='search';input.placeholder='Find in '+label(view.title).toLowerCase();input.value=initial;
 const count=el('span');count.className='surface-count';
 const bar=el('div');bar.className='surface-search';bar.append(input,count);content.append(bar);
 const update=()=>{const text=input.value.trim().toLocaleLowerCase();surfaceFilters.set(key,input.value);
  const items=state.map((row,index)=>({row,index})).filter(x=>!text||JSON.stringify(x.row).toLocaleLowerCase().includes(text));
  count.textContent=items.length+' of '+state.length+' records';onChange(items);};
 input.oninput=update;update();
}
function renderRecordGrid(view,state,ctx,surface){
 if(!Array.isArray(state)){ctx.content.append(show(view.title,state));return;}
 collectionActions(surface,ctx.content);
 const gallery=el('div');gallery.className='surface-record-grid';let shown=40;
 const footer=el('div');footer.className='surface-pagination';
 function draw(items){gallery.replaceChildren();footer.replaceChildren();
  for(const entry of items.slice(0,shown)){
   const card=sourceSummaryCard(view,entry.row,surface,entry.index,(row)=>{
    const detail=sourceDetailCard(view,row,surface);const close=localSurfaceButton('Close details',()=>detail.remove());detail.prepend(close);card.after(detail);
   });gallery.append(card);
  }
  if(items.length>shown)footer.append(localSurfaceButton('Show more records',()=>{shown+=40;draw(items);}));
  if(!items.length)gallery.append(el('p','No matching records.'));
 }
 searchableRows(view,state,ctx.content,draw);ctx.content.append(gallery,footer);
}
function renderMasterDetail(view,state,ctx,surface){
 if(!Array.isArray(state)){ctx.content.append(show(view.title,state));return;}
 collectionActions(surface,ctx.content);
 const workspace=el('div');workspace.className='surface-master-detail';const list=el('div'),detail=el('section');list.className='surface-record-list';detail.className='surface-detail-pane';
 workspace.append(list,detail);
 const id=view.viewId||view.actualStateSlot;let selected=surfaceSelections.get(id),visible=[],shown=70;
 function display(items){visible=items;list.replaceChildren();detail.replaceChildren();if(!items.length){list.append(el('p','No matching records.'));return;}
  let active=items.find(r=>rowIdentity(r.row,surface,r.index)===selected)||items[0];selected=rowIdentity(active.row,surface,active.index);surfaceSelections.set(id,selected);
  const displayed=items.slice(0,shown);if(!displayed.includes(active))displayed.push(active);
  for(const entry of displayed){
   const key=rowIdentity(entry.row,surface,entry.index),button=el('button',rowTitle(entry.row,surface));button.type='button';button.className='surface-record-selector';if(key===selected)button.setAttribute('aria-pressed','true');
   const summary=el('small',(surface.displayRoles?.summaryFields||[]).filter(k=>k!==surface.displayRoles?.titleField).map(k=>sourcePretty(entry.row?.[k])).join(' · '));button.append(summary);
   button.onclick=()=>{selected=key;surfaceSelections.set(id,key);display(visible);};list.append(button);
  }
  if(items.length>shown)list.append(localSurfaceButton('Show more records',()=>{shown+=70;display(visible);}));
  detail.append(sourceDetailCard(view,active.row,surface));
 }
 searchableRows(view,state,ctx.content,display);ctx.content.append(workspace);
}
function renderLifecycleBoard(view,state,ctx,surface){
 if(!Array.isArray(state)){ctx.content.append(show(view.title,state));return;}
 collectionActions(surface,ctx.content);
 const model=surface.actualLifecycleModel,category=model?.actualLifecycleCategoryField;
 if(!category){renderRecordGrid(view,state,ctx,surface);return;}
 const board=el('div');board.className='surface-lifecycle-board';
 const detail=el('section');detail.className='surface-board-detail';
 function draw(items){board.replaceChildren();detail.replaceChildren();
  const lanes=new Map();
  for(const value of model.actualObservedCategoryValues||[])lanes.set(JSON.stringify(value),{value,rows:[]});
  for(const entry of items){const value=entry.row?.[category]??null,key=JSON.stringify(value);if(!lanes.has(key))lanes.set(key,{value,rows:[]});lanes.get(key).rows.push(entry);}
  for(const [key,lane] of lanes){const column=el('section');column.className='surface-lifecycle-lane';column.setAttribute('aria-label',sourcePretty(lane.value));const title=el('div');title.className='surface-lane-title';title.append(el('h3',sourcePretty(lane.value)),el('span',String(lane.rows.length)));column.append(title);
   let count=25;const cards=el('div');cards.className='surface-lane-cards';const more=el('div');
   function showRows(){cards.replaceChildren();more.replaceChildren();for(const entry of lane.rows.slice(0,count)){cards.append(sourceSummaryCard(view,entry.row,surface,entry.index,row=>{detail.replaceChildren(sourceDetailCard(view,row,surface));detail.scrollIntoView({block:'nearest'});}));}
    if(lane.rows.length>count)more.append(localSurfaceButton('Show more',()=>{count+=25;showRows();}));}
   showRows();if(!lane.rows.length)cards.append(el('small','No records'));column.append(cards,more);board.append(column);
  }
 }
 searchableRows(view,state,ctx.content,draw);ctx.content.append(board,detail);
 const evidence=el('details');evidence.append(el('summary','Source workflow transitions'));
 for(const edge of model.actualSourceLifecycleTransitions||[]){const action=(surface.actions||[]).find(a=>a.command===edge.actualSourceCommand);const p=el('p',sourcePretty(edge.actualBeforeCategory)+' → '+sourcePretty(edge.actualAfterCategory)+' · '+(action?.title||label(edge.actualSourceCommand)));evidence.append(p);}
 ctx.content.append(evidence);
}
function renderStructuredDetail(view,state,ctx,surface){
 const card=el('article');card.className='surface-detail';card.append(el('h3',view.title));
 if(state&&typeof state==='object'&&!Array.isArray(state)){
  card.append(fieldCards(state,Object.keys(state)));
  for(const [k,v]of Object.entries(state)){if(v&&typeof v==='object'){const d=el('details');d.append(el('summary',label(k)),show(k,v));card.append(d);}}
 }else card.append(el('p',sourcePretty(state)));
 for(const a of surface.actions||[])card.append(sourceActionButton(a,null));
 ctx.content.append(card);
}
function renderValueTimeline(view,state,ctx,surface){
 const card=el('article');card.className='surface-detail';if(Array.isArray(state)){const list=el('ol');list.className='surface-value-timeline';let count=40;
  const more=el('div');function draw(){list.replaceChildren();more.replaceChildren();for(const value of state.slice(0,count)){const row=el('li');row.append(typeof value==='object'?show('Value',value):el('span',sourcePretty(value)));list.append(row);}if(state.length>count)more.append(localSurfaceButton('Show more values',()=>{count+=40;draw();}));}
  draw();card.append(el('p',state.length+' values'),list,more);
 }else card.append(show(view.title,state));
 for(const a of surface.actions||[])card.append(sourceActionButton(a,null));ctx.content.append(card);
}
function renderValueFocus(view,state,ctx,surface){
 const card=el('article');card.className='surface-value-focus';card.append(el('h3',view.title),el('strong',sourcePretty(state)));for(const a of surface.actions||[])card.append(sourceActionButton(a,null));ctx.content.append(card);
}
function renderActionLibrary(content){
 const section=el('div');section.className='surface-action-library';
 for(const route of routes.filter(r=>r.command)){
  const card=el('article');card.className='surface-record';card.append(el('h3',route.title));
  if(route.arguments?.fields){card.append(el('p',Object.keys(route.arguments.fields).map(label).join(' · ')||'No additional arguments'));}
  card.append(btn('Prepare '+route.title,()=>openSourceCommand(route.command)));section.append(card);
 }
 content.append(section);
}
function renderSourceNextSteps(content){
 const latest=[...(snapshot.history||[])].reverse().find(row=>row.phase==='completed'&&row.operation);
 if(!latest)return;
 const observed=(compiledStateNavigation?.actualCausalWorkflowNavigationLinks||[]).filter(r=>r.fromCommand===latest.operation);
 const byCommand=new Map(observed.map(item=>[item.toCommand,item]));
 for(const edge of compiledStateNavigation?.actualCanonicalSourceStateFlow||[]){
  if(!edge.actualOriginalProducerCommands?.includes(latest.operation))continue;
  for(const command of edge.actualOriginalConsumerCommands||[]){if(command===latest.operation||byCommand.has(command))continue;
   byCommand.set(command,{toCommand:command,fromCommand:latest.operation,actualOriginalSourcePrecedenceObserved:false,actualTypedPreviousResultArgumentBindings:[]});
  }
 }
 const choices=[...byCommand.values()];if(!choices.length)return;
 const card=el('section');card.className='surface-next-steps';card.append(el('h3','Related next operations'),el('p','Original source data dependencies and separately observed transitions. These are choices to review, not required or automatic actions.'));
 for(const next of choices){const route=routes.find(r=>r.command===next.toCommand);if(route){const fields={};for(const binding of next.actualOriginalSourcePrecedenceObserved===true?(next.actualTypedPreviousResultArgumentBindings||[]):[]){const value=resultPointer(latest.result,binding.originalPreviousResultPath);if(value!==undefined)fields[binding.argument]=value;}card.append(btn(route.title,()=>openSourceCommand(route.command,fields)));}}
 content.append(card);
}
function newSourceEventIdentity(){
 if(globalThis.crypto?.randomUUID)return crypto.randomUUID();
 if(globalThis.crypto?.getRandomValues){const bytes=crypto.getRandomValues(new Uint8Array(16));return Array.from(bytes,x=>x.toString(16).padStart(2,'0')).join('');}
 throw Error('A secure local event identity generator is unavailable.');
}
