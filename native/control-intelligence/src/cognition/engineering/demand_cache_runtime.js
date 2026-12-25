// Source-generated lexical evaluation sessions. No external storage, I/O,
// cross-input cache, global mutation, model, or domain-specific solver.
function problem(message){throw new Error(message)}
function limits(g={}){
  const n=(name,def,max)=>{const v=g[name]??def;if(!Number.isSafeInteger(v)||v<1||v>max)problem('E_GRANT: '+name);return v};
  return {calls:n('calls',200000,10000000),entries:n('entries',20000,1000000),depth:n('depth',384,1200),keyUnits:n('keyUnits',8000000,40000000),perKey:n('perKey',64000,1000000),retainedUnits:n('retainedUnits',8000000,40000000)};
}
function encoding(value,limit){
  const pieces=[];let units=0;const path=new Set(),bits=new DataView(new ArrayBuffer(8));
  const add=s=>{units+=s.length;if(units>limit)problem('E_GRANT: serialization');pieces.push(s)};
  const enc=(v,d)=>{
    if(d>80)problem('E_GRANT: value depth');
    if(v===null){add('n');return}if(typeof v==='boolean'){add(v?'t':'f');return}
    if(typeof v==='bigint'){const s=v.toString();add('i'+s.length+':'+s);return}
    if(typeof v==='number'){if(!Number.isFinite(v))problem('E_TYPE: finite binary64');bits.setFloat64(0,v,false);add('r'+bits.getBigUint64(0,false).toString(16).padStart(16,'0'));return}
    if(typeof v==='string'){add('s'+v.length+':');add(v);return}
    if(typeof v!=='object'||path.has(v))problem('E_TYPE: original acyclic native value');path.add(v);
    if(Array.isArray(v)){add('a'+v.length+'[');for(let i=0;i<v.length;i++){if(!Object.hasOwn(v,i))problem('E_TYPE: sparse original array');enc(v[i],d+1)}add(']')}
    else{const keys=Object.keys(v).sort();add('d'+keys.length+'{');for(const k of keys){enc(k,d+1);enc(v[k],d+1)}add('}')}
    path.delete(v);
  };enc(value,0);return {key:pieces.join(''),units}
}
export function profile(input,strategy='direct',grant={}){
  if(strategy!=='direct'&&strategy!=='cached')problem('E_STRATEGY');
  const g=limits(grant);const stats={calls:0,bodies:0,hits:0,entries:0,keyUnits:0,retainedUnits:0,maximumDepth:0};let active=0;
  const tables=new Map(),pending=new Map();
  const demand={invoke(symbol,args,compute){
    if(++stats.calls>g.calls)problem('E_GRANT: original function calls');
    if(++active>g.depth)problem('E_GRANT: recursive depth');stats.maximumDepth=Math.max(active,stats.maximumDepth);
    try{
      if(strategy==='direct'){stats.bodies++;return compute()}
      const encoded=encoding(args,g.perKey);stats.keyUnits+=encoded.units;if(stats.keyUnits>g.keyUnits)problem('E_GRANT: aggregate key work');
      if(!tables.has(symbol)){tables.set(symbol,new Map());pending.set(symbol,new Set())}
      const cache=tables.get(symbol),busy=pending.get(symbol),key=encoded.key;
      if(cache.has(key)){stats.hits++;return cache.get(key)}if(busy.has(key))problem('E_CYCLE: repeated active original invocation');
      busy.add(key);try{
        stats.bodies++;const result=compute();if(stats.entries>=g.entries)problem('E_GRANT: cache entries');
        const size=encoding(result,Math.min(g.perKey,g.retainedUnits)).units+encoded.units;
        if(stats.retainedUnits+size>g.retainedUnits)problem('E_GRANT: retained exact values');
        stats.retainedUnits+=size;stats.entries++;cache.set(key,result);return result
      }finally{busy.delete(key)}
    }finally{active--}
  }};
  const result=originalSession(input,demand);return {result,stats}
}
// Calibration is an explicit user/workspace-local execution, never conducted
// implicitly while generating source. A default solve stays on the direct path.
// Comparing portable call-body work does not establish a wall-clock speedup.
export function qualify(inputs,grant={}){
  if(!Array.isArray(inputs)||inputs.length<2||inputs.length>12)problem('E_EVIDENCE: two to twelve representative independent inputs');
  const evidence=[],seen=new Set();let direct=0,cache=0,hits=0;
  for(const input of inputs){
    const ident=encoding(input,1000000).key;if(seen.has(ident))problem('E_EVIDENCE: duplicate calibration input');seen.add(ident);
    const a=profile(input,'direct',grant),b=profile(input,'cached',grant);
    if(encoding(a.result,1000000).key!==encoding(b.result,1000000).key)problem('E_SEMANTICS: candidate differs from original direct lowering');
    direct+=a.stats.bodies;cache+=b.stats.bodies;hits+=b.stats.hits;evidence.push({direct:a.stats,cached:b.stats});
  }
  // Prefer no extra storage unless substantial actual duplicate computation
  // was eliminated. Do not select by a hand-assigned application domain.
  const strategy=hits>0&&4*cache<=3*direct?'cached':'direct';
  return {strategy,evidence,qualifiedOn:inputs.length,wallClockSpeedupEstablished:false,
    profile(input,extra=grant){return profile(input,strategy,extra)},solve(input,extra=grant){return profile(input,strategy,extra).result}}
}
export function solve(input){return profile(input,'direct').result}
