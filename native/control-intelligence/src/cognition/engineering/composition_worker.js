"use strict";
importScripts("composition_contract.js");
// Exact signed integers survive the text boundary; no platform JSON number
// rounding. A generic closed-program dataflow executor, not a domain engine.
function read(source) {
 let at=0; const ws=()=>{while(/\s/.test(source[at]||"")&&at<source.length)at++},fail=()=>{throw Error("Invalid input near character "+(at+1))};
 const string=()=>{let start=at++;while(at<source.length){let c=source[at++];if(c==="\\")at++;else if(c==='"')return JSON.parse(source.slice(start,at));}fail()};
 function value(depth=0){if(depth>64)throw Error("Input nesting too deep");ws();let c=source[at];
  if(c==='"')return string();
  if(c==="["){at++;let a=[];ws();if(source[at]==="]"){at++;return a}for(;;){a.push(value(depth+1));ws();if(source[at]==="]"){at++;return a}if(source[at++]!==",")fail()}}
  if(c==="{"){at++;let entries=[];ws();if(source[at]==="}"){at++;return Object.fromEntries(entries)}for(;;){ws();if(source[at]!=='"')fail();let k=string();if(entries.some(e=>e[0]===k))throw Error("Duplicate input key "+k);ws();if(source[at++]!==":")fail();entries.push([k,value(depth+1)]);ws();if(source[at]==="}"){at++;return Object.fromEntries(entries)}if(source[at++]!==",")fail()}}
  for(const [name,v] of [["true",true],["false",false],["null",null]])if(source.startsWith(name,at)){at+=name.length;return v;}
  const token=/^-?(?:0|[1-9][0-9]*)/.exec(source.slice(at));if(!token)fail();at+=token[0].length;const v=BigInt(token[0]);if(v<-(1n<<63n)||v>=(1n<<63n))throw Error("Signed integer overflow");return v;
 }if(typeof source!=="string"||source.length>262144)throw Error("Input too large");let v=value();ws();if(at!==source.length)fail();return v;
}
function exact(v){if(typeof v==="bigint")return v.toString();if(v===null||typeof v!=="object")return JSON.stringify(v);if(Array.isArray(v))return "["+v.map(exact).join(",")+"]";return "{"+Object.keys(v).sort().map(k=>JSON.stringify(k)+":"+exact(v[k])).join(",")+"}"}
function path(v,p){if(!p)return v;for(const k of p.slice(1).split("/")){const key=k.replaceAll("~1","/").replaceAll("~0","~");if(v===null||typeof v!=="object"||!Object.hasOwn(v,key))throw Error("Missing inferred output "+p);v=v[key]}return v;}
let prior=null;
onmessage=({data})=>{try{
 const results=Object.create(null),inputs=Object.create(null),reused=[],recomputed=[];
 for(const stage of COMPOSITION.stages){let fields=[],whole,wholeSet=false;
  for(const p of stage.ports){let v;if(p.binding)v=path(results[p.binding.from],p.binding.outputPath);else{if(!Object.hasOwn(data.inputs,p.externalInput))throw Error("Missing input "+p.externalInput);v=read(data.inputs[p.externalInput]);}if(p.field===undefined){whole=v;wholeSet=true}else fields.push([p.field,v]);}
  const problem=wholeSet?whole:Object.fromEntries(fields),pin=exact(problem);inputs[stage.id]=pin;
  if(prior&&prior.inputs[stage.id]===pin){results[stage.id]=prior.results[stage.id];reused.push(stage.id)}else{results[stage.id]=COMPOSITION_SOLVERS[stage.id]({problem});recomputed.push(stage.id)}
 }
 const outputs=Object.fromEntries(Object.entries(results).map(([id,v])=>[id,exact(v)]));
 if(data.restore&&JSON.stringify(outputs)!==JSON.stringify(data.restore))throw Error("Stored output verification failed");
 prior={inputs,results};postMessage({id:data.id,ok:true,outputs,reused,recomputed});
}catch(e){postMessage({id:data.id,ok:false,error:String(e.message||e)})}};
