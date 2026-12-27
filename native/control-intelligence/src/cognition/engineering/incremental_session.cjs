'use strict';
// Exact source-invented local stream processing. No cache import or I/O
// beyond explicitly supplied input lines and the generated source manifest.
const fs=require('node:fs'),path=require('node:path'),readline=require('node:readline');
const {shape,parse,stringify}=require('./interfaces'),{solve}=require('./incremental_kernel.cjs');
const CONTRACT=parse(fs.readFileSync(path.join(__dirname,'incremental_source_architecture.json'),'utf8'));
class IncrementalSession{
 #entries=[];#generation=0n;#extent;#maxBytes;
 constructor(maxEntries,maxBytes){if(typeof maxEntries!=='bigint'||maxEntries<=0n||maxEntries>=(1n<<63n))throw Error('explicit positive native cache entry extent required');if(typeof maxBytes!=="bigint"||maxBytes<2n||maxBytes>=(1n<<63n))throw Error("explicit positive cache byte extent required");this.#extent=maxEntries;this.#maxBytes=maxBytes;}
 update(input){
  if(!shape(CONTRACT.actualOriginalInputShape,input))throw Error('original typed source input mismatch');
  const generation=this.#generation+1n;if(generation>=(1n<<63n))throw Error('start a new original incremental session');
  const result=solve({sourceInput:input,entries:this.#entries,maxEntries:this.#extent,generation});
  if(!shape(CONTRACT.actualOriginalOutputShape,result.output)||!Array.isArray(result.entries)||BigInt(result.entries.length)>this.#extent)throw Error('native incremental source output or cache extent mismatch');
  let used=2n;const retained=[];for(let i=result.entries.length-1;i>=0;i--){const size=BigInt(Buffer.byteLength(stringify(result.entries[i]),"utf8"))+1n;if(used+size>this.#maxBytes)break;retained.push(result.entries[i]);}this.#entries=parse(stringify(retained.reverse()));this.#generation=generation;
  return {output:parse(stringify(result.output)),cacheHits:result.cacheHits,cacheMisses:result.cacheMisses,priorInputCacheHits:result.priorInputCacheHits,retainedEntries:BigInt(this.#entries.length),retainedCacheWireBytesUpperBound:used,sessionGeneration:generation};
 }
}
if(require.main===module){
 const a=process.argv.slice(2);if(a.length!==4||a[0]!=='--max-entries'||!/^\d+$/.test(a[1])||a[2]!=='--max-cache-bytes'||!/^\d+$/.test(a[3]))throw Error('usage: node incremental_session.cjs --max-entries N --max-cache-bytes N');
 const session=new IncrementalSession(BigInt(a[1]),BigInt(a[3]));const lines=readline.createInterface({input:process.stdin,crlfDelay:Infinity});
 lines.on('line',line=>{try{process.stdout.write(stringify(session.update(parse(line)))+'\n');}catch(error){process.stdout.write(stringify({error:String(error.message||error),cacheUnchanged:true})+'\n');}});
}
module.exports={IncrementalSession};
