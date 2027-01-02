'use strict';
// A workbench over the existing deterministic skill and session engines.
const wf={generation:0,busy:false,record:null,dirty:false,receipt:null,timer:null,versionReview:null};
const wfKinds=['health','wait','capture','input','assert_text','window','assert_window','assert_package','await_package','assert_view','partner_invoke','await_partner_operation','assert_partner_capability'];
const wfTerminal=new Set(['completed','cancelled','failed','timed_out','outcome_unknown']);
function wfSchedulable(def){
 const steps=def?.steps||[];
 return steps.every((step,i)=>{
  if(step.kind==='partner_invoke')return false;
  if(step.kind!=='input')return true;
  if(def.stop_on_error===false||(step.device||def.device)!=='phone'||step.payload?.action!=='click_view')return false;
  const target=step.payload,identity=['expected_package','expected_signer','expected_version_code','expected_update_ms'];
  if(!identity.every(key=>target[key]!==undefined)||!target.view_id||!target.text)return false;
  for(const later of steps.slice(i+1)){
   if(later.kind==='input')break;
   const seen=later.payload;
   if(later.kind==='assert_view'&&(later.device||def.device)==='phone'&&later.depends_on?.includes(i)&&
      seen?.action==='observe_view'&&identity.every(key=>seen[key]===target[key])&&seen.view_id&&seen.text&&
      (seen.view_id!==target.view_id||seen.text!==target.text))return true;
  }
  return false;
 });
}
function wfSecure(){return location.protocol==='https:'||['localhost','127.0.0.1','[::1]'].includes(location.hostname);}
function wfText(value){return String(value??'');}
function wfMessage(value){$('#wf-state').textContent=value;}
function wfLive(gen,token){return state.page==='workflows'&&gen===wf.generation&&token===state.token;}
function wfElement(tag,text,cls){const node=document.createElement(tag);if(text!==undefined)node.textContent=text;if(cls)node.className=cls;return node;}
function wfSelect(values,current){const select=wfElement('select');for(const value of values){const option=wfElement('option',value);option.value=value;select.append(option);}select.value=current;return select;}
function wfField(label,control){const node=wfElement('label',label);node.append(control);return node;}
function wfInput(value,type='text'){const el=wfElement('input');el.type=type;el.value=wfText(value);el.autocomplete='off';return el;}
function wfEditable(record=wf.record){return !record||record.definition?.schema_version===1&&Array.isArray(record.definition.steps);}
function wfClearVersionReview(){wf.versionReview=null;const panel=$('#wf-historical-panel');panel.hidden=true;panel.open=false;$('#wf-historical-exact').textContent='';}
function wfReviewedVersion(record,version){const r=wf.versionReview;return !!(r&&record&&r.id===record.id&&r.version===version&&r.current_version===record.version&&r.current_sha256===record.sha256);}
function wfControls(){
 const ready=!!state.token&&wfSecure()&&!wf.busy;
 const saved=wf.record&&!wf.dirty,editable=wfEditable();
 for(const id of ['refresh','new'])$('#wf-'+id).disabled=!ready;
 for(const id of ['add','save','description','device','timeout','stop'])$('#wf-'+id).disabled=!ready||!editable;
 $('#wf-id').disabled=!ready||!editable;
 $('#wf-reset').disabled=!ready||!wf.record;
 $('#wf-approve').disabled=!ready||!saved||wf.record.state==='approved';
 $('#wf-revoke').disabled=!ready||!saved||wf.record.state!=='approved';
 $('#wf-run').disabled=!ready||!saved||!editable||wf.record.state!=='approved'||
  wf.record.manual_execution_contract!=='exact_version_approval_v1';
 $('#wf-review-version').disabled=!ready||!saved||!$('#wf-versions').value;
 $('#wf-rollback').disabled=!ready||!saved||!wfReviewedVersion(wf.record,Number($('#wf-versions').value));
 $('#wf-cancel').disabled=!ready||!wf.receipt?.id||wfTerminal.has(wf.receipt.state);
 $('#wf-approval').disabled=!ready;
 $('#wf-auto-create').disabled=!ready||!saved||!editable||wf.record.state!=='approved'||!Number.isSafeInteger(wf.record.approved_ms)||
  !wfSchedulable(wf.record.definition);
 $('#wf-auto-refresh').disabled=!ready;
 const condition=$('#wf-auto-condition').value;
 $('#wf-auto-path').disabled=!ready||condition==='time';
 $('#wf-auto-free').disabled=!ready||condition!=='disk_free_at_or_below';
 $('#wf-auto-runs').disabled=!ready;
 $('#wf-auto-repeat').disabled=!ready||Number($('#wf-auto-runs').value)<=1;
 $('#wf-version').textContent=wf.record?'v'+wf.record.version+' · '+wf.record.state+(wf.dirty?' · unsaved changes':''):'New draft';
}
function wfLeave(){
 wf.generation++;wf.busy=false;clearTimeout(wf.timer);wf.timer=null;
 wf.record=null;wf.receipt=null;wf.dirty=false;wfClearVersionReview();$('#wf-device-editor').hidden=false;$('#wf-typed-record').hidden=true;$('#wf-typed-record').textContent='';
 for(const id of ['approval','id','description','auto-path','auto-prerequisite'])$('#wf-'+id).value='';
 $('#wf-auto-list').replaceChildren();$('#wf-auto-state').textContent='Select an approved workflow, then authorize the condition.';
 for(const id of ['library','history','steps','results','versions'])$('#wf-'+id).replaceChildren();
 $('#wf-exact').textContent='';$('#wf-approved').textContent='';
 $('#wf-receipt').textContent='Select an execution from history.';
 wfMessage('Connect to the authorized Control host.');wfControls();
}
function wfDirty(){if(!wfEditable())return;wfClearVersionReview();wf.dirty=true;$('#wf-approved').textContent='Save and review this draft before approval or execution.';wfControls();}
function wfStep(value={}){
 const row=wfElement('div',undefined,'wf-step'),head=wfElement('div',undefined,'wf-step-head');
 const number=wfElement('strong','Step'),remove=wfElement('button','Remove');remove.type='button';head.append(number,remove);
 const kind=wfSelect(wfKinds,value.kind||'health'),device=wfSelect(['default','pc','phone'],value.device||'default');
 const wait=wfInput(value.wait_ms??0,'number');wait.min='0';wait.max='10000';
 const expected=wfInput(value.text??'');expected.maxLength=300;
 const depends=wfInput((value.depends_on||[]).map(x=>x+1).join(', '));
 const payload=wfElement('textarea');payload.rows=3;payload.value=JSON.stringify(value.payload||{},null,2);payload.spellcheck=false;
 const fields=wfElement('div',undefined,'wf-fields');fields.append(wfField('Operation',kind),wfField('Device',device),
  wfField('Wait (ms)',wait),wfField('Expected package / window / text',expected),wfField('Requires earlier step numbers',depends));
 const payloadLabel=wfField('Explicit input / capture payload (JSON object)',payload);
 const pkg=wfInput(value.payload?.package||'');pkg.maxLength=180;
 const action=wfInput(value.payload?.action||'');action.maxLength=80;
 const receipt=wfInput(value.payload?.request_id||'');receipt.maxLength=100;
 const prior=wfInput(Number.isInteger(value.payload?.from_step)?value.payload.from_step+1:'','number');prior.min='1';
 const args=wfElement('textarea');args.rows=3;args.spellcheck=false;args.value=JSON.stringify(value.payload?.arguments||{},null,2);
 const pkgField=wfField('Approved phone app package',pkg),actionField=wfField('Advertised action',action);
 const receiptField=wfField('Existing operation ID',receipt),priorField=wfField('Or use an earlier invocation step number',prior);
 const argsField=wfField('Action arguments',args);
 const pin=wfInput(Number.isInteger(value.payload?.capability_step)?value.payload.capability_step+1:'','number');pin.min='1';
 const pinField=wfField('Require a capability check from earlier step',pin);
 const revision=wfInput(value.payload?.authority_revision||'');revision.readOnly=true;
 const intent=wfInput(value.payload?.intent||'');intent.readOnly=true;
 const module=wfInput(value.payload?.module||'');module.readOnly=true;
 const contract=wfElement('div',undefined,'wf-fields');
 const bindAction=wfElement('button','Read approved action from phone');bindAction.type='button';
 contract.append(wfField('Reviewed authority',revision),wfField('Partner intent',intent),wfField('Partner module',module),bindAction);
 bindAction.addEventListener('click',()=>wfOperation(async(g,t)=>{
  const packageName=pkg.value.trim(),actionName=action.value.trim();
  if(!packageName||!actionName)throw Error('Choose the exact app package and advertised action first.');
  const result=await request('/phone/app-bridge/capabilities',{method:'POST',body:{package:packageName}});
  if(!wfLive(g,t)||!row.isConnected||kind.value!=='assert_partner_capability'||
     pkg.value.trim()!==packageName||action.value.trim()!==actionName)return;
  const matches=Array.isArray(result.actions)?result.actions.filter(item=>item&&item.name===actionName):[];
  if(result.ok!==true||result.package!==packageName||result.protocol!=='asterion.v1'||result.owner_approved!==true||
     !/^[a-f0-9]{64}$/.test(result.authority_revision||'')||matches.length!==1)
    throw Error('The app did not return one approved action under a supported authority.');
  revision.value=result.authority_revision;intent.value=matches[0].intent;module.value=matches[0].module||'';
  wfDirty();wfMessage('Approved action read from the paired phone. Save and review the workflow before approval.');
 }));
 for(const el of [pkg,action])el.addEventListener('input',()=>{revision.value='';intent.value='';module.value='';});
 row.append(head,fields,payloadLabel,pkgField,actionField,receiptField,priorField,argsField,pinField,contract);
 const update=()=>{
  const selecting=kind.value==='partner_invoke', observing=kind.value==='await_partner_operation',
        checking=kind.value==='assert_partner_capability';
  wait.disabled=!['wait','await_package','assert_window','await_partner_operation'].includes(kind.value);
  expected.disabled=checking||kind.value==='assert_view'||(!kind.value.startsWith('assert_')&&kind.value!=='await_package');
  payloadLabel.hidden=!['input','capture','assert_view'].includes(kind.value);
  pkgField.hidden=!(selecting||observing||checking);actionField.hidden=!(selecting||checking);
  argsField.hidden=pinField.hidden=!selecting;contract.hidden=!checking;
  receiptField.hidden=priorField.hidden=!observing;
  if((selecting||observing||checking)&&device.value==='pc')device.value='phone';
 };
 row.readStep=()=>{
  const dep=depends.value.trim()?depends.value.split(',').map(x=>Number(x.trim())-1):[];
  if(dep.some(x=>!Number.isInteger(x)||x<0))throw Error('Use earlier step numbers for dependencies.');
  const result={kind:kind.value};
  if(device.value!=='default')result.device=device.value;
  if(!wait.disabled)result.wait_ms=Number(wait.value);
  if(!expected.disabled)result.text=expected.value;
  if(dep.length)result.depends_on=dep;
  if(!payloadLabel.hidden){
   const value=JSON.parse(payload.value);
   if(value===null||typeof value!=='object'||Array.isArray(value))throw Error('Step payload must be a JSON object.');
   result.payload=value;
  }
  if(kind.value==='partner_invoke'){
   const parsed=JSON.parse(args.value);
   if(!parsed||typeof parsed!=='object'||Array.isArray(parsed))throw Error('Use an object for action arguments.');
   result.payload={package:pkg.value.trim(),action:action.value.trim(),arguments:parsed};
   if(pin.value){
    const preflight=Number(pin.value)-1;
    if(!Number.isSafeInteger(preflight)||preflight<0||!dep.includes(preflight))
     throw Error('Include the capability check in this step’s required earlier steps.');
    result.payload.capability_step=preflight;
   }
  }else if(kind.value==='assert_partner_capability'){
   if(!/^[a-f0-9]{64}$/.test(revision.value)||!intent.value)throw Error('Read the approved capability from the paired phone.');
   result.payload={package:pkg.value.trim(),action:action.value.trim(),authority_revision:revision.value,
    intent:intent.value,module:module.value};
  }else if(kind.value==='await_partner_operation'){
   if(prior.value){
    const fromStep=Number(prior.value)-1;
    if(!Number.isSafeInteger(fromStep)||fromStep<0||!dep.includes(fromStep))
     throw Error('Include the invocation in this step’s required earlier steps.');
    if(pkg.value.trim()||receipt.value.trim())throw Error('Choose an earlier invocation or an existing operation, not both.');
    result.payload={from_step:fromStep};
   }else result.payload={package:pkg.value.trim(),request_id:receipt.value.trim()};
  }
  return result;
 };
 row.depends=depends;row.number=number;row.partnerPrior=prior;row.capabilityPin=pin;
 kind.addEventListener('change',update);row.addEventListener('input',wfDirty);row.addEventListener('change',wfDirty);
 remove.addEventListener('click',()=>{
  if(wf.busy)return;
  const rows=[...$('#wf-steps').children],index=rows.indexOf(row);
  if(rows.length===1){wfMessage('A workflow needs at least one step.');return;}
  const values=rows.filter(x=>x!==row);
  for(const other of values){
   const list=other.depends.value.trim()?other.depends.value.split(',').map(x=>Number(x.trim())-1):[];
   if(list.includes(index)){wfMessage('Remove the dependent step reference first.');return;}
  }
  row.remove();
  for(const other of values){
   const list=other.depends.value.trim()?other.depends.value.split(',').map(x=>Number(x.trim())-1):[];
   other.depends.value=list.map(x=>x>index?x:x+1).join(', ');
   if(other.partnerPrior.value&&Number(other.partnerPrior.value)>index+1)
    other.partnerPrior.value=Number(other.partnerPrior.value)-1;
   if(other.capabilityPin.value&&Number(other.capabilityPin.value)>index+1)
    other.capabilityPin.value=Number(other.capabilityPin.value)-1;
  }
  wfNumber();wfDirty();
 });
 update();return row;
}
function wfNumber(){[...$('#wf-steps').children].forEach((row,i)=>row.number.textContent='Step '+(i+1));}
function wfAdd(value){if($('#wf-steps').children.length>=80)throw Error('Maximum 80 steps.');$('#wf-steps').append(wfStep(value));wfNumber();}
function wfDraft(record=null){
 wf.record=record;wf.dirty=false;wfClearVersionReview();const doc=record?.definition,editable=wfEditable(record);
 $('#wf-id').value=record?.id||'';$('#wf-id').readOnly=!!record;
 $('#wf-description').value=doc?.description||'';$('#wf-device').value=doc?.device||'pc';
 $('#wf-timeout').value=doc?.timeout_s||120;$('#wf-stop').checked=doc?.stop_on_error!==false;
 $('#wf-device-editor').hidden=!editable;$('#wf-typed-record').hidden=editable;$('#wf-typed-record').textContent=editable?'':'This is a '+wfText(doc?.kind||'specialized skill')+' record, not a deterministic device workflow. Native calculations and service workflows use their own existing typed execution route.';
 $('#wf-steps').replaceChildren();if(editable){for(const step of doc?.steps||[{kind:'health'}])wfAdd(step);}else $('#wf-exact-panel').open=true;
 $('#wf-exact').textContent=record?record.sha256+'\n'+JSON.stringify(doc,null,2):'No saved definition.';
 $('#wf-approved').textContent=record?'Saved version '+record.version+' · '+record.state:'Save the draft, then review and approve its exact definition.';
 $('#wf-approval').value='';$('#wf-versions').replaceChildren();$('#wf-history').replaceChildren();
 wfControls();
}
function wfBuild(){
 if(!wfEditable())throw Error('This specialized skill cannot be replaced by the device-workflow editor.');
 const id=$('#wf-id').value.trim(),description=$('#wf-description').value.trim(),timeout=Number($('#wf-timeout').value);
 if(!/^[a-z][a-z0-9_:-]{3,71}$/.test(id))throw Error('Identifier: 4–72 lowercase letters, digits, colon, underscore or hyphen.');
 if(description.length<4||description.length>180)throw Error('Describe the workflow (4–180 characters).');
 if(!Number.isInteger(timeout)||timeout<2||timeout>300)throw Error('Time budget must be 2–300 seconds.');
 return {id,description,device:$('#wf-device').value,timeout_s:timeout,stop_on_error:$('#wf-stop').checked,
  expected_version:wf.record?.version||0,steps:[...$('#wf-steps').children].map(x=>x.readStep())};
}
async function wfOperation(action){
 if(state.page!=='workflows'||!state.token||!wfSecure()||wf.busy)return;
 const generation=wf.generation,token=state.token;wf.busy=true;clearTimeout(wf.timer);wfControls();
 try{await action(generation,token);}
 catch(error){if(wfLive(generation,token))wfMessage('Workflow operation: '+wfText(error?.message||'Unavailable').slice(0,240));}
 finally{if(wfLive(generation,token)){wf.busy=false;wfControls();wfPoll();}}
}
function wfPath(id,suffix=''){return '/v2/skills/'+encodeURIComponent(id)+suffix;}
async function wfLoadLibrary(gen,token){
 const data=await request('/v2/skills?limit=100');if(!wfLive(gen,token))return;
 const box=$('#wf-library');box.replaceChildren();
 for(const item of data.items||[]){
  const button=wfElement('button',undefined,'wf-list-item');button.type='button';
  button.append(wfElement('strong',item.id),wfElement('small','v'+item.version+' · '+item.state));
  button.addEventListener('click',()=>{if(wf.dirty&&!confirm('Discard unsaved changes?'))return;wfOperation((g,t)=>wfLoad(item.id,g,t));});box.append(button);
 }
 if(!box.children.length)box.append(wfElement('p','No saved workflows. Create a draft.'));
}
async function wfLoadHistory(id,gen,token){
 const data=await request(wfPath(id,'/runs'));if(!wfLive(gen,token))return;
 const box=$('#wf-history');box.replaceChildren();
 if(data.kind==='service-workflow'){
  if(data.skillId!==id||!Array.isArray(data.runs))throw Error('Service workflow receipt identity changed.');
  for(const item of data.runs){if(item.skillId!==id)throw Error('Service workflow receipt identity changed.');
   const detail=wfElement('details');detail.append(wfElement('summary','v'+wfText(item.version)+' · '+wfText(item.state)+' · '+wfText(item.requestId)),wfElement('pre',JSON.stringify(item,null,2),'detail-pre'));box.append(detail);
  }
  if(!box.children.length)box.append(wfElement('p','No retained service workflow executions.'));
  return;
 }
 for(const item of data.items||[]){
  const session=item.session||{},button=wfElement('button',undefined,'wf-list-item');button.type='button';
  button.append(wfElement('strong','v'+item.version+' · '+session.state),
   wfElement('small',new Date(item.created_ms).toLocaleString()));
  button.addEventListener('click',()=>wfOperation(async(g,t)=>{wf.receipt=session;await wfReadReceipt(g,t);}));
  box.append(button);
 }
 if(!box.children.length)box.append(wfElement('p',wf.record?.definition?.kind==='native-computation-capsule'?'Native calculation execution receipts are retained in Control Work on the phone, not this worker session registry.':'No retained executions for this workflow.'));
}
async function wfLoad(id,gen,token){
 const data=await request(wfPath(id));
 if(!wfLive(gen,token))return;
 if(data.id!==id||!data.definition||!Number.isInteger(data.version)||!/^[a-f0-9]{64}$/.test(data.sha256||''))throw Error('Invalid saved definition receipt.');
 wfDraft(data);
 const versions=await request(wfPath(id,'/versions'));if(!wfLive(gen,token))return;
 if(versions.id!==id||versions.current_version!==data.version||!Array.isArray(versions.versions))throw Error('Saved version changed; reload its exact record.');
 const seen=new Set();for(const version of versions.versions){
  if(!Number.isSafeInteger(version.version)||version.version<1||seen.has(version.version)||!/^[a-f0-9]{64}$/.test(version.sha256||''))throw Error('Invalid historical version inventory.');seen.add(version.version);
  const option=wfElement('option','Version '+version.version+' · '+version.sha256.slice(0,12));
  option.value=String(version.version);option.dataset.sha256=version.sha256;$('#wf-versions').append(option);
 }
 await wfLoadHistory(id,gen,token);
 wfMessage('Review the exact saved definition. Editing requires a new approval.');
}
function wfShowReceipt(receipt){
 wf.receipt=receipt;
 $('#wf-receipt').textContent='State: '+wfText(receipt.state)+' · '+(receipt.id||'No session admission established')+
  (receipt.steps_total?' · '+(receipt.current_step??0)+' / '+receipt.steps_total+' steps':'')+
  (receipt.source?' · '+receipt.source:'')+(receipt.error?' · '+receipt.error:'');
 const box=$('#wf-results');box.replaceChildren();
 for(const item of receipt.results||[]){
  const node=wfElement('details');node.append(wfElement('summary','Step '+(item.index+1)+' · '+item.kind+' · '+(item.ok?'verified':item.skipped?'skipped':'failed')),
    wfElement('pre',JSON.stringify(item,null,2),'detail-pre'));box.append(node);
 }
 const retainedEnd=new Set(['completed','failed','rejected','cancelled','not_dispatched']);
 for(const ref of receipt.partner_operations||[]){
  if(!receipt.id||!Number.isSafeInteger(ref.step_index)||ref.step_index<0||ref.step_index>=80||
     !/^ctl-[A-Za-z0-9_.-]+-[0-9]+$/.test(ref.request_id||''))continue;
  const row=wfElement('article',undefined,'wf-step');
  row.append(wfElement('strong','App operation · step '+(ref.step_index+1)),
    wfElement('p',ref.package+' · '+(ref.state==='reserved'?'Awaiting a confirmed result':wfText(ref.state))));
  if(!retainedEnd.has(ref.state)){
   const observe=wfElement('button','Check this operation');observe.type='button';
   observe.addEventListener('click',()=>wfOperation(async(g,t)=>{
    if(wf.receipt?.id!==receipt.id)return;
    const evidence=await request('/sessions/'+encodeURIComponent(receipt.id)+
       '/partner-status/'+ref.step_index,{method:'POST'});
    if(!wfLive(g,t)||wf.receipt?.id!==receipt.id)return;
    if(evidence.request_id!==ref.request_id||evidence.package!==ref.package||evidence.workflow_resumed!==false)
     throw Error('App operation identity changed.');
    await wfReadReceipt(g,t);
    if(wfLive(g,t))wfMessage(evidence.verification==='exact_partner_observation'?
      'App reported '+wfText(evidence.last_retained_state)+'. The workflow was not resumed.':
      evidence.verification==='conflicting_partner_terminal_receipt'?
       'The app returned a conflicting result. The original receipt was preserved and the workflow was not resumed.':
       'No new verified result for this app operation. It was not retried.');
   }));
   row.append(observe);
  }
  box.append(row);
 }
 if(!box.children.length&&receipt.source==='durable_worker_receipt')box.append(wfElement('p','After restart, only retained counts and terminal state are available; private step observations are not persisted.'));
 wfControls();
}
async function wfReadReceipt(gen,token){
 if(!wf.receipt)return;
 const id=wf.receipt.id;
 if(!id){wfShowReceipt(wf.receipt);return;}
 const result=await request('/sessions/'+encodeURIComponent(id));
 if(!wfLive(gen,token)||wf.receipt?.id!==id)return;
 if(result.id!==id)throw Error('Session receipt identity mismatch.');
 wfShowReceipt(result);
}
function wfPoll(){
 clearTimeout(wf.timer);
 if(state.page==='workflows'&&state.token&&wf.receipt?.id&&!wfTerminal.has(wf.receipt.state)&&!wf.busy)
  wf.timer=setTimeout(()=>wfOperation(wfReadReceipt),1300);
}
function wfSecret(){
 const input=$('#wf-approval'),secret=input.value;input.value='';
 if(secret.length<32)throw Error('Enter the separately configured owner approval secret.');
 return {'X-Owner-Approval':secret};
}
function wfReview(message){return confirm(message);}
$('#wf-refresh').addEventListener('click',()=>wfOperation(wfLoadLibrary));
$('#wf-new').addEventListener('click',()=>{if(wf.busy||wf.dirty&&!confirm('Discard unsaved changes?'))return;wfDraft();wfDirty();});
$('#wf-add').addEventListener('click',()=>{if(!wfEditable())return;try{wfAdd();wfDirty();}catch(e){wfMessage(e.message);}});
$('#wf-reset').addEventListener('click',()=>{if(wf.record&&(!wf.dirty||confirm('Discard unsaved changes?')))wfOperation((g,t)=>wfLoad(wf.record.id,g,t));});
for(const id of ['id','description','device','timeout','stop'])$('#wf-'+id).addEventListener('input',wfDirty);
$('#wf-versions').addEventListener('change',()=>{wfClearVersionReview();wfControls();});
$('#wf-review-version').addEventListener('click',()=>wfOperation(async(g,t)=>{
 const record=wf.record,selector=$('#wf-versions'),version=Number(selector.value),expected=selector.selectedOptions[0]?.dataset.sha256;
 if(!record||wf.dirty||!Number.isSafeInteger(version)||version<1||!/^[a-f0-9]{64}$/.test(expected||''))return;
 wfClearVersionReview();const r=await request(wfPath(record.id,'/versions/'+version));
 if(!wfLive(g,t)||wf.record!==record||wf.dirty||Number(selector.value)!==version)return;
 if(r.ok!==true||r.review_contract!=='exact_historical_definition_v1'||r.id!==record.id||r.version!==version||r.sha256!==expected||r.current_version!==record.version||r.current_sha256!==record.sha256||typeof r.definition_json!=='string')throw Error('Historical definition or current version changed. Reload before review.');
 const bytes=new TextEncoder().encode(r.definition_json);const digest=[...new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))].map(x=>x.toString(16).padStart(2,'0')).join('');
 if(!wfLive(g,t)||wf.record!==record||wf.dirty||Number(selector.value)!==version)return;
 if(digest!==expected)throw Error('Historical definition bytes do not match the stored SHA-256.');
 const definition=JSON.parse(r.definition_json);if(!definition||typeof definition!=='object'||Array.isArray(definition))throw Error('Invalid historical definition.');
 wf.versionReview=r;$('#wf-historical-exact').textContent='Version '+version+' · SHA-256 '+digest+'\n'+JSON.stringify(definition,null,2);$('#wf-historical-panel').hidden=false;$('#wf-historical-panel').open=true;
 wfMessage('Review the exact historical definition. Restoring it creates a new unapproved draft, not an execution.');
}));
$('#wf-save').addEventListener('click',()=>wfOperation(async(g,t)=>{
 const draft=wfBuild();const result=await request('/v2/skills',{method:'POST',body:draft});
 if(!wfLive(g,t))return;
 if(result.id!==draft.id||result.state!=='draft')throw Error('Draft receipt not established.');
 await wfLoadLibrary(g,t);await wfLoad(draft.id,g,t);
}));
$('#wf-approve').addEventListener('click',()=>wfOperation(async(g,t)=>{
 const r=wf.record;if(!r||wf.dirty||!wfReview('Approve '+r.id+' version '+r.version+'? Exact SHA-256: '+r.sha256))return;
 const receipt=await request(wfPath(r.id,'/approve'),{method:'POST',headers:wfSecret(),body:{sha256:r.sha256,version:r.version}});
 if(wfLive(g,t)){if(receipt.id!==r.id||receipt.version!==r.version||receipt.sha256!==r.sha256||receipt.state!=='approved')throw Error('Exact version approval receipt not established. Reload before retrying.');await wfLoadLibrary(g,t);await wfLoad(r.id,g,t);}
}));
$('#wf-revoke').addEventListener('click',()=>wfOperation(async(g,t)=>{
 const r=wf.record;if(!r||wf.dirty||!wfReview('Revoke approval for '+r.id+'? Already admitted sessions require separate cancellation.'))return;
 await request(wfPath(r.id,'/revoke'),{method:'POST',headers:wfSecret()});
 if(wfLive(g,t)){await wfLoadLibrary(g,t);await wfLoad(r.id,g,t);}
}));
$('#wf-rollback').addEventListener('click',()=>wfOperation(async(g,t)=>{
 const r=wf.record,version=Number($('#wf-versions').value),review=wf.versionReview;
 if(!r||wf.dirty||!wfReviewedVersion(r,version)||!wfReview('Restore reviewed version '+version+' ('+review.sha256+') as a new unapproved draft instead of current version '+r.version+'? No execution follows.'))return;
 const headers=wfSecret();wfClearVersionReview();
 try{
  const receipt=await request(wfPath(r.id,'/rollback'),{method:'POST',headers,body:{version,current_sha256:r.sha256,current_version:r.version,target_sha256:review.sha256}});
  if(!wfLive(g,t))return;
  if(receipt.id!==r.id||receipt.version!==r.version+1||receipt.restored_from!==version||receipt.sha256!==review.sha256||receipt.state!=='draft'||receipt.owner_approval_required!==true)throw Error('Rollback receipt not established.');
  await wfLoadLibrary(g,t);await wfLoad(r.id,g,t);
 }catch(error){if(wfLive(g,t))throw Error('Restore not confirmed. Reload the exact skill and review before any retry. '+wfText(error?.message));}
}));
$('#wf-run').addEventListener('click',()=>wfOperation(async(g,t)=>{
 const r=wf.record;if(!r||wf.dirty||r.state!=='approved'||r.manual_execution_contract!=='exact_version_approval_v1'||
  !wfReview('Execute approved '+r.id+' v'+r.version+' on '+r.definition.device+'? Review the exact ordered steps first.'))return;
 const requestId='workflow-'+crypto.randomUUID();
 wfMessage('Submitting '+requestId+' once. If interrupted, inspect execution history before starting another run.');
 try{
  const result=await request(wfPath(r.id,'/run'),{method:'POST',body:{sha256:r.sha256,request_id:requestId,
    version:r.version,approval_ms:r.approved_ms}});
  if(!wfLive(g,t))return;
  if(result.skill!==r.id||result.sha256!==r.sha256||result.request_id!==requestId||
    result.version!==r.version||result.approval_ms!==r.approved_ms||!result.session)
    throw Error('Execution admission receipt mismatch.');
  wfShowReceipt(result.session);
 }catch(error){
  if(wfLive(g,t))await wfLoadHistory(r.id,g,t);
  throw Error('Run '+requestId+' not confirmed. Inspect retained history; no automatic replay. '+wfText(error.message));
 }
 await wfLoadHistory(r.id,g,t);await wfReadReceipt(g,t);
}));
$('#wf-cancel').addEventListener('click',()=>wfOperation(async(g,t)=>{
 if(!wf.receipt?.id||wfTerminal.has(wf.receipt.state))return;
 await request('/sessions/'+encodeURIComponent(wf.receipt.id)+'/cancel',{method:'POST'});
 if(wfLive(g,t))await wfReadReceipt(g,t);
}));
function wfAutoInteger(id,lo,hi){
 const value=Number($('#wf-auto-'+id).value);
 if(!$('#wf-auto-'+id).value.trim()||!Number.isSafeInteger(value)||value<lo||value>hi)
  throw Error('Invalid '+id+' value.');
 return value;
}
function wfAutoRender(data){
 const list=$('#wf-auto-list');list.replaceChildren();
 const rows=data.items||[];
 for(const row of rows){
  if(!/^[a-f0-9]{32}$/.test(row.id||'')||!row.definition||!row.receipt)continue;
  const r=row.receipt,d=row.definition,box=wfElement('div',undefined,'wf-step');
  box.append(wfElement('strong',d.skill_id+' · v'+d.version+' · '+row.state),
   wfElement('small',d.condition+' · Last observation: '+r.observation+' · Prerequisite: '+r.prerequisite),
   wfElement('small','Deadline: '+new Date(row.expires_ms).toLocaleString()),
   wfElement('small','Verified occurrences: '+(Array.isArray(r.occurrences)?r.occurrences.filter(x=>x.state==='completed').length:
     row.state==='completed'&&r.session?.state==='completed'&&r.session.completed_steps===r.session.steps_total&&r.session.failed_steps===0?1:0)+' / '+(d.max_runs||1)+
     (d.repeat_seconds?' · At least '+d.repeat_seconds+' seconds after completion':'')),
   wfElement('small',row.state==='waiting'?'Next check: '+new Date(row.next_ms).toLocaleString():'Current occurrence: '+(r.occurrence||1)),
   wfElement('small','Receipt: '+row.id));
  if(r.cancellation_requested)box.append(wfElement('p','Cancellation requested; no future occurrence may be admitted.'));
  if(r.pause_requested&&!r.cancellation_requested&&['running','dispatching'].includes(row.state))
   box.append(wfElement('p','Pause requested after the active occurrence; its actual receipt is still pending.'));
  if(Array.isArray(r.occurrences)&&r.occurrences.length){
   const history=wfElement('details');history.append(wfElement('summary','Occurrence history · '+r.occurrences.length));
   for(const occurrence of r.occurrences){
    const detail=wfElement('div',undefined,'wf-step');
    detail.append(wfElement('strong','Occurrence '+occurrence.index+' · '+occurrence.state),
      wfElement('small',new Date(occurrence.finished_ms).toLocaleString()+' · '+occurrence.request_id));
    if(occurrence.error)detail.append(wfElement('small',occurrence.error));
    if(occurrence.session?.id){
     const inspect=wfElement('button','Inspect this execution');inspect.type='button';
     inspect.addEventListener('click',()=>wfOperation(async(g,t)=>{wf.receipt=occurrence.session;await wfReadReceipt(g,t);}));
     detail.append(inspect);
    }
    history.append(detail);
   }
   box.append(history);
  }
  if(r.error)box.append(wfElement('p',r.error));
  if(row.state==='paused'||row.state==='waiting'||(['running','dispatching'].includes(row.state)&&!r.pause_requested&&!r.cancellation_requested)){
   const resume=row.state==='paused',operation=resume?'resume':'pause';
   const control=wfElement('button',resume?'Resume automation':row.state==='waiting'?'Pause automation':'Pause after current occurrence');control.type='button';
   control.addEventListener('click',()=>wfOperation(async(g,t)=>{
    if(!wfReview(resume?'Resume this exact unchanged grant before its original deadline?':'Pause future admission? Any active occurrence is not interrupted.'))return;
    const updated=await request('/v2/automations/'+row.id+'/'+operation,{method:'POST',headers:wfSecret()});
    if(wfLive(g,t))wfAutoRender({items:rows.map(x=>x.id===row.id?updated:x)});
   }));box.append(control);
  }
  if(['waiting','paused','running','dispatching'].includes(row.state)){
   const cancel=wfElement('button','Cancel automation');cancel.type='button';
   cancel.addEventListener('click',()=>wfOperation(async(g,t)=>{
    if(!wfReview('Cancel future work for this automation? Already executed steps cannot be undone.'))return;
    const updated=await request('/v2/automations/'+row.id+'/cancel',{method:'POST',headers:wfSecret()});
    if(wfLive(g,t))wfAutoRender({items:rows.map(x=>x.id===row.id?updated:x)});
   }));box.append(cancel);
  }
  if(r.session?.id){
   const review=wfElement('button','Inspect native session receipt');review.type='button';
   review.addEventListener('click',()=>wfOperation(async(g,t)=>{wf.receipt=r.session;await wfReadReceipt(g,t);}));
   box.append(review);
  }
  list.append(box);
 }
 if(!list.children.length)list.append(wfElement('p','No retained conditional workflows.'));
 $('#wf-auto-state').textContent='Retained automation receipts. Refresh to observe updated conditions and execution results.';
}
$('#wf-auto-condition').addEventListener('change',wfControls);
$('#wf-auto-runs').addEventListener('input',wfControls);
$('#wf-auto-refresh').addEventListener('click',()=>wfOperation(async(g,t)=>{
 const data=await request('/v2/automations',{headers:wfSecret()});
 if(wfLive(g,t))wfAutoRender(data);
}));
$('#wf-auto-create').addEventListener('click',()=>wfOperation(async(g,t)=>{
 const r=wf.record;
 if(!r||wf.dirty||!wfEditable(r)||r.state!=='approved'||!wfSchedulable(r.definition))return;
 const condition=$('#wf-auto-condition').value;
 const body={id:crypto.randomUUID().replaceAll('-',''),skill_id:r.id,sha256:r.sha256,version:r.version,
  approval_ms:r.approved_ms,condition,delay_seconds:wfAutoInteger('delay',1,2592000),
  lifetime_seconds:wfAutoInteger('lifetime',2,2592000),check_seconds:wfAutoInteger('check',15,3600),
  max_runs:wfAutoInteger('runs',1,32)};
 if(body.max_runs>1){
  body.repeat_seconds=wfAutoInteger('repeat',60,2592000);
  if(body.delay_seconds+body.repeat_seconds>=body.lifetime_seconds)throw Error('The recurrence interval must fit before the authorization deadline.');
 }
 if(body.delay_seconds>=body.lifetime_seconds)throw Error('First check must occur before expiry.');
 if(condition!=='time'){
  body.path=$('#wf-auto-path').value.trim();if(!body.path||body.path.length>2048)throw Error('Enter an authorized path.');
 }
 if(condition==='disk_free_at_or_below')body.free_bytes=wfAutoInteger('free',0,Number.MAX_SAFE_INTEGER);
 const prereq=$('#wf-auto-prerequisite').value.trim();
 if(prereq){if(!/^[a-f0-9]{32}$/.test(prereq))throw Error('Invalid prerequisite session ID.');body.prerequisite_session=prereq;}
 if(!wfReview('Authorize up to '+body.max_runs+' future execution(s) of '+r.id+' version '+r.version+'? Exact SHA-256: '+r.sha256+
  (body.repeat_seconds?'\nWait '+body.repeat_seconds+' seconds after verified completion; no overlap, no missed-run replay.':'')+
  '\nCondition: '+condition+(body.path?'\nPath: '+body.path:'')+
  (body.free_bytes!==undefined?'\nFree bytes: '+body.free_bytes:'')+
  '\nFirst check: '+body.delay_seconds+' seconds; check interval: '+body.check_seconds+' seconds; expiry: '+body.lifetime_seconds+' seconds.'+
  '\nPrerequisite: '+(prereq||'None')+'\nEach run needs a fresh matching observation. Failure or uncertainty stops the series. Only approved observation/wait/assertion steps.'))return;
 $('#wf-auto-state').textContent='Submitting once with receipt '+body.id+'.';
 try{
  const result=await request('/v2/automations',{method:'POST',headers:wfSecret(),body});
  if(!wfLive(g,t))return;
  if(result.id!==body.id)throw Error('Different automation identity.');
  wfAutoRender({items:[result]});
 }catch(error){
  if(wfLive(g,t))$('#wf-auto-state').textContent='Admission not confirmed: '+body.id+'. Refresh retained automations; no automatic replay.';
  throw error;
 }
}));
function wfEnter(){
 if(!wfSecure()){wfMessage('Use the local Windows dashboard or existing private HTTPS. The owner credential is never accepted on cleartext LAN.');wfControls();return;}
 if(!wf.record&&!$('#wf-steps').children.length)wfDraft();wfControls();
 if(state.token)wfOperation(wfLoadLibrary);
}
document.addEventListener('visibilitychange',()=>{if(document.hidden)$('#wf-approval').value='';});
wfControls();
