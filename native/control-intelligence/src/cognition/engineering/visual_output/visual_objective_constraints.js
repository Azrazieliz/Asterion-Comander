// Source-span-preserving objective constraint primitives. These functions do
// not infer permission, external effects or real-world truth. They compile a
// bounded natural-language quantity/scope expression into explicit constraints
// that another solver can satisfy, reject, or leave unresolved.
const CVObjective=(()=>{
 const NUM={zero:0,no:0,none:0,one:1,a:1,an:1,two:2,three:3,four:4,five:5,six:6,seven:7,eight:8,nine:9,ten:10,eleven:11,twelve:12};
 const numeral='(?:zero|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|[0-9]+)';
 const n=s=>Object.hasOwn(NUM,s.toLowerCase())?NUM[s.toLowerCase()]:Number(s);
 function span(source,start,end){while(start<end&&/\s/.test(source[start]))start++;while(end>start&&/\s/.test(source[end-1]))end--;return{text:source.slice(start,end),start,end};}
 function clauses(source){
  let out=[],start=0,quote=false;
  for(let i=0;i<source.length;i++){const ch=source[i];if(ch==='"'&&(i===0||source[i-1]!=='\\'))quote=!quote;
   if(!quote&&(/[;\n]/.test(ch)||ch==='.'&&!(/\d/.test(source[i-1]||'')&&/\d/.test(source[i+1]||'')))){const v=span(source,start,i);if(v.text)out.push(v);start=i+1;}
  }
  if(quote)throw Error('An unclosed quotation makes the visual objective ambiguous.');
  const v=span(source,start,source.length);if(v.text)out.push(v);return out;
 }
 function featureSegments(source,start,end){
  let result=[],cursor=start,quote=false,connector='base';
  // Protect "between N and M" and "one or two" before splitting conjunctions.
  const text=source.slice(start,end),ranges=[...text.matchAll(new RegExp('\\bbetween\\s+'+numeral+'\\s+and\\s+'+numeral+'\\b|\\b'+numeral+'\\s+or\\s+'+numeral+'\\b','gi'))].map(m=>[start+m.index,start+m.index+m[0].length]);
  const separators=/\b(?:with|without|but|and|or|except)\b|,/gi;separators.lastIndex=0;
  let previous=start;
  for(const m of text.matchAll(separators)){const at=start+m.index;
   for(let i=previous;i<at;i++)if(source[i]==='"'&&source[i-1]!=='\\')quote=!quote;
   previous=at+m[0].length;if(quote||ranges.some(([a,b])=>at>=a&&at<b))continue;
   const v=span(source,cursor,at);if(v.text)result.push({...v,connector});
   connector=m[0].toLowerCase();cursor=at+m[0].length;
  }
  const v=span(source,cursor,end);if(v.text)result.push({...v,connector});return result;
 }
 function quantity(text,{negatedScope=false,plural=false,max=12}={}){
  const s=text.toLowerCase(),extract=(regex,convert,mode)=>{const m=s.match(regex);if(!m)return null;const [lo,hi]=convert(m);return{min:lo,max:hi,mode,explicit:true,source:m[0],localSpan:[m.index,m.index+m[0].length]};};
  const b=(m)=>[n(m[1]),n(m[2])],fixed=m=>[n(m[1]),n(m[1])];
  const r=extract(new RegExp('\\bbetween\\s+('+numeral+')\\s+and\\s+('+numeral+')\\b'),b,'interval')
   ||extract(new RegExp('\\bfrom\\s+('+numeral+')\\s+to\\s+('+numeral+')\\b'),b,'interval')
   ||extract(new RegExp('\\b('+numeral+')\\s+or\\s+('+numeral+')\\b'),m=>[Math.min(n(m[1]),n(m[2])),Math.max(n(m[1]),n(m[2]))],'alternatives')
   ||extract(new RegExp('\\b(?:at least|no fewer than|not fewer than|minimum(?: of)?)\\s+('+numeral+')\\b'),m=>[n(m[1]),max],'lower-bound')
   ||extract(new RegExp('\\b(?:at most|up to|no more than|not more than|maximum(?: of)?)\\s+('+numeral+')\\b'),m=>[0,n(m[1])],'upper-bound')
   ||extract(new RegExp('\\b(?:exactly|precisely)\\s+('+numeral+')\\b'),fixed,'exact')
   ||extract(/\b(?:no|none|zero|not any)\b/,()=>[0,0],'absence')
   ||extract(new RegExp('\\b('+numeral+')\\b'),fixed,'exact')
   ||extract(/\b(?:a|an)\b/,()=>[1,1],'exact');
  if(/\b(?:about|approximately|roughly|several|many|few|not exactly|more than|fewer than)\b/.test(s)){
   const supported=r&&['lower-bound','upper-bound'].includes(r.mode);
   if(!supported)return{unresolved:'Unbounded or non-representable quantity expression',explicit:false};
  }
  if(negatedScope){
   if(r&&r.min>0)return{unresolved:'A negative feature scope conflicts with a positive count',explicit:true};
   return{min:0,max:0,mode:'scoped-absence',explicit:!!r,source:r?.source||null,localSpan:r?.localSpan||null};
  }
  if(r){
   if(!Number.isInteger(r.min)||!Number.isInteger(r.max)||r.min<0||r.max<r.min||r.max>max)return{unresolved:'Quantity is contradictory or outside the bounded geometry domain',explicit:true};
   if(r.mode==='alternatives'){const m=s.match(new RegExp('\\b('+numeral+')\\s+or\\s+('+numeral+')\\b'));r.allowed=[n(m[1]),n(m[2])];}
   return r;
  }
  if(/\b(?:not|except|unless|neither|nor|either)\b/.test(s))return{unresolved:'Unresolved negation or alternative scope',explicit:false};
  return{min:plural?2:1,max:plural?max:1,mode:'indefinite',explicit:false,source:null,localSpan:null};
 }
 // A lexical modifier's polarity belongs to its local clause, not the
 // whole request. Quoted labels and quoted original content are not styling
 // instructions. Conjunction carries exclusion only where there is no new
 // affirmative connector; ambiguous alternatives are kept unresolved.
 function qualifiers(text,definitions){
  const found=[];let quote=false;
  for(let i=0;i<text.length;i++)if(text[i]==='"'&&text[i-1]!=='\\')quote=!quote;
  if(quote)throw Error('An unclosed quotation makes objective attributes ambiguous.');
  const quoted=[...text.matchAll(/"[^"]*"/g)].map(m=>[m.index,m.index+m[0].length]);
  for(const [domain,values]of Object.entries(definitions))for(const [value,pattern]of Object.entries(values)){
   const re=new RegExp(pattern.source,pattern.flags.includes('g')?pattern.flags:pattern.flags+'g');
   for(const m of text.matchAll(re)){
    if(quoted.some(([a,b])=>m.index>=a&&m.index<b))continue;
    const prefix=text.slice(Math.max(0,m.index-110),m.index),left=prefix.split(/[.;,!:]/).at(-1).split(/\b(?:but|rather|instead|with|use|make|and then)\b/i).at(-1);
    const negative=/\b(?:not|no|without|avoid|exclude|neither|nor)\b(?!\s+only\b)[^.;,!:]{0,62}$/i.test(left);
    found.push({domain,value,polarity:negative?'exclude':'require',source:{text:m[0],start:m.index,end:m.index+m[0].length}});
   }
  }
  found.sort((a,b)=>a.source.start-b.source.start);
  const conflict=[];
  for(const [domain,values]of Object.entries(definitions)){
   const rs=found.filter(v=>v.domain===domain),positive=[...new Set(rs.filter(v=>v.polarity==='require').map(v=>v.value))];
   if(positive.length>1)conflict.push({domain,reason:'Incompatible positive attribute choices',sources:rs.filter(v=>v.polarity==='require').map(v=>v.source)});
   for(const value of Object.keys(values))if(rs.some(v=>v.value===value&&v.polarity==='require')&&rs.some(v=>v.value===value&&v.polarity==='exclude'))conflict.push({domain,value,reason:'Both required and excluded',sources:rs.filter(v=>v.value===value).map(v=>v.source)});
  }
  const choose=(domain,fallback)=>{const rs=found.filter(v=>v.domain===domain),positive=rs.find(v=>v.polarity==='require');
   if(positive)return positive.value;
   const excluded=new Set(rs.filter(v=>v.polarity==='exclude').map(v=>v.value));
   if(!excluded.has(fallback))return fallback;
   return Object.keys(definitions[domain]||{}).find(v=>!excluded.has(v))||null;
  };
  return{requirements:found,conflicts:conflict,choose};
 }
 function matches(selector,item){return Object.entries(selector).every(([k,v])=>v===null||v===undefined||item[k]===v);}
 function satisfies(q,count){return count>=q.min&&count<=q.max&&(!q.allowed||q.allowed.includes(count));}
 // Finite count constraint synthesis. Each assignment is validated against
 // *all* overlapping scoped requirements, not only the feature that caused
 // generation. Addition cannot repair a previously exceeded upper bound.
 function solve(requirements,variables,{limit=12,states=20000}={}){
  const constraints=requirements.map(r=>({...r,indices:variables.map((v,i)=>matches(r.selector,v)?i:-1).filter(i=>i>=0)}));
  for(const r of constraints)if(r.quantity.min>0&&!r.indices.length)return{state:'unrepresented',reason:'No available constructive operator represents a positive requirement.',conflictSources:[r.source]};
  const counts=new Uint8Array(variables.length),seen=new Set();let visits=0,best=null,exhausted=false;
  const totals=()=>constraints.map(r=>r.indices.reduce((s,i)=>s+counts[i],0));
  function visit(cost){
   if(cost>=(best?.cost??Infinity)||visits++>=states){if(visits>=states)exhausted=true;return;}
   const hash=Array.from(counts).join(',');if(seen.has(hash))return;seen.add(hash);
   const v=totals();if(constraints.some((r,i)=>v[i]>r.quantity.max))return;
   const per=new Map();for(let i=0;i<counts.length;i++){const group=variables[i].operation;per.set(group,(per.get(group)||0)+counts[i]);}
   if([...per.values()].some(n=>n>limit))return;
   const unmet=constraints.map((r,i)=>({r,i})).filter(({r,i})=>!satisfies(r.quantity,v[i]));
   if(!unmet.length){best={cost,counts:[...counts],v};return;}
   // Choose the most constrained unsatisfied cardinality domain. Every
   // branch must advance its count; alternatives never leak through a range.
   unmet.sort((a,b)=>a.r.indices.length-b.r.indices.length||b.r.quantity.min-v[b.i]-(a.r.quantity.min-v[a.i]));
   const q=unmet[0].r;
   const choices=q.indices.filter(i=>counts[i]<(variables[i].max??limit)).sort((a,b)=>{
    const score=i=>variables[i].cost+(counts[i]===0?.12:0)-.08*unmet.filter(({r})=>r.indices.includes(i)).length;
    return score(a)-score(b);
   });
   for(const i of choices){counts[i]++;visit(cost+variables[i].cost+(counts[i]===1?.12:0));counts[i]--;}
  }
  visit(0);
  if(!best)return{state:exhausted?'search-unresolved':'contradictory',reason:exhausted?'Bounded count search could not establish a solution.':'No assignment satisfies all scoped cardinality requirements.',conflictSources:requirements.map(r=>r.source),statesExamined:visits};
  const groups=variables.map((v,i)=>({...v,n:best.counts[i]})).filter(v=>v.n);
  return{state:'satisfied',groups,statesExamined:visits,optimalityEstablished:!exhausted,requirements:constraints.map((r,i)=>({source:r.source,selector:r.selector,quantity:r.quantity,intendedCount:best.v[i],satisfied:satisfies(r.quantity,best.v[i]),interpretationOrigin:r.origin}))};
 }
 return{span,clauses,featureSegments,quantity,qualifiers,matches,satisfies,solve};
})();
