// Measured marks are distinct from calibrated inferences. Source trajectories are
// displayed as sampled windows, never interpolated into an asserted exact curve.
const CVArgument=(()=>{
 const ns='http://www.w3.org/2000/svg',E=(t,a={},v)=>{const n=document.createElementNS(ns,t);for(const[k,x]of Object.entries(a))n.setAttribute(k,x);if(v!==undefined)n.textContent=v;return n;},
 H=(t,v)=>{const n=document.createElement(t);n.textContent=v;return n;},pad=18,ink='#233332',muted='#465c58',paper='#f7f5ef',palette=['#21695f','#754765','#365c82','#895d30'];
 function txt(g,x,y,v,opt={}){const t=E('text',{x,y,fill:opt.color||ink,'font-size':opt.size||13,'font-weight':opt.weight||400,'font-family':'sans-serif','data-label':'true'},v);g.append(t);return t;}
 function line(g,x,y,x2,y2,attrs={}){g.append(E('line',{x1:x,y1:y,x2,y2,stroke:muted,...attrs}));}
 const range=xs=>[Math.min(...xs),Math.max(...xs)];
 function scale(x,d0,d1,r0,r1){return r0+(x-d0)/(d1-d0||1)*(r1-r0);}
 function render(doc,width){const p=doc.source.projection,w=width;let h=600;const s=E('svg',{xmlns:ns,width:w,height:h,viewBox:'0 0 '+w+' '+h,role:'img','aria-label':'Reviewed visual argument'});s.append(E('rect',{width:w,height:h,fill:paper}));txt(s,pad,26,'REVIEWED EVIDENCE', {size:11,weight:700,color:palette[0]});const title=txt(s,pad,59,'What the source supports',{size:24,weight:700});if(w<350)title.setAttribute('font-size',20);
 let conclusion,ambiguousHighest=false,numericAxisEstablished=false,exactIntersectionEstablished=false;
 if(p.status==='source-chart-estimate'){
  const bars=p.marks,axis=p.axisCalibration,numeric=axis&&bars.every(b=>Number.isFinite(b.estimatedValue));numericAxisEstablished=!!numeric;const [xl,xr]=range(bars.flatMap(b=>[b.bounds[0],b.bounds[2]])),[yt,yb]=range(bars.flatMap(b=>[b.bounds[1],b.bounds[3]]));
  txt(s,pad,90,'01  /  Observed mark geometry',{weight:700});for(const b of bars){const [x,y,r,d]=b.bounds,L=scale(x,xl,xr,pad,w-pad),R=scale(r,xl,xr,pad,w-pad),T=scale(y,yt,yb,113,250),B=scale(d,yt,yb,113,250);s.append(E('rect',{x:L,y:T,width:R-L,height:B-T,fill:palette[0],'data-witness-mark':b.markIdentity}));}
  txt(s,pad,275,'02  /  '+(numeric?'Calibrated estimate and uncertainty':'No measured numeric scale'),{weight:700});
  if(numeric){const u=axis.estimatedValueUncertainty,sorted=bars.slice().sort((a,b)=>b.estimatedValue-a.estimatedValue),[mn,mx]=range(sorted.flatMap(r=>[r.estimatedValue-u,r.estimatedValue+u]));ambiguousHighest=sorted.length>1&&sorted[0].estimatedValue-u<=sorted[1].estimatedValue+u;
   sorted.forEach((b,i)=>{const y=307+i*37,x=scale(b.estimatedValue,mn,mx,w*.39,w-pad-20),a=scale(b.estimatedValue-u,mn,mx,w*.39,w-pad-20),d=scale(b.estimatedValue+u,mn,mx,w*.39,w-pad-20);
    const label=b.label.length>16?b.label.slice(0,14)+'…':b.label;txt(s,pad,y,label,{size:11});line(s,a,y-3,d,y-3,{'stroke-width':5,stroke:'#b1c9bf','data-interval-for':b.markIdentity,'data-lower':b.estimatedValue-u,'data-upper':b.estimatedValue+u});s.append(E('circle',{cx:x,cy:y-3,r:4,fill:palette[0]}));txt(s,pad,y+12,b.estimatedValue.toFixed(1)+' ± '+u.toFixed(1),{size:10,color:muted});});h=Math.max(h,330+sorted.length*37);
   conclusion=ambiguousHighest?'The two leading estimated intervals cannot be separated.':sorted[0].label+' has the largest separated estimated interval; conditional on the axis reading.';
  }else conclusion='The relative mark geometry is observed; no reliably calibrated numeric ranking is asserted.';
 }else if(p.status==='visual-trajectory-comparison'){
  const rows=p.series.flatMap(r=>r.samples),[xl,xr]=range(rows.flatMap(r=>[r.left,r.right])),[yt,yb]=range(rows.map(r=>r.meanY));txt(s,pad,92,'Measured windows · image coordinates',{weight:700});
  const X=x=>scale(x,xl,xr,pad,w-pad),Y=y=>scale(y,yt,yb,130,390);
  p.series.forEach((r,i)=>r.samples.forEach((m,j)=>{const y=Y(m.meanY),x=X(m.left),x2=X(m.right);line(s,x,y,x2,y,{stroke:palette[i%palette.length],'stroke-width':3,'data-sample':r.series+':'+j});s.append(E('circle',{cx:(x+x2)/2,cy:y,r:3,fill:palette[i%palette.length]}));}));
  const band=E('rect',{x:0,y:118,width:0,height:280,fill:'#b3834d','fill-opacity':.14,'data-window-band':'true'});s.insertBefore(band,s.children[3]);s._focus=r=>{band.setAttribute('x',X(r.xInterval[0]));band.setAttribute('width',X(r.xInterval[1])-X(r.xInterval[0]));band.dataset.sourceInterval=r.xInterval.join(':');};
  conclusion=p.orderReversals.length+' relative order reversals are supported in the measured windows. Exact intersections and units are not established.';
 }else throw Error('Unsupported original reviewed projection.');
 s.setAttribute('height',h);s.setAttribute('viewBox','0 0 '+w+' '+h);s.firstElementChild.setAttribute('height',h);
 return{svg:s,conclusion,ambiguousHighest,numericAxisEstablished,exactIntersectionEstablished};
 }
 async function compose(doc,host,{width}){const source=doc.source;if(source.newImageRead!==false||source.pixelReconstructionAuthorized!==false||source.projection.sourceRoot!==source.originalImage)throw Error('Missing reviewed original evidence.');let r=render(doc,width);const cap=H('figcaption',''),title=H('strong',r.conclusion);cap.append(title,H('p','Conditional on the original measurements. No image was re-read or reconstructed.'));
  if(source.projection.orderReversals)source.projection.orderReversals.forEach((x,i)=>{const b=H('button','Inspect possible crossing '+(i+1));b.type='button';b.dataset.focusProof=i;b.onclick=()=>r.svg._focus(x);cap.append(b);});
  const proof=H('details','');proof.append(H('summary','Original observed and inferred witnesses'));for(const w of source.witnesses)proof.append(H('p',(w.observed?'Observed: ':'Inferred: ')+w.fact+' · '+w.predicate));cap.append(proof);host.replaceChildren(r.svg,cap);
  const rect=r.svg.getBoundingClientRect(),labels=[...r.svg.querySelectorAll('text')].map(e=>e.getBoundingClientRect());let clipped=0,overlap=0;labels.forEach((a,i)=>{if(a.left<rect.left-.8||a.right>rect.right+.8||a.top<rect.top-.8||a.bottom>rect.bottom+.8)clipped++;for(const b of labels.slice(0,i))if(Math.min(a.right,b.right)-Math.max(a.left,b.left)>.8&&Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top)>.8)overlap++;});
  return{svg:r.svg,model:{title:source.title},report:{sourceRoot:source.originalImage,actualGeometry:{clipped,overlap},passMeasuredConstraints:!clipped&&!overlap,conditionalConclusion:r.conclusion,ambiguousHighest:r.ambiguousHighest,numericAxisEstablished:r.numericAxisEstablished,exactIntersectionEstablished:false,newImageRead:false,pixelReconstructionAuthorized:false,worldTruthEstablished:false,sourceWitnesses:source.witnesses.map(v=>v.fact)}};}
 return{compose};
})();
