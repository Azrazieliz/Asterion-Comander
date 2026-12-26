// Source-bound quantitative visual explanations. The original source rows
// remain in the publication; this layer derives additional editable figures
// from explicit rectangular data, not from hallucinated numerical facts.
const CVQuantitativeEvidence=(()=>{
 const NS='http://www.w3.org/2000/svg',E=(t,a={},s)=>{const n=document.createElementNS(NS,t);for(const[k,v]of Object.entries(a))n.setAttribute(k,String(v));if(s!==undefined)n.textContent=String(s);return n;};
 const terms=s=>new Set((s.toLowerCase().match(/[\p{L}\p{N}]+/gu)||[]).filter(v=>v.length>2));
 const cellSpans=row=>{const out=[];let start=0;const line=row.sourceText;for(let i=0;i<=line.length;i++)if(i===line.length||line[i]==='|'&&line[i-1]!=='\\'){const raw=line.slice(start,i),text=raw.trim();if(text||start!==0&&i!==line.length)out.push({text,span:[row.sourceSpan[0]+start+(raw.length-raw.trimStart().length),row.sourceSpan[0]+start+raw.trimEnd().length],sourceId:row.id});start=i+1;}return out;};
 const numeric=s=>{const m=s.match(/^([−+-]?(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?|[−+-]?\.\d+)(\s*%)?$/);if(!m)return null;const n=Number(m[1].replace(/,/g,'').replace('−','-'));return Number.isFinite(n)?{value:n,unit:m[2]?'%':null}:null;};
 const timeLabel=s=>{if(/^\d{4}$/.test(s))return Number(s)*12;const m=s.match(/^(\d{4})-(0[1-9]|1[0-2])$/);if(m)return Number(m[1])*12+Number(m[2])-1;const d=s.match(/^(\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])$/);if(d){const t=Date.parse(s+'T00:00:00Z');if(Number.isFinite(t)&&new Date(t).toISOString().slice(0,10)===s)return t/86400000;}return null;};
 const fmt=x=>Number(x.toPrecision(8)).toLocaleString('en-US',{maximumFractionDigits:8});
 function derive(model){
  const wanted=/\b(?:charts?|graphs?|quantitative|data visuali[sz]ation|trends?|comparison|compare|visual evidence|figures?)\b/i.test(model.brief),forbidden=/\b(?:no|without|avoid)\s+(?:any\s+)?(?:charts?|graphs?|figures?|data visuali[sz]ation)\b/i.test(model.brief);
  if(!wanted||forbidden)return{tables:[],figures:[],unresolved:[],requested:wanted&&!forbidden};
  const source=model.rows,query=terms(model.brief),tables=[],all=[],unresolved=[];
  for(let i=0;i+2<source.length;i++){
   const h=source[i],delimiter=source[i+1];if(!h.sourceText.includes('|')||!delimiter.sourceText.includes('|'))continue;
   const head=cellSpans(h),div=cellSpans(delimiter);if(head.length<2||head.length>9||head.length!==div.length||!div.every(c=>/^:?-{3,}:?$/.test(c.text)))continue;
   const rows=[];let j=i+2;while(j<source.length&&source[j].sourceText.includes('|')){const cells=cellSpans(source[j]);if(cells.length!==head.length)break;rows.push({sourceId:source[j].id,cells});j++;}
   if(rows.length<2){i=j-1;continue;}
   const table={id:'data-table-'+(tables.length+1),heading:source.slice(0,i).reverse().find(r=>r.kind==='heading')?.display||model.title,header:head,delimiterSourceId:delimiter.id,rows};tables.push(table);i=j-1;
   // A column becomes quantitative only with consistent numeric syntax and
   // units. Missing samples are explicit gaps, not zeros. Other textual cells
   // remain in the original source table with their exact evidence.
   const labels=rows.map(r=>r.cells[0].text),dates=labels.map(timeLabel),temporal=new Set(labels.map(v=>v.length)).size===1&&dates.every(v=>v!==null)&&new Set(dates).size===dates.length&&(/^\s*(?:year|date|month|period|time|quarter)\b/i.test(head[0].text)||labels.every(v=>/^\d{4}-/.test(v)));
   if(new Set(labels).size!==labels.length||labels.some(v=>!v)){unresolved.push({tableId:table.id,reason:'ambiguous-category-identity'});continue;}
   for(let c=1;c<head.length;c++){
    const observations=rows.map((r,k)=>({id:table.id+'-column-'+c+'-row-'+k,label:labels[k],labelSpan:r.cells[0].span,sourceId:r.sourceId,original:r.cells[c].text,sourceSpan:r.cells[c].span,parsed:numeric(r.cells[c].text),time:temporal?dates[k]:null})),known=observations.filter(o=>o.parsed),unrecognized=observations.filter(o=>!o.parsed&&!/^(?:|—|–|-|n\/?a|missing|not recorded|unknown)$/i.test(o.original)),units=new Set(known.map(o=>o.parsed.unit||'bare'));
    if(known.length<2||unrecognized.length||units.size!==1)continue;
    const metric=head[c],matches=[...terms(metric.text)].filter(v=>query.has(v)),spanMatch=[...terms(table.heading)].filter(v=>query.has(v)),ordered=temporal?[...observations].sort((a,b)=>a.time-b.time):observations;
    const min=known.reduce((a,b)=>a.parsed.value<=b.parsed.value?a:b),max=known.reduce((a,b)=>a.parsed.value>=b.parsed.value?a:b),first=ordered.find(o=>o.parsed),last=[...ordered].reverse().find(o=>o.parsed),change=last.parsed.value-first.parsed.value;
    const evidence={metric:metric.text,metricSpan:metric.span,knownCount:known.length,missingCount:observations.length-known.length,range:{min:{label:min.label,value:min.original,sourceSpan:min.sourceSpan},max:{label:max.label,value:max.original,sourceSpan:max.sourceSpan}},derivedChange:temporal?{first:first.label,last:last.label,delta:change,unit:units.has('%')?'percentage points':metric.text.match(/\(([^()]{1,32})\)\s*$/)?.[1]||'same source metric unit',operandSpans:[first.sourceSpan,last.sourceSpan]}:null};
    all.push({id:table.id+'-metric-'+c,tableId:table.id,title:metric.text,tableHeading:table.heading,categoryHeader:head[0],metric,mode:temporal?'ordered-time-series':'category-comparison',observations:ordered,unit:units.has('%')?'%':null,evidence,objectiveMatches:matches,score:matches.length*5+Math.min(3,spanMatch.length)+(temporal&&/\btrend/i.test(model.brief)?3:0)});
   }
  }
  all.sort((a,b)=>b.score-a.score);const direct=all.filter(f=>f.objectiveMatches.length),selected=(direct.length?direct.filter(f=>!direct.some(other=>other.tableId===f.tableId&&other.objectiveMatches.length>f.objectiveMatches.length&&f.objectiveMatches.every(v=>other.objectiveMatches.includes(v)))):all).sort((a,b)=>tables.findIndex(t=>t.id===a.tableId)-tables.findIndex(t=>t.id===b.tableId)||b.score-a.score);
  // Bound figure volume and keep the original tables verbatim. Excluded
  // metrics are reported, not conflated with missing source material.
  return{requested:true,tables,figures:selected.slice(0,6),unresolved,availableMetricCount:all.length,unrenderedMetricIds:all.filter(f=>!selected.slice(0,6).includes(f)).map(f=>f.id),sourceWorldTruthEstablished:false};
 }
 function plan(model,t,wrap){
  const d=derive(model),maxRows=Math.max(2,Math.floor((t.H-t.margin*2-240)/42)),pages=[];
  for(const f of d.figures){const n=f.observations.length,split=f.mode==='category-comparison'?maxRows:Math.min(Math.max(2,Math.floor((t.W-t.margin*2-92)/95)),maxRows);for(let i=0;i<n;i+=split)pages.push({id:f.id+'-part-'+i,figure:f,rows:f.observations.slice(i,i+split),start:i,end:Math.min(n,i+split)});}
  return{...d,pages,originalSource:model.source};
 }
 function render(page,t,svg,wrap){
  const f=page.figure,L=t.margin,R=t.W-t.margin,top=t.margin+40,group=E('g',{'data-generated-navigation':'true','data-quantitative-figure':page.id,'data-quantitative-mode':f.mode}),tcopy=(v,x,y,size,attrs={})=>group.append(E('text',{x,y,fill:t.fg,'font-family':t.family,'font-size':size,...attrs},v));let y=top;
  tcopy('SOURCE EVIDENCE  /  '+f.tableHeading.slice(0,70),L,y,13,{fill:t.muted,'font-weight':650});y+=38;
  for(const line of wrap(f.title,R-L,`650 29px ${t.family}`)){tcopy(line,L,y,29,{'font-weight':650,fill:t.accent});y+=34;}
  const subtitle=f.mode==='ordered-time-series'?'Time-ordered observations · original reported values':'Comparison by '+f.categoryHeader.text+' · original reported values';
  tcopy(subtitle,L,y+3,15,{fill:t.muted});y+=39;
  const vals=f.observations.filter(o=>o.parsed).map(o=>o.parsed.value),lo=Math.min(0,...vals),hi=Math.max(0,...vals),span=hi-lo||1,chartTop=y,bottom=t.H-t.margin-138,available=bottom-chartTop;
  const bounded=page.rows.length;let noteStart=bottom+50;
  if(f.mode==='category-comparison'){
   const labelW=(R-L)*.40,valueW=Math.min(110,(R-L)*.19),x0=L+labelW,x1=R-valueW,scale=v=>x0+(x1-x0)*(v-lo)/span,baseline=scale(0),rowH=Math.min(56,available/bounded);
   group.append(E('line',{x1:baseline,x2:baseline,y1:chartTop-9,y2:chartTop+rowH*bounded,stroke:t.muted,'stroke-width':1}));for(const[o,i]of page.rows.map((v,i)=>[v,i])){const yy=chartTop+i*rowH,g=E('g',{'data-quantitative-observation':o.id});const label=wrap(o.label,labelW-10,`400 15px ${t.family}`);if(label.length*17>rowH)throw Error('Quantitative category label exceeds row geometry');for(const[line,k]of label.map((v,i)=>[v,i]))g.append(E('text',{x:L,y:yy+14+k*17,'font-size':15,'font-family':t.family,fill:t.fg,'data-quantitative-label':o.id},line));
    if(o.parsed){const x=scale(o.parsed.value),w=Math.abs(x-baseline);g.append(E('rect',{x:Math.min(x,baseline),y:yy+1,width:o.parsed.value===0?.7:w,height:18,fill:o.parsed.value<0?(t.secondaryAccent||t.muted):t.accent,'data-quantitative-mark':o.id,'data-zero-position':baseline,'data-scale-units-per-pixel':span/(x1-x0),'data-mark-direction':o.parsed.value<0?-1:1}));}
    g.append(E('text',{x:R,y:yy+14,'font-size':15,'font-family':t.family,fill:t.fg,'text-anchor':'end','data-quantitative-value':o.id},o.original||'Not recorded'));group.append(g);
   }
   noteStart=chartTop+rowH*bounded+65;for(const v of [...new Set([lo,0,hi])])tcopy(fmt(v)+(f.unit||''),scale(v),chartTop+rowH*bounded+23,12,{'text-anchor':v===lo?'start':v===hi?'end':'middle',fill:t.muted});
  }else{
   const chartL=L+72,chartR=R-28,chartB=Math.min(bottom-75,chartTop+Math.min(420,(R-L)*.69)),xMin=page.rows[0].time,xMax=page.rows.at(-1).time,x=v=>chartL+(chartR-chartL)*(v-xMin)/(xMax-xMin||1),scale=v=>chartB-(chartB-chartTop)*(v-lo)/span;
   noteStart=chartB+100;const tickStep=10**Math.floor(Math.log10(span/4)),nice=[1,2,2.5,5,10].map(v=>v*tickStep).find(v=>v>=span/5)||tickStep*10,ticks=[...new Set([lo,0,hi,...Array.from({length:Math.min(10,Math.floor((hi-lo)/nice)+1)},(_,i)=>Math.ceil(lo/nice)*nice+i*nice).filter(v=>v>=lo&&v<=hi)])].sort((a,b)=>a-b).filter((v,i,a)=>i===0||Math.abs(scale(v)-scale(a[i-1]))>=18);for(const v of ticks){const yy=scale(v);group.append(E('line',{x1:chartL,x2:chartR,y1:yy,y2:yy,stroke:t.muted,'stroke-opacity':.35}));tcopy(fmt(v)+(f.unit||''),chartL-9,yy+4,12,{'text-anchor':'end',fill:t.muted});}
   let previous=null;for(const[o,i]of page.rows.map((v,i)=>[v,i])){const xx=x(o.time),g=E('g',{'data-quantitative-observation':o.id}),yy=o.parsed?scale(o.parsed.value):null;if(o.parsed){if(previous)group.append(E('line',{x1:previous.x,x2:xx,y1:previous.y,y2:yy,stroke:t.accent,'stroke-width':2.5}));g.append(E('circle',{cx:xx,cy:yy,r:4.7,fill:t.accent,'data-quantitative-mark':o.id,'data-zero-position':scale(0),'data-scale-units-per-pixel':span/(chartB-chartTop)}));previous={x:xx,y:yy};}else previous=null;
    // Values and exact period labels are retained in a readable ledger rather
    // than crowding the observed series with overlapping local annotations.
    const anchor=i===0?'start':i===page.rows.length-1?'end':'middle';
    g.append(E('text',{x:xx,y:chartB+24,'font-size':12,'font-family':t.family,fill:t.muted,'text-anchor':anchor,'data-quantitative-label':o.id},o.label),E('text',{x:xx,y:chartB+43,'font-size':15,'font-family':t.family,fill:t.fg,'text-anchor':anchor,'data-quantitative-value':o.id},o.original||'Not recorded'));group.append(g);
   }
  }
  const ev=f.evidence,notes=[`Observed range: ${ev.range.min.label} (${ev.range.min.value}) to ${ev.range.max.label} (${ev.range.max.value}).`];
  if(ev.derivedChange)notes.push(`First to last reported observation: ${ev.derivedChange.first} → ${ev.derivedChange.last}; change ${ev.derivedChange.delta>0?'+':''}${fmt(ev.derivedChange.delta)} ${ev.derivedChange.unit}.`);
  if(ev.missingCount)notes.push(`${ev.missingCount} unreported observation(s); not treated as zero.`);
  let ny=noteStart;for(const note of notes)for(const line of wrap(note,R-L,`400 15px ${t.family}`)){tcopy(line,L,ny,15,{fill:t.muted});ny+=19;}
  svg.append(group);return svg;
 }
 function inspect(plan,svgs){const issues=[],rows=[];for(const page of plan.pages){const g=svgs.map(s=>s.querySelector('[data-quantitative-figure="'+page.id+'"]')).find(Boolean);if(!g){issues.push({kind:'quantitative-page-missing',id:page.id});continue;}for(const o of page.rows){const group=g.querySelector('[data-quantitative-observation="'+o.id+'"]'),value=group?.querySelector('[data-quantitative-value]'),label=[...(group?.querySelectorAll('[data-quantitative-label]')||[])].map(n=>n.textContent).join(' '),mark=group?.querySelector('[data-quantitative-mark]'),correctLabel=label.replace(/\s+/g,'')===o.label.replace(/\s+/g,''),correctValue=value?.textContent===(o.original||'Not recorded');let recovered=null,error=null;if(mark&&o.parsed){const baseline=Number(mark.getAttribute('data-zero-position')),scale=Number(mark.getAttribute('data-scale-units-per-pixel'));recovered=page.figure.mode==='category-comparison'?Number(mark.getAttribute('width'))*scale*Number(mark.getAttribute('data-mark-direction')):(baseline-Number(mark.getAttribute('cy')))*scale;error=Math.abs(recovered-o.parsed.value);}
   const exactSource=plan.originalSource.slice(...o.sourceSpan)===o.original&&plan.originalSource.slice(...o.labelSpan)===o.label;const accepted=exactSource&&correctLabel&&correctValue&&(o.parsed?mark&&error<=Math.max(.001,Math.abs(o.parsed.value)*1e-6,o.parsed.value===0?Number(mark.getAttribute('data-scale-units-per-pixel')):0):!mark);if(!accepted)issues.push({kind:'quantitative-source-or-geometry-mismatch',id:o.id});rows.push({id:o.id,sourceSpan:o.sourceSpan,labelSpan:o.labelSpan,expectedOriginal:o.original,actualRenderedValue:value?.textContent??null,actualRenderedLabel:label,actualGeometryRecoveredValue:recovered,absoluteGeometryError:error,exactSourceSpanVerified:exactSource,sourceBoundGeometryEstablished:!!accepted});
  }}return{schema:'asterion.control.quantitative-source-visual-evidence/1',sourceTables:plan.tables,figures:plan.figures.map(f=>({id:f.id,mode:f.mode,evidence:f.evidence,objectiveMatches:f.objectiveMatches})),availableMetricCount:plan.availableMetricCount,unrenderedMetricIds:plan.unrenderedMetricIds,sourceBindingIssues:plan.unresolved,actualRenderedObservations:rows,issues,sourceWorldTruthEstablished:false,professionalQualityEstablished:false};}
 return{derive,plan,render,inspect};
})();
