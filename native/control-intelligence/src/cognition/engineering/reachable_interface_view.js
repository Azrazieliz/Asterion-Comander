import model from './model.mjs';
const get=id=>document.getElementById(id);
const el=(tag,txt)=>{const a=document.createElement(tag);if(txt!==undefined)a.textContent=txt;return a};
const label=k=>k.replace(/[_-]/g,' ').replace(/([a-z])([A-Z])/g,'$1 $2');
const brief=get('brief'),work=get('work'),facts=get('facts'),message=get('message');
get('product').textContent=model.title;document.title=model.title;brief.textContent=model.objective;
let current=null,busy=false,previous=[],sequence=0;const fallbackSurfaces=new Set(),surfaceSettings=new Map();
function workerRequest(request){return new Promise((ok,no)=>{
  const w=new Worker('./worker.mjs',{type:'module'});let closed=false;
  const done=(cb,v)=>{if(!closed){closed=true;clearTimeout(timer);w.terminate();cb(v)}};
  const timer=setTimeout(()=>done(no,new Error('Action timed out. Your previous state is unchanged.')),3500);
  w.onmessage=e=>e.data?.ok?done(ok,e.data.result):done(no,new Error(e.data?.error||'Action failed'));
  w.onerror=()=>done(no,new Error('The local workflow module could not run.'));w.postMessage(request);
})}
function value(t){const [k,p]=t;if(k==='o')return p.map(([n,v])=>label(n)+': '+value(v)).join('; ')||'(empty)';if(k==='a')return p.map(value).join(', ')||'(empty)';return String(p)}
function details(state,changed){
  facts.replaceChildren();
  if(!state||state[0]!=='o')return;
  const all=el('details'),summary=el('summary','All current information');all.append(summary);
  const related=el('dl'),more=el('dl');
  for(const [k,t] of state[1]){const dest=changed.has(k)?related:more;dest.append(el('dt',label(k)),el('dd',value(t)))}
  if(related.children.length){facts.append(el('h2','In this step'),related)}
  if(more.children.length){all.append(more);facts.append(all)}
}
function draw(){
  const m=current;work.replaceChildren();if(!m)return;
  const phase=m.phase===null?null:model.phases[m.phase];
  const known=m.matched==='exact', directions=phase?.actions||[];
  const primary=known?directions.find(x=>x.advancesObservedGoal)?.action:undefined;
  const changed=new Set(directions.flatMap(x=>x.observedChangedStateFields));details(m.state,changed);
  const heading=m.goal?'Goal reached':m.order.length===1?model.actions[m.order[0]].label:m.order.length?'Choose your next step':'No action available';
  get('heading').textContent=heading;get('phase').textContent=m.goal?'Complete':primary!==undefined?'Next step':'Workspace';
  const sub=get('subtitle');sub.textContent=m.goal?'The original completion condition is satisfied.':known&&phase.minimumObservedStepsToGoal!==null?'Shortest observed route: '+phase.minimumObservedStepsToGoal+' more '+(phase.minimumObservedStepsToGoal===1?'step.':'steps.'):'Available actions are checked against the current state.';
  const recommended=el('div'),choices=el('div');choices.className='choices';recommended.className='leading';work.append(recommended,choices);
  for(const ai of m.order){const a=model.actions[ai];const spatial=model.spatial?.bindings?.find(b=>b.action===ai);if(spatial&&!fallbackSurfaces.has(ai)){const direct=spatialPanel(m,ai,spatial,a);if(direct){recommended.append(direct);continue}}const form=el('form');form.dataset.action=a.id;const controls=Object.create(null);
    const isLead=ai===primary||m.order.length===1;if(isLead)form.classList.add('primary');
    if(m.order.length>1&&Object.keys(a.fields).length)form.append(el('h2',a.label));
    for(const [key,kind] of Object.entries(a.fields)){
      const l=el('label',label(key)),inp=el('input');inp.name=key;inp.type=kind==='checkbox'?'checkbox':'text';
      if(kind==='integer'){inp.inputMode='numeric';inp.pattern='-?(0|[1-9][0-9]*)';inp.required=true}
      if(kind==='text')inp.maxLength=4096;l.append(inp);form.append(l);controls[key]=inp;
    }
    const b=el('button',a.label);b.type='submit';b.disabled=busy;form.append(b);(isLead?recommended:choices).append(form);
    form.onsubmit=async e=>{e.preventDefault();if(busy)return;const args=Object.create(null);for(const [k,x] of Object.entries(controls))args[k]=x.type==='checkbox'?x.checked:x.value;
      await run({op:'apply',state:m.state,action:ai,args},true)};
  }
  get('back').hidden=!previous.length;get('back').disabled=busy;work.setAttribute('aria-busy',String(busy))
}
async function run(request,push){
  if(busy)return;const token=++sequence;busy=true;message.setAttribute('role','status');message.textContent='Working…';
  work.querySelectorAll('button').forEach(b=>b.disabled=true);get('back').disabled=true;work.setAttribute('aria-busy','true');
  try{const next=await workerRequest(request);if(token!==sequence)return;if(push){previous.push(current);if(previous.length>32)previous.shift()}current=next;message.textContent='';busy=false;fallbackSurfaces.clear();draw();const focus=request.op==='cell'?[...work.querySelectorAll('.spatial-panel')].find(p=>p.dataset.spatialAction===model.actions[request.action].id)?.querySelector('button[data-row="'+request.row+'"][data-column="'+request.col+'"]'):null;(focus||get('heading')).focus({preventScroll:true})}
  catch(e){if(token!==sequence)return;busy=false;if(request.op==='cell'){fallbackSurfaces.add(request.action);draw()}message.setAttribute('role','alert');message.textContent=e.message;work.querySelectorAll('button').forEach(b=>b.disabled=false);get('back').disabled=false;work.setAttribute('aria-busy','false')}
}
get('back').onclick=()=>{if(previous.length&&!busy){current=previous.pop();message.textContent='Last change undone.';draw();get('heading').focus({preventScroll:true})}};
run({op:'inspect',state:model.initial},false);
function spatialPanel(m,ai,b,a){
 const entry=m.state[1].find(([k])=>k===b.stateField),surface=entry?.[1];
 if(!surface||surface[0]!=='a'||surface[1].length!==b.rows||surface[1].some(row=>row[0]!=='a'||row[1].length!==b.columns))return null;
 const panel=el('section');panel.className='spatial-panel';panel.dataset.spatialAction=a.id;
 panel.append(el('h2',label(b.stateField)),el('p',a.label+': select a cell.'));
 const controls=Object.create(null),settings=el('div');settings.className='spatial-tools';
 for(const [k,type] of Object.entries(a.fields)){
  if(k===b.rowArgument||k===b.columnArgument)continue;
  const l=el('label',label(k)),x=el('input');x.name=k;x.type=type==='checkbox'?'checkbox':'text';const sk=JSON.stringify([ai,k]),previous=surfaceSettings.has(sk)?surfaceSettings.get(sk):a.samples?.[0]?.[k];x.value=type==='checkbox'?'':String(previous??'');
  if(type==='checkbox')x.checked=previous===true;x.oninput=()=>surfaceSettings.set(sk,type==='checkbox'?x.checked:x.value);if(type==='integer')x.inputMode='numeric';l.append(x);settings.append(l);controls[k]=x
 }panel.append(settings);
 const scroll=el('div'),board=el('div');scroll.className='spatial-scroll';board.className='spatial-grid';board.setAttribute('role','group');board.setAttribute('aria-label',label(b.stateField));board.style.setProperty('--cols',String(b.columns));scroll.append(board);panel.append(scroll);
 const cells=[];
 for(let r=0;r<b.rows;r++)for(let c=0;c<b.columns;c++){
  const txt=value(surface[1][r][1][c]),v=el('button',txt);v.type='button';v.className='cell';v.dataset.row=String(r);v.dataset.column=String(c);v.dataset.kind=surface[1][r][1][c][1]===true?'on':surface[1][r][1][c][1]===false?'off':'value';v.setAttribute('aria-label',label(b.stateField)+' row '+(r+1)+' column '+(c+1)+': '+txt);
  v.onclick=()=>{if(busy)return;const args=Object.create(null);for(const [k,x] of Object.entries(controls))args[k]=x.type==='checkbox'?x.checked:x.value;run({op:'cell',state:m.state,action:ai,row:r,col:c,args},true)};
  v.onkeydown=e=>{const delta={ArrowLeft:[0,-1],ArrowRight:[0,1],ArrowUp:[-1,0],ArrowDown:[1,0]}[e.key];if(!delta)return;e.preventDefault();const rr=r+delta[0],cc=c+delta[1];if(rr>=0&&cc>=0&&rr<b.rows&&cc<b.columns)cells[rr*b.columns+cc].focus()};cells.push(v);board.append(v)
 }return panel
}
