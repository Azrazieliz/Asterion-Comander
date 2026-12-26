// Transferable relations on independently measured visible spatial extents.
// This does not claim semantic identity, aperture membership, or depth from
// bounding boxes. Existing contour mask operators remain authoritative there.
const CVConstraintGraph=(()=>{
 const operators={
  'aligned-horizontal':{axis:'y',patterns:/\b(?:horizontally aligned with|on the same row as|level with)\b/i},
  'aligned-vertical':{axis:'x',patterns:/\b(?:vertically aligned with|in the same column as)\b/i},
  'aligned-left':{axis:'x',edge:'left',patterns:/\b(?:left-aligned with|aligned at the left edge with)\b/i},
  'aligned-right':{axis:'x',edge:'right',patterns:/\b(?:right-aligned with|aligned at the right edge with)\b/i},
  'aligned-top':{axis:'y',edge:'top',patterns:/\b(?:top-aligned with|aligned at the top edge with)\b/i},
  'aligned-bottom':{axis:'y',edge:'bottom',patterns:/\b(?:bottom-aligned with|aligned at the bottom edge with)\b/i},
  'equal-size':{patterns:/\b(?:same size as|equal in size to|equally sized with)\b/i},
  'adjacent':{patterns:/\b(?:beside|next to|adjacent to|near)\b/i},
  'separated':{patterns:/\b(?:apart from|separated from|well away from)\b/i},
  'centered-on':{patterns:/\b(?:centered on|centred on|centered within|centred within)\b/i},
  'repeated-interval':{group:true,patterns:/\b(?:evenly spaced|equally spaced|regular intervals)\b/i}
 };
 const clamp=(v,a,b)=>Math.max(a,Math.min(b,v)),supported=kind=>!!operators[kind],patterns=Object.entries(operators).filter(([,v])=>!v.group).map(([k,v])=>[k,v.patterns]),center=(r,a)=>a==='x'?r.cx:r.cy;
 const edgeDistance=(a,b)=>Math.hypot(Math.max(0,b.left-a.right,a.left-b.right),Math.max(0,b.top-a.bottom,a.top-b.bottom));
 function measure(r,obs){if(typeof CVGroupGeometry!=='undefined'&&CVGroupGeometry.supported(r.op))return CVGroupGeometry.measure(r,obs);const a=obs[r.x],b=obs[r.y],op=operators[r.op];if(!op||!a||!b)return null;let error,target,actual,unit,delta=null;
  if(op.axis){const k=op.edge||('c'+op.axis);actual=a[k]-b[k];target=0;error=Math.max(0,Math.abs(actual)-.025);unit='normalized position difference';delta=op.axis==='x'?[actual,0]:[0,actual];}
  else if(r.op==='equal-size'){actual=Math.log(Math.sqrt(a.count/b.count));target=0;error=Math.max(0,Math.abs(actual)-Math.log(1.12));unit='log ratio of square-root painted area';}
  else if(r.op==='centered-on'){actual=Math.hypot(a.cx-b.cx,a.cy-b.cy);target=0;error=Math.max(0,actual-.035);unit='normalized center distance';delta=[a.cx-b.cx,a.cy-b.cy];}
  else if(r.op==='adjacent'||r.op==='separated'){actual=edgeDistance(a,b);target=r.op==='adjacent'?.10:.20;const desired=r.op==='adjacent'?.065:.23,errorSigned=r.op==='adjacent'?Math.max(0,actual-target):Math.max(0,target-actual);error=errorSigned;unit='minimum normalized visible-bounds distance';if(error){let dx=b.cx-a.cx,dy=b.cy-a.cy;if(Math.hypot(dx,dy)<.005)dx=.02;const d=Math.hypot(dx,dy);delta=[dx/d*(desired-actual),dy/d*(desired-actual)];}}
  else if(r.op==='repeated-interval'){const members=[...new Set(r.members||[])].map(i=>({i,row:obs[i]})).filter(v=>v.row);if(members.length<3)return null;const axis=r.axis||'x',ordered=members.sort((a,b)=>center(a.row,axis)-center(b.row,axis)),first=center(ordered[0].row,axis),last=center(ordered.at(-1).row,axis),spacing=(last-first)/(ordered.length-1),corrections=ordered.map((v,i)=>({i:v.i,offset:first+i*spacing-center(v.row,axis)}));actual=Math.max(...corrections.map(v=>Math.abs(v.offset)));target=0;error=Math.max(0,actual-.025);unit='maximum deviation from evenly distributed observed centers';return{...r,actual,target,error,loss:3*error**2,established:error<=.006,unit,groupCorrections:corrections,axis};}
  if(!Number.isFinite(error))return null;return{...r,actual,target,error,loss:3*error**2,established:error<=.006,unit,delta};}
 // Propose using measured residual, without changing visual programs. The
 // caller re-renders the resulting candidate and accepts only lowered loss.
 function propose(receipt,layout,locked,gain=1){if(!receipt||receipt.established)return;if(receipt.groupVectorCorrections){CVGroupGeometry.propose(receipt,layout,locked,gain);return;}const r=receipt,a=r.x,b=r.y,lockA=locked.has(a),lockB=locked.has(b);if(r.groupCorrections){for(const v of r.groupCorrections)if(!locked.has(v.i))layout[v.i][r.axis]+=clamp(v.offset*gain,-.12,.12);return;}if(lockA&&lockB)return;
  const wa=lockA?0:lockB?1:.5,wb=lockB?0:lockA?1:.5;if(r.op==='equal-size'){const factor=clamp(r.actual*gain,-.24,.24);layout[a].scale*=Math.exp(-factor*wa);layout[b].scale*=Math.exp(factor*wb);}else if(r.delta){const [x,y]=r.delta.map(v=>clamp(v*gain,-.12,.12));layout[a].x-=x*wa;layout[b].x+=x*wb;layout[a].y-=y*wa;layout[b].y+=y*wb;}}
 return{supported,patterns,measure,propose};
})();
