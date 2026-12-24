import {step} from './protocol.mjs';
const plan=await (await fetch('./project.json')).json(), model=await (await fetch('./model.json')).json();
const key='owned-local-protocol:'+plan.modelDigest, pageSize=12;
const $=id=>document.getElementById(id);
document.documentElement.style.setProperty('--accent',plan.accent);
$('workspace').classList.add(plan.layoutStyle);if(plan.compactActions)$('workspace').classList.add('compact-actions');document.title=plan.title;$('title').textContent=plan.title;$('objective').textContent=plan.objective;
const initial=()=>({modelDigest:plan.modelDigest,state:model.initialState,history:[]});
let stored=initial(),offset=0,openError="";
try{const raw=localStorage.getItem(key);if(raw){const parsed=JSON.parse(raw);if(parsed.modelDigest===plan.modelDigest&&Number.isInteger(parsed.state)&&parsed.state>=0&&parsed.state<model.states.length&&Array.isArray(parsed.history))stored=parsed;else throw Error('Saved model identity changed');}}
catch(e){openError='Local journal could not be opened: '+e.message+' · Reset explicitly to create a fresh local journal.';}
const label=v=>typeof v==='string'?(v.replace(/[-_]/g,' ').replace(/([a-z])([A-Z])/g,'$1 $2').replace(/^./,s=>s.toUpperCase())):JSON.stringify(v);
const stateName=s=>plan.stateLabels[s];
function display(v){if(v===null)return 'None';if(typeof v==='boolean')return v?'Yes':'No';if(Array.isArray(v))return v.map(display).join(' · ');if(typeof v==='object')return Object.entries(v).map(([k,x])=>label(k)+': '+display(x)).join('\n');return label(v);}
function persist(next){localStorage.setItem(key,JSON.stringify(next));stored=next;}
function element(tag,cls,value){const el=document.createElement(tag);if(cls)el.className=cls;if(value!==undefined)el.textContent=value;return el;}
function render(){
 $('current-badge').textContent=stateName(stored.state);
 $('current-description').textContent='Direct controls derived from the inferred current state.';
 $('notice').textContent=openError||'Local journal ready · '+model.states.length+' inferred states';
 $('state-map').replaceChildren();for(const state of model.states){const card=element('div','state-card'+(state.state===stored.state?' active':''));card.append(element('span','',stateName(state.state)),element('small','',state.state===stored.state?'Current state':'Inferred state '+(state.state+1)));$('state-map').append(card);}
 $('actions').replaceChildren();
 const groups=plan.stateActions[stored.state]||[];
 for(const group of ['primary','observation','rejected']){
  const items=groups.filter(t=>t.group===group);if(!items.length)continue;
  const container=group==='rejected'?element('details','event-group rejected-events'):element('section','event-group');
  const heading=group==='primary'?'Change state':group==='observation'?'Local observations and operations':'Rejected in this state';
  container.append(element(group==='rejected'?'summary':'h3','group-title',heading+(group==='rejected'?' ('+items.length+')':'')));
  const grid=element('div','event-grid');
  for(const t of items){
   const card=element('div','action'),b=element('button',group==='primary'?'primary':'',label(t.event));
   b.disabled=!!openError;b.dataset.event=JSON.stringify(t.event);b.setAttribute('aria-label',label(t.event)+' · '+stateName(t.nextState));
   b.onclick=()=>{try{const r=step(stored.state,t.event);if(!r.known)throw Error('The learned protocol does not represent that event');const next={...stored,state:r.state,history:[...stored.history,{event:t.event,output:r.output,from:stored.state,to:r.state}]};persist(next);offset=0;render();}catch(e){$('notice').textContent='Local journal error: '+e.message;}};
   card.append(b,element('small','',group==='rejected'?'Observed rejection · state unchanged':'Next: '+stateName(t.nextState)));grid.append(card);
  }
  container.append(grid);$('actions').append(container);
 }
 if(!$('actions').children.length)$('actions').append(element('p','empty','No original event is represented for this state.'));
 $('total').textContent=stored.history.length+' local events';
 $('history').replaceChildren();const rows=stored.history.slice().reverse().slice(offset,offset+pageSize);
 for(const row of rows){const div=element('div','record');div.append(element('strong','',label(row.event)+' · '+stateName(row.from)+' → '+stateName(row.to)),element('pre','',display(row.output)));$('history').append(div);}
 if(!rows.length)$('history').append(element('p','empty','No event has been recorded yet.'));
 $('newer').disabled=offset===0;$('older').disabled=offset+pageSize>=stored.history.length;
}
$('newer').onclick=()=>{offset=Math.max(0,offset-pageSize);render();};$('older').onclick=()=>{offset+=pageSize;render();};
$('reset').onclick=()=>{if(confirm('Reset this generated app’s local simulation journal?')){try{persist(initial());openError='';offset=0;render();}catch(e){$('notice').textContent='Local journal error: '+e.message;}}};
render();
