(()=>{
 const q=JSON.parse(document.getElementById('original').textContent),host=document.getElementById('art'),state=document.getElementById('state'),note=document.getElementById('note'),save=document.getElementById('save');
 const h=(tag,text='')=>{const e=document.createElement(tag);e.textContent=text;return e;};
 let current=null,changes={},history=[],generation=0,w0=0,timer,learned=null,observed=false;
 const requiresLearned=q.source.kind==='learned-visual-artifact'||q.source.kind==='reviewed-learned-visual-artifact';
 const controls=h('fieldset'),pick=h('select'),curve=h('select'),layers=h('select'),tone=h('select'),viewPick=h('select'),up=h('button','Move view earlier'),down=h('button','Move view later'),apply=h('button','Revise shared visual program'),undo=h('button','Undo artifact revision'),exportPack=h('button','Save visual artifact ZIP'),print=h('button','Print complete visual artifact'),status=h('p');
 controls.append(h('legend','Edit one shared program and recompose its dependent views.'));
 pick.id='artifact-concept';curve.id='artifact-contour';layers.id='artifact-layers';tone.id='artifact-palette';viewPick.id='artifact-view';up.id='artifact-view-up';down.id='artifact-view-down';apply.id='artifact-apply';undo.id='artifact-undo';status.id='artifact-status';status.setAttribute('role','status');
 const mount=(label,input,opts)=>{const a=h('label',label+' ');for(const[v,t]of opts){const o=h('option',t);o.value=v;input.append(o);}a.append(input);controls.append(a);};
 mount('Concept program',pick,[]);mount('Contour',curve,[['auto','Original derived contour'],['faceted','Faceted abstract contour'],['invented-contour','Fluid invented contour']]);
 mount('Material layering',layers,[['auto','Original derived layers'],['1','Restrained layers'],['3','Layered expression']]);mount('Palette temperature',tone,[['auto','Original objective'],['warm','Warm'],['cool','Cool']]);mount('View order',viewPick,[]);
 controls.append(up,down,apply,undo,exportPack,print,status);document.querySelector('article').prepend(controls);apply.disabled=undo.disabled=exportPack.disabled=print.disabled=up.disabled=down.disabled=true;
 const paper=h('style');document.head.append(paper);
 const css=h('style');css.textContent=`
 [data-artifact-page]{background:#fff;margin:18px 0;padding:clamp(12px,2.4vw,25px);border:1px solid #c9d1cf;border-radius:4px;box-shadow:0 6px 20px #122b2210}
 [data-artifact-page] header{display:grid;grid-template-columns:1fr auto;align-items:baseline;gap:12px;padding:0 0 12px;color:#243b3d}
 [data-artifact-page] header h2{margin:0;font:600 clamp(17px,2.2vw,26px)/1.2 system-ui,sans-serif;letter-spacing:-.02em}
 [data-artifact-page] header small{font-size:12px;color:#5a6c68;font-variant-numeric:tabular-nums}
 [data-artifact-page] svg{width:100%;height:auto;border-radius:2px;display:block}
 [data-artifact-page] .view-caption{font-size:13px;color:#475c57;padding:10px 0 0;line-height:1.45}
 [data-artifact-page] details{font-size:12px;border-top:1px solid #d5dddd;margin-top:8px;padding:8px 0}
 .artifact-summary{padding:14px;background:#fff;margin-top:14px;border:1px solid #c9d1cf}
 fieldset label{display:inline-flex;align-items:center;gap:5px;margin:6px 10px 6px 0}fieldset button{margin:4px}
 @media print{body{margin:0;background:#fff}article{padding:0;max-width:none}article>fieldset,article>footer,#state,.artifact-summary,[data-artifact-page] details{display:none!important}
  [data-artifact-page]{break-after:page;page-break-after:always;break-inside:avoid;box-shadow:none;border:0;margin:0;padding:0;border-radius:0}
  [data-artifact-page]:last-of-type{break-after:auto;page-break-after:auto}
  [data-artifact-page] svg{max-height:160mm;max-width:100%;object-fit:contain;print-color-adjust:exact;-webkit-print-color-adjust:exact}
  [data-artifact-page] header h2{font-size:15pt}[data-artifact-page] .view-caption{font-size:9pt}}
 `;document.head.append(css);
 function deliver(blob,name){const u=URL.createObjectURL(blob),a=h('a');a.href=u;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(u),1500);}
 function download(text,type,name){deliver(new Blob([text],{type}),name);}
 function present(result){
  host.replaceChildren();current=result;paper.textContent='@media print{@page{size:'+result.manifest.printPagePolicy.format+';margin:12mm}}';const old=pick.value,oldView=viewPick.value;pick.replaceChildren();viewPick.replaceChildren();
  for(const n of result.prepared.model.nodes){const o=h('option',n.label);o.value=n.id;pick.append(o);}if(result.prepared.model.nodes.some(n=>n.id===old))pick.value=old;
  for(const page of result.pages){const v=h('option',page.spec.title);v.value=page.spec.id;viewPick.append(v);}
  if(result.pages.some(p=>p.spec.id===oldView))viewPick.value=oldView;
  for(const [i,page]of result.pages.entries()){
   const section=h('section');section.dataset.artifactPage=page.spec.id;const hd=h('header'),t=h('h2',page.spec.title),ordinal=h('small',String(i+1).padStart(2,'0')+' / '+String(result.pages.length).padStart(2,'0'));hd.append(t,ordinal);
   const desc=h('p',page.spec.kind==='comparison'?'Comparable visual forms at a common normalized program-coordinate scale; not actual physical dimensions.':page.spec.kind==='section'?'Symbolic interior and aperture relationships; no physical cross-section is established.':page.spec.kind==='exploded'?'The same source-qualified component programs shown separately; original relationships remain in the full artifact.':page.spec.kind==='flow'||page.spec.kind==='sequence'?'Original functional relationships; actual causal or chronological truth is not established.':'Source-linked visual composition using the same retained concept programs.');desc.className='view-caption';
   const details=h('details');details.append(h('summary','Inspect projection and measured visual evidence'),h('pre',JSON.stringify({projection:page.semantics,programPins:page.report.retainedProgramPins,measuredConstraints:page.report.passMeasuredConstraints,svgSha256:page.sha256},null,2)));
   section.append(hd,page.svg,desc,details);host.append(section);
  }
  const summary=h('div');summary.className='artifact-summary';summary.append(h('strong','Cross-view assessment'),h('p',result.manifest.crossViewAssessment.exactProgramPinsConsistent?'The exact same source-qualified visual programs are retained across every view.':'Cross-view program identity remains unresolved.'),h('p',result.manifest.crossViewAssessment.allOriginalRelationsRepresented?'Every original relation is retained in at least one view.':'One or more original relation views remain unresolved.'));
  const d=h('details');d.append(h('summary','Inspect complete artifact evidence'),h('pre',JSON.stringify(result.manifest.crossViewAssessment,null,2)));summary.append(d);host.append(summary);
  apply.disabled=save.disabled=exportPack.disabled=print.disabled=!result.manifest.passMeasuredConstraints;undo.disabled=!history.length;up.disabled=down.disabled=false;state.style.display='none';
  note.textContent=result.manifest.passMeasuredConstraints?'Complete multi-view vector artifact · measured cross-view program identity and layout · artistic quality unverified':'Artifact candidate formed; one or more measured view or consistency constraints remain unresolved.';
  document.dispatchEvent(new CustomEvent('control-visual-rendered',{detail:result.manifest}));
 }
 async function render(next,action='initial',reuse=false){
  const n=++generation,w=Math.floor(host.getBoundingClientRect().width);if(!w)return false;
  const stage=h('div');Object.assign(stage.style,{position:'absolute',top:'0',left:'0',visibility:'hidden',pointerEvents:'none',width:w+'px'});document.body.append(stage);apply.disabled=undo.disabled=exportPack.disabled=print.disabled=true;
  try{const r=await CVArtifact.compose(q,stage,{width:w,changes:next,learnedVocabulary:learned,sourceFilesObservedThisOpen:observed,retainedPreparation:reuse&&current?current.prepared:null});if(n!==generation)return false;if(action!=='initial'&&action!=='source'&&!r.manifest.passMeasuredConstraints)throw Error('The revised multi-view artifact did not satisfy original view/consistency constraints; the previous artifact remains.');
   r.manifest.revision={kind:action,retainedEdits:next,originalObjectiveUnchanged:true,geometryProgramsReused:reuse&&!!current};changes=next;w0=w;present(r);return true;
  }catch(e){if(n!==generation)return false;if(current){status.textContent=e.message;apply.disabled=false;undo.disabled=!history.length;exportPack.disabled=print.disabled=!current.manifest.passMeasuredConstraints;}else{state.style.display='';state.textContent=e.message;note.textContent='No qualified multi-view artifact established.';}
   document.dispatchEvent(new CustomEvent('control-visual-unresolved',{detail:{reason:e.message,priorArtifactPreserved:!!current}}));return false;
  }finally{stage.remove();}
 }
 apply.onclick=async()=>{if(!current)return;const next={geometry:{...changes.geometry},style:{...changes.style},viewOrder:changes.viewOrder||[]},g={...next.geometry[pick.value]};
  if(curve.value==='auto')delete g.geometry;else g.geometry=curve.value;if(layers.value==='auto')delete g.layers;else g.layers=+layers.value;if(tone.value==='auto')delete next.style.tone;else next.style.tone=tone.value;next.geometry[pick.value]=g;
  history.push(changes);if(await render(next,'edit'))status.textContent='All dependent views recomposed from one revised program graph.';else history.pop();undo.disabled=!history.length;
 };
 async function move(delta){if(!current)return;const order=current.pages.map(p=>p.spec.id),i=order.indexOf(viewPick.value),j=i+delta;if(i<1||j<1||j>=order.length)return;[order[i],order[j]]=[order[j],order[i]];
  const next={...changes,viewOrder:order};history.push(changes);if(await render(next,'view-order',true))status.textContent='View order revised using the exact retained visual programs.';else history.pop();undo.disabled=!history.length;
 }
 up.onclick=()=>move(-1);down.onclick=()=>move(1);undo.onclick=async()=>{const p=history.pop();if(!p)return;if(await render(p,'undo'))status.textContent='Prior multi-view design restored.';else history.push(p);undo.disabled=!history.length;};
 save.onclick=()=>{if(current&&!save.disabled)download(CVArtifact.svgText(current.atlas),'image/svg+xml;charset=utf-8','control-visual-atlas.svg');};
 exportPack.onclick=()=>{if(!current||exportPack.disabled)return;const files=current.pages.map(p=>({name:p.spec.id+'.svg',text:CVArtifact.svgText(p.svg)}));files.push({name:'visual-atlas.svg',text:CVArtifact.svgText(current.atlas)},{name:'artifact-manifest.json',text:JSON.stringify(current.manifest,null,2)});
  if(learned)files.push({name:'learned-visual-operators.json',text:JSON.stringify(learned,null,2)});deliver(CVArtifact.zip(files),'control-visual-artifact.zip');};
 print.onclick=()=>{if(current&&!print.disabled)window.print();};
 const schedule=()=>{clearTimeout(timer);timer=setTimeout(()=>{if((!requiresLearned||learned)&&Math.abs(Math.floor(host.getBoundingClientRect().width)-w0)>2)render(changes,'resize',true);},100);};new ResizeObserver(schedule).observe(host);
 if(requiresLearned){
  const learner=h('fieldset'),images=h('input'),prior=h('input'),saveModel=h('button','Save learned visual basis'),learnerStatus=h('p');images.type='file';images.accept='image/png';images.multiple=true;images.id='artifact-learning-images';prior.type='file';prior.accept='application/json,.json';prior.id='artifact-learning-model';saveModel.type='button';saveModel.disabled=true;
  const l=h('label','Select 2–6 original PNG forms '),l2=h('label','Or reopen an induced visual model ');l.append(images);l2.append(prior);learner.append(h('legend','Original visual vocabulary for every artifact view'),l,l2,saveModel,learnerStatus);document.querySelector('article').prepend(learner);
  let token=0;async function establish(v,sourceObserved){learned=v;observed=sourceObserved;current=null;changes={};history=[];saveModel.disabled=false;learnerStatus.textContent='Learned basis retained for the complete multi-view program graph.';await render(changes,'source');}
  images.onchange=async()=>{const n=++token,files=[...images.files];images.disabled=prior.disabled=true;try{if(files.length<2||files.length>6)throw Error('Select two to six original PNGs.');const assets=[];for(const [i,f]of files.entries())assets.push({name:f.name.replace(/\.png$/i,'').slice(0,80)||'Reference '+(i+1),...await CVSelected.capture(f)});const model=await CVLearnedGeometry.learn(assets);if(n===token)await establish(model,true);}catch(e){if(n===token)learnerStatus.textContent=e.message;}finally{images.disabled=prior.disabled=false;}};
  prior.onchange=async()=>{const n=++token,f=prior.files[0];if(!f)return;images.disabled=prior.disabled=true;try{if(f.size>150000)throw Error('The data-only learned basis exceeds the model size limit.');const model=await CVLearnedGeometry.reopen(JSON.parse(await f.text()));if(n===token)await establish(model,false);}catch(e){if(n===token)learnerStatus.textContent=e.message;}finally{images.disabled=prior.disabled=false;}};
  saveModel.onclick=()=>{if(learned)download(JSON.stringify(learned,null,2),'application/json','control-learned-visual-operators.json');};state.textContent='Select original visual forms or a saved learned contour basis before producing the artifact.';
 }else render(changes);
})();
