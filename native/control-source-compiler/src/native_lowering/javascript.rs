//! Generic JavaScript lowering of pure native program control/data flow.
//! Browser-side code has no network, ambient data, or model dependency.
use super::required;use crate::HostSemantics;use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
const M={
 arr:(...v)=>v,
 rec:(...pairs)=>Object.fromEntries(Array.from({length:pairs.length/2},(_,i)=>[pairs[2*i],pairs[2*i+1]])),
 list(v){if(!Array.isArray(v))throw new TypeError('native collection');return v;},
 truth(v){if(typeof v!=='boolean')throw new TypeError('native boolean');return v;},
 PredicateFailure:class extends Error{constructor(code){super('E_PREDICATE: '+code);this.code=code;}},
 require(v,f,code){if(!M.truth(v))throw new M.PredicateFailure(code);return f();},
 attempt(f){try{return {accepted:true,value:f(),error:null};}catch(e){if(!(e instanceof M.PredicateFailure))throw e;return {accepted:false,value:null,error:{code:'E_PREDICATE',message:e.code}};}},
 integer(v){if(!Number.isSafeInteger(v))throw new TypeError('native exact JS integer');return v;},
 get(v,path,fallback){if(typeof path!=='string'||(path!==''&&!path.startsWith('/')))throw new TypeError('native JSON pointer');if(path==='')return v;for(const encoded of path.slice(1).split('/')){const key=encoded.replaceAll('~1','/').replaceAll('~0','~');let found=false;if(Array.isArray(v)){if(/^(0|[1-9][0-9]*)$/.test(key)){const index=Number(key);if(Number.isSafeInteger(index)&&index<v.length){v=v[index];found=true;}}}else if(v!==null&&typeof v==='object'&&Object.hasOwn(v,key)){v=v[key];found=true;}if(!found){if(fallback!==undefined)return fallback();throw new TypeError('native missing path '+path);}}return v;},
 unicodeKeyCompare(a,b){const x=[...a],y=[...b];for(let i=0;i<Math.min(x.length,y.length);i++){const d=x[i].codePointAt(0)-y[i].codePointAt(0);if(d)return d;}return x.length-y.length;},
 keys(v){if(v===null||typeof v!=='object'||Array.isArray(v))throw new TypeError('native record keys');return Object.keys(v).sort(M.unicodeKeyCompare);},
 entries(v){return M.keys(v).map(k=>[k,v[k]]);},
 object(v){const out=Object.create(null);for(const pair of M.list(v)){if(!Array.isArray(pair)||pair.length!==2||typeof pair[0]!=='string')throw new TypeError('native computed object entry');const key=pair[0];if(Object.hasOwn(out,key))throw new TypeError('native duplicate computed key');out[key]=pair[1];}return out;},
 merge(replace,...values){const out=Object.create(null);for(const value of values){if(value===null||typeof value!=='object'||Array.isArray(value))throw new TypeError('native merge operand');for(const key of Object.keys(value)){if(!replace&&Object.hasOwn(out,key)&&!M.equal(out[key],value[key]))throw new TypeError('native merge conflict');out[key]=value[key];}}return out;},
 at(v,key){if(Array.isArray(v)){if(typeof key!=='number'||!Number.isSafeInteger(key)||key<0||key>=v.length)throw new TypeError('native array index');return v[key];}if(v===null||typeof v!=='object'||typeof key!=='string'||!Object.hasOwn(v,key))throw new TypeError('native record key');return v[key];},
 length(v){if(Array.isArray(v))return v.length;if(typeof v==='string')return [...v].length;if(v!==null&&typeof v==='object')return Object.keys(v).length;throw new TypeError('native extent');},
 canonical(v){if(v===null||typeof v!=='object')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(x=>M.canonical(x)).join(',')+']';return '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+M.canonical(v[k])).join(',')+'}';},
 rawEqual(a,b){if(a===b)return true;if(a===null||b===null||typeof a!==typeof b||typeof a!=='object')return false;if(Array.isArray(a)||Array.isArray(b))return Array.isArray(a)&&Array.isArray(b)&&a.length===b.length&&a.every((x,i)=>M.rawEqual(x,b[i]));const keys=Object.keys(a);return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&M.rawEqual(a[k],b[k]));},
 canonicalValue(v){if(typeof v==='string')return v.normalize('NFC');if(v===null||typeof v!=='object')return v;if(Array.isArray(v))return v.map(x=>M.canonicalValue(x));const out=Object.create(null);for(const k of Object.keys(v)){const key=k.normalize('NFC');if(Object.hasOwn(out,key))throw new TypeError('native duplicate normalized key');out[key]=M.canonicalValue(v[k]);}return out;},
 canonicalEqual(a,b){return M.rawEqual(M.canonicalValue(a),M.canonicalValue(b));},
 patternType(v,t){switch(t){case 'any':return true;case 'number':return M.patternNumber(v);case 'integer':return M.patternInteger(v);case 'string':return typeof v==='string';case 'boolean':return typeof v==='boolean';case 'array':return Array.isArray(v);case 'object':return v!==null&&typeof v==='object'&&!Array.isArray(v);case 'null':return v===null;default:return v!==null&&typeof v==='object'&&!Array.isArray(v)&&(v.type===t||v.nativeType===t);}},
 matchPattern(p,v,bindings){if(p!==null&&typeof p==='object'&&!Array.isArray(p)&&Object.hasOwn(p,'$var')&&typeof p.$var==='string'){const name=p.$var;if(!name)throw new TypeError('native empty pattern variable');if(typeof p.$type==='string'&&!M.patternType(v,p.$type))return false;if(Object.hasOwn(bindings,name))return M.rawEqual(bindings[name],v);bindings[name]=v;return true;}if(Array.isArray(p)&&Array.isArray(v))return p.length===v.length&&p.every((x,i)=>M.matchPattern(x,v[i],bindings));if(p!==null&&v!==null&&typeof p==='object'&&typeof v==='object'&&!Array.isArray(p)&&!Array.isArray(v)){const keys=Object.keys(p).filter(k=>k!=='$subset');if(p.$subset!==true&&keys.length!==Object.keys(v).length)return false;return keys.every(k=>Object.hasOwn(v,k)&&M.matchPattern(p[k],v[k],bindings));}return M.rawEqual(p,v);},
 checkPatternAbi(v){if(v===null||typeof v==='string'||typeof v==='boolean')return;if(Array.isArray(v)){v.forEach(x=>M.checkPatternAbi(x));return;}if(typeof v==='object'){Object.keys(v).forEach(k=>M.checkPatternAbi(v[k]));return;}if(!M.patternNumber(v))throw new TypeError('native pattern value outside exact source ABI');},
 matchResult(value,pattern){M.checkPatternAbi(value);M.checkPatternAbi(pattern);const bindings=Object.create(null);const matched=M.matchPattern(pattern,value,bindings);return M.rec('matched',matched,'bindings',matched?bindings:Object.create(null));},
 patternNumber(v){return typeof v==='number'&&Number.isSafeInteger(v);},patternInteger(v){return M.patternNumber(v);},
 equal(a,b){return M.rawEqual(a,b);},
 cmp(op,a,b){if(op==='eq')return M.canonicalEqual(a,b);if(op==='ne')return !M.canonicalEqual(a,b);if(op==='in')return M.list(b).some(v=>M.equal(v,a));let x=M.integer(a),y=M.integer(b);if(op==='lt')return x<y;if(op==='le')return x<=y;if(op==='gt')return x>y;if(op==='ge')return x>=y;throw new TypeError('native comparison');},
 integerOp(op,a,b){let x=M.integer(a),y=M.integer(b);if(op==='div'||op==='rem'){if(y===0)throw new RangeError('native integer zero divisor');const A=BigInt(x),B=BigInt(y);let r=op==='div'?A/B:A%B;if(op==='rem'&&r<0n)r=B<0n?r-B:r+B;return M.integer(Number(r));}return M.integer(op==='add'?x+y:op==='sub'?x-y:op==='mul'?x*y:NaN);},
 fold(v,a,f){M.list(v).forEach((item,index)=>{a=f(item,index,a)});return a;},
 iterate(state,maximum,condition,body){maximum=M.integer(maximum);if(maximum<0)throw new RangeError('native iterate maximum');for(let index=0;;index++){const active=M.truth(condition(state,index));if(!active||index===maximum)return M.rec('state',state,'iterations',index,'complete',!active);state=body(state,index);}},
 map:(v,f)=>M.list(v).map(f),filter:(v,f)=>M.list(v).filter((x,i)=>M.truth(f(x,i))),
 range(a,b){a=M.integer(a);b=M.integer(b);if(a>b)throw new TypeError('native range');return Array.from({length:b-a},(_,i)=>a+i);},
 concat(...v){if(v.every(x=>typeof x==='string'))return v.join('');return v.flatMap(x=>M.list(x));},
 representedReal(v){if(typeof v==='number'&&Number.isFinite(v)){const view=new DataView(new ArrayBuffer(8));view.setFloat64(0,v);const bits=view.getBigUint64(0),e=Number((bits>>52n)&2047n),f=bits&((1n<<52n)-1n);let n=e===0?f:((1n<<52n)|f),d=1n;const shift=e===0?-1074:e-1023-52;if((bits>>63n)!==0n)n=-n;if(shift>=0)n<<=BigInt(shift);else d<<=BigInt(-shift);return {n,d};}
 if(v!==null&&typeof v==='object'&&!Array.isArray(v)&&Object.keys(v).length===2&&Object.hasOwn(v,'numerator')&&Object.hasOwn(v,'denominator')){const n=BigInt(M.integer(v.numerator)),d=BigInt(M.integer(v.denominator));if(d<=0n)throw new TypeError('native positive rational denominator');let a=n<0n?-n:n,b=d;while(b!==0n){const r=a%b;a=b;b=r;}if(a!==1n)throw new TypeError('native reduced rational');return {n,d};}throw new TypeError('native finite represented-real operand');},
 exactOrder(a,b){const x=a.n*b.d,y=b.n*a.d;return x<y?-1:x>y?1:0;},
 sort(v,key,unique){const rows=M.list(v).map((value,index)=>({value,index,key:M.representedReal(key(value,index))}));rows.sort((a,b)=>M.exactOrder(a.key,b.key)||a.index-b.index);return rows.filter((row,i)=>!unique||!i||M.exactOrder(rows[i-1].key,row.key)!==0).map(r=>r.value);}
};
"#;
// The same expression emitter supports a second exact, signed-64-bit
// platform representation. This is general compiler infrastructure, not a
// graph or application-specific operator vocabulary.
const RUNTIME_I64:&str=r#"
const M={
 arr:(...v)=>v,
 rec:(...pairs)=>Object.fromEntries(Array.from({length:pairs.length/2},(_,i)=>[pairs[2*i],pairs[2*i+1]])),
 list(v){if(!Array.isArray(v))throw new TypeError('native collection');return v;},
 truth(v){if(typeof v!=='boolean')throw new TypeError('native boolean');return v;},
 PredicateFailure:class extends Error{constructor(code){super('E_PREDICATE: '+code);this.code=code;}},
 require(v,f,code){if(!M.truth(v))throw new M.PredicateFailure(code);return f();},
 attempt(f){try{return {accepted:true,value:f(),error:null};}catch(e){if(!(e instanceof M.PredicateFailure))throw e;return {accepted:false,value:null,error:{code:'E_PREDICATE',message:e.code}};}},
 integer(v){if(typeof v!=='bigint'||v<-(1n<<63n)||v>(1n<<63n)-1n)throw new TypeError('native signed integer overflow or type');return v;},
 jsonInteger(v){if(typeof v!=='bigint'||v<-(1n<<63n)||v>=(1n<<64n))throw new TypeError('native exact JSON integer');return v;},
 numeric(v){if(typeof v==='bigint')return M.jsonInteger(v);if(typeof v==='number'&&Number.isFinite(v))return v;throw new TypeError('native finite numeric operand');},
 real(v){return Number(M.numeric(v));},
 arithmeticOp(op,...values){const a=values.map(M.real);let r;
  if(op==='add'){r=0;for(const x of a)r+=x;}else if(op==='mul'){r=1;for(const x of a)r*=x;}
  else if(['sub','div','pow','atan2'].includes(op)){if(a.length!==2)throw new TypeError('native binary arithmetic arity');const [x,y]=a;if(op==='sub')r=x-y;else if(op==='div')r=x/y;else if(op==='pow')r=Math.pow(x,y);else{if(x===0&&y===0)throw new RangeError('native atan2 origin');r=Math.atan2(x,y);}}
  else if(op==='min'||op==='max'){if(!a.length)throw new TypeError('native empty reduction');r=a[0];for(const v of a.slice(1))r=op==='min'?Math.min(r,v):Math.max(r,v);}
  else{if(!a.length)throw new TypeError('native unary operand');const x=a[0];if(op==='neg')r=-x;else if(op==='abs')r=Math.abs(x);else if(op==='sqrt')r=Math.sqrt(x);else if(op==='sin')r=Math.sin(x);else if(op==='cos')r=Math.cos(x);else if(op==='exp')r=Math.exp(x);else if(op==='log')r=Math.log(x);else if(op==='acos'){if(a.length!==1)throw new TypeError('native acos arity');r=Math.acos(x);}else if(op==='floor')r=Math.floor(x);else if(op==='ceil')r=Math.ceil(x);else throw new TypeError('native binary64 operator');}
  if(!Number.isFinite(r))throw new RangeError('native nonfinite arithmetic');return r;},

 get(v,path,fallback){if(typeof path!=='string'||(path!==''&&!path.startsWith('/')))throw new TypeError('native JSON pointer');if(path==='')return v;for(const encoded of path.slice(1).split('/')){const key=encoded.replaceAll('~1','/').replaceAll('~0','~');let found=false;if(Array.isArray(v)){if(/^(0|[1-9][0-9]*)$/.test(key)){const index=Number(key);if(Number.isSafeInteger(index)&&index<v.length){v=v[index];found=true;}}}else if(v!==null&&typeof v==='object'&&Object.hasOwn(v,key)){v=v[key];found=true;}if(!found){if(fallback!==undefined)return fallback();throw new TypeError('native missing path '+path);}}return v;},
 unicodeKeyCompare(a,b){const x=[...a],y=[...b];for(let i=0;i<Math.min(x.length,y.length);i++){const d=x[i].codePointAt(0)-y[i].codePointAt(0);if(d)return d;}return x.length-y.length;},
 keys(v){if(v===null||typeof v!=='object'||Array.isArray(v))throw new TypeError('native record keys');return Object.keys(v).sort(M.unicodeKeyCompare);},
 entries(v){return M.keys(v).map(k=>[k,v[k]]);},
 object(v){const out=Object.create(null);for(const pair of M.list(v)){if(!Array.isArray(pair)||pair.length!==2||typeof pair[0]!=='string')throw new TypeError('native computed object entry');const key=pair[0];if(Object.hasOwn(out,key))throw new TypeError('native duplicate computed key');out[key]=pair[1];}return out;},
 merge(replace,...values){const out=Object.create(null);for(const value of values){if(value===null||typeof value!=='object'||Array.isArray(value))throw new TypeError('native merge operand');for(const key of Object.keys(value)){if(!replace&&Object.hasOwn(out,key)&&!M.equal(out[key],value[key]))throw new TypeError('native merge conflict');out[key]=value[key];}}return out;},
 at(v,key){if(Array.isArray(v)){if(typeof key!=='bigint'||key<0n||key>=BigInt(v.length))throw new TypeError('native array index');return v[Number(key)];}if(v===null||typeof v!=='object'||typeof key!=='string'||!Object.hasOwn(v,key))throw new TypeError('native record key');return v[key];},
 length(v){if(Array.isArray(v))return BigInt(v.length);if(typeof v==='string')return BigInt([...v].length);if(v!==null&&typeof v==='object')return BigInt(Object.keys(v).length);throw new TypeError('native extent');},
 canonical(v){if(typeof v==='bigint')return 'i:'+M.jsonInteger(v).toString();if(typeof v==='number')return 'f:'+M.real(v).toString();if(v===null||typeof v!=='object')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(x=>M.canonical(x)).join(',')+']';return '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+M.canonical(v[k])).join(',')+'}';},
 rawEqual(a,b){if(a===b)return true;if(a===null||b===null||typeof a!==typeof b||typeof a!=='object')return false;if(Array.isArray(a)||Array.isArray(b))return Array.isArray(a)&&Array.isArray(b)&&a.length===b.length&&a.every((x,i)=>M.rawEqual(x,b[i]));const keys=Object.keys(a);return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&M.rawEqual(a[k],b[k]));},
 canonicalValue(v){if(typeof v==='string')return v.normalize('NFC');if(v===null||typeof v!=='object')return v;if(Array.isArray(v))return v.map(x=>M.canonicalValue(x));const out=Object.create(null);for(const k of Object.keys(v)){const key=k.normalize('NFC');if(Object.hasOwn(out,key))throw new TypeError('native duplicate normalized key');out[key]=M.canonicalValue(v[k]);}return out;},
 canonicalEqual(a,b){return M.rawEqual(M.canonicalValue(a),M.canonicalValue(b));},
 patternType(v,t){switch(t){case 'any':return true;case 'number':return M.patternNumber(v);case 'integer':return M.patternInteger(v);case 'string':return typeof v==='string';case 'boolean':return typeof v==='boolean';case 'array':return Array.isArray(v);case 'object':return v!==null&&typeof v==='object'&&!Array.isArray(v);case 'null':return v===null;default:return v!==null&&typeof v==='object'&&!Array.isArray(v)&&(v.type===t||v.nativeType===t);}},
 matchPattern(p,v,bindings){if(p!==null&&typeof p==='object'&&!Array.isArray(p)&&Object.hasOwn(p,'$var')&&typeof p.$var==='string'){const name=p.$var;if(!name)throw new TypeError('native empty pattern variable');if(typeof p.$type==='string'&&!M.patternType(v,p.$type))return false;if(Object.hasOwn(bindings,name))return M.rawEqual(bindings[name],v);bindings[name]=v;return true;}if(Array.isArray(p)&&Array.isArray(v))return p.length===v.length&&p.every((x,i)=>M.matchPattern(x,v[i],bindings));if(p!==null&&v!==null&&typeof p==='object'&&typeof v==='object'&&!Array.isArray(p)&&!Array.isArray(v)){const keys=Object.keys(p).filter(k=>k!=='$subset');if(p.$subset!==true&&keys.length!==Object.keys(v).length)return false;return keys.every(k=>Object.hasOwn(v,k)&&M.matchPattern(p[k],v[k],bindings));}return M.rawEqual(p,v);},
 checkPatternAbi(v){if(v===null||typeof v==='string'||typeof v==='boolean')return;if(Array.isArray(v)){v.forEach(x=>M.checkPatternAbi(x));return;}if(typeof v==='object'){Object.keys(v).forEach(k=>M.checkPatternAbi(v[k]));return;}if(!M.patternNumber(v))throw new TypeError('native pattern value outside exact source ABI');},
 matchResult(value,pattern){M.checkPatternAbi(value);M.checkPatternAbi(pattern);const bindings=Object.create(null);const matched=M.matchPattern(pattern,value,bindings);return M.rec('matched',matched,'bindings',matched?bindings:Object.create(null));},
 patternNumber(v){return typeof v==='bigint'?v>=-(1n<<63n)&&v<(1n<<64n):typeof v==='number'&&Number.isFinite(v);},patternInteger(v){return typeof v==='bigint'&&M.patternNumber(v);},
 equal(a,b){return M.rawEqual(a,b);},
 cmp(op,a,b,exact=false){if(op==='eq')return M.canonicalEqual(a,b);if(op==='ne')return !M.canonicalEqual(a,b);if(op==='in')return M.list(b).some(v=>M.equal(v,a));if(exact||(a!==null&&b!==null&&typeof a==='object'&&typeof b==='object'&&Object.hasOwn(a,'numerator')&&Object.hasOwn(b,'numerator'))){const o=M.exactOrder(M.representedReal(a),M.representedReal(b));if(op==='lt')return o<0;if(op==='le')return o<=0;if(op==='gt')return o>0;if(op==='ge')return o>=0;throw new TypeError('native comparison');}const x=M.numeric(a),y=M.numeric(b);if(typeof x!==typeof y)throw new TypeError('native default comparison requires same numeric type');if(op==='lt')return x<y;if(op==='le')return x<=y;if(op==='gt')return x>y;if(op==='ge')return x>=y;throw new TypeError('native comparison');},
 integerOp(op,a,b){let x=M.integer(a),y=M.integer(b);if(op==='add')return M.integer(x+y);if(op==='sub')return M.integer(x-y);if(op==='mul')return M.integer(x*y);if(op==='div'||op==='rem'){if(y===0n||(op==='div'&&x===-(1n<<63n)&&y===-1n))throw new RangeError('native integer divisor');let r=op==='div'?x/y:x%y;if(op==='rem'&&r<0n)r=y<0n?r-y:r+y;return M.integer(r);}throw new TypeError('native integer operator');},
 fold(v,a,f){M.list(v).forEach((item,index)=>{a=f(item,BigInt(index),a)});return a;},
 iterate(state,maximum,condition,body){maximum=M.integer(maximum);if(maximum<0n)throw new RangeError('native iterate maximum');for(let index=0n;;index++){const active=M.truth(condition(state,index));if(!active||index===maximum)return M.rec('state',state,'iterations',index,'complete',!active);state=body(state,index);}},
 map:(v,f)=>M.list(v).map((x,i)=>f(x,BigInt(i))),filter:(v,f)=>M.list(v).filter((x,i)=>M.truth(f(x,BigInt(i)))),
 range(a,b){a=M.integer(a);b=M.integer(b);if(a>b)throw new TypeError('native range');const r=[];for(let i=a;i<b;i++)r.push(i);return r;},
 concat(...v){if(v.every(x=>typeof x==='string'))return v.join('');return v.flatMap(x=>M.list(x));},
 representedReal(v){if(typeof v==='bigint')return {n:M.jsonInteger(v),d:1n};if(typeof v==='number'&&Number.isFinite(v)){const view=new DataView(new ArrayBuffer(8));view.setFloat64(0,v);const bits=view.getBigUint64(0),e=Number((bits>>52n)&2047n),f=bits&((1n<<52n)-1n);let n=e===0?f:((1n<<52n)|f),d=1n;const shift=e===0?-1074:e-1023-52;if((bits>>63n)!==0n)n=-n;if(shift>=0)n<<=BigInt(shift);else d<<=BigInt(-shift);return {n,d};}
 if(v!==null&&typeof v==='object'&&!Array.isArray(v)&&Object.keys(v).length===2&&Object.hasOwn(v,'numerator')&&Object.hasOwn(v,'denominator')){const n=M.integer(v.numerator),d=M.jsonInteger(v.denominator);if(d<=0n)throw new TypeError('native positive rational denominator');let a=n<0n?-n:n,b=d;while(b!==0n){const r=a%b;a=b;b=r;}if(a!==1n)throw new TypeError('native reduced rational');return {n,d};}throw new TypeError('native finite represented-real operand');},
 exactOrder(a,b){const x=a.n*b.d,y=b.n*a.d;return x<y?-1:x>y?1:0;},
 sort(v,key,unique){const rows=M.list(v).map((value,index)=>({value,index,key:M.representedReal(key(value,BigInt(index)))}));rows.sort((a,b)=>M.exactOrder(a.key,b.key)||a.index-b.index);return rows.filter((row,i)=>!unique||!i||M.exactOrder(rows[i-1].key,row.key)!==0).map(r=>r.value);}
};
"#;
// Strict TypeScript recursive value ABI, independent of domain vocabularies.
const RUNTIME_TS:&str=r#"
export type V=null|boolean|bigint|number|string|V[]|{[key:string]:V};
type Fn=(v:V,i:bigint)=>V;
function list(v:V):V[]{if(!Array.isArray(v))throw new TypeError('native collection');return v}
function truth(v:V):boolean{if(typeof v!=='boolean')throw new TypeError('native boolean');return v}
function integer(v:V):bigint{if(typeof v!=='bigint'||v<-(1n<<63n)||v>(1n<<63n)-1n)throw new TypeError('native signed integer');return v}
function jsonInteger(v:V):bigint{if(typeof v!=='bigint'||v<-(1n<<63n)||v>=(1n<<64n))throw new TypeError('native exact JSON integer');return v}
function numeric(v:V):bigint|number{if(typeof v==='bigint')return jsonInteger(v);if(typeof v==='number'&&Number.isFinite(v))return v;throw new TypeError('native finite numeric operand')}
function real(v:V):number{return Number(numeric(v))}
type RepresentedReal={n:bigint,d:bigint};
function representedReal(v:V):RepresentedReal{if(typeof v==='bigint')return {n:jsonInteger(v),d:1n};if(typeof v==='number'&&Number.isFinite(v)){const view=new DataView(new ArrayBuffer(8));view.setFloat64(0,v);const bits=view.getBigUint64(0),e=Number((bits>>52n)&2047n),f=bits&((1n<<52n)-1n);let n=e===0?f:((1n<<52n)|f),d=1n;const shift=e===0?-1074:e-1023-52;if((bits>>63n)!==0n)n=-n;if(shift>=0)n<<=BigInt(shift);else d<<=BigInt(-shift);return {n,d}}
 if(v!==null&&typeof v==='object'&&!Array.isArray(v)&&Object.keys(v).length===2&&Object.hasOwn(v,'numerator')&&Object.hasOwn(v,'denominator')){const n=integer(v.numerator),d=jsonInteger(v.denominator);if(d<=0n)throw new TypeError('native positive rational denominator');let a=n<0n?-n:n,b=d;while(b!==0n){const r=a%b;a=b;b=r}if(a!==1n)throw new TypeError('native reduced rational');return {n,d}}throw new TypeError('native finite represented-real operand')}
