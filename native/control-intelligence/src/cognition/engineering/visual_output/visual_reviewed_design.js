// Reviewed visual evidence -> independently composed editable component graph.
// The graph is a redesign of source observations and hypotheses, not a
// recognition oracle. Text, original bounds and relation witnesses are frozen.
const CVReviewedDesign=(()=>{
 const NS='http://www.w3.org/2000/svg',ctx=document.createElement('canvas').getContext('2d'),
  el=(t,a={},v)=>{const n=document.createElementNS(NS,t);for(const[k,x]of Object.entries(a))n.setAttribute(k,String(x));if(v!==undefined)n.textContent=v;return n;},
  clamp=(n,a,b)=>Math.max(a,Math.min(b,n)),med=a=>{const b=[...a].sort((a,b)=>a-b);return b[Math.floor(b.length/2)]||.01;},
  words=s=>(s.toLowerCase().match(/[\p{L}\p{N}]+/gu)||[]),center=b=>[(b[0]+b[2])/2,(b[1]+b[3])/2],
  area=b=>(b[2]-b[0])*(b[3]-b[1]),union=(a,b)=>[Math.min(a[0],b[0]),Math.min(a[1],b[1]),Math.max(a[2],b[2]),Math.max(a[3],b[3])];
 function policy(brief,changes={}){
  const attributes=CVObjective.qualifiers(brief,{
   orientation:{landscape:/\b(wide|landscape|horizontal)\b/i,portrait:/\b(portrait|vertical|tall)\b/i,auto:/\b(automatic orientation)\b/i},
   ground:{dark:/\b(dark|midnight)\b/i,light:/\b(light|bright)\b/i},
   fidelity:{preserve:/\b(preserve(?:\s+the)?\s+(?:original\s+)?(?:arrangement|position|positions|layout|relative\s+placement))\b/i,reorganize:/\b(reorganize|rearrange|reflow|redesign)\b/i},
   density:{compact:/\b(compact|dense)\b/i,spacious:/\b(spacious|airy|minimal)\b/i}
  });
  // Redesign and preserving arrangement can be requested together: style,
  // typographic and component improvements need not alter source topology.
  const conflicts=attributes.conflicts.filter(v=>v.domain!=='fidelity');
  if(conflicts.length)throw Error('Unresolved design objective attributes: '+conflicts.map(c=>c.domain+' ('+c.reason+')').join(' · '));
  const explicitPreserve=attributes.requirements.some(r=>r.domain==='fidelity'&&r.value==='preserve'&&r.polarity==='require');
  const focus=[...brief.matchAll(/\b(?:emphasize|emphasise|highlight|focus on|prioritize)\s+(?:"([^"]+)"|([^.;,]{2,65}))/gi)].map(m=>(m[1]||m[2]).trim());
  return{orientation:attributes.choose('orientation','auto'),ground:attributes.choose('ground','light'),density:attributes.choose('density','spacious'),preserveArrangement:explicitPreserve,
   focus,sourceAttributeConstraints:attributes.requirements,...changes.policy};
 }
 function verify(source){
  if(source.kind!=='reviewed-visual-design'||source.newImageRead!==false||source.pixelReconstructionAuthorized!==false||source.worldTruthEstablished!==false||source.originalEvidenceModified!==false)throw Error('Reviewed source provenance required.');
  if(!Array.isArray(source.sourceNodes)||!source.sourceNodes.length||source.sourceNodes.length>48||!Array.isArray(source.sourceRelations)||source.sourceRelations.length>120)throw Error('Bounded original visual component witnesses required.');
  const roots=new Set(source.sourceRoots),groups=new Map(source.sourceGroups.map(g=>[g.id,g])),nodes=new Map();
  for(const n of source.sourceNodes){const b=n.normalizedSourceBounds,g=groups.get(n.sourceGroup);
   if(!roots.has(n.sourceRoot)||!n.id.startsWith(n.sourceRoot+':')||nodes.has(n.id)||!g||g.sourceRoot!==n.sourceRoot||n.realWorldEntityEstablished!==false||!Array.isArray(n.sourceFactIds)||!n.sourceFactIds.length||
     !Array.isArray(b)||b.length!==4||b.some(v=>!Number.isFinite(v)||v<0||v>1)||b[0]>=b[2]||b[1]>=b[3])throw Error('Inconsistent reviewed source component.');
   if(!Array.isArray(n.originalLabels)||n.originalLabels.some(l=>typeof l.text!=='string'||!['original-document-text-geometry','fully-admitted-local-ocr','conditional-class-hypothesis'].includes(l.epistemic)))throw Error('Unrepresented original label evidence.');
   nodes.set(n.id,n);
  }
  for(const e of source.sourceRelations)if(!nodes.has(e.from)||!nodes.has(e.to)||e.from===e.to||nodes.get(e.from).sourceRoot!==e.sourceRoot||nodes.get(e.to).sourceRoot!==e.sourceRoot||e.semanticDependencyEstablished!==false||!Array.isArray(e.sourceFactIds)||!e.sourceFactIds.length)throw Error('Invalid original relationship witness.');
  return{nodes,groups};
 }
 function conceptGraph(input,changes={}){
  const source=input.source,{nodes,groups}=verify(source),p=policy(input.brief,changes),components=[],mapping=new Map(),terms=new Set(words(p.focus.join(' '))),degrees=new Map();
  for(const e of source.sourceRelations){degrees.set(e.from,(degrees.get(e.from)||0)+1);degrees.set(e.to,(degrees.get(e.to)||0)+1);}
  for(const [gid,g]of groups){
   const rows=[...nodes.values()].filter(n=>n.sourceGroup===gid).sort((a,b)=>a.normalizedSourceBounds[1]-b.normalizedSourceBounds[1]||a.normalizedSourceBounds[0]-b.normalizedSourceBounds[0]),
    unitHeight=med(rows.map(n=>n.normalizedSourceBounds[3]-n.normalizedSourceBounds[1]));
   const clusters=[];let active=null;
   for(const n of rows){const b=n.normalizedSourceBounds,height=b[3]-b[1],heading=n.componentKind==='admitted-text-line'&&height>unitHeight*1.35;
    // Invent editorial components by measuring source alignment and vertical
    // rhythm. A heading or an explicitly connected region is never merged into
    // a neighboring paragraph merely because it shares a similar label.
    const merge=active&&n.componentKind==='admitted-text-line'&&!heading&&active.kind==='source-text-group'&&active.nodes.length<5&&
     active.nodes.every(x=>!degrees.has(x.id))&&!degrees.has(n.id)&&
     Math.abs(active.box[0]-b[0])<.055&&b[1]-active.box[3]<unitHeight*1.45&&b[1]>=active.box[1];
    if(merge){active.nodes.push(n);active.box=union(active.box,b);}
    else{active={group:gid,kind:heading?'source-heading':n.componentKind==='admitted-text-line'?'source-text-group':n.componentKind,box:b.slice(),nodes:[n]};clusters.push(active);}
   }
   for(const v of clusters){
    const labels=v.nodes.flatMap(x=>x.originalLabels.map(l=>({...l,sourceNodeId:x.id}))),id='component-'+components.length;
    const matches=words(labels.map(l=>l.text).join(' ')).filter(x=>terms.has(x)).length,
      degree=v.nodes.reduce((n,x)=>n+(degrees.get(x.id)||0),0),sourceArea=area(v.box),largest=Math.max(...v.nodes.map(n=>n.normalizedSourceBounds[3]-n.normalizedSourceBounds[1])),
      priority=changes.priority?.[id]??clamp(.30+.25*Math.min(1,largest/unitHeight/2)+.18*Math.min(1,degree/3)+.10*Math.sqrt(sourceArea)+.24*matches+(v.kind==='source-heading'?.18:0),.1,1);
    const c={...v,id,labels,sourceNodeIds:v.nodes.map(n=>n.id),sourceFactIds:[...new Set(v.nodes.flatMap(n=>n.sourceFactIds))],priority,focusMatches:matches,sourceGroup:g,originalCenter:center(v.box)};
    for(const n of v.nodes)mapping.set(n.id,id);components.push(c);
   }
  }
  const relations=source.sourceRelations.map((e,i)=>({...e,id:'relation-'+(i+1),fromComponent:mapping.get(e.from),toComponent:mapping.get(e.to)}));
  if(relations.some(e=>!e.fromComponent||!e.toComponent||e.fromComponent===e.toComponent))throw Error('A source relationship would be lost in component consolidation.');
  return{source,p,components,relations,mapping,groups:[...groups.values()],changes};
 }
 function wrap(text,max,size,weight=400){
  ctx.font=weight+' '+size+'px sans-serif';const m=v=>ctx.measureText(v).width,lines=[];let t='';
  for(const w of text.split(/\s+/)){if(!w)continue;if(m(w)>max){if(t){lines.push(t);t='';}for(const ch of w){if(t&&m(t+ch)>max){lines.push(t);t='';}t+=ch;}continue;}
   if(t&&m(t+' '+w)>max){lines.push(t);t=w;}else t=t?t+' '+w:w;}
  if(t)lines.push(t);return lines;
 }
 function card(c,width,profile){
  const pad=profile.pad,body=profile.body,lines=[];let y=pad;
  const place=(str,size,weight,role,sourceNodeId=null)=>{const rows=wrap(str,width-2*pad,size,weight);for(const text of rows){lines.push({text,size,weight,role,sourceNodeId,x:pad,y:y+size*.87});y+=size*1.35;}};
  if(c.kind==='conditional-scene-region'||c.kind==='conditional-learned-concept-region'||c.kind==='conditional-source-memory-region')place('Candidate region · not identified',Math.max(11,body*.76),650,'qualifier');
  else if(c.kind==='framed-source-region')place('Original framed region',Math.max(11,body*.76),650,'qualifier');
  if(!c.labels.length)place('Unlabelled source region',body,500,'generated-descriptor');
  for(const l of c.labels){const conditional=l.epistemic==='conditional-class-hypothesis',size=c.kind==='source-heading'?body*1.36:body*(.95+.19*c.priority);
   place((conditional?'Possible: ':'')+l.text,size,c.priority>.72||c.kind==='source-heading'?650:400,conditional?'conditional-label':'original-label',l.sourceNodeId);y+=3;
  }
  return{...c,width,height:Math.max(profile.body*3,y+pad),lines};
 }
 function crossing(a,b,c,d){const cc=(a,b,c)=>(b.x-a.x)*(c.y-a.y)-(b.y-a.y)*(c.x-a.x);return cc(a,b,c)*cc(a,b,d)<0&&cc(c,d,a)*cc(c,d,b)<0;}
 function orderCost(order,candidates,model,cols){
  const where=new Map(order.map((v,i)=>[v.id,{x:i%cols,y:Math.floor(i/cols),v}])),rows=Math.ceil(order.length/cols),sourceWeight=model.p.preserveArrangement?2.6:.55;
  let cost=0,links=[];
  for(const [i,c]of order.entries()){const x=i%cols,y=Math.floor(i/cols),[sx,sy]=c.originalCenter;
   cost+=sourceWeight*((x/Math.max(1,cols-1)-sx)**2+(y/Math.max(1,rows-1)-sy)**2)+c.priority*y*.065;
   // Same-source groups stay near one another without assuming cross-source
   // identity. Original neighborhood is an optional design constraint.
   for(const d of order.slice(0,i)){if(c.group!==d.group)continue;const u=where.get(d.id),distance=Math.hypot(sx-d.originalCenter[0],sy-d.originalCenter[1]);
    if(distance<.22)cost+=(Math.abs(x-u.x)+Math.abs(y-u.y))*.035*(1-distance/.22);}
  }
  for(const e of model.relations){const a=where.get(e.fromComponent),b=where.get(e.toComponent);if(!a||!b)continue;cost+=.23*Math.hypot(a.x-b.x,a.y-b.y);links.push({a,b});}
  for(let i=0;i<links.length;i++)for(let j=0;j<i;j++){const a=links[i],b=links[j];if([a.a.v.id,a.b.v.id].some(x=>x===b.a.v.id||x===b.b.v.id))continue;if(crossing(a.a,a.b,b.a,b.b))cost+=.9;}
  return cost;
 }
 function arrange(model,width,profile,kind){
  const margin=profile.margin,gap=profile.gap,cols=profile.cols,cw=(width-2*margin-(cols-1)*gap)/cols;
  if(cw<profile.body*8+2*profile.pad)return null;
  let order=model.components.map(c=>card(c,cw,profile));
  if(kind==='focus')order.sort((a,b)=>b.priority-a.priority||a.originalCenter[1]-b.originalCenter[1]);
  else if(kind==='source-columns')order.sort((a,b)=>a.group.localeCompare(b.group)||a.originalCenter[0]-b.originalCenter[0]||a.originalCenter[1]-b.originalCenter[1]);
  else order.sort((a,b)=>a.group.localeCompare(b.group)||a.originalCenter[1]-b.originalCenter[1]||a.originalCenter[0]-b.originalCenter[0]);
  const initial=orderCost(order,order,model,cols);let best=initial;
  // Independent layout invention: bounded local search over measured component
  // slots. This is not a preselected scene, workflow or poster blueprint.
  const budget=Math.max(16,Math.min(140,Math.floor(600000/Math.max(1,order.length**2+model.relations.length**2)))),limit={visits:0};
  for(let pass=0;pass<Math.min(6,order.length)&&limit.visits<budget;pass++){let changed=false;for(let i=0;i<order.length&&limit.visits<budget;i++)for(let j=i+1;j<order.length&&limit.visits<budget;j++){
    if(order.length>24&&j-i>8)continue;limit.visits++;
    const copy=order.slice();[copy[i],copy[j]]=[copy[j],copy[i]];const q=orderCost(copy,copy,model,cols);
    if(q+1e-5<best){order=copy;best=q;changed=true;}
   }if(!changed)break;
  }
  const headerSize=clamp(width*.055,25,48),titleLines=wrap(model.source.title||'Reviewed visual design',width-2*margin,headerSize,700);
  let y=margin+titleLines.length*headerSize*1.27+profile.body*2.7;
  const slots=[],rowBands=[];
  for(let i=0;i<order.length;i+=cols){
   const row=order.slice(i,i+cols),h=Math.max(...row.map(c=>c.height));
   rowBands.push(y);
   row.forEach((c,j)=>slots.push({...c,x:margin+j*(cw+gap),y,slotHeight:h}));
   y+=h+gap;
  }
  const baseHeight=y+gap,ratio=width/baseHeight,goal=model.p.orientation==='landscape'?1.5:model.p.orientation==='portrait'?.75:1;
  return{profile,kind,slots,cols,rowBands,initialCost:initial,layoutCost:best,baseHeight,titleLines,headerSize,
   measuredObjective:best+.8*Math.abs(Math.log(ratio/goal))};
 }
 const segHit=(a,b,r)=>{
  if(Math.abs(a.x-b.x)<.001)return a.x>r.x+1&&a.x<r.x+r.width-1&&Math.max(a.y,b.y)>r.y+1&&Math.min(a.y,b.y)<r.y+r.slotHeight-1;
  if(Math.abs(a.y-b.y)<.001)return a.y>r.y+1&&a.y<r.y+r.slotHeight-1&&Math.max(a.x,b.x)>r.x+1&&Math.min(a.x,b.x)<r.x+r.width-1;
  return true;
 };
 function ports(r){return[{x:r.x-2,y:r.y+r.slotHeight/2,side:'l'},{x:r.x+r.width+2,y:r.y+r.slotHeight/2,side:'r'},{x:r.x+r.width/2,y:r.y-2,side:'t'},{x:r.x+r.width/2,y:r.y+r.slotHeight+2,side:'b'}];}
 function routes(plan,model,width){
  const slots=new Map(plan.slots.map(v=>[v.id,v])),g=plan.profile.gap,margin=plan.profile.margin,
   used=[],out=[],xc=[margin*.48,width-margin*.48],yc=[plan.rowBands[0]-g*.55,plan.baseHeight-g*.45];
  for(const r of plan.slots){xc.push(r.x-g/2,r.x+r.width+g/2);yc.push(r.y-g/2,r.y+r.slotHeight+g/2);}
  const uniq=(a,max)=>[...new Set(a.map(v=>Math.round(clamp(v,2,max-2)*10)/10))];
  for(const e of model.relations){
   const from=slots.get(e.fromComponent),to=slots.get(e.toComponent);let best=null;
   const evaluate=pts=>{
    pts=pts.filter((p,i)=>!i||Math.hypot(p.x-pts[i-1].x,p.y-pts[i-1].y)>1);if(pts.length<2)return;
    let hits=0,len=0,crossings=0;for(let i=1;i<pts.length;i++){const a=pts[i-1],b=pts[i];len+=Math.abs(a.x-b.x)+Math.abs(a.y-b.y);
     for(const r of plan.slots){if(segHit(a,b,r))hits++;}
     for(const line of used)for(let j=1;j<line.length;j++)if(crossing(a,b,line[j-1],line[j]))crossings++;
    }
    const loss=hits*1e5+crossings*35+len*.015+pts.length*.8;
    if(!best||loss<best.loss)best={pts,hits,crossings,len,loss};
   };
   for(const a of ports(from))for(const b of ports(to)){
    evaluate([a,{x:a.x,y:b.y},b]);evaluate([a,{x:b.x,y:a.y},b]);
    for(const x of uniq(xc,width))evaluate([a,{x,y:a.y},{x,y:b.y},b]);
    for(const y of uniq(yc,plan.baseHeight))evaluate([a,{x:a.x,y},{x:b.x,y},b]);
   }
   if(!best)throw Error('No bounded source relationship route.');
   used.push(best.pts);out.push({...e,...best});
  }return out;
 }
 function draw(model,plan,width){
  const dark=model.p.ground==='dark',palette=dark?{bg:'#172129',ink:'#f3f5ef',muted:'#bac9c9',card:'#253440',accent:'#a6e2d0',edge:'#8eb7be'}:{bg:'#f6f7f3',ink:'#172c30',muted:'#4f6260',card:'#e5ece8',accent:'#215f59',edge:'#48747a'},
   svg=el('svg',{xmlns:NS,width,role:'img','aria-label':model.source.title,'data-reviewed-design':'true'}),bg=el('rect',{width,fill:palette.bg});
  svg.append(el('title',{},model.source.title),el('desc',{},'Source-linked redesign. Dashed connectors and possible class labels remain hypotheses, not established dependencies or object identities.'),bg);
  const x0=plan.profile.margin;let yy=x0+plan.headerSize*.86;
  for(const line of plan.titleLines){svg.append(el('text',{x:x0,y:yy,'font-size':plan.headerSize,'font-weight':700,'font-family':'sans-serif',fill:palette.ink,'data-role':'title'},line));yy+=plan.headerSize*1.27;}
  const qualifierSize=Math.max(11,plan.profile.body*.8);let qy=yy+plan.profile.body*.55;for(const line of wrap('Source-linked redesign · candidate relations are conditional',width-2*x0,qualifierSize)){svg.append(el('text',{x:x0,y:qy,'font-size':qualifierSize,'font-family':'sans-serif',fill:palette.muted,'data-role':'qualifier'},line));qy+=qualifierSize*1.25;}
  const rts=routes(plan,model,width);
  for(const r of rts){
   const g=el('g',{'data-source-relation':r.id,'aria-label':r.originalRelationLabel});g.append(el('title',{},r.id+' · '+r.originalRelationLabel+' · conditional source relation'));
   const d=r.pts.map((p,i)=>(i?'L':'M')+p.x+' '+p.y).join(' ');
   g.append(el('path',{d,fill:'none',stroke:palette.edge,'stroke-width':1.7,'stroke-dasharray':'5 3','data-conditional-relation':'true'}));
   if(r.conditionalDirection){const a=r.pts.at(-2),b=r.pts.at(-1),dx=b.x-a.x,dy=b.y-a.y,h=Math.hypot(dx,dy),ux=dx/h,uy=dy/h;
    g.append(el('path',{d:'M '+(b.x-8*ux+4*uy)+' '+(b.y-8*uy-4*ux)+' L '+b.x+' '+b.y+' L '+(b.x-8*ux-4*uy)+' '+(b.y-8*uy+4*ux),stroke:palette.edge,fill:'none','stroke-width':1.8}));}
   svg.append(g);
  }
  for(const c of plan.slots){
   const g=el('g',{'data-component-id':c.id,'data-source-node-count':c.sourceNodeIds.length,tabindex:0,role:'button','aria-label':c.labels.map(l=>l.text).join(' ')||'Unlabelled source region'});
   g.append(el('rect',{x:c.x,y:c.y,width:c.width,height:c.slotHeight,rx:5,fill:palette.card,'data-component-boundary':'true'}));
   if(c.priority>=.75)g.append(el('rect',{x:c.x,y:c.y,width:3,height:c.slotHeight,fill:palette.accent}));
   for(const l of c.lines)g.append(el('text',{x:c.x+l.x,y:c.y+l.y,'font-family':'sans-serif','font-size':l.size,'font-weight':l.weight,fill:l.role==='qualifier'?palette.muted:palette.ink,'data-role':l.role,'data-source-node':l.sourceNodeId||''},l.text));
   svg.append(g);
  }
  let y=plan.baseHeight+plan.profile.body;
  if(rts.length){svg.append(el('text',{x:x0,y,'font-size':plan.profile.body,'font-weight':700,'font-family':'sans-serif',fill:palette.ink,'data-role':'legend-heading'},'Conditional source relationship index'));y+=plan.profile.body*1.6;
   for(const r of rts){const a=model.components.find(c=>c.id===r.fromComponent),b=model.components.find(c=>c.id===r.toComponent),
    label=c=>c.labels[0]?.text||c.id,
    text=r.id.replace('relation-','')+'  ·  '+label(a)+(r.conditionalDirection?' → ':' — ')+label(b)+'  ·  '+r.originalRelationLabel;
    for(const line of wrap(text,width-x0*2,plan.profile.body*.84)){svg.append(el('text',{x:x0,y,'font-size':plan.profile.body*.84,'font-family':'sans-serif',fill:palette.muted,'data-role':'relationship-legend'},line));y+=plan.profile.body*1.2;}
   }
  }
  const height=Math.ceil(y+x0);svg.setAttribute('viewBox','0 0 '+width+' '+height);svg.setAttribute('height',height);bg.setAttribute('height',height);return{svg,routes:rts,height};
 }
 function arrangements(model,plan){
  const checks=[];for(let i=0;i<plan.slots.length;i++)for(let j=i+1;j<plan.slots.length;j++){const a=plan.slots[i],b=plan.slots[j];if(a.group!==b.group)continue;
   const x=a.box,y=b.box,overlapX=Math.min(x[2],y[2])-Math.max(x[0],y[0]),overlapY=Math.min(x[3],y[3])-Math.max(x[1],y[1]);
   if(overlapY>0&&x[2]+.01<=y[0])checks.push({from:a.id,to:b.id,relation:'source-left',established:a.x+a.width<=b.x+.5});
   if(overlapY>0&&y[2]+.01<=x[0])checks.push({from:b.id,to:a.id,relation:'source-left',established:b.x+b.width<=a.x+.5});
   if(overlapX>0&&x[3]+.01<=y[1])checks.push({from:a.id,to:b.id,relation:'source-above',established:a.y+a.slotHeight<=b.y+.5});
   if(overlapX>0&&y[3]+.01<=x[1])checks.push({from:b.id,to:a.id,relation:'source-above',established:b.y+b.slotHeight<=a.y+.5});
  }return{requested:model.p.preserveArrangement,measured:checks,established:checks.every(v=>v.established)};
 }
 function inspect(r,plan,width,model){
  const boxes=[],clipped=[],overlaps=[],escapes=[];for(const t of r.svg.querySelectorAll('text')){const b=t.getBBox(),g=t.parentElement,id=g.dataset.componentId||null,a={x:b.x,y:b.y,w:b.width,h:b.height,id,role:t.dataset.role};
   if(b.x<-.5||b.y<-.5||b.x+b.width>width+.5||b.y+b.height>r.height+.5)clipped.push(a);
   const p=plan.slots.find(c=>c.id===id);if(p&&(b.x<p.x-.5||b.y<p.y-.5||b.x+b.width>p.x+p.width+.5||b.y+b.height>p.y+p.slotHeight+.5))escapes.push(a);
   for(const other of boxes){if(Math.min(a.x+a.w,other.x+other.w)-Math.max(a.x,other.x)>.7&&Math.min(a.y+a.h,other.y+other.h)-Math.max(a.y,other.y)>.7)overlaps.push([a,other]);}boxes.push(a);
  }
  const blocked=r.routes.filter(x=>x.hits>0).map(x=>x.id);
  const sourceArrangement=arrangements(model,plan);return{sourceArrangement,actualSvgBoundsObserved:true,labelCount:boxes.length,clipped,overlaps,componentEscapes:escapes,connectorRoutesThroughUnrelatedComponents:blocked,pass:!clipped.length&&!overlaps.length&&!escapes.length&&!blocked.length&&(!sourceArrangement.requested||sourceArrangement.established)};
 }
 async function compose(input,stage,{width,changes={}}){
  const model=conceptGraph(input,changes),w=clamp(Math.round(width),280,1344),base=clamp(w/48,14,21),
   profiles=[];
  for(const cols of w<480?[1,2]:[1,2,3,4])for(const kind of ['source-rows','source-columns','focus']){
   const p={cols,body:Math.round(base),margin:Math.max(18,Math.round(w*.05)),pad:model.p.density==='compact'?10:15,gap:model.p.density==='compact'?26:40};
   const plan=arrange(model,w,p,kind);if(plan)profiles.push(plan);
  }
  profiles.sort((a,b)=>{if(model.p.preserveArrangement){const pa=arrangements(model,a).established,pb=arrangements(model,b).established;if(pa!==pb)return pb-pa;}return a.measuredObjective-b.measuredObjective;});
  if(!profiles.length)throw Error('No readable source component layout fits the local surface.');
  let best=null,proof=[];for(const plan of profiles.slice(0,5)){
   const r=draw(model,plan,w);stage.replaceChildren(r.svg);const q=inspect(r,plan,w,model);
   proof.push({columns:plan.cols,proposal:plan.kind,quality:q});
   if(!best||q.pass&&!best.quality.pass)best={r,plan,quality:q};
   if(q.pass)break;
  }
  stage.replaceChildren(best.r.svg);
  const represented=new Set(model.components.flatMap(c=>c.sourceNodeIds)),sourceComplete=represented.size===input.source.sourceNodes.length;
  const report={kind:'reviewed-source-component-design',originalObjective:input.brief,sourceRoots:input.source.sourceRoots,sourceGroups:model.groups,
   intendedDesignPolicy:model.p,derivedConceptComponents:model.components.map(({nodes,...c})=>c),sourceNodeLineage:Object.fromEntries(model.mapping),originalRelations:model.relations,
   chosenLayout:{variant:best.plan.kind,columns:best.plan.cols,initialGraphLayoutCost:best.plan.initialCost,optimizedGraphLayoutCost:best.plan.layoutCost,placements:best.plan.slots.map(c=>({id:c.id,x:c.x,y:c.y,w:c.width,h:c.slotHeight,priority:c.priority}))},
   layoutCandidates:profiles.map(p=>({variant:p.kind,cols:p.cols,initialCost:p.initialCost,optimizedCost:p.layoutCost,measuredObjective:p.measuredObjective})),actualGeometryCandidatesInspected:proof,
   renderedConnectorRoutes:best.r.routes.map(({id,pts,hits,crossings,conditionalDirection})=>({id,pts,hits,crossings,conditionalDirection})),
   actualGeometry:best.quality,originalSourceNodesRepresented:represented.size,sourceComplete,unresolvedSourceElements:input.source.unresolvedSourceElements,
   passMeasuredConstraints:best.quality.pass&&sourceComplete,sourceGraphModified:false,originalPixelsReconstructed:false,worldTruthEstablished:false,professionalQualityEstablished:false,
   sourceEvidenceOnly:true,externalEffectsAuthorized:false,externalModelUsed:false,editableComponentGraph:true};
  return{svg:best.r.svg,report,model};
 }
 return{conceptGraph,compose};
})();
