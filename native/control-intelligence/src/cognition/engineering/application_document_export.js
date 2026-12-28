/* Compile actual source output into an ordinary portable document.
 * Only a presently observed generated source result or durable source
 * state is admitted; no fabricated data, source execution, or network. */
function documentEscape(value){return String(value).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;').replaceAll("'",'&#39;');}
function documentRole(key){return String(key).replaceAll('_',' ').replace(/([a-z])([A-Z])/g,'$1 $2');}
function documentScalar(value){
 if(value===null)return 'None';
 if(value===undefined)return 'Not present';
 if(typeof value==='boolean')return value?'Yes':'No';
 if(typeof value==='object')return JSON.stringify(value,null,2);
 return String(value);
}
function documentShapeOf(value){
 if(value===null)return {kind:'null'};
 if(Array.isArray(value))return {kind:'array',items:value.length?documentShapeOf(value[0]):{kind:'any'}};
 if(typeof value==='object')return {kind:'record',fields:Object.fromEntries(Object.entries(value).map(([k,v])=>[k,documentShapeOf(v)])),additional:false};
 if(typeof value==='number')return {kind:Number.isInteger(value)?'integer':'number'};
 return {kind:typeof value};
}
function orderedDocumentFields(value,shape){
 const exact=Object.keys(shape?.fields||{}).filter(k=>Object.hasOwn(value,k));
 return [...exact,...Object.keys(value).filter(k=>!exact.includes(k))];
}
function documentScalarCell(value){
 const rendered=documentEscape(documentScalar(value));
 return value!==null&&typeof value==='object'?'<pre>'+rendered+'</pre>':rendered;
}
function documentBlock(title,value,shape,depth=2){
 if(!shape||shape.kind==='any'||shape.kind==='union')shape=documentShapeOf(value);
 const level=Math.min(depth,6),heading=title?'<h'+level+'>'+documentEscape(documentRole(title))+'</h'+level+'>':'';
 if(Array.isArray(value)){
  if(!value.length)return '<section>'+heading+'<p class="empty">No records.</p></section>';
  const items=shape.items||documentShapeOf(value[0]);
  if(value.every(row=>row!==null&&typeof row==='object'&&!Array.isArray(row))){
   // Table columns are the actual union of observed keys, ordered by the
   // original declared result roles. Missing values are never invented.
   const keys=[...new Set([...Object.keys(items.fields||{}),...value.flatMap(row=>Object.keys(row))])].filter(k=>value.some(row=>Object.hasOwn(row,k)));
   const table='<table><caption>'+documentEscape(value.length+' original records')+'</caption><thead><tr>'+keys.map(k=>'<th scope="col">'+documentEscape(documentRole(k))+'</th>').join('')+'</tr></thead><tbody>'+value.map(row=>'<tr>'+keys.map(k=>'<td>'+documentScalarCell(row[k])+'</td>').join('')+'</tr>').join('')+'</tbody></table>';
   return '<section>'+heading+'<div class="table-wrap">'+table+'</div></section>';
  }
  if(value.every(v=>v===null||typeof v!=='object'))return '<section>'+heading+'<ol>'+value.map(v=>'<li>'+documentScalarCell(v)+'</li>').join('')+'</ol></section>';
  return '<section>'+heading+value.map((v,i)=>documentBlock('Entry '+(i+1),v,items,depth+1)).join('')+'</section>';
 }
 if(value!==null&&typeof value==='object'){
  const keys=orderedDocumentFields(value,shape),simple=keys.filter(k=>value[k]===null||typeof value[k]!=='object'),nested=keys.filter(k=>!simple.includes(k));
  const facts=simple.length?'<dl class="facts">'+simple.map(k=>'<div><dt>'+documentEscape(documentRole(k))+'</dt><dd>'+documentScalarCell(value[k])+'</dd></div>').join('')+'</dl>':'';
  return '<section>'+heading+facts+nested.map(k=>documentBlock(k,value[k],shape.fields?.[k],depth+1)).join('')+'</section>';
 }
 return '<section>'+heading+'<p class="value">'+documentScalarCell(value)+'</p></section>';
}
function currentDocumentSource(){
 if(!snapshot)return null;
 if(plan.runtimeMode==='state'&&Object.hasOwn(snapshot,'state'))return {value:snapshot.state,shape:plan.stateContract?.stateShape,kind:'Durable source state',revision:snapshot.version};
 if(Object.hasOwn(snapshot,'result'))return {value:snapshot.result,shape:plan.publicOutput,kind:'Observed source result',revision:snapshot.revision??snapshot.version};
 return null;
}
function createObservedDocument(){
 const source=currentDocumentSource();if(!source)throw Error('No observed source result is available.');
 const title=plan.title||'Application result';
 const authority=plan.exactOriginalObjectiveSha256||'';
 const revision=source.revision===undefined?'':('<dt>Source revision</dt><dd>'+documentEscape(source.revision)+'</dd>');
 const html='<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>'+documentEscape(title)+'</title><style>'+
 ':root{color-scheme:light;font:15px/1.6 system-ui,sans-serif;color:#14242a;background:#fff}*{box-sizing:border-box}body{max-width:980px;margin:0 auto;padding:2.5rem}header{border-bottom:3px solid #176a67;padding-bottom:1.6rem;margin-bottom:2rem}header small{font-weight:700;letter-spacing:.08em;color:#176a67;text-transform:uppercase}h1{font-size:2rem;line-height:1.14;margin:.5rem 0}h2,h3,h4,h5,h6{line-height:1.3;margin:1.5rem 0 .65rem;color:#153f42}section{margin:.5rem 0 1.4rem;min-width:0}section section{border-left:2px solid #d5e0e1;padding-left:1rem}.facts{display:grid;grid-template-columns:repeat(auto-fit,minmax(12rem,1fr));gap:.8rem;margin:.75rem 0}.facts div{background:#f1f5f5;border:1px solid #dbe5e5;padding:.8rem;border-radius:.5rem}dt{font-weight:650;font-size:.85rem;color:#416065}dd{margin:.15rem 0;overflow-wrap:anywhere;white-space:pre-wrap}table{width:100%;border-collapse:collapse;font-size:.88rem;margin:.5rem 0}caption{text-align:left;color:#416065;font-weight:600;margin-bottom:.5rem}th,td{text-align:left;border-bottom:1px solid #cbd9da;padding:.55rem;vertical-align:top;overflow-wrap:anywhere}th{background:#e8f1f1;font-weight:650}thead{display:table-header-group}pre{white-space:pre-wrap;overflow-wrap:anywhere;margin:0;font:inherit}.table-wrap{overflow:auto}.empty{color:#65787b;font-style:italic}.value{white-space:pre-wrap;overflow-wrap:anywhere}footer{margin-top:3rem;padding-top:1rem;border-top:1px solid #ccd7d7;font-size:.8rem;color:#4a6367;overflow-wrap:anywhere}@media print{body{padding:0;max-width:none}h2,h3,h4{break-after:avoid}.facts div,tr{break-inside:avoid}.table-wrap{overflow:visible}table{font-size:10pt}}@page{size:auto;margin:15mm}'+
 '</style></head><body><header><small>'+documentEscape(source.kind)+'</small><h1>'+documentEscape(title)+'</h1><p>Generated from the current actual application source output.</p><dl>'+revision+'</dl></header><main>'+
 documentBlock('',source.value,source.shape||documentShapeOf(source.value))+
 '</main><footer><p>Original objective SHA-256: '+documentEscape(authority)+'</p><p>This document presents the actual local source result. It does not establish independent correctness, external verification, or publication authorization.</p></footer></body></html>';
 return html;
}
function renderDocumentArtifactAction(content){
 if(!currentDocumentSource())return;
 const bar=el('div');bar.className='surface-collection-actions';
 const button=el('button','Export source-result document');button.type='button';
 button.onclick=()=>{try{const html=createObservedDocument();const blob=new Blob([html],{type:'text/html;charset=utf-8'}),url=URL.createObjectURL(blob);
  const a=el('a');a.href=url;a.download=(plan.title||'source-result').replace(/[^a-zA-Z0-9._-]+/g,'-').replace(/^-+|-+$/g,'').slice(0,70)+'.html';document.body.append(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(url),2000);
  $('#status').textContent='Source-result document exported. Open it for printing or PDF saving.';
 }catch(error){$('#status').textContent=error.message;}};
 bar.append(button);content.append(bar);
}
