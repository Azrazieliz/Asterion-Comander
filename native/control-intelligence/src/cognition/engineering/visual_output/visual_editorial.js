// Objective-driven editorial composition. Source statements remain source
// statements; type, hierarchy, grouping and placement are derived independently
// from the brief and measured local font geometry.
const CVEditorial=(()=>{
 const NS='http://www.w3.org/2000/svg',cl=(v,a,b)=>Math.max(a,Math.min(b,v)),words=s=>(s.toLowerCase().match(/[\p{L}\p{N}]+/gu)||[]);
 const el=(name,attrs={},text)=>{const n=document.createElementNS(NS,name);for(const[k,v]of Object.entries(attrs))n.setAttribute(k,String(v));if(text!==undefined)n.textContent=text;return n;};
 const canvas=document.createElement('canvas'),ctx=canvas.getContext('2d',{willReadFrequently:true});
 const stop=new Set('the a an and is are to of on in for by from with it as or be this that'.split(' '));
 function tokenize(s){return words(s).filter(x=>!stop.has(x));}
 function policy(brief){
  const low=brief.toLowerCase(),focus=[...brief.matchAll(/\b(?:emphasise|emphasize|highlight|prioritize|prioritise|focus on)\s+(?:"([^"]+)"|([\p{L}\p{N}][^.;,]{1,60}))/giu)].map(m=>(m[1]||m[2]).trim());
  const lexical=CVObjective.qualifiers(brief,{
   aspect:{square:/\b(square|1:1)\b/i,landscape:/\b(landscape|wide|16:9)\b/i,portrait:/\b(portrait|a4)\b/i},
   density:{dense:/\b(compact|dense|detailed|information-rich)\b/i,airy:/\b(airy|spacious|minimal|luxur[yia])\b/i,balanced:/\b(balanced density)\b/i},
   tone:{urgent:/\b(urgent|emergency|alert|warning|bold)\b/i,calm:/\b(quiet|calm|restful|elegant|premium|refined)\b/i,balanced:/\b(balanced)\b/i},
   ground:{dark:/\b(dark|midnight|nocturnal)\b/i,light:/\b(light|bright)\b/i},
   temperature:{warm:/\b(warm|earthy|paper|cream)\b/i,cool:/\b(cool|neutral)\b/i},
   family:{'sans-serif':/\b(technical|scientific|clinical|compact|modern|sans-serif)\b/i,serif:/\b(?<!sans-)serif\b/i}
  });
  if(lexical.conflicts.length)throw Error('Unresolved visual objective attributes: '+lexical.conflicts.map(c=>c.domain+' ('+c.reason+')').join(' · '));
  const select=(key,fallback)=>lexical.choose(key,fallback);
  const a=select('aspect',/\b(poster|print)\b/i.test(brief)?'portrait':'auto'),d=select('density','balanced');
  const aspect={square:1,landscape:1.5,portrait:.72,auto:1.04}[a]||1.04,density=d==='dense'?1:d==='airy'?-.8:0,tone=select('tone','balanced');
  const dark=select('ground','light')==='dark',warm=select('temperature','cool')==='warm',family=select('family','serif');
  if(!tone||!family)throw Error('No permitted presentation attribute remains.');
  return{aspect,density,tone,dark,warm,family,focus,originalBrief:brief,interpretedAttributeConstraints:lexical.requirements};

 }
 function sourceRows(source){
  const raw=source.prose,lines=[],re=/[^\r\n]+/g;for(const m of raw.matchAll(re)){
   const t=m[0].trim();if(t)lines.push({raw:m[0],text:t,start:m.index,end:m.index+m[0].length});
  }
  if(!lines.length||lines.length>90)throw Error('Provide from one to ninety original text lines.');
  let groups=[],active=null,labels=[];
  for(let i=0;i<lines.length;i++){
   const line=lines[i],next=lines[i+1],explicit=line.text.match(/^#{1,4}\s+(.+)$/),
    marked=line.text.match(/^(?:heading|section|subtitle|title)\s*:\s*(.+)$/i),
    labeled=line.text.match(/^([^:]{2,55}):\s+(.+)$/),
    bullet=line.text.match(/^(?:[-*•]|\d+[.)])\s+(.+)$/);
   const length=tokenize(line.text).length,
    probableHeading=!bullet&&!labeled&&!/[.!?;]$/.test(line.text)&&length<=6&&line.text.length<=65&&next&&next.text.length>line.text.length*1.35;
   const sourceLine={...line,id:'line-'+(i+1)};
   if(explicit||marked||probableHeading){
    const text=explicit?.[1]||marked?.[1]||line.text;
    const heading=marked&&/^title\s*:/i.test(line.text)||explicit&&line.text.startsWith('# ')&&groups.length===0?'title':'heading';
    active={id:'block-'+(groups.length+1),heading:text,headingLine:sourceLine,kind:heading,lines:[],sourceOrder:groups.length};groups.push(active);labels.push(text);
   }else if(labeled&&!bullet){
    const kind=labeled[2].length<=90&&/[\p{N}]/u.test(labeled[2])?'fact':'labeled-copy';
    active={id:'block-'+(groups.length+1),heading:labeled[1],headingLine:null,kind,lines:[{...sourceLine,display:labeled[2]}],sourceOrder:groups.length};groups.push(active);active=null;
   }else{
    if(!active||active.kind==='title'||active.lines.length>=4||!next&&active.lines.length>2){active={id:'block-'+(groups.length+1),heading:'',headingLine:null,kind:'prose',lines:[],sourceOrder:groups.length};groups.push(active);}
    active.lines.push({...sourceLine,display:bullet?.[1]||line.text,bullet:!!bullet});
   }
  }
  if(groups.length>32)throw Error('The original copy has too many independent sections for one visual sheet. Divide it into pages.');
  // A title from the owner's original brief is content, unlike synthetic claims.
  const title=groups.find(g=>g.kind==='title');
  if(title){title.kind='heading';}
  return{groups,title:title?.heading||source.title||'',titleId:title?.id||null,sourceLines:lines,source:raw};
 }
 function derive(brief,source,changes={}){
  const p={...policy(brief),...changes.policy},parsed=sourceRows(source),termset=new Set(tokenize(p.focus.join(' '))),originalTerms=new Set(tokenize(brief.replace(/"[^"]+"/g,'')));
  const g=parsed.groups.filter(x=>x.id!==parsed.titleId||x.lines.length).map(x=>{
   const content=[x.heading,...x.lines.map(l=>l.display)].join(' '),t=tokenize(content),distinct=new Set(t),direct=[...distinct].filter(v=>termset.has(v)).length,relevance=[...distinct].filter(v=>originalTerms.has(v)).length;
   let importance=cl(.38+(x.kind==='fact'?.17:0)+(x.heading?.09:0)+direct*.32+relevance*.025,0,1);
   if(changes.priority?.[x.id]!==undefined)importance=changes.priority[x.id];
   return{...x,importance,focusMatches:direct,content,estimatedWords:t.length};
  });
  const groupedOrder=g.map(x=>x.id);return{...parsed,groups:g,policy:p,groupedOrder,changes};
 }
 function rgb(hex){return[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16));}
 function luminance(c){return rgb(c).map(n=>n/255).map(v=>v<=.04045?v/12.92:Math.pow((v+.055)/1.055,2.4)).reduce((s,v,i)=>s+v*[.2126,.7152,.0722][i],0);}
 function contrast(a,b){const x=luminance(a),y=luminance(b);return(Math.max(x,y)+.05)/(Math.min(x,y)+.05);}
 function palette(p){
  const bg=p.dark?(p.warm?'#26211e':'#171e25'):(p.warm?'#f8f2e7':'#f7f8f6'),ink=p.dark?'#f4f3ed':'#15292d';
  const pigments=p.dark?['#a6d9cd','#e9bb86','#e5b3b0','#cad3ed']:['#235a53','#80432a','#8e3538','#3a4b83'];
  const chosen=p.tone==='urgent'?pigments[2]:p.tone==='calm'?pigments[0]:p.warm?pigments[1]:pigments[3];
  return{bg,ink,muted:p.dark?'#c2cacd':'#4a5a58',accent:contrast(bg,chosen)>=4.5?chosen:ink,line:p.dark?'#586369':'#a9b5b1',panel:p.dark?'#232d34':'#e9efea'};
 }
 function measure(text,font){ctx.font=font;return ctx.measureText(text).width;}
 function wrap(text,max,font){const out=[];let line='';for(const tok of text.split(/\s+/u)){if(!tok)continue;
  if(measure(tok,font)>max){if(line){out.push(line);line='';}for(const ch of tok){if(line&&measure(line+ch,font)>max){out.push(line);line='';}line+=ch;}continue;}
  if(line&&measure(line+' '+tok,font)>max){out.push(line);line=tok;}else line=line?line+' '+tok:tok;
 }if(line)out.push(line);return out;}
 function font(weight,size,family){return weight+' '+size+'px '+family;}
 function block(g,w,style){
  const pad=style.pad,usable=w-2*pad,hfont=cl(style.body*(1.12+.27*g.importance),style.body+1,36),fontFamily=style.bodyFamily,
   headingFamily=style.family,lead=g.kind==='fact'&&g.lines.length===1;
  let y=pad,lines=[];
  const place=(str,size,weight,family,color,role,id,margin=0)=>{y+=margin;const f=font(weight,size,family),rows=wrap(str,usable-(role==='bullet'?12:0),f),step=size*(role==='headline'?1.13:1.36);
   for(let j=0;j<rows.length;j++){lines.push({text:rows[j],x:pad+(role==='bullet'?12:0),y:y+size*.87,size,weight,family,color,role,sourceId:id,bullet:role==='bullet'&&j===0});y+=step;}
  };
  if(g.heading)place(g.heading,hfont,650,headingFamily,'ink','heading',g.headingLine?.id||g.lines[0]?.id);
  for(const l of g.lines){
   const fsize=lead?cl(style.body*(1.69+.38*g.importance),style.body+2,49):style.body;
   place(l.display,fsize,lead?650:400,lead?headingFamily:fontFamily,lead?'accent':'ink',l.bullet?'bullet':lead?'fact':'copy',l.id,g.heading||lines.length?style.lineGap:0);
  }
  return{...g,w,h:y+pad,lines,prominence:g.importance,emphasis:lead||g.importance>=.78};
 }
 // Optimize a contiguous row partition. A row is made of n blocks, each
 // assigned proportional widths by semantic priority and measured text density.
 // No application/domain-specific layouts are used.
 function pack(model,width,profile){
  const p=model.policy,style={body:profile.body,pad:profile.pad,lineGap:profile.lineGap,family:profile.family,bodyFamily:'sans-serif'},
   margin=profile.margin,gap=profile.gap,inner=width-margin*2,groups=model.groups,n=groups.length,cache=new Map();
  const row=(i,k)=>{const key=i+':'+k;if(cache.has(key))return cache.get(key);
   const b=groups.slice(i,i+k),available=inner-(k-1)*gap,weights=b.map(x=>.86+x.importance*.60+Math.min(.27,x.estimatedWords/90)),sum=weights.reduce((a,v)=>a+v,0),
    ws=weights.map(v=>available*(.52/k+.48*v/sum));
   if(ws.some(v=>v<profile.body*8+2*profile.pad)&&k>1)return null;
   let x=margin;const blocks=b.map((g,j)=>{const m=block(g,ws[j],style);const out={...m,x};x+=ws[j]+gap;return out;});
   const height=Math.max(...blocks.map(v=>v.h)),imbalance=blocks.reduce((a,b)=>a+(height-b.h)*b.w,0)/Math.max(1,height*inner),
      hierarchy=blocks.reduce((a,b)=>a+Math.max(0,b.importance-.55)*Math.max(0,.66-b.w/inner),0),
      sharePenalty=b.reduce((a,v,j)=>a+(v.importance>.79&&k>1?.8:0)+(v.estimatedWords>55&&k>1?.4:0),0),
      cost=.6*imbalance+hierarchy+sharePenalty+.00045*height+(k===1&&n>2?.08:0);
   const r={blocks,height,cost,imbalance};cache.set(key,r);return r;
  };
  const dp=Array(n+1).fill(null);dp[n]={cost:0,rows:[]};
  for(let i=n-1;i>=0;i--)for(let k=1;k<=Math.min(profile.cols,n-i);k++){const r=row(i,k),tail=dp[i+k];if(!r||!tail)continue;const cost=r.cost+tail.cost;
   if(!dp[i]||cost<dp[i].cost)dp[i]={cost,rows:[r,...tail.rows]};}
  if(!dp[0])throw Error('No readable column partition.');
  const title=model.title||'',titleSize=profile.titleSize,header=wrap(title,inner,font(700,titleSize,profile.family));
  const titleHeight=header.length*(titleSize*1.14),y0=margin+titleHeight+(header.length?gap*1.7:0);
  let y=y0,placements=[];for(const row of dp[0].rows){for(const b of row.blocks)placements.push({...b,y,rowHeight:row.height});y+=row.height+gap;}
  const measuredHeight=y+margin-gap,target=width/p.aspect,space=Math.max(0,target-measuredHeight),
   outerHeight=Math.max(measuredHeight,target),areaUse=placements.reduce((a,b)=>a+b.w*b.h,0)/(Math.max(1,(outerHeight-y0-margin)*inner));
  // Respect the density target by comparing measured use of actual space.
  const densityTarget=cl(.73+.10*p.density,.50,.88),aspectCost=Math.max(0,measuredHeight-target)/target,
   balance=Math.abs(densityTarget-areaUse),objective=dp[0].cost+2.6*aspectCost+balance*.48+space/target*.10+(profile.family!==p.family?.065:0);
  return{profile,style,placements,width,height:outerHeight,header,titleHeight,titleSize,margin,inner,gap,y0,areaUse,aspectCost,objective,rows:dp[0].rows.length};
 }
 function profiles(model,width){
  const p=model.policy,proposals=[],cols=width<500?[1,2]:[1,2,3],density=p.density,
   base=cl(width/44+(density<0?1.5:0),14,23),families=[p.family,p.family==='serif'?'sans-serif':'serif'];
  for(const col of cols)for(const scale of [.94,1.08])for(const family of families){
   const body=Math.round(base*scale),pad=Math.round(cl(12+(density<0?5:0),10,20)),margin=Math.round(cl(width*.055+(density<0?8:0),20,56)),
    gap=Math.round(cl(body*(density>0?.73:1.08),10,28));
   proposals.push({cols:col,body,pad,margin,gap,lineGap:Math.max(3,body*.3),family,titleSize:Math.round(cl(width*(p.tone==='urgent'?.080:.067),31,86))});
  }return proposals;
 }
 function draw(model,plan){
  const p=model.policy,colors=palette(p),svg=el('svg',{xmlns:NS,width:plan.width,height:plan.height,viewBox:'0 0 '+plan.width+' '+plan.height,role:'img','aria-label':model.title||'Original editorial design','data-editorial-design':'true'});
  svg.append(el('title',{},model.title||'Original editorial design'),el('desc',{},model.source),el('rect',{width:plan.width,height:plan.height,fill:colors.bg}));
  const header=el('g',{'data-editorial-title':'true'});let hy=plan.margin+plan.titleSize*.87;
  for(const row of plan.header){header.append(el('text',{x:plan.margin,y:hy,'font-size':plan.titleSize,'font-weight':700,'font-family':plan.profile.family,fill:colors.ink,'data-role':'title'},row));hy+=plan.titleSize*1.14;}svg.append(header);
  if(plan.header.length)svg.append(el('line',{x1:plan.margin,x2:plan.width-plan.margin,y1:plan.y0-plan.gap*.7,y2:plan.y0-plan.gap*.7,stroke:colors.accent,'stroke-width':p.tone==='urgent'?4:2}));
  const byId=new Map();
  for(const b of plan.placements){
   const g=el('g',{'data-block-id':b.id,'data-importance':b.importance,'data-component':b.kind,'aria-label':b.heading||b.lines.map(x=>x.text).join(' ').slice(0,100),tabindex:0});
   const background=b.emphasis?colors.panel:colors.bg;
   g.append(el('rect',{x:b.x,y:b.y,width:b.w,height:b.rowHeight,rx:p.tone==='calm'?5:0,fill:background,'data-block-boundary':'true'}));
   if(b.emphasis)g.append(el('rect',{x:b.x,y:b.y,width:3,height:b.rowHeight,fill:colors.accent}));
   for(const l of b.lines){const x=b.x+l.x,y=b.y+l.y;
    if(l.bullet)g.append(el('circle',{cx:x-7,cy:y-l.size*.29,r:2.1,fill:colors.accent}));
    const fg=colors[l.color],fill=contrast(fg,background)>=4.5?fg:colors.ink;
    g.append(el('text',{x,y,'font-size':l.size,'font-weight':l.weight,'font-family':l.family,fill,'data-role':l.role,'data-source-line':l.sourceId,'data-contrast':contrast(fill,background)},l.text));
   }
   svg.append(g);byId.set(b.id,g);
  }return{svg,byId,colors};
 }
 function inspect(rendered,plan){
  const svg=rendered.svg,boxes=[],clipped=[],overlaps=[],weak=[],blockEscapes=[];
  for(const t of svg.querySelectorAll('text')){const b=t.getBBox(),g=t.parentElement,id=g.dataset.blockId||'title',a={x:b.x,y:b.y,w:b.width,h:b.height,id,role:t.dataset.role};
   if(b.x<-.5||b.y<-.5||b.x+b.width>plan.width+.5||b.y+b.height>plan.height+.5)clipped.push(a);
   const block=plan.placements.find(v=>v.id===id);
   if(block&&(b.x<block.x-.5||b.x+b.width>block.x+block.w+.5||b.y<block.y-.5||b.y+b.height>block.y+block.rowHeight+.5))blockEscapes.push(a);
   if(t.dataset.contrast&&+t.dataset.contrast<4.5)weak.push(a);
   for(const old of boxes){if(Math.min(a.x+a.w,old.x+old.w)-Math.max(a.x,old.x)>.7&&Math.min(a.y+a.h,old.y+old.h)-Math.max(a.y,old.y)>.7)overlaps.push([old,a]);}
   boxes.push(a);
  }
  return{labels:boxes.length,clipped,overlaps,weakContrast:weak,blockEscapes,actualSvgBoundsObserved:true,pass:!clipped.length&&!overlaps.length&&!weak.length&&!blockEscapes.length};
 }
 async function compose(input,stage,{width,changes={}}){
  const model=derive(input.brief,input.source,changes),w=cl(Math.round(width),280,1344);
  if(!model.title&&!model.groups.length)throw Error('No original body or title was supplied.');
  const proposed=profiles(model,w).map(profile=>pack(model,w,profile)).sort((a,b)=>a.objective-b.objective);
  let select=null,rendered=null,quality=null;const inspected=[];
  for(const plan of proposed.slice(0,5)){const r=draw(model,plan);stage.replaceChildren(r.svg);const q=inspect(r,plan);inspected.push({profile:plan.profile,objective:plan.objective,measuredGeometry:q});
   if(!select||q.pass&&!quality.pass||q.pass===quality.pass&&plan.objective<select.objective){select=plan;rendered=r;quality=q;}
   if(q.pass)break;
  }
  stage.replaceChildren(rendered.svg);
  const used=new Set([...rendered.svg.querySelectorAll('[data-source-line]')].map(e=>e.dataset.sourceLine));
  const titleGroup=model.titleId&&sourceRows(input.source).groups.find(x=>x.id===model.titleId);if(titleGroup?.headingLine&&select.header.length)used.add(titleGroup.headingLine.id);
  const missing=model.sourceLines.map((l,i)=>({line:i+1,source:l.raw})).filter(l=>!used.has('line-'+l.line));
  const report={kind:'objective-editorial-design',modelKind:'source-text-to-typographic-component-and-row-partition',originalObjective:input.brief,originalCopy:input.source.prose,
   inferredDesignPolicy:model.policy,derivedComponents:model.groups.map(g=>({id:g.id,kind:g.kind,importance:g.importance,focusMatches:g.focusMatches,heading:g.heading,sourceOrder:g.sourceOrder,
    sourceLineIds:[g.headingLine?.id,...g.lines.map(l=>l.id)].filter(Boolean),wordCount:g.estimatedWords})),
   chosenLayout:{columns:select.profile.cols,rows:select.rows,bodyFont:select.profile.body,displayFamily:select.profile.family,canvas:[select.width,select.height],areaUse:select.areaUse},
   generatedLayoutCandidates:proposed.map(v=>({profile:v.profile,objective:v.objective,areaUse:v.areaUse,height:v.height,rows:v.rows})),
   actualGeometry:quality,actualGeometryCandidatesInspected:inspected,sourceLinesRepresented:used.size,sourceLineCount:model.sourceLines.length,unmappedSourceLines:missing,passMeasuredConstraints:quality.pass&&!missing.length,
   sourceLineWitnesses:model.sourceLines.map((l,i)=>({id:'line-'+(i+1),utf16Span:[l.start,l.end],original:l.raw,represented:used.has('line-'+(i+1))})),originalCopyChanged:false,semanticTruthOfCopyEstablished:false,professionalQualityEstablished:false,externalModelUsed:false,externalEffectsAuthorized:false,editableComponentGraph:true};
  return{svg:rendered.svg,report,model,select};
 }
 return{derive,compose};
})();
