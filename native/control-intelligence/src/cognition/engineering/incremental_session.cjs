'use strict';
// Exact source-invented local stream processing. No cache import or I/O
// beyond explicitly supplied input lines and the generated source manifest.
const fs=require('node:fs'),path=require('node:path'),readline=require('node:readline');
const {shape,parse,stringify}=require('./interfaces'),{solve}=require('./incremental_kernel.cjs');
const CONTRACT=parse(fs.readFileSync(path.join(__dirname,'incremental_source_architecture.json'),'utf8'));
function emptyCache(serial=0n){return {buckets:Object.create(null),order:[],head:0n,size:0n,serial};}
function wireBytes(value){return BigInt(Buffer.byteLength(stringify(value),'utf8'));}
function liveEntries(cache){
 if(!cache||typeof cache!=='object'||Array.isArray(cache)||Object.keys(cache).length!==5||typeof cache.head!=='bigint'||typeof cache.size!=='bigint'||typeof cache.serial!=='bigint'||!Array.isArray(cache.order)||!cache.buckets||typeof cache.buckets!=='object'||Array.isArray(cache.buckets)||cache.head<0n||cache.head>BigInt(cache.order.length)||cache.size!==BigInt(cache.order.length)-cache.head)throw Error('invalid native source memo index');
 const indexed=new Map();const key=(bucket,serial)=>JSON.stringify([bucket,serial.toString()]);
 for(const [bucket,rows]of Object.entries(cache.buckets)){if(!Array.isArray(rows))throw Error('invalid native callable memo bucket');for(const row of rows){if(!row||typeof row.generation!=='bigint'||row.generation<=0n||typeof row.serial!=='bigint'||row.serial<=0n||row.serial>cache.serial||indexed.has(key(bucket,row.serial)))throw Error('invalid native source memo serial');indexed.set(key(bucket,row.serial),row);}}
 const result=[];let last=0n;for(const reference of cache.order.slice(Number(cache.head))){if(!reference||typeof reference.bucket!=='string'||typeof reference.serial!=='bigint'||reference.serial<=last)throw Error('invalid native source memo order');const id=key(reference.bucket,reference.serial);if(!indexed.has(id))throw Error('native source memo order missing procedure result');result.push([reference.bucket,indexed.get(id)]);indexed.delete(id);last=reference.serial;}
 if(indexed.size)throw Error('native source memo bucket contains unindexed result');return result;
}
function trimCache(cache,maxBytes){
 const rows=liveEntries(cache),base=emptyCache(cache.serial),retained=[];let used=wireBytes(base);
 for(let i=rows.length-1;i>=0;i--){const [bucket,row]=rows[i],reference={bucket,serial:row.serial},size=wireBytes(row)+wireBytes(reference)+wireBytes(bucket)+6n;if(used+size>maxBytes)break;retained.push([bucket,row]);used+=size;}
 for(const [bucket,row]of retained.reverse()){(base.buckets[bucket]??=[]).push(row);base.order.push({bucket,serial:row.serial});}base.size=BigInt(retained.length);
 const actual=wireBytes(base);if(actual>maxBytes){const cleared=emptyCache();return [cleared,wireBytes(cleared)];}return [base,actual];
}
class IncrementalSession{
 #entries=emptyCache();#generation=0n;#extent;#maxBytes;
 constructor(maxEntries,maxBytes){if(typeof maxEntries!=='bigint'||maxEntries<=0n||maxEntries>=(1n<<63n))throw Error('explicit positive native cache entry extent required');if(typeof maxBytes!=="bigint"||maxBytes<wireBytes(emptyCache())||maxBytes>=(1n<<63n))throw Error("explicit positive cache byte extent required");this.#extent=maxEntries;this.#maxBytes=maxBytes;}
 update(input){
  if(!shape(CONTRACT.actualOriginalInputShape,input))throw Error('original typed source input mismatch');
  const generation=this.#generation+1n;if(generation>=(1n<<63n))throw Error('start a new original incremental session');
  const result=solve({sourceInput:input,entries:this.#entries,maxEntries:this.#extent,generation});
  if(!shape(CONTRACT.actualOriginalOutputShape,result.output)||!result.entries||typeof result.entries.size!=="bigint"||result.entries.size>this.#extent)throw Error('native incremental source output or cache extent mismatch');
  const [retained,used]=trimCache(result.entries,this.#maxBytes);this.#entries=parse(stringify(retained));this.#generation=generation;
  return {output:parse(stringify(result.output)),cacheHits:result.cacheHits,cacheMisses:result.cacheMisses,priorInputCacheHits:result.priorInputCacheHits,retainedEntries:this.#entries.size,retainedCacheWireBytes:used,sessionGeneration:generation};
 }
}
if(require.main===module){
 const a=process.argv.slice(2);if(a.length!==4||a[0]!=='--max-entries'||!/^\d+$/.test(a[1])||a[2]!=='--max-cache-bytes'||!/^\d+$/.test(a[3]))throw Error('usage: node incremental_session.cjs --max-entries N --max-cache-bytes N');
 const session=new IncrementalSession(BigInt(a[1]),BigInt(a[3]));const lines=readline.createInterface({input:process.stdin,crlfDelay:Infinity});
 lines.on('line',line=>{try{process.stdout.write(stringify(session.update(parse(line)))+'\n');}catch(error){process.stdout.write(stringify({error:String(error.message||error),cacheUnchanged:true})+'\n');}});
}
module.exports={IncrementalSession};
