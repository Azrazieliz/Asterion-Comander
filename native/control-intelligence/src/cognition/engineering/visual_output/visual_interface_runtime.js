// Local, deterministic state machine interpreted from a derived interaction
// graph. No host/network effects, credentials, or implicit external access.
const CVInterfaceRuntime=(()=>{
 const clone=v=>JSON.parse(JSON.stringify(v));
 const fail=reason=>({ok:false,reason});
 const nextState=model=>({schema:'asterion.control.local-interface-state/1',records:Object.fromEntries(model.entities.map(e=>[e.id,[]])),nextId:1,route:model.routes[0]?.id||null,selected:null,revision:0});
 function create(model){
  const entities=new Map(model.entities.map(e=>[e.id,e])),routes=new Map(model.routes.map(r=>[r.id,r]));
  let state=nextState(model),history=[],navHistory=[];
  const fieldPermitted=(e,op,id)=>e.operations.some(a=>a.op===op&&(a.fieldId===null||a.fieldId===id))&&!e.forbidden.some(a=>a.op===op&&(a.fieldId===null||a.fieldId===id));
  const permitted=(e,op)=>e.operations.some(a=>a.op===op)&&!e.forbidden.some(a=>a.op===op&&a.fieldId===null);
  const fields=(e,input,existing=null)=>{
   if(!input||typeof input!=='object'||Array.isArray(input))return{errors:{form:'Provide typed local values.'}};
   const values={},errors={};
   if(Object.keys(input).some(k=>!e.fields.some(f=>f.id===k)))errors.form='Unrecognized local field.';
   for(const f of e.fields){
    const raw=Object.hasOwn(input,f.id)?input[f.id]:existing?.[f.id]??(f.type==='boolean'?false:'');
    if(raw===''||raw===null||raw===undefined){if(f.required)errors[f.id]=f.label+' is required.';values[f.id]=f.type==='boolean'?false:null;continue;}
    let v=raw;
    if(f.type==='boolean'){if(typeof raw!=='boolean')errors[f.id]='Choose true or false.';}
    else if(f.type==='number'){
     if(typeof raw!=='number'&&!/^[+-]?\d+(?:\.\d+)?$/.test(String(raw)))errors[f.id]='Enter a valid number.';
     v=Number(raw);if(!Number.isFinite(v))errors[f.id]='Enter a finite number.';
     if(f.limits&&(v<f.limits[0]||f.limits[1]!==null&&v>f.limits[1]))errors[f.id]='Enter a value within the specified range.';
    }else if(f.type==='enum'){
     if(!f.enumValues.includes(raw))errors[f.id]='Choose one of the defined values.';
    }else if(f.type==='date'){
     if(typeof raw!=='string'||!/^\d{4}-\d{2}-\d{2}$/.test(raw)||!Number.isFinite(Date.parse(raw))||new Date(raw).toISOString().slice(0,10)!==raw)errors[f.id]='Enter a valid calendar date.';
    }else if(f.type==='time'){
     if(typeof raw!=='string'||!/^([01]\d|2[0-3]):[0-5]\d$/.test(raw))errors[f.id]='Enter a valid time.';
    }else if(f.type==='reference'){
     if(typeof raw!=='string'||!state.records[f.referenceEntity]?.some(r=>r.id===raw))errors[f.id]='Select an existing '+entities.get(f.referenceEntity)?.name.toLowerCase()+'.';
    }else{
     if(typeof raw!=='string'||raw.length>(f.type==='textarea'?8000:512))errors[f.id]='Enter bounded text.';
     if(f.type==='email'&&typeof raw==='string'&&!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(raw))errors[f.id]='Enter an email address.';
     v=typeof raw==='string'?raw.trim():raw;if(f.required&&!v)errors[f.id]=f.label+' is required.';
    }
    if(f.unique&&!errors[f.id]&&state.records[e.id].some(r=>r.id!==existing?.id&&r.values[f.id]===v))errors[f.id]='This value must be unique.';
    values[f.id]=v;
   }
   return{values,errors};
  };
  function commit(candidate,receipt){const old=clone(state);candidate.revision=state.revision+1;history.push(old);if(history.length>50)history.shift();state=candidate;return{ok:true,receipt:{...receipt,revision:state.revision,externalEffectsExecuted:false}};}
  function dispatch(action){
   if(!action||typeof action.kind!=='string')return fail('Invalid local interaction.');
   if(action.kind==='navigate'){
    const r=routes.get(action.route);if(!r)return fail('Unknown derived view.');
    if(state.route!==r.id)navHistory.push({route:state.route,selected:state.selected});state={...state,route:r.id,selected:null};return{ok:true,receipt:{kind:'navigate',route:r.id}};
   }
   if(action.kind==='back'){const previous=navHistory.pop();if(!previous)return fail('No previous view.');state={...state,...previous};return{ok:true,receipt:{kind:'back',route:state.route}};}
   if(action.kind==='undo'){
    if(!history.length)return fail('No local change to undo.');const old=history.pop(),route=state.route,revision=state.revision;
    state={...old,route,selected:null,revision:revision+1};return{ok:true,receipt:{kind:'undo',revision:state.revision,externalEffectsExecuted:false}};
   }
   const e=entities.get(action.entity);if(!e)return fail('Unknown derived local entity.');
   const rows=state.records[e.id],row=rows.find(v=>v.id===action.id);
   if(action.kind==='select'){if(!row||!permitted(e,'read'))return fail('The selected item is unavailable.');state={...state,selected:row.id};return{ok:true,receipt:{kind:'select',id:row.id}};}
   if(!['create','update','remove'].includes(action.kind)||!permitted(e,action.kind))return fail('The requested operation was not derived or was explicitly excluded.');
   if(action.kind!=='create'&&!row)return fail('The record no longer exists.');
   const candidate=clone(state);
   if(action.kind==='remove'){
    if(action.confirmed!==true)return fail('Confirm this local removal.');
    for(const entity of model.entities)for(const f of entity.fields.filter(f=>f.referenceEntity===e.id))if(state.records[entity.id].some(r=>r.values[f.id]===row.id))return fail('Another local item references this record; remove or change that reference first.');
    candidate.records[e.id]=candidate.records[e.id].filter(r=>r.id!==row.id);candidate.selected=null;
    return commit(candidate,{kind:'remove',entity:e.id,id:row.id});
   }
   if(action.kind==='update')for(const [id,value]of Object.entries(action.values||{})){const old=row.values[id];if(!fieldPermitted(e,'update',id)&&String(value??'')!==String(old??''))return{ok:false,reason:'The original objective did not permit changing this field.',fieldErrors:{[id]:'This field is outside the derived update scope.'}};}
   const r=fields(e,action.values,row?{id:row.id,...row.values}:null);
   if(Object.keys(r.errors).length)return{ok:false,reason:'Correct the indicated local fields.',fieldErrors:r.errors};
   const id=action.kind==='create'?e.id+'-'+candidate.nextId++:row.id;
   const newRecord={id,values:r.values};
   if(action.kind==='create')candidate.records[e.id].push(newRecord);else candidate.records[e.id]=candidate.records[e.id].map(v=>v.id===row.id?newRecord:v);
   candidate.selected=id;return commit(candidate,{kind:action.kind,entity:e.id,id,validatedFields:Object.keys(r.values)});
  }
  function view(entity,{query='',filterField=null,filterValue=null,sortField=null,descending=false}={}){
   const e=entities.get(entity);if(!e)return[];let rows=state.records[entity].slice();
   if(query&&permitted(e,'search')){const q=query.toLowerCase();rows=rows.filter(r=>Object.entries(r.values).some(([id,v])=>fieldPermitted(e,'search',id)&&typeof v==='string'&&v.toLowerCase().includes(q)));}
   if(filterField&&fieldPermitted(e,'filter',filterField)&&e.fields.some(f=>f.id===filterField))rows=rows.filter(r=>String(r.values[filterField]??'')===String(filterValue??''));
   if(sortField&&fieldPermitted(e,'sort',sortField)&&e.fields.some(f=>f.id===sortField))rows.sort((a,b)=>{const x=a.values[sortField],y=b.values[sortField],d=x==null?1:y==null?-1:typeof x==='number'&&typeof y==='number'?x-y:String(x).localeCompare(String(y));return descending?-d:d;});
   return clone(rows);
  }
  function aggregate(entity,field){
   const e=entities.get(entity);if(!e||!permitted(e,'aggregate'))return null;
   const rows=state.records[entity],f=e.fields.find(f=>f.id===field&&fieldPermitted(e,'aggregate',field)),groups=new Map();
   if(f)for(const row of rows){const key=String(row.values[f.id]??'Unspecified');groups.set(key,(groups.get(key)||0)+1);}
   const numeric=f?.type==='number'?rows.map(r=>r.values[f.id]).filter(v=>typeof v==='number'&&Number.isFinite(v)):null;
   return{recordCount:rows.length,groups:[...groups].map(([value,count])=>({value,count})),numericSum:numeric?numeric.reduce((a,b)=>a+b,0):null};
  }
  return{dispatch,view,aggregate,get state(){return clone(state);},get canUndo(){return history.length>0;},get canBack(){return navHistory.length>0;},permitted,fieldPermitted};
 }
 return{create};
})();
