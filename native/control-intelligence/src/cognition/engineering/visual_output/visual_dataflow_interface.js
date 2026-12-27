// Source-bound typed dataflow interaction design. Actual selected local data
// is interpreted through the original native stage contract; no source files
// are invented, no remote access or production qualification is inferred.
const CVDataflowInterface=(()=>{
 const clone=v=>JSON.parse(JSON.stringify(v)),name=s=>String(s).replace(/_/g,' ').replace(/^./u,x=>x.toUpperCase()),ident=s=>typeof s==='string'&&/^[a-zA-Z][a-zA-Z0-9_]{0,63}$/.test(s);
 const allowed=new Set(['string','integer','number','boolean','nullable-string','nullable-integer','nullable-number','nullable-boolean']),formats=new Set(['json','csv','tsv']),own=(o,k)=>Object.hasOwn(o,k),obj=v=>v!==null&&typeof v==='object'&&!Array.isArray(v);
 function span(bytes,range){if(!Array.isArray(range)||range.length!==2||!range.every(Number.isSafeInteger)||range[0]<0||range[1]<=range[0]||range[1]>bytes.length)return null;try{return new TextDecoder('utf-8',{fatal:true}).decode(bytes.slice(range[0],range[1]));}catch(_){return null;}}
 const validSchema=s=>obj(s)&&Object.keys(s).length<=128&&Object.entries(s).every(([k,t])=>ident(k)&&allowed.has(t)),sameSchema=(a,b)=>Object.keys(a).length===Object.keys(b).length&&Object.entries(a).every(([k,v])=>b[k]===v);
 const keysOk=(k,s)=>Array.isArray(k)&&k.every(v=>own(s,v))&&new Set(k).size===k.length;
 const valueOk=(v,t)=>t?.startsWith('nullable-')&&v===null||({'string':()=>typeof v==='string','integer':()=>Number.isSafeInteger(v),'number':()=>typeof v==='number'&&Number.isFinite(v),'boolean':()=>typeof v==='boolean'}[String(t).replace(/^nullable-/,'')]?.()||false);
 function compile(q){
  const p=q.source.nativeDataflowInterfaceProjection,original=q.originalRequest||q.source.prose;
  if(p?.schema!=='asterion.control.original-dataflow-interaction-projection/1'||p.originalObjective!==original||p.externalEffectsAuthorized!==false||p.publicationAuthorized!==false||p.actualGeneratedApplicationExecuted!==false||p.actualOriginalSourceFilesRead!==false||p.actualOriginalOutputFilesWritten!==false)throw Error('An intact native original dataflow projection is required.');
  const a=p.inferredTypedMultiModuleArchitecture,bytes=new TextEncoder().encode(original);
  if(!obj(a?.originalNamedSources)||!formats.has(a.originalOutputFormat)||!Array.isArray(a.stages)||!a.stages.length||a.stages.length>(q.source.actualNativeInteractionResourceGrant?.actualSourceStageOrTransitionCapacity??64))throw Error('The original dataflow architecture is unresolved.');
  const sources=new Map();for(const [id,s]of Object.entries(a.originalNamedSources)){if(!ident(id)||!formats.has(s.format)||!validSchema(s.fields)||!Object.keys(s.fields).length)throw Error('Invalid original typed source declaration.');sources.set(id,{...s,id,label:name(id)});}
  if(!sources.has(a.initialSource))throw Error('Original initial source missing.');
  let current=sources.get(a.initialSource).fields;
  const stages=[];
  for(const [i,s]of a.stages.entries()){
   const text=span(bytes,s.originalSourceSpan),m=s.derivedMechanism,si=s.typedInput,so=s.typedOutput;
   if(!text||text!==s.exactOriginalClause||!validSchema(si)||!validSchema(so)||!sameSchema(current,si)||!obj(m))throw Error('Original dataflow stage source/schema changed.');
   const op=m.operation;let layout='structured-table';
   if(op==='filter'){if(!own(si,m.field)||!['eq','ne','lt','le','gt','ge'].includes(m.comparator)||typeof m.exclude!=='boolean')throw Error('Original filter mechanism unresolved.');layout='selection-comparison';}
   else if(op==='distinct'||op==='sort'){if(!keysOk(m.keys,si)||!m.keys.length)throw Error('Original ordering or identity key unresolved.');layout=op==='distinct'?'identity-review':'ordered-results';}
   else if(op==='derive'){const operand=v=>obj(v)&&(own(v,'sourceField')&&own(si,v.sourceField)||own(v,'originalLiteral')&&typeof v.originalLiteral==='number');if(own(si,m.targetField)||!own(so,m.targetField)||!operand(m.left)||!operand(m.right)||!['+','-','*','/'].includes(m.operator))throw Error('Original derived computation unresolved.');layout='calculation-review';}
   else if(op==='group-and-aggregate'){if(!keysOk(m.keys,si)||!Array.isArray(m.aggregates)||!m.aggregates.length||m.aggregates.some(v=>!['count','sum','mean','min','max'].includes(v.operation)||v.inputField!==null&&!own(si,v.inputField)||!own(so,v.targetField)||!span(bytes,v.sourceSpan)))throw Error('Original aggregation mechanism unresolved.');layout='aggregate-analysis';}
   else if(op==='limit'){if(!Number.isSafeInteger(m.count)||m.count<0)throw Error('Original result extent unresolved.');layout='selection-comparison';}
   else if(op==='project'){if(!keysOk(m.fields,si)||!m.fields.length)throw Error('Original field projection unresolved.');layout='schema-comparison';}
   else if(op==='join'){const other=sources.get(m.rightSource);if(!other||!own(si,m.leftKey)||!own(other.fields,m.rightKey)||typeof m.leftJoin!=='boolean')throw Error('Original typed source join unresolved.');layout='input-relationship';}
   else throw Error('Unsupported original dataflow operation: '+op);
   stages.push({...s,id:'stage-'+i,ordinal:i+1,sourceText:text,layout,operation:op,label:name(op.replace(/-/g,'_')),newFields:Object.keys(so).filter(k=>!own(si,k)),removedFields:Object.keys(si).filter(k=>!own(so,k))});current=so;
  }
  return{original,p,sources,initialSource:a.initialSource,outputFormat:a.originalOutputFormat,stages,outputSchema:current,unresolved:p.unresolvedOriginalRequirements||[],title:q.source.title||'Original dataflow'};
 }
 // Strict bounded JSON intake rejects duplicate keys, unsafe integer precision
 // loss, and nonfinite numbers instead of silently adopting JSON.parse behavior.
 function strictJson(s){
  let i=0,nodes=0;const ws=()=>{while(/\s/u.test(s[i]||'')&&i<s.length)i++;},fail=()=>{throw Error('Invalid original JSON data near character '+i);};
  function value(depth=0){if(depth>32||++nodes>300000)throw Error('Original data structure exceeds local preview bounds.');ws();const c=s[i];
   if(c==='"'){const start=i++;while(i<s.length){const v=s[i++];if(v==='\\'){i++;continue;}if(v==='"'){try{return JSON.parse(s.slice(start,i));}catch(_){fail();}}}fail();}
   if(c==='{'){i++;const o=Object.create(null),keys=new Set();ws();if(s[i]==='}'){i++;return o;}while(i<s.length){ws();if(s[i]!=='"')fail();const k=value(depth+1);if(keys.has(k))throw Error('Duplicate original JSON field: '+k);keys.add(k);ws();if(s[i++]!==':')fail();o[k]=value(depth+1);ws();const end=s[i++];if(end==='}')return o;if(end!==',')fail();}fail();}
   if(c==='['){i++;const a=[];ws();if(s[i]===']'){i++;return a;}while(i<s.length){a.push(value(depth+1));ws();const end=s[i++];if(end===']')return a;if(end!==',')fail();}fail();}
   for(const [literal,v]of [['true',true],['false',false],['null',null]])if(s.slice(i,i+literal.length)===literal){i+=literal.length;return v;}
   const m=/^-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?/.exec(s.slice(i));if(m){i+=m[0].length;const v=Number(m[0]);if(!Number.isFinite(v)||!/[.eE]/.test(m[0])&&!Number.isSafeInteger(v))throw Error('Original number exceeds exact local numeric preview range.');return v;}fail();
  }
  const v=value();ws();if(i!==s.length)fail();return v;
 }
 function separated(s,delimiter){
  const rows=[];let row=[],cell='',quoted=false,closed=false,started=false;
  const push=()=>{row.push(cell);cell='';closed=false;started=false;},finish=()=>{push();rows.push(row);row=[];if(rows.length>10001)throw Error('Original source exceeds local row bound.');};
  for(let i=0;i<s.length;i++){const c=s[i];if(quoted){if(c==='"'){if(s[i+1]==='"'){cell+='"';i++;}else{quoted=false;closed=true;}}else cell+=c;continue;}
   if(closed&&c!==delimiter&&c!=='\r'&&c!=='\n')throw Error('Unexpected content after quoted field.');
   if(c==='"'&&!started){quoted=true;started=true;continue;}if(c==='"')throw Error('Quote in original unquoted field.');if(c===delimiter){push();continue;}if(c==='\n'||c==='\r'){if(c==='\r'&&s[i+1]==='\n')i++;finish();continue;}started=true;cell+=c;
  }
  if(quoted)throw Error('Original delimited input has unclosed quote.');if(row.length||cell||started||closed)finish();
  const header=rows.shift();if(!header?.length||header.some(v=>!v)||new Set(header).size!==header.length)throw Error('Original input header missing or duplicated.');
  return rows.map((r,i)=>{if(r.length!==header.length)throw Error('Unexpected column count in original row '+(i+2));return Object.fromEntries(header.map((k,j)=>[k,r[j]]));});
 }
 function normalize(rows,schema,textual=false){
  if(!Array.isArray(rows)||rows.length>10000)throw Error('Original data must be a bounded array of records.');
  return rows.map((r,i)=>{if(!obj(r))throw Error('Original row '+(i+1)+' is not a record.');const out=Object.fromEntries(Object.entries(r));
   for(const [k,t]of Object.entries(schema)){if(!own(r,k))throw Error('Original row '+(i+1)+' is missing '+k);let v=r[k];const kind=t.replace(/^nullable-/,'');if(t.startsWith('nullable-')&&(v===null||textual&&v===''))v=null;else if(textual){if(kind==='number'||kind==='integer'){if(!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(v.trim())||kind==='integer'&&!/^[+-]?\d+$/.test(v.trim()))throw Error('Invalid original number at row '+(i+1)+': '+k);v=Number(v);}else if(kind==='boolean'){if(!['true','false','1','0'].includes(String(v).toLowerCase()))throw Error('Invalid original boolean at row '+(i+1)+': '+k);v=['true','1'].includes(String(v).toLowerCase());}}
    if(!valueOk(v,t))throw Error('Original field '+k+' in row '+(i+1)+' does not match '+t+' or exceeds exact local range.');out[k]=v;
   }return out;
  });
 }
 async function intake(file,source){
  if(file.size>5*1024*1024)throw Error('Original selected file exceeds local preview bound.');const bytes=new Uint8Array(await file.arrayBuffer());let text=new TextDecoder('utf-8',{fatal:true}).decode(bytes);if(text.charCodeAt(0)===0xfeff)text=text.slice(1);
  const rows=source.format==='json'?strictJson(text):separated(text,source.format==='csv'?',':'\t'),normalized=normalize(rows,source.fields,source.format!=='json'),digest=[...new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))].map(x=>x.toString(16).padStart(2,'0')).join('');
  return{sourceId:source.id,originalFileName:file.name,originalFileBytes:file.size,actualOriginalFileSha256:digest,rows:normalized,actualOriginalTypedRows:normalized.length,rawSelectedDataNotUploaded:true};
 }
 function cmp(a,b){if(a===null&&b===null)return 0;if(typeof a!==typeof b||a===null||b===null)return null;if(a===b)return 0;if(typeof a==='string'){const x=[...a],y=[...b];for(let i=0;i<Math.min(x.length,y.length);i++){const d=x[i].codePointAt(0)-y[i].codePointAt(0);if(d)return Math.sign(d);}return Math.sign(x.length-y.length);}if(typeof a==='number'||typeof a==='boolean')return a<b?-1:1;return null;}
 const key=(r,ks)=>JSON.stringify(ks.map(k=>r[k])),operand=(r,o)=>own(o,'sourceField')?r[o.sourceField]:o.originalLiteral;
 function arithmetic(a,op,b,t){if(typeof a!=='number'||typeof b!=='number')throw Error('Original numeric operand missing.');const v=op==='+'?a+b:op==='-'?a-b:op==='*'?a*b:op==='/'&&b!==0?a/b:NaN;if(!valueOk(v,t))throw Error('Derived numeric value exceeds exact local preview range.');return v;}
 function filterPredicate(v,o){const d=cmp(v,o.originalValue),good=o.comparator==='eq'?d===0:o.comparator==='ne'?d!==0:o.comparator==='lt'?d===-1:o.comparator==='le'?d===-1||d===0:o.comparator==='gt'?d===1:d===1||d===0;return good!==o.exclude;}
 function execute(rows,stage,inputs,model){
  const m=stage.derivedMechanism,op=m.operation;let out=[];
  if(op==='filter')out=rows.filter(r=>filterPredicate(r[m.field],m));
  else if(op==='distinct'){const seen=new Set();for(const r of rows){const k=key(r,m.keys);if(!seen.has(k)){seen.add(k);out.push(r);}}}
  else if(op==='sort'){if(rows.some(r=>m.keys.some(k=>r[k]===null)))throw Error('Original sort key has unsupported null ordering.');out=rows.map((r,i)=>({r,i})).sort((a,b)=>{for(const k of m.keys){const d=cmp(a.r[k],b.r[k]);if(d)return m.descending?-d:d;}return a.i-b.i;}).map(r=>r.r);}
  else if(op==='derive')out=rows.map(r=>({...r,[m.targetField]:arithmetic(operand(r,m.left),m.operator,operand(r,m.right),stage.typedOutput[m.targetField])}));
  else if(op==='limit')out=rows.slice(0,m.count);
  else if(op==='project')out=rows.map(r=>Object.fromEntries(m.fields.map(k=>[k,r[k]])));
  else if(op==='group-and-aggregate'){
   const groups=new Map();for(const r of rows){const k=key(r,m.keys);if(!groups.has(k))groups.set(k,[]);groups.get(k).push(r);}if(!m.keys.length&&!groups.size)groups.set('[]',[]);
   for(const [k,group]of groups){const result=Object.fromEntries(m.keys.map((f,i)=>[f,JSON.parse(k)[i]]));for(const a of m.aggregates){const values=a.inputField===null?[]:group.map(r=>r[a.inputField]);let v;
    if(a.operation==='count')v=a.inputField===null?group.length:values.filter(x=>x!==null).length;
    else if(a.operation==='sum'||a.operation==='mean'){let sum=0;for(const x of values)sum=arithmetic(sum,'+',x,a.operation==='mean'?'number':stage.typedOutput[a.targetField]);if(a.operation==='mean'&&!values.length)throw Error('Original mean of empty group.');v=a.operation==='mean'?arithmetic(sum,'/',values.length,'number'):sum;}
    else{if(!values.length)throw Error('Original extremum of empty group.');v=values[0];for(const x of values.slice(1)){const d=cmp(x,v);if(d===null)throw Error('Original extremum comparison has unresolved type.');if(d===(a.operation==='min'?-1:1))v=x;}}
    result[a.targetField]=v;
   }out.push(result);}
  }else if(op==='join'){
   const other=inputs.get(m.rightSource).rows,right=model.sources.get(m.rightSource),fields=Object.keys(right.fields).filter(k=>k!==m.rightKey).map(k=>[k,own(stage.typedInput,k)?m.rightSource+'_'+k:k]),index=new Map();
   for(const r of other){const k=key(r,[m.rightKey]);if(!index.has(k))index.set(k,[]);index.get(k).push(r);}
   for(const r of rows){const matched=index.get(key(r,[m.leftKey]))||[];if(!matched.length&&m.leftJoin){if(fields.some(([,z])=>own(r,z)))throw Error('Original joined field conflicts with source record.');out.push({...r,...Object.fromEntries(fields.map(([,z])=>[z,null]))});}for(const peer of matched){if(fields.some(([,z])=>own(r,z)))throw Error('Original joined field conflicts with source record.');out.push({...r,...Object.fromEntries(fields.map(([k,z])=>[z,peer[k]]))});if(out.length>10000)throw Error('Original join exceeds local preview result extent.');}if(out.length>10000)throw Error('Original join exceeds local preview result extent.');}
  }
  return normalize(out,stage.typedOutput);
 }
 // Independent structural checks on actual stage output. Source typed schema,
 // row order, subset, key multiplicity and original arithmetic are distinct.
 function assess(before,after,stage,inputs){
  const m=stage.derivedMechanism,op=m.operation,checks=[],add=(kind,pass,expected,actual)=>checks.push({kind,pass,expected,actual});
  const canon=r=>JSON.stringify(Object.keys(r).sort().map(k=>[k,r[k]])),a=before.map(canon),b=after.map(canon);
  add('actual-output-typed-schema',after.every(r=>Object.entries(stage.typedOutput).every(([k,t])=>own(r,k)&&valueOk(r[k],t))),Object.keys(stage.typedOutput).length,after.length);
  if(op==='filter'){const expected=before.filter(r=>filterPredicate(r[m.field],m)).map(canon);add('original-filter-source-subsequence',JSON.stringify(expected)===JSON.stringify(b),expected.length,b.length);}
  else if(op==='distinct'){const seen=new Set(),expected=[];for(let i=0;i<before.length;i++){const k=key(before[i],m.keys);if(!seen.has(k)){seen.add(k);expected.push(a[i]);}}add('first-original-key-occurrence-retained',JSON.stringify(expected)===JSON.stringify(b),seen.size,b.length);}
  else if(op==='sort'){let ordered=true;for(let i=1;i<after.length;i++){let d=0;for(const k of m.keys){d=cmp(after[i-1][k],after[i][k]);if(d)break;}if(d&&((m.descending&&d<0)||(!m.descending&&d>0)))ordered=false;}add('original-key-order-and-record-multiplicity',ordered&&JSON.stringify(a.slice().sort())===JSON.stringify(b.slice().sort()),a.length,b.length);}
  else if(op==='derive'){let match=before.length===after.length;for(let i=0;i<before.length&&match;i++){const row=after[i],original=Object.fromEntries(Object.entries(row).filter(([k])=>k!==m.targetField));match=canon(original)===a[i]&&row[m.targetField]===arithmetic(operand(before[i],m.left),m.operator,operand(before[i],m.right),stage.typedOutput[m.targetField]);}add('original-derived-value-and-source-fields-retained',match,a.length,b.length);}
  else if(op==='limit')add('original-prefix-bounded',JSON.stringify(a.slice(0,m.count))===JSON.stringify(b),Math.min(a.length,m.count),b.length);
  else if(op==='project')add('original-projection-only-requested-fields',after.length===before.length&&after.every((r,i)=>Object.keys(r).length===m.fields.length&&m.fields.every(k=>r[k]===before[i][k])),m.fields.length,after.length);
  else if(op==='group-and-aggregate'){const expected=new Map();for(const r of before){const k=key(r,m.keys);if(!expected.has(k))expected.set(k,[]);expected.get(k).push(r);}if(!m.keys.length&&!expected.size)expected.set('[]',[]);add('actual-group-key-representation',after.length===expected.size&&new Set(after.map(r=>key(r,m.keys))).size===expected.size&&after.every(r=>expected.has(key(r,m.keys))),expected.size,after.length);
   for(const ag of m.aggregates){let pass=true;for(const r of after){const group=expected.get(key(r,m.keys))||[],values=ag.inputField===null?[]:group.map(v=>v[ag.inputField]);let n;if(ag.operation==='count')n=ag.inputField===null?group.length:values.filter(v=>v!==null).length;else if(ag.operation==='sum'||ag.operation==='mean'){n=values.reduce((s,v)=>s+v,0);if(ag.operation==='mean')n/=values.length;}else n=values.reduce((v,x)=>cmp(x,v)===(ag.operation==='min'?-1:1)?x:v,values[0]);if(r[ag.targetField]!==n)pass=false;}add('original-aggregate-value:'+ag.targetField,pass,ag.operation,after.length);}
  }else if(op==='join'){const other=inputs.get(m.rightSource).rows,typed=stage.typedInput,originalRightFields=Object.keys(stage.typedOutput).filter(k=>!own(typed,k)),groups=new Map();for(const peer of other){const k=key(peer,[m.rightKey]);(groups.get(k)||groups.set(k,[]).get(k)).push(peer);}let expected=0,actualPairs=new Map();for(const r of after){const k=canon(r);actualPairs.set(k,(actualPairs.get(k)||0)+1);}let preserved=true;for(const r of before){const matching=groups.get(key(r,[m.leftKey]))||[];const witnesses=matching.length?matching:m.leftJoin?[null]:[];for(const peer of witnesses){const row={...r};for(const col of originalRightFields){const sourceCol=col.startsWith(m.rightSource+'_')&&own(typed,col.slice(m.rightSource.length+1))?col.slice(m.rightSource.length+1):col;row[col]=peer===null?null:peer[sourceCol];}const k=canon(row),n=actualPairs.get(k)||0;if(!n)preserved=false;else actualPairs.set(k,n-1);expected++;}}add('original-join-row-and-pair-multiplicity',after.length===expected&&preserved&&[...actualPairs.values()].every(v=>v===0),expected,after.length);}
  return checks;
 }
 function run(model,inputs){let rows=inputs.get(model.initialSource)?.rows;if(!rows)throw Error('Select all required original input files first.');const receipts=[],results=[];for(const stage of model.stages){const before=rows;try{rows=execute(before,stage,inputs,model);const checks=assess(before,rows,stage,inputs);const receipt={sourceStage:stage.id,originalClause:stage.sourceText,actualInputRowCount:before.length,actualOutputRowCount:rows.length,actualInputFields:Object.keys(stage.typedInput),actualOutputFields:Object.keys(stage.typedOutput),independentActualStageChecks:checks,actualSourceContractStagePass:checks.every(v=>v.pass)};receipts.push(receipt);results.push({stage,before:before.slice(0,60),after:rows.slice(0,60),actualFullInputRowCount:before.length,actualFullOutputRowCount:rows.length,boundedPreview:true,receipt});if(!receipt.actualSourceContractStagePass)return{ok:false,receipts,results,error:'Independent local stage check did not qualify.'};}catch(e){return{ok:false,receipts,results,error:String(e.message||e),failedStage:stage.id};}}
  return{ok:true,receipts,results,output:rows,actualOriginalLocalSourceDataExecuted:true,productionRuntimeQualified:false,externalEffectsExecuted:false};
 }
 function serialize(rows,format,schema){if(format==='json')return JSON.stringify(rows,null,2);const delimiter=format==='tsv'?'\t':',',keys=[...new Set([...Object.keys(schema),...rows.flatMap(r=>Object.keys(r))])],field=v=>{const s=v===null?'':typeof v==='object'?JSON.stringify(v):String(v??'');return s.includes(delimiter)||/["\r\n]/.test(s)?'"'+s.replace(/"/g,'""')+'"':s;};return[keys.map(field).join(delimiter),...rows.map(r=>keys.map(k=>field(r[k])).join(delimiter))].join('\r\n')+'\r\n';}
 return{compile,intake,run,serialize,name};
})();