function exactOrder(a:RepresentedReal,b:RepresentedReal):number{const x=a.n*b.d,y=b.n*a.d;return x<y?-1:x>y?1:0}
function arithmeticOp(op:string,...values:V[]):number{const a=values.map(real);let r:number;
 if(op==='add'){r=0;for(const x of a)r+=x}else if(op==='mul'){r=1;for(const x of a)r*=x}
 else if(['sub','div','pow','atan2'].includes(op)){if(a.length!==2)throw new TypeError('native binary arithmetic arity');const[x,y]=a;if(op==='sub')r=x-y;else if(op==='div')r=x/y;else if(op==='pow')r=Math.pow(x,y);else{if(x===0&&y===0)throw new RangeError('native atan2 origin');r=Math.atan2(x,y)}}
 else if(op==='min'||op==='max'){if(!a.length)throw new TypeError('native empty reduction');r=a[0];for(const v of a.slice(1))r=op==='min'?Math.min(r,v):Math.max(r,v)}
 else{if(!a.length)throw new TypeError('native unary operand');const x=a[0];if(op==='neg')r=-x;else if(op==='abs')r=Math.abs(x);else if(op==='sqrt')r=Math.sqrt(x);else if(op==='sin')r=Math.sin(x);else if(op==='cos')r=Math.cos(x);else if(op==='exp')r=Math.exp(x);else if(op==='log')r=Math.log(x);else if(op==='acos'){if(a.length!==1)throw new TypeError('native acos arity');r=Math.acos(x)}else if(op==='floor')r=Math.floor(x);else if(op==='ceil')r=Math.ceil(x);else throw new TypeError('native binary64 operator')}
 if(!Number.isFinite(r))throw new RangeError('native nonfinite arithmetic');return r}

