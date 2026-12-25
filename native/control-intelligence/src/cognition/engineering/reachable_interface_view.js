import model from './model.mjs';
const get=id=>document.getElementById(id);
const el=(tag,txt)=>{const a=document.createElement(tag);if(txt!==undefined)a.textContent=txt;return a};
const label=k=>k.replace(/[_-]/g,' ').replace(/([a-z])([A-Z])/g,'$1 $2');
const brief=get('brief'),work=get('work'),facts=get('facts'),message=get('message');
get('product').textContent=model.title;document.title=model.title;brief.textContent=model.objective;
let current=null,busy=false,previous=[],sequence=0;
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
  for(const ai of m.order){const a=model.actions[ai];const form=el('form');form.dataset.action=a.id;const controls=Object.create(null);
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
  try{const next=await workerRequest(request);if(token!==sequence)return;if(push){previous.push(current);if(previous.length>32)previous.shift()}current=next;message.textContent='';busy=false;draw();get('heading').focus({preventScroll:true})}
  catch(e){if(token!==sequence)return;busy=false;message.setAttribute('role','alert');message.textContent=e.message;work.querySelectorAll('button').forEach(b=>b.disabled=false);get('back').disabled=false;work.setAttribute('aria-busy','false')}
}
get('back').onclick=()=>{if(previous.length&&!busy){current=previous.pop();message.textContent='Last change undone.';draw();get('heading').focus({preventScroll:true})}};
run({op:'inspect',state:model.initial},false);
