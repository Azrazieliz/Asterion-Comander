(()=>{
 const q=JSON.parse(document.getElementById('original').textContent),host=document.getElementById('art'),state=document.getElementById('state'),note=document.getElementById('note'),save=document.getElementById('save');
 const h=(tag,text='')=>{const e=document.createElement(tag);e.textContent=text;return e;};
 let current=null,changes={},history=[],generation=0,w0=0,timer,learnedVocabulary=null,sourceFilesObservedThisOpen=false;
 const requiresLearned=q.source.kind==='learned-conceptual-illustration'||q.source.kind==='reviewed-learned-conceptual-illustration';
 const fs=h('fieldset'),pick=h('select'),curve=h('select'),material=h('select'),tone=h('select'),apply=h('button','Revise original composition'),undo=h('button','Undo revision'),proof=h('button','Save visual program'),status=h('p');
 fs.append(h('legend','Refine an invented visual concept while preserving the original graph.'));
 pick.id='conceptual-component';curve.id='conceptual-contour';material.id='conceptual-material';tone.id='conceptual-tone';apply.id='conceptual-apply';undo.id='conceptual-undo';status.id='conceptual-status';status.setAttribute('role','status');
 const mount=(label,input,options)=>{const a=h('label',label+' ');for(const[v,t]of options){const o=h('option',t);o.value=v;input.append(o);}a.append(input);fs.append(a);};
 mount('Concept',pick,[]);mount('Contour',curve,[['auto','Original derived contour'],['faceted','Faceted abstract contour'],['invented-contour','Fluid invented contour']]);
 mount('Material layers',material,[['auto','Original derived layers'],['matte','Matte / restrained'],['metallic','Layered metallic'],['translucent','Layered translucent']]);
 mount('Palette temperature',tone,[['auto','Original objective'],['warm','Warm'],['cool','Cool']]);const revisionText=h('textarea'),revisionApply=h('button','Apply scoped visual revision');revisionText.setAttribute('aria-label','Natural-language scene revision');revisionText.placeholder='Describe the change using the original concept names. You can explicitly preserve other actors.';revisionText.rows=2;revisionText.maxLength=2000;revisionApply.type='button';revisionApply.disabled=true;const revisionLabel=h('label','Natural-language revision ');revisionLabel.append(revisionText);fs.append(apply,undo,proof,revisionLabel,revisionApply,status);document.querySelector('article').append(fs);apply.disabled=undo.disabled=proof.disabled=true;
 function download(text,type,name){const u=URL.createObjectURL(new Blob([text],{type})),a=h('a');a.href=u;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(u),1500);}
 function present(r,stage){
  host.replaceChildren(r.svg);current=r;const old=pick.value;pick.replaceChildren();
  for(const n of r.model.nodes){const o=h('option',n.label);o.value=n.id;pick.append(o);}if(r.model.nodes.some(n=>n.id===old))pick.value=old;
  const cap=h('figcaption'),d=h('details');d.append(h('summary','Inspect original symbolic visual programs'),h('p',r.report.generatedGeometryPrograms.length+' independently synthesized contour programs · '+r.report.originalRelations.length+' original or conditional source relationships. These are symbolic visual ideas, not asserted object likenesses.'));
  for(const n of r.report.conceptBindings){const detail=h('p',n.label+' · '+n.meaning.geometry+' · '+n.meaning.apertureCount+' derived apertures · '+n.referenceAnchorIds.length+' source anchors');detail.dataset.conceptEvidence=n.id;d.append(detail,h('pre',JSON.stringify({sourceSpans:n.descriptionSpans,meaning:n.meaning},null,2)));}
  const critique=r.report.independentPaintedComposition;if(critique){const review=h('details');review.append(h('summary','Independent painted-composition critique'));
   if(critique.state==='actual-paint-measured'){review.append(h('p',critique.measuredImprovement?'Reframed the composition after independently rasterizing alternatives and preserving painted concept contributions.':'The original framing was retained or no stronger measured alternative was found.'));
    review.append(h('p','Measured painted coverage: '+(critique.selectedMeasurement.foregroundFraction*100).toFixed(1)+'% · mean foreground contrast: '+critique.selectedMeasurement.averageForegroundContrast.toFixed(2)+' · '+critique.candidateMeasurements.length+' candidate framings.'));
    for(const row of critique.selectedLayerContributions){const name=r.model.nodes.find(n=>n.id===row.id)?.label||row.id;review.append(h('p',name+': '+row.independentlyPaintedContributionPixels+' contributing pixels; '+(row.visibleSaliencyShare*100).toFixed(1)+'% measured saliency.'));}
    if(critique.goals.issues.length)review.append(h('p','Original composition cues require interpretation: '+critique.goals.issues.map(x=>x.kind).join(', ')+'.'));
   }else review.append(h('p','Painted composition not independently qualified: '+(critique.reason||critique.state)));
   review.append(h('p','These are measured visual proxies, not evidence that the aesthetic objective or professional quality is established.'));d.append(review);
  }
  cap.append(d);host.append(cap);
  for(const g of r.svg.querySelectorAll('[data-concept]')){g.setAttribute('tabindex','0');g.setAttribute('role','button');const select=()=>{pick.value=g.dataset.concept;d.open=true;for(const e of d.querySelectorAll('[data-concept-evidence]'))e.style.fontWeight=e.dataset.conceptEvidence===pick.value?'700':'400';};g.addEventListener('click',select);g.addEventListener('keydown',e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();select();}});}
  apply.disabled=save.disabled=!r.report.passMeasuredConstraints;revisionApply.disabled=false;proof.disabled=false;undo.disabled=!history.length;state.style.display='none';
  note.textContent=r.report.passMeasuredConstraints?'Original symbolic composition · actual contour and layout measurements · artistic quality unverified':'Composition candidate formed; one or more measured visual constraints remain unresolved.';
  document.dispatchEvent(new CustomEvent('control-visual-rendered',{detail:r.report}));
 }
 async function render(next,action='initial'){
  const n=++generation,w=Math.floor(host.getBoundingClientRect().width);if(!w)return false;
  const stage=h('div');Object.assign(stage.style,{position:'absolute',top:'0',left:'0',visibility:'hidden',pointerEvents:'none',width:w+'px'});document.body.append(stage);apply.disabled=undo.disabled=true;
  try{const effective=action==='natural-edit'?next:{...next,activeRevision:null};const r=await CVConceptual.compose(q,stage,{width:w,changes:effective,prior:action==='undo'?null:current,learnedVocabulary,sourceFilesObservedThisOpen});if(n!==generation)return false;if((action==='edit'||action==='natural-edit')&&!r.report.passMeasuredConstraints){const a=r.report.actualIndependentLocalSceneRevision,unresolved=a?.actualLocalRevisionOperationReceipts?.filter(v=>!(v.actualGeometricOrPigmentProgramOutcomeEstablished===true||v.actualRequestedRelativeGeometryEstablished===true||v.actualStyleProgramMatches===true||v.actualPreservationWitness?.actualRequestedPlacementPreserved===true)).map(v=>v.operation.originalLocalRevisionClause?.text||v.operation.kind)||[];throw Error('The measured revision did not preserve all original visual constraints'+(unresolved.length?': '+unresolved.join(' · '):'')+'; prior artwork retained.');}
   r.report.revision={kind:action,retainedEdits:next,originalConceptActorIdentitiesRetained:true,explicitSupersededOriginalRelations:r.model.explicitLocalSupersededOriginalRelations||[]};changes=next;w0=w;present(r,stage);return true;
  }catch(e){if(n!==generation)return false;if(current){status.textContent=e.message;apply.disabled=false;revisionApply.disabled=false;undo.disabled=!history.length;}else{state.style.display='';state.textContent=e.message;note.textContent='No qualified conceptual composition established.';}
   document.dispatchEvent(new CustomEvent('control-visual-unresolved',{detail:{reason:e.message,priorCompositionPreserved:!!current}}));return false;
  }finally{stage.remove();}
 }
 apply.onclick=async()=>{if(!current)return;const next={...changes,geometry:{...changes.geometry},style:{...changes.style},activeRevision:null},g={...next.geometry[pick.value]};
  delete g.referenceContourTransfer;if(curve.value==='auto')delete g.geometry;else g.geometry=curve.value;
  if(material.value==='auto'){delete g.material;delete g.layers;}else{g.material=material.value;g.layers=material.value==='matte'?1:3;}
  if(tone.value==='auto')delete next.style.tone;else next.style.tone=tone.value;
  next.geometry[pick.value]=g;history.push(changes);if(await render(next,'edit'))status.textContent='Original concepts and relationships retained; visual expression revised.';else history.pop();undo.disabled=!history.length;
 };
 revisionApply.onclick=async()=>{if(!current||typeof CVSceneRevision==='undefined')return;const revision=CVSceneRevision.derive(revisionText.value,current,changes,pick.value);if(revision.state!=='conditional-source-revision-derived'){status.textContent=revision.issues.map(x=>x.reason).join(' · ');return;}revisionApply.disabled=true;history.push(changes);if(await render(revision.changes,'natural-edit')){const proof=current.report.actualIndependentLocalSceneRevision;status.textContent='Measured scoped revision accepted; '+(proof?.actualUnaffectedProgramIdentityEvidence?.filter(v=>v.actualUnchangedProgramRetained).length||0)+' unaffected original visual programs retained.';revisionText.value='';}else history.pop();revisionApply.disabled=false;undo.disabled=!history.length;};
 undo.onclick=async()=>{const p=history.pop();if(!p)return;if(await render(p,'undo'))status.textContent='Prior visual composition restored.';else history.push(p);undo.disabled=!history.length;};
 save.onclick=()=>{if(current&&!save.disabled)download(new XMLSerializer().serializeToString(current.svg),'image/svg+xml;charset=utf-8','control-conceptual.svg');};
 proof.onclick=()=>{if(current)download(JSON.stringify({schema:'asterion.control.invented-conceptual-design/1',originalObjective:q.brief,originalSource:q.source,edits:changes,compositionEvidence:current.report},null,2),'application/json','control-conceptual-program.json');};
 const schedule=()=>{clearTimeout(timer);timer=setTimeout(()=>{if((!requiresLearned||learnedVocabulary)&&Math.abs(Math.floor(host.getBoundingClientRect().width)-w0)>2)render(changes,'resize');},90);};new ResizeObserver(schedule).observe(host);
 if(requiresLearned){
  const learner=h('fieldset'),title=h('legend','Learn reusable visual operators from your selected original forms.'),images=h('input'),prior=h('input'),saveModel=h('button','Save learned visual basis'),learnerStatus=h('p');
  images.type='file';images.accept='image/png';images.multiple=true;images.id='conceptual-learning-images';prior.type='file';prior.accept='application/json,.json';prior.id='conceptual-learning-model';saveModel.type='button';saveModel.disabled=true;
  const label=h('label','Select 2–6 original separable PNG forms '),modelLabel=h('label','Or reopen an induced data-only visual model ');label.append(images);modelLabel.append(prior);
  learner.append(title,h('p','The original contours and pigments are measured, not copied as named object templates. New symbolic forms are synthesized from combinations of their signed-distance fields.'),label,modelLabel,saveModel,learnerStatus);document.querySelector('article').prepend(learner);
  let selection=0;const establish=async(v,observed)=>{learnedVocabulary=v;sourceFilesObservedThisOpen=observed;current=null;changes={};history=[];saveModel.disabled=false;learnerStatus.textContent='Retained '+v.samples.length+' source contour observations. Synthesizing novel visual programs…';await render(changes,'learned-source');};
  images.onchange=async()=>{const token=++selection,files=[...images.files];images.disabled=prior.disabled=true;try{if(files.length<2||files.length>6)throw Error('Select two to six original PNGs.');
   const assets=[];for(const [i,f]of files.entries()){const sample=await CVSelected.capture(f);assets.push({name:f.name.replace(/\.png$/i,'').slice(0,80)||'Reference '+(i+1),...sample});}
   const v=await CVLearnedGeometry.learn(assets);if(token===selection)await establish(v,true);
  }catch(e){if(token===selection)learnerStatus.textContent=e.message;}finally{images.disabled=prior.disabled=false;}};
  prior.onchange=async()=>{const token=++selection,f=prior.files[0];if(!f)return;images.disabled=prior.disabled=true;try{if(f.size>150000)throw Error('The saved visual basis exceeds the bounded data-only model size.');const v=await CVLearnedGeometry.reopen(JSON.parse(await f.text()));if(token===selection)await establish(v,false);}catch(e){if(token===selection)learnerStatus.textContent=e.message;}finally{images.disabled=prior.disabled=false;}};
  saveModel.onclick=()=>{if(learnedVocabulary)download(JSON.stringify(learnedVocabulary,null,2),'application/json','control-learned-visual-operators.json');};
  state.textContent='Select original separable visual forms or a saved learned contour model.';
 }else render(changes);
})();