function at(v:V,k:V):V{if(v===null||typeof v!=='object')throw new TypeError('native index');if(Array.isArray(v)){if(typeof k!=='bigint'||k<0n||k>=BigInt(v.length))throw new TypeError('native array index');return v[Number(k)]}if(typeof k!=='string'||!Object.hasOwn(v,k))throw new TypeError('native record key');return v[k]}
function rawEqual(a:V,b:V):boolean{if(a===b)return true;if(a===null||b===null||typeof a!==typeof b||typeof a!=='object'||typeof b!=='object')return false;if(Array.isArray(a)||Array.isArray(b))return Array.isArray(a)&&Array.isArray(b)&&a.length===b.length&&a.every((x,i)=>rawEqual(x,b[i]));const keys=Object.keys(a);return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&rawEqual(a[k],b[k]))}
function canonicalValue(v:V):V{if(typeof v==='string')return v.normalize('NFC');if(v===null||typeof v!=='object')return v;if(Array.isArray(v))return v.map(canonicalValue);const out:{[k:string]:V}=Object.create(null);for(const k of Object.keys(v)){const key=k.normalize('NFC');if(Object.hasOwn(out,key))throw new TypeError('native duplicate normalized key');out[key]=canonicalValue(v[k])}return out}
function canonicalEqual(a:V,b:V):boolean{return rawEqual(canonicalValue(a),canonicalValue(b))}
function patternNumber(v:V):boolean{return typeof v==='bigint'?v>=-(1n<<63n)&&v<(1n<<64n):typeof v==='number'&&Number.isFinite(v)}
function patternType(v:V,typ:string):boolean{switch(typ){case 'any':return true;case 'number':return patternNumber(v);case 'integer':return typeof v==='bigint'&&patternNumber(v);case 'string':return typeof v==='string';case 'boolean':return typeof v==='boolean';case 'array':return Array.isArray(v);case 'object':return v!==null&&typeof v==='object'&&!Array.isArray(v);case 'null':return v===null;default:return v!==null&&typeof v==='object'&&!Array.isArray(v)&&(v.type===typ||v.nativeType===typ)}}
function matchPattern(p:V,v:V,bindings:{[k:string]:V}):boolean{if(p!==null&&typeof p==='object'&&!Array.isArray(p)&&Object.hasOwn(p,'$var')&&typeof p.$var==='string'){const name=p.$var;if(!name)throw new TypeError('native empty pattern variable');if(typeof p.$type==='string'&&!patternType(v,p.$type))return false;if(Object.hasOwn(bindings,name))return rawEqual(bindings[name],v);bindings[name]=v;return true}if(Array.isArray(p)&&Array.isArray(v))return p.length===v.length&&p.every((x,i)=>matchPattern(x,v[i],bindings));if(p!==null&&v!==null&&typeof p==='object'&&typeof v==='object'&&!Array.isArray(p)&&!Array.isArray(v)){const keys=Object.keys(p).filter(k=>k!=='$subset');if(p.$subset!==true&&keys.length!==Object.keys(v).length)return false;return keys.every(k=>Object.hasOwn(v,k)&&matchPattern(p[k],v[k],bindings))}return rawEqual(p,v)}
function checkPatternAbi(v:V):void{if(v===null||typeof v==='string'||typeof v==='boolean')return;if(Array.isArray(v)){v.forEach(checkPatternAbi);return}if(typeof v==='object'){Object.keys(v).forEach(k=>checkPatternAbi(v[k]));return}if(!patternNumber(v))throw new TypeError('native pattern value outside exact source ABI')}
function matchResult(value:V,pattern:V):V{checkPatternAbi(value);checkPatternAbi(pattern);const bindings:{[k:string]:V}=Object.create(null);const matched=matchPattern(pattern,value,bindings);return {matched,bindings:matched?bindings:Object.create(null)}}
function canonical(v:V):string{if(typeof v==='bigint')return 'i:'+jsonInteger(v);if(typeof v==='number')return 'f:'+real(v).toString();if(v===null||typeof v!=='object')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(canonical).join(',')+']';return '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+canonical(v[k])).join(',')+'}'}
const M={
 arr:(...v:V[]):V=>v,
 rec:(...pairs:V[]):V=>{const out:{[k:string]:V}=Object.create(null);for(let i=0;i<pairs.length;i+=2){const k=pairs[i];if(typeof k!=='string')throw new TypeError('native key');out[k]=pairs[i+1]}return out},
 list,truth,integer,at,canonical,arithmeticOp,matchResult,
 PredicateFailure:class extends Error{constructor(public readonly code:string){super('E_PREDICATE: '+code);}},
 require(v:V,f:()=>V,code:string):V{if(!truth(v))throw new M.PredicateFailure(code);return f()},
 attempt(f:()=>V):V{try{return {accepted:true,value:f(),error:null}}catch(e){if(!(e instanceof M.PredicateFailure))throw e;return {accepted:false,value:null,error:{code:'E_PREDICATE',message:e.code}}}},
 get(v:V,path:V,fallback?:()=>V):V{if(typeof path!=='string'||(path!==''&&!path.startsWith('/')))throw new TypeError('native JSON pointer');if(path==='')return v;for(const encoded of path.slice(1).split('/')){const key=encoded.replaceAll('~1','/').replaceAll('~0','~');let found=false;if(Array.isArray(v)){if(/^(0|[1-9][0-9]*)$/.test(key)){const index=Number(key);if(Number.isSafeInteger(index)&&index<v.length){v=v[index];found=true}}}else if(v!==null&&typeof v==='object'&&Object.hasOwn(v,key)){v=v[key];found=true}if(!found){if(fallback!==undefined)return fallback();throw new TypeError('native missing path '+path)}}return v},
 unicodeKeyCompare(a:string,b:string):number{const x=[...a],y=[...b];for(let i=0;i<Math.min(x.length,y.length);i++){const d=(x[i].codePointAt(0)??0)-(y[i].codePointAt(0)??0);if(d)return d}return x.length-y.length},
 keys(v:V):string[]{if(v===null||typeof v!=='object'||Array.isArray(v))throw new TypeError('native record keys');return Object.keys(v).sort(M.unicodeKeyCompare)},
 entries(v:V):V{if(v===null||typeof v!=='object'||Array.isArray(v))throw new TypeError('native record entries');return M.keys(v).map(k=>[k,v[k]])},
 object(v:V):V{const out:{[k:string]:V}=Object.create(null);for(const pair of list(v)){if(!Array.isArray(pair)||pair.length!==2||typeof pair[0]!=='string')throw new TypeError('native computed object entry');const key=pair[0];if(Object.hasOwn(out,key))throw new TypeError('native duplicate computed key');out[key]=pair[1]}return out},
 merge(replace:boolean,...values:V[]):V{const out:{[k:string]:V}=Object.create(null);for(const value of values){if(value===null||typeof value!=='object'||Array.isArray(value))throw new TypeError('native merge operand');for(const key of Object.keys(value)){if(!replace&&Object.hasOwn(out,key)&&!M.equal(out[key],value[key]))throw new TypeError('native merge conflict');out[key]=value[key]}}return out},
 length(v:V):V{if(Array.isArray(v))return BigInt(v.length);if(typeof v==='string')return BigInt([...v].length);if(v!==null&&typeof v==='object')return BigInt(Object.keys(v).length);throw new TypeError('native extent')},
 equal(a:V,b:V):boolean{return rawEqual(a,b)},
 cmp(op:string,a:V,b:V,exact:boolean=false):V{if(op==='eq')return canonicalEqual(a,b);if(op==='ne')return !canonicalEqual(a,b);if(op==='in')return list(b).some(v=>M.equal(v,a));if(exact||(a!==null&&b!==null&&typeof a==='object'&&typeof b==='object'&&Object.hasOwn(a,'numerator')&&Object.hasOwn(b,'numerator'))){const o=exactOrder(representedReal(a),representedReal(b));if(op==='lt')return o<0;if(op==='le')return o<=0;if(op==='gt')return o>0;if(op==='ge')return o>=0;throw new TypeError('native comparison')}const x=numeric(a),y=numeric(b);if(typeof x!==typeof y)throw new TypeError('native default comparison requires same numeric type');if(op==='lt')return x<y;if(op==='le')return x<=y;if(op==='gt')return x>y;if(op==='ge')return x>=y;throw new TypeError('native comparison')},
 integerOp(op:string,a:V,b:V):V{const x=integer(a),y=integer(b);if(op==='add')return integer(x+y);if(op==='sub')return integer(x-y);if(op==='mul')return integer(x*y);if(op==='div'||op==='rem'){if(y===0n||(op==='div'&&x===-(1n<<63n)&&y===-1n))throw new RangeError('native integer divisor');let r=op==='div'?x/y:x%y;if(op==='rem'&&r<0n)r=y<0n?r-y:r+y;return integer(r)}throw new TypeError('native integer operator')},
 fold(v:V,a:V,f:(item:V,index:bigint,acc:V)=>V):V{list(v).forEach((item,index)=>{a=f(item,BigInt(index),a)});return a},
 iterate(state:V,maximum:V,condition:(s:V,i:bigint)=>V,body:(s:V,i:bigint)=>V):V{const max=integer(maximum);if(max<0n)throw new RangeError('native iterate maximum');for(let index=0n;;index++){const active=truth(condition(state,index));if(!active||index===max)return M.rec('state',state,'iterations',index,'complete',!active);state=body(state,index)}},
 map:(v:V,f:Fn):V=>list(v).map((x,i)=>f(x,BigInt(i))),
 filter:(v:V,f:Fn):V=>list(v).filter((x,i)=>truth(f(x,BigInt(i)))),
 range(a:V,b:V):V{const lo=integer(a),hi=integer(b);if(lo>hi)throw new TypeError('native range');const r:V[]=[];for(let i=lo;i<hi;i++)r.push(i);return r},
 concat(...v:V[]):V{if(v.every(x=>typeof x==='string'))return v.join('');return v.flatMap(list)},
 sort(v:V,key:Fn,unique:boolean):V{const rows=list(v).map((value,index)=>({value,index,key:representedReal(key(value,BigInt(index)))}));rows.sort((a,b)=>exactOrder(a.key,b.key)||a.index-b.index);return rows.filter((row,i)=>!unique||!i||exactOrder(rows[i-1].key,row.key)!==0).map(r=>r.value)}
};
"#;
fn exact_literal(v:&Value)->Result<String,String>{Ok(match v{
 Value::Number(n)=>if let Some(v)=n.as_i64(){format!("{v}n")}else if let Some(v)=n.as_u64(){format!("{v}n")}else if n.is_f64(){let _=n.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: JavaScript finite binary64 literal")?;n.to_string()}else{return Err("E_TYPE: JavaScript signed integer source literal".into())},
 Value::Array(a)=>format!("M.arr({})",a.iter().map(exact_literal).collect::<Result<Vec<_>,_>>()?.join(",")),
 Value::Object(o)=>format!("M.rec({})",o.iter().map(|(k,x)|Ok(format!("{},{}",quoted(k),exact_literal(x)?))).collect::<Result<Vec<_>,String>>()?.join(",")),
 _=>v.to_string()
})}
fn quoted(s:&str)->String{serde_json::to_string(s).unwrap()}
fn literal(v:&Value)->Result<String,String>{if let Some(n)=v.as_i64(){if n.unsigned_abs()>9_007_199_254_740_991{return Err("E_TYPE: JavaScript exact integer source extent".into());}}else if v.is_number(){return Err("E_TYPE: JavaScript mechanism numeric projection".into());}Ok(match v{Value::Array(a)=>format!("M.arr({})",a.iter().map(literal).collect::<Result<Vec<_>,_>>()?.join(",")),Value::Object(o)=>format!("M.rec({})",o.iter().map(|(k,x)|Ok(format!("{},{}",quoted(k),literal(x)?))).collect::<Result<Vec<_>,String>>()?.join(",")),_=>v.to_string()})}
pub struct Emitter{names:BTreeMap<String,String>,serial:u64,exact_i64:bool}
impl Emitter{
 fn fresh(&mut self)->String{self.serial+=1;format!("v{}",self.serial)}
 pub fn expression(&mut self,node:&Value,env:&BTreeMap<String,String>,depth:usize)->Result<String,String>{
  if depth>256{return Err("E_RESOURCE: generic JavaScript source stack extent".into());}
  let op=node["op"].as_str().ok_or("E_TYPE: JavaScript mechanism expression")?;let d=depth+1;
  let result=match op{
   "const"=>if self.exact_i64{exact_literal(&node["value"])?}else{literal(&node["value"])?},
   "input"=>format!("M.get(input,{})",quoted(node["path"].as_str().unwrap_or(""))),
   "var"=>env.get(node["name"].as_str().ok_or("E_TYPE: JavaScript native binding")?).cloned().ok_or("E_SCOPE: JavaScript binding absent")?,
   "get"=>{let value=self.expression(&node["value"],env,d)?;let path=if let Some(path)=node["path"].as_str(){quoted(path)}else{self.expression(&node["path"],env,d)?};
    if let Some(default)=node.get("default"){format!("M.get({value},{path},()=>({}))",self.expression(default,env,d)?)}else{format!("M.get({value},{path})")}}, 
   "object"=>format!("M.object({})",self.expression(&node["entries"],env,d)?),
   "keys"|"entries"=>format!("M.{op}({})",self.expression(&node["value"],env,d)?),
   "merge"=>{let args=node["args"].as_array().ok_or("E_TYPE: JS merge operands")?.iter().map(|n|self.expression(n,env,d)).collect::<Result<Vec<_>,_>>()?;format!("M.merge({}{})",node["replace"]==true,if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   "at"=>format!("M.at({},{})",self.expression(&node["value"],env,d)?,self.expression(&node["key"],env,d)?),
   "length"=>format!("M.length({})",self.expression(&node["value"],env,d)?),
   "match"=>format!("M.matchResult({},{})",self.expression(&node["value"],env,d)?,if self.exact_i64{exact_literal(&node["pattern"])?}else{literal(&node["pattern"])?}),
   "range"=>format!("M.range({},{})",self.expression(&node["start"],env,d)?,self.expression(&node["end"],env,d)?),
   "array"|"concat"=>{let values=if op=="array"{&node["items"]}else{&node["args"]};let args=values.as_array().ok_or("E_TYPE: JavaScript list operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("M.{}({})",if op=="array"{"arr"}else{"concat"},args.join(","))},
   "record"=>{let fields=node["fields"].as_object().ok_or("E_TYPE: JavaScript record fields")?;let args=fields.iter().map(|(k,v)|Ok(format!("{},{}",quoted(k),self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;format!("M.rec({})",args.join(","))},
   "if"=>format!("(M.truth({})?({}):({}))",self.expression(&node["condition"],env,d)?,self.expression(&node["then"],env,d)?,self.expression(&node["else"],env,d)?),
   "attempt"=>format!("M.attempt(()=>({}))",self.expression(&node["value"],env,d)?),
   "assert"=>{let code=match node.get("code"){None=>"required owned constraint",Some(v)=>v.as_str().ok_or("E_TYPE: JavaScript owned predicate identifier")?};format!("M.require({},()=>({}),{})",self.expression(&node["condition"],env,d)?,self.expression(&node["value"],env,d)?,quoted(code))},
   "arithmetic"=>{if !self.exact_i64{return Err("E_UNSUPPORTED: binary64 source requires distinct exact-integer JS ABI".into());}let operator=node["operator"].as_str().ok_or("E_TYPE: JS binary64 operator")?;if !matches!(operator,"add"|"mul"|"sub"|"div"|"pow"|"min"|"max"|"neg"|"abs"|"sqrt"|"sin"|"cos"|"exp"|"log"|"acos"|"atan2"|"floor"|"ceil"){return Err("E_UNSUPPORTED: JS binary64 operator".into());}let args=node["args"].as_array().ok_or("E_TYPE: JS binary64 operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("M.arithmeticOp({}{})",quoted(operator),if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   "integer"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: JavaScript integer operands")?;format!("M.integerOp({},{},{})",quoted(node["operator"].as_str().ok_or("E_TYPE: JavaScript integer operator")?),self.expression(&args[0],env,d)?,self.expression(&args[1],env,d)?)},
   "compare"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: JavaScript comparison operands")?;let operator=node["operator"].as_str().ok_or("E_TYPE: JavaScript comparator")?;let exact=match node.get("numeric"){None=>false,Some(_) if matches!(operator,"eq"|"ne"|"in")=>false,Some(v) if v=="exact-real"&&self.exact_i64=>true,_=>return Err("E_UNSUPPORTED: explicit JS numeric comparison policy".into())};format!("M.cmp({},{},{})",quoted(operator),self.expression(&args[0],env,d)?,format!("{}{}",self.expression(&args[1],env,d)?,if self.exact_i64{if exact{",true"}else{",false"}}else{""}))},
   "and"|"or"=>{let terms=node["items"].as_array().ok_or("E_TYPE: JavaScript boolean operands")?.iter().map(|v|Ok(format!("M.truth({})",self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;if terms.is_empty(){(op=="and").to_string()}else{format!("({})",terms.join(if op=="and"{"&&"}else{"||"}))}},
   "not"=>format!("(!M.truth({}))",self.expression(&node["value"],env,d)?),
   "let"=>{let mut local=env.clone();let mut body=String::new();for row in node["bindings"].as_array().ok_or("E_TYPE: JavaScript lexical block")?{let value=self.expression(&row["value"],&local,d)?;let name=self.fresh();body.push_str(&format!("const {name}={value};"));local.insert(row["name"].as_str().ok_or("E_TYPE: lexical symbol")?.into(),name);}
    let value=self.expression(&node["body"],&local,d)?;format!("(()=>{{{body}return {value};}})()")},
   "iterate"=>{let initial=self.expression(&node["initial"],env,d)?;let maximum=self.expression(&node["maximum"],env,d)?;
    let state=node["stateName"].as_str().unwrap_or("state");let index=node["indexName"].as_str().unwrap_or("iteration");if state.is_empty()||index.is_empty()||state==index{return Err("E_TYPE: distinct iterate state/index bindings".into());}
    let mut local=env.clone();let s=self.fresh();let i=self.fresh();local.insert(state.into(),s.clone());local.insert(index.into(),i.clone());let condition=self.expression(&node["condition"],&local,d)?;let body=self.expression(&node["body"],&local,d)?;
    format!("M.iterate({initial},{maximum},({s},{i})=>({condition}),({s},{i})=>({body}))")},
   "fold"|"map"|"filter"|"sort"|"unique"=>{
    let values=self.expression(&node["value"],env,d)?;let initial=if op=="fold"{Some(self.expression(&node["initial"],env,d)?)}else{None};
    let mut local=env.clone();let item=self.fresh();let i=self.fresh();local.insert(if matches!(op,"sort"|"unique"){"item".into()}else{node["itemName"].as_str().unwrap_or("item").into()},item.clone());local.insert(node["indexName"].as_str().unwrap_or("index").into(),i.clone());
    if let Some(initial)=initial{let acc=self.fresh();local.insert(node["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());let body=self.expression(&node["body"],&local,d)?;format!("M.fold({values},{initial},({item},{i},{acc})=>({body}))")}
    else if matches!(op,"sort"|"unique"){if node["order"]!="numeric"{return Err("E_UNSUPPORTED: JS canonical ordering".into());}let key=if let Some(expression)=node.get("key"){self.expression(expression,&local,d)?}else{item.clone()};format!("M.sort({values},({item},{i})=>({key}),{})",op=="unique")}
    else{let body=self.expression(&node["body"],&local,d)?;format!("M.{op}({values},({item},{i})=>({body}))")}
   },
   "call"=>{let symbol=node["name"].as_str().ok_or("E_TYPE: JS function name")?;let function=self.names.get(symbol).cloned().ok_or("E_DEPENDENCY: JS generated function")?;
    let args=node["args"].as_array().ok_or("E_TYPE: JS call arguments")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("{function}(input{})",if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   _=>return Err(format!("E_UNSUPPORTED: generic JavaScript lowering for {op}")),
  };Ok(result)
 }
}
/// Revision-unit source lowering uses this same exact lexical emitter.
/// The caller has already checked its source execution contract; the host
/// independently admits the exact pure program here before expression emission.
pub fn revision_emitter(host:&dyn HostSemantics,program:&Value)->Result<Emitter,String>{host.pure_closed(program)?;let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: original callable map")?;Ok(Emitter{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0,exact_i64:true})}
fn compile_mode(host:&dyn HostSemantics,program:&Value,exact_i64:bool,module:bool,typed:bool,ports:&BTreeMap<String,String>)->Result<String,String>{
 host.pure_closed(program)?;
 let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: JS mechanism functions")?;
 let mut emitter=Emitter{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0,exact_i64};
 let mut code=String::new();
 for target in ports.values(){if !module||!target.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_TYPE: exact JS source port module identity".into());}code.push_str(&format!("import {{solve as dep_{target}}} from \"./{target}.js\";\n"));}
 code.push_str(if typed{RUNTIME_TS}else if exact_i64{RUNTIME_I64}else{RUNTIME});
 for(name,function)in functions{
  let id=emitter.names[name].clone();let mut env=BTreeMap::new();let mut params=vec!["input".to_owned()];
  for p in function["parameters"].as_array().ok_or("E_TYPE: JS function parameters")?{let symbol=emitter.fresh();env.insert(p.as_str().ok_or("E_TYPE: JS parameter name")?.into(),symbol.clone());params.push(symbol);}
  let body=if let Some(target)=ports.get(name){if params.len()!=2{return Err("E_TYPE: exact one-record JS source port".into());}format!("dep_{target}({})",params[1])}else{emitter.expression(&function["body"],&env,0)?};let params=if typed{params.iter().map(|p|format!("{p}:V")).collect::<Vec<_>>().join(",")}else{params.join(",")};code.push_str(&format!("function {id}({params}){}{{return {body};}}\n",if typed{":V"}else{""}));
 }
 let body=emitter.expression(&program["body"],&BTreeMap::new(),0)?;
 code.push_str(&format!("{}function solve(input{}){}{{return {body};}}\n",if module{"export "}else{""},if typed{":V"}else{""},if typed{":V"}else{""}));
 Ok(code)
}

pub fn compile(host:&dyn HostSemantics,program:&Value)->Result<String,String>{compile_mode(host,program,false,true,false,&BTreeMap::new())}
pub fn compile_exact_i64_script(host:&dyn HostSemantics,program:&Value)->Result<String,String>{compile_mode(host,program,true,false,false,&BTreeMap::new())}

pub fn compile_typescript(host:&dyn HostSemantics,program:&Value)->Result<String,String>{compile_mode(host,program,true,true,true,&BTreeMap::new())}

pub fn compile_ports(host:&dyn HostSemantics,program:&Value,typed:bool,ports:&BTreeMap<String,String>)->Result<String,String>{compile_mode(host,program,true,true,typed,ports)}

