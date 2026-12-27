// A source-qualified semantic argument graph becomes an explanatory,
// editable visual atlas. No relation direction, truth or cause is invented.
const CVArgumentAtlas=(()=>{
 const NS='http://www.w3.org/2000/svg',E=(t,a={},s)=>{const n=document.createElementNS(NS,t);for(const[k,v]of Object.entries(a))n.setAttribute(k,v);if(s!==undefined)n.textContent=String(s);return n;};
 const kindInfo={'contradictory-source-polarity':['X','Opposite source polarity'],'shared-verified-proof-dependency':['P','Shared verified proof dependency'],'shared-proof-witness':['W','Shared proof witness'],'shared-topic-participant':['T','Shared topic participant']};
 const norm=s=>String(s).replace(/\s+/gu,'');
 function verify(program){
  if(program?.schema!=='asterion.control.native-argument-visual-program/1'||program.causalRelationsInferred!==false||program.allOriginalArgumentClaimsAndEdgesRepresented!==true||program.externalEffectsAuthorized!==false||program.visualGroupingIsExplanatoryNotInferredMeaning!==true)return null;
  if(!Array.isArray(program.nodes)||!Array.isArray(program.edges)||!Array.isArray(program.narrativePanels))return null;
  const grant=program.actualNativeArgumentVisualResourceGrant;if(grant){if(grant.intrinsicPermanentClaimCountCeiling!==false||grant.actualOriginalClaimCount!==program.nodes.length||grant.actualOriginalRelationCount!==program.edges.length||grant.actualConsumedGroupingWork>grant.actualGrantedWork)return null;}else if(program.nodes.length>36||program.edges.length>180)return null;
  const nodes=new Map(),edges=new Map(),panelOf=new Map();
  for(const n of program.nodes){if(!Number.isInteger(n.id)||nodes.has(n.id)||typeof n.exactOriginalClaimText!=='string'||n.originalClaimPointer!==`/answers/argumentPlan/claims/${n.id}`)return null;nodes.set(n.id,n);}
  for(const e of program.edges){if(!Number.isInteger(e.id)||edges.has(e.id)||!nodes.has(e.from)||!nodes.has(e.to)||e.from===e.to||!kindInfo[e.kind]||e.originalRelationPointer!==`/answers/argumentPlan/logicalAndRhetoricalEdges/${e.id}`||e.causalDirectionNotInferred!==true||e.actualOriginalRelation?.kind!==e.kind||e.actualOriginalRelation?.from!==e.from||e.actualOriginalRelation?.to!==e.to)return null;edges.set(e.id,e);}
  for(const p of program.narrativePanels){if(!Number.isInteger(p.id)||!Array.isArray(p.sourceClaimIds)||!p.sourceClaimIds.length||p.sourceClaimIds.length>6)return null;for(const id of p.sourceClaimIds){if(!nodes.has(id)||panelOf.has(id))return null;panelOf.set(id,p.id);}}
  if(panelOf.size!==nodes.size)return null;
  const local=new Set(),bridges=new Set();
  for(const p of program.narrativePanels)for(const id of p.localRelationIds||[]){const e=edges.get(id);if(!e||local.has(id)||panelOf.get(e.from)!==p.id||panelOf.get(e.to)!==p.id)return null;local.add(id);}
  for(const b of program.crossPanelRelationLinks||[]){const e=edges.get(b.relationId);if(!e||bridges.has(e.id)||panelOf.get(e.from)===panelOf.get(e.to)||b.firstPanel!==panelOf.get(e.from)||b.secondPanel!==panelOf.get(e.to))return null;bridges.add(e.id);}
  if(local.size+bridges.size!==edges.size)return null;
  return{program,nodes,edges,panelOf};
 }
 function plan(program,t,wrap){
  const graph=verify(program);if(!graph)return null;
  const pages=[],width=t.W-2*t.margin,top=t.margin+82,bottom=t.H-t.margin-32,font=Math.max(15,Math.min(21,t.body*.88)),lineH=font*1.28;
  // Real content wrapping determines page allocation. Each semantic group is
  // a narrative unit; continuation pages preserve claim identity and full copy.
  for(const panel of graph.program.narrativePanels){
   let items=[],y=top;const flush=()=>{if(items.length){pages.push({kind:'claim-panel',panelId:panel.id,items});items=[];y=top;}};
   for(const id of panel.sourceClaimIds){const node=graph.nodes.get(id),lines=wrap(node.exactOriginalClaimText,width-78,`500 ${font}px ${t.family}`),max=Math.max(1,Math.floor((bottom-top-38)/lineH));
    for(let i=0;i<lines.length;i+=max){const fragment=lines.slice(i,i+max),h=fragment.length*lineH+34;if(y+h>bottom&&items.length)flush();items.push({id,start:i,lines:fragment,y,h});y+=h;}
   }
   flush();
   if(panel.localRelationIds?.length){pages.push({kind:'relation-matrix',panelId:panel.id,claimIds:panel.sourceClaimIds,edgeIds:panel.localRelationIds});}
  }
  // All inter-group relations remain visible as an explicit bridge index.
  // This is a relationship view, never an asserted execution timeline.
  const bridges=graph.program.crossPanelRelationLinks||[],per=Math.max(1,Math.floor((bottom-top)/(font*2.9)));
  for(let i=0;i<bridges.length;i+=per)pages.push({kind:'relation-bridges',items:bridges.slice(i,i+per).map(b=>({...b,edge:graph.edges.get(b.relationId)}))});
  return{...graph,pages,font,lineH,top,bottom,width,originalClaimsRetained:true};
 }
 function render(atlas,t,page,frame){
  const g=E('g',{'data-generated-navigation':'true','data-coordinated-visual':'semantic-argument-atlas','data-argument-atlas-page':page.kind}),L=t.margin,R=t.W-t.margin,top=atlas.top;
  const text=(s,x,y,size=atlas.font,a={})=>E('text',{x,y,'font-size':size,'font-family':t.family,fill:t.fg,...a},s);
  const title=page.kind==='claim-panel'?`Argument group ${page.panelId+1} · source claims`:page.kind==='relation-matrix'?`Argument group ${page.panelId+1} · evidence relations`:'Connections between argument groups';
  g.append(text(title,L,t.margin+23,Math.max(20,t.body*1.10),{'font-weight':650,fill:t.accent}),text('Original native argument evidence; grouping is explanatory, not causal.',L,t.margin+49,Math.min(13,atlas.font),{fill:t.muted}));
  if(page.kind==='claim-panel'){
   for(const item of page.items){const n=atlas.nodes.get(item.id),box=E('g',{'data-argument-claim-id':n.id,'data-argument-source-pointer':n.originalClaimPointer,'data-argument-fragment-start':item.start});box.append(E('title',{},n.originalClaimPointer),E('rect',{x:L,y:item.y-8,width:atlas.width,height:item.h-5,rx:5,fill:t.bg,stroke:t.muted,'stroke-width':.5}),text('C'+(n.id+1),L+12,item.y+atlas.font,atlas.font,{'font-weight':650,fill:t.accent}));
    item.lines.forEach((v,j)=>box.append(text(v,L+64,item.y+atlas.font+j*atlas.lineH,atlas.font,{'font-weight':500,'data-argument-claim-text':n.id,'data-argument-line':item.start+j})));g.append(box);
   }
  }else if(page.kind==='relation-matrix'){
   const ids=page.claimIds,n=ids.length,side=Math.min(atlas.width-90,atlas.bottom-top-130,Math.max(48,n*70)),cell=side/n,x0=L+(atlas.width-side)/2+18,y0=top+36;
   const lookup=new Map();for(const id of page.edgeIds){const e=atlas.edges.get(id),i=ids.indexOf(e.from),j=ids.indexOf(e.to),key=`${Math.min(i,j)}:${Math.max(i,j)}`;if(!lookup.has(key))lookup.set(key,[]);lookup.get(key).push(e);}
   ids.forEach((id,i)=>{g.append(text('C'+(id+1),x0+i*cell+cell/2,y0-13,Math.min(16,cell*.32),{'text-anchor':'middle','font-weight':650,fill:t.accent}),text('C'+(id+1),x0-12,y0+i*cell+cell/2+5,Math.min(16,cell*.32),{'text-anchor':'end','font-weight':650,fill:t.accent}));});
   for(let i=0;i<n;i++)for(let j=0;j<n;j++){const x=x0+j*cell,y=y0+i*cell,relations=i<j?lookup.get(`${i}:${j}`)||[]:[];
    g.append(E('rect',{x,y,width:cell,height:cell,fill:relations.length?t.accent:t.bg,'fill-opacity':relations.length?.16:1,stroke:t.muted,'stroke-width':.65}));
    if(i===j){g.append(text('—',x+cell/2,y+cell/2+4,Math.min(13,cell*.25),{'text-anchor':'middle',fill:t.muted}));continue;}
    const size=Math.max(9,Math.min(16,cell*.27,cell/Math.max(2,relations.length+1.2))),h=relations.length*size*1.12;
    relations.forEach((e,k)=>{const label=kindInfo[e.kind][0],r=E('g',{'data-argument-relation-id':e.id,'data-argument-relation-kind':e.kind,'data-argument-relation-source':e.originalRelationPointer});r.append(E('title',{},kindInfo[e.kind][1]+' · '+e.originalRelationPointer),text(label,x+cell/2,y+(cell-h)/2+size+k*size*1.12,size,{'text-anchor':'middle','font-weight':700,fill:t.accent}));g.append(r);});
   }
   let ly=y0+side+29;for(const[k,v]of Object.entries(kindInfo)){if(!page.edgeIds.some(id=>atlas.edges.get(id).kind===k))continue;g.append(text(v[0]+'  ·  '+v[1],L,ly,13,{fill:t.muted}));ly+=19;}
  }else if(page.kind==='relation-bridges'){
   for(const[item,i]of page.items.map((v,i)=>[v,i])){const e=item.edge,y=top+i*atlas.font*2.9,r=E('g',{'data-argument-relation-id':e.id,'data-argument-relation-kind':e.kind,'data-argument-relation-source':e.originalRelationPointer});r.append(E('title',{},e.originalRelationPointer),text(`Group ${item.firstPanel+1} · C${e.from+1}     —     Group ${item.secondPanel+1} · C${e.to+1}`,L,y+atlas.font,atlas.font,{'font-weight':600}),text(kindInfo[e.kind][0]+'  ·  '+kindInfo[e.kind][1],L,y+atlas.font*2.25,13,{fill:t.muted}));g.append(r);}
  }
  frame.append(g);return frame;
 }
 function inspect(atlas,svgs){
  const seen=new Map(),edges=new Map(),issues=[];
  for(const svg of svgs)for(const g of svg.querySelectorAll('[data-argument-atlas-page]')){
   for(const t of g.querySelectorAll('[data-argument-claim-text]')){const id=Number(t.dataset.argumentClaimText),line=Number(t.dataset.argumentLine),row=seen.get(id)||[];row.push({line,text:t.textContent});seen.set(id,row);}
   for(const r of g.querySelectorAll('[data-argument-relation-id]')){const id=Number(r.dataset.argumentRelationId),row=edges.get(id)||[];row.push({kind:r.dataset.argumentRelationKind,pointer:r.dataset.argumentRelationSource,text:r.querySelector('text')?.textContent||'',actualVisibleMarker:!!r.querySelector('text')});edges.set(id,row);}
  }
  const claims=[...atlas.nodes.values()].map(n=>{const rows=(seen.get(n.id)||[]).sort((a,b)=>a.line-b.line),copy=rows.map(v=>v.text).join(' '),pass=rows.length>0&&rows.every((v,i)=>v.line===i)&&norm(copy)===norm(n.exactOriginalClaimText);if(!pass)issues.push({kind:'missing-argument-claim-copy',sourceClaimId:n.id});return {sourceClaimId:n.id,originalSourcePointer:n.originalClaimPointer,actualOriginalClaimTextPreserved:pass,actualRenderedText:copy};});
  const relations=[...atlas.edges.values()].map(e=>{const r=edges.get(e.id)||[],pass=r.length===1&&r[0].kind===e.kind&&r[0].pointer===e.originalRelationPointer&&r[0].actualVisibleMarker;if(!pass)issues.push({kind:'missing-or-changed-argument-relation',originalRelationId:e.id});return{originalRelationId:e.id,actualOriginalRelationPointer:e.originalRelationPointer,actualRenderedRelationWitness:r,actualOriginalRelationPreserved:pass};});
  return{actualOriginalClaimCoverage:claims,actualOriginalRelationCoverage:relations,actualArgumentAtlasPages:svgs.filter(v=>v.querySelector('[data-argument-atlas-page]')).length,allOriginalClaimTextAndRelationsPreserved:issues.length===0,issues,actualHumanUnderstandingEstablished:false,causalTruthInferred:false};
 }
 return{plan,render,inspect};
})();
