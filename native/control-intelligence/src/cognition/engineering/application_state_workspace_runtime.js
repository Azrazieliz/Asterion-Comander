/* The native compiler emits actual per-workspace and per-command functions
 * bound to the exact original graph. These rendering primitives cannot
 * change the source program, state ownership or transport authority. */
function stateRouteButton(id,text,child=false){
 const route=routes.find(r=>r.id===id);if(!route)return null;
 const n=btn(text||route.title,()=>navigate(id));if(child)n.className='state-nav-child';
 if(id===current)n.setAttribute('aria-current','page');
 return n;
}
function renderCompiledStateNavigation(nav){
 const addGroup=(title,rows)=>{const group=el('section');group.className='state-nav-group';group.append(el('h2',title));
  for(const entry of rows){const button=stateRouteButton(entry.id,entry.title,entry.child);if(button)group.append(button);}
  if(group.childElementCount>1)nav.append(group);
 };
 addGroup('Session',[{id:'input',title:session?'Change session':'Open session'}]);
 const currentWorkspace=compiledStateWorkspace.actualWorkspaceRoutes.find(w=>w.id===current||w.actualSourceStateViews.some(v=>v.route===current)||w.actualSourceCommands.some(c=>c.route===current));
 for(const w of compiledStateWorkspace.actualWorkspaceRoutes){
  const nested=w===currentWorkspace||compiledStateWorkspace.actualWorkspaceRoutes.length===1;
  addGroup(compiledStateWorkspace.actualWorkspaceRoutes.length===1?'Workspace':w.title,[{id:w.id,title:compiledStateWorkspace.actualWorkspaceRoutes.length===1?'Overview':w.title},...(nested?w.actualSourceStateViews.map(v=>({id:v.route,title:v.title,child:true})):[])]);
 }
 addGroup('Activity and tools',[{id:'history',title:'Activity'},{id:'goal-preview'},{id:'source-action-library',title:'All operations'},{id:'state',title:'Exact state'},{id:'result',title:'Latest result'}]);
}
function renderCompiledStateContent(route,content){
 const workspace=compiledStateWorkspaces[route.id];if(workspace){workspace(content);return true;}
 const command=compiledStateEditors[route.id];if(command){return command(route,content)===true;}
 return false;
}
function sourceValueSummary(value,shape){
 if(value===undefined||value===null)return value===null?'None':'Unavailable';
 if(Array.isArray(value))return String(value.length)+(shape?.items?.kind==='record'?' records':' entries');
 if(typeof value==='object')return String(Object.keys(value).length)+' fields';
 return sourcePretty(value);
}
function sourceStateContextCard(v,value,actionText='Open details'){
 const card=el('article');card.className='state-context-card';card.append(el('h4',v.title));
 const summary=el('div',sourceValueSummary(value,v.shape));summary.className='state-value';card.append(summary);
 if(value&&typeof value==='object'&&!Array.isArray(value)){
  const fields=Object.entries(v.shape?.fields||{}).filter(([,t])=>['integer','unsignedInteger','number','boolean','string'].includes(t.kind)).map(([k])=>k);
  // A short overview leaves the exact original values available in the
  // source view; it does not define or truncate the underlying state.
  if(fields.length)card.append(fieldCards(value,fields.slice(0,4)));
 }
 if(v.route){const b=stateRouteButton(v.route,actionText);if(b)card.append(b);}
 return card;
}
function workspaceCommandCard(c){
 const card=el('article');card.className='state-command-panel';card.append(el('h4',c.title));
 const reads=Object.values(c.actualStateReads||{}),writes=Object.keys(c.actualStateWrites||{});
 if(reads.length)card.append(el('p','Uses '+[...new Set(reads)].map(label).join(' · ')));
 if(writes.length)card.append(el('p','Produces '+writes.map(label).join(' · ')));
 else card.append(el('p','Read-only result; no source state replacement.'));
 card.append(btn('Open '+c.title,()=>openSourceCommand(c.command)));return card;
}
function renderStateWorkspace(content,workspace){
 const root=el('div');root.className='state-workspace state-'+workspace.layout;
 const intro=el('p',workspace.layout==='causal-workspace'?'Related source tasks are arranged by their typed data dependencies. These are navigation paths, not a mandatory execution order.':workspace.layout==='coordination-workspace'?'Related state resources and commands are shown together because their original source dataflow is interconnected.':workspace.layout==='collection-workspace'?'Open a source collection or record and its applicable operations.':'Current state and relevant typed source operations.');
 intro.className='state-workspace-intro';root.append(intro);
 const context=el('section'),grid=el('div');context.append(el('h3',workspace.actualSourceStateViews.length===1?workspace.actualSourceStateViews[0].title:'Current state'));grid.className='state-context-grid';
 for(const v of workspace.actualSourceStateViews)grid.append(sourceStateContextCard(v,snapshot.state?.[v.slot]));context.append(grid);
 const operations=el('section');operations.append(el('h3',workspace.layout==='causal-workspace'?'Related task flow':'Related operations'));
 if(workspace.layout==='causal-workspace'||workspace.layout==='coordination-workspace'){
  const sequence=el('div');sequence.className='state-flow-grid';
  for(const group of workspace.actualSourceCausalCommandGroups){const lane=el('article');lane.className='state-flow-card';
   lane.append(el('h4',group.actualRecurringCommandGroup?'Interdependent operations':'Source dependency group'));
   for(const c of group.commands)lane.append(btn(c.title,()=>openSourceCommand(c.command)));sequence.append(lane);
  }operations.append(sequence);
 }else{
  const commands=el('div');commands.className='state-command-grid';for(const c of workspace.actualSourceCommands)commands.append(workspaceCommandCard(c));operations.append(commands);
 }
 if(workspace.layout==='causal-workspace'){root.append(operations,context);}else root.append(context,operations);
 const graph=el('details');graph.className='state-graph-detail';graph.append(el('summary','How source resources connect'));
 for(const edge of workspace.actualCanonicalSourceStateFlow){
  const line=el('div');line.className='state-flow-edge';const producers=el('div'),consumers=el('div');
  producers.append(el('strong',edge.title));for(const c of edge.producerCommands)producers.append(el('p',c.title+' produces'));
  for(const c of edge.consumerCommands)consumers.append(el('p',c.title+' uses'));
  if(!edge.consumerCommands.length)consumers.append(el('p','No associated reader in the admitted source graph.'));
  const arrow=el('span','→');arrow.className='state-flow-plus';line.append(producers,arrow,consumers);graph.append(line);
 }
 root.append(graph);content.append(root);
}
function structuredSourceResult(value,shape,title){
 const wrap=el('section');wrap.append(el('h4',title));
 if(shape?.kind==='record'&&value&&typeof value==='object'&&!Array.isArray(value)){
  const grid=el('div');grid.className='state-result-grid';
  for(const [key,fieldShape] of Object.entries(shape.fields||{})){
   if(!Object.hasOwn(value,key))continue;const val=value[key];
   if(val!==null&&typeof val==='object')grid.append(structuredSourceResult(val,fieldShape,label(key)));
   else grid.append(show(key,val));
  }
  wrap.append(grid);return wrap;
 }
 if(shape?.kind==='array'&&shape.items?.kind==='record'&&Array.isArray(value)){
  const section=el('div');section.className='state-result-scroll';const table=el('table'),head=el('thead'),heading=el('tr'),body=el('tbody'),columns=Object.keys(shape.items.fields||{});
  for(const col of columns)heading.append(el('th',label(col)));head.append(heading);table.append(head,body);section.append(table);wrap.append(section);
  let count=40;const more=localSurfaceButton('Show more results',()=>{count+=40;draw();});
  const draw=()=>{body.replaceChildren();for(const row of value.slice(0,count)){const tr=el('tr');for(const col of columns){const val=row?.[col];tr.append(el('td',val&&typeof val==='object'?JSON.stringify(val):sourcePretty(val)));}body.append(tr);}more.hidden=count>=value.length;};
  wrap.append(el('p',value.length+' records'),more);draw();return wrap;
 }
 wrap.append(show(title,value));return wrap;
}
function renderStateCommandEditor(route,content,spec){
 // The exact operation route, argument shape and command identity all
 // survive source compilation. If any mismatch is found, the preserved
 // original command UI remains the only available route.
 if(route.command!==spec.command||JSON.stringify(route.arguments)!==JSON.stringify(spec.actualTypedArguments))return false;
 const root=el('div');root.className='state-command-editor';
 const editor=el('section'),review=el('section');review.className='state-preview-panel';
 editor.append(el('h3',spec.actualCommandNature==='read-only-query'?'Query inputs':spec.actualCommandNature==='new-state-producer'?'Create state value':'Operation inputs'));
 if(rowPrefill?.route===route.id){const note=el('p','Selected source values have been copied into this editor. Review and edit before using them.');note.className='state-edit-description';editor.append(note);}
 const controls=field(route.arguments,'Source arguments',rowPrefill?.route===route.id?rowPrefill.fields:undefined);
 const form=el('form');form.className='state-command-form';if(spec.presentation==='compact-typed-grid')form.classList.add('state-compact-fields');
 if(spec.presentation==='no-extra-arguments')form.append(el('p','This operation uses its original current state without additional input fields.'));
 // Preserve the original typed adapter encoding, including optional and
 // union choices. Hidden markup is never removed from the exact ABI.
 form.append(controls.node);
 const actions=el('div');actions.className='state-command-actions';
 const preview=el('button',spec.actualCommandNature==='read-only-query'?'Preview query result':'Preview result');preview.type='button';
 const submit=el('button','Queue operation');submit.type='submit';actions.append(preview,submit);form.append(actions);
 const description=el('p','A preview only computes against the current saved revision. A queued operation is processed separately in submission order and can see a later revision.');
 description.className='state-edit-description';form.append(description);editor.append(form);
 const currentContext=el('section');currentContext.append(el('h3','Source context'),el('p','Saved revision '+snapshot.version));
 const visited=new Set();for(const v of spec.actualCurrentStateReadRoles){if(visited.has(v.slot))continue;visited.add(v.slot);currentContext.append(sourceStateContextCard(v,snapshot.state?.[v.slot],'Open current state'));}
 if(!visited.size)currentContext.append(el('p','No prior state field is required by this source operation.'));
 if(spec.actualProposedStateWriteRoles.length){const target=el('section');target.append(el('h3','State result roles'));for(const v of spec.actualProposedStateWriteRoles){const line=el('p',v.title);target.append(line);}currentContext.append(target);}
 review.append(currentContext);
 const resultArea=el('section');resultArea.setAttribute('aria-live','polite');review.append(resultArea);
 let editEpoch=0;
 preview.onclick=async()=>{if(busy||!form.reportValidity())return;const epoch=editEpoch;try{
  const observed=await call('preview-event',{session,operation:route.command,arguments:controls.value()});const proposed=observed.preview;
  if(epoch!==editEpoch){resultArea.replaceChildren(el('p','Inputs changed while preview was running. Preview the current inputs again.'));return;}
  resultArea.replaceChildren(el('h3','Preview · revision '+proposed.revision),el('p','Not persisted.'),structuredSourceResult(proposed.result,spec.actualTypedResult,'Source result'));
  if(spec.actualProposedStateWriteRoles.length){const grid=el('div');grid.className='state-context-grid';
   for(const v of spec.actualProposedStateWriteRoles){const c=sourceStateContextCard({...v,route:null},proposed.proposedState?.[v.slot]);grid.append(c);}
   resultArea.append(el('h4','Proposed state values'),grid);
  }
  const exact=el('details');exact.append(el('summary','Review complete source result and proposed state'),show('Result',proposed.result),show('Proposed state',proposed.proposedState));resultArea.append(exact);
 }catch(e){resultArea.replaceChildren(el('p',e.message||'Source preview failed.'));}};
 // Editing the input invalidates the displayed preview; it never
 // invalidates or changes an already queued or committed original event.
 const invalidate=()=>{editEpoch++;resultArea.replaceChildren(el('p','Inputs changed. Preview again to inspect the new result.'));};
 form.addEventListener('input',invalidate);
 // Collection add/remove controls alter the encoded value without always
 // emitting a native input event.
 form.addEventListener('click',e=>{const target=e.target.closest?.('button');if(target&&target!==preview&&target!==submit&&controls.node.contains(target))invalidate();});
 form.onsubmit=async e=>{e.preventDefault();if(busy||!form.reportValidity())return;try{const eventIdentity=newSourceEventIdentity();await call('submit-event',{session,eventIdentity,operation:route.command,arguments:controls.value()});navigate('history');}catch(error){$('#status').textContent=error.message;}};
 root.append(editor,review);content.append(root);return true;
}
function renderCompiledStateSession(route,content){
 if(JSON.stringify(plan.stateContract.stateShape)!==JSON.stringify(compiledStateWorkspace.actualOriginalInitialStateShape))return false;
 const layout=el('div');layout.className='state-session-grid';
 const resume=el('section');resume.className='state-command-panel';resume.append(el('h3','Open existing workspace'));
 const saved=el('input');saved.value=session||'';saved.required=true;saved.placeholder='Existing session identity';const savedLabel=el('label','Existing session identity');savedLabel.append(saved);
 const resumeForm=el('form');const open=el('button','Open saved session');open.type='submit';resumeForm.append(savedLabel,open);resumeForm.onsubmit=async e=>{e.preventDefault();try{await call('inspect',{session:saved.value});navigate(sourcePrimaryRoute());}catch{}};
 resume.append(resumeForm,el('p','Open saved state, revisions and activity without creating or changing any source records.'));
 const create=el('section');create.className='state-command-panel';create.append(el('h3','Create a new workspace'),el('p','Supply the original initial state. No application data is invented.'));
 const name=el('input');name.required=true;name.placeholder='New session identity';const nameLabel=el('label','New session identity');nameLabel.append(name);
 const form=el('form'),control=field(compiledStateWorkspace.actualOriginalInitialStateShape,'Initial source state');const commit=el('button','Initialize workspace');commit.type='submit';
 form.append(nameLabel,control.node,commit);form.onsubmit=async e=>{e.preventDefault();try{await call('initialize',{session:name.value,state:control.value()});navigate(sourcePrimaryRoute());}catch{}};create.append(form);
 const map=el('section');map.className='state-session-map';map.append(el('h3','Available source workspaces'));
 for(const w of compiledStateWorkspace.actualWorkspaceRoutes){const item=el('article');item.className='state-context-card';item.append(el('h4',w.title),el('p',w.actualSourceStateViews.map(v=>v.title).join(' · ')));map.append(item);}
 layout.append(resume,create,map);content.append(layout);return true;
}
