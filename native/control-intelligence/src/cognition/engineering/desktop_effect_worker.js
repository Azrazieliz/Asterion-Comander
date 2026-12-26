'use strict';
const fs=require('node:fs'),{parse,stringify}=require('./interfaces'),{Journal}=require('./desktop_effect_jobs'),{fetchReviewed}=require('./desktop_effect_runtime');
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
async function main(args){if(args.length<3||args[0]!=='--db')throw new Error('usage: node desktop_effect_worker.js --db FILE COMMAND');const journal=new Journal(args[1]),command=args[2],rest=args.slice(3);
 try{if(command==='prepare')console.log(stringify(journal.prepare(parse(fs.readFileSync(0,'utf8')))));
 else if(command==='enqueue'){if(rest.length!==2||rest[0]!=='--approved-request-digest')throw new Error('exact reviewed request digest required');console.log(journal.enqueue(parse(fs.readFileSync(0,'utf8')),rest[1]));}
 else if(command==='status'||command==='cancel'){if(rest.length!==1)throw new Error('exact job ID required');console.log(stringify(command==='status'?journal.snapshot(rest[0]):journal.cancel(rest[0])));}
 else if(command==='worker'){if(!rest.includes('--execute-reviewed-network'))throw new Error('explicit authorization to execute previously approved GET jobs required');do{const result=await journal.executeOne(fetchReviewed);if(result!==null)console.log(stringify(result));if(rest.includes('--once'))break;if(result===null)await sleep(500);}while(true);}
 else throw new Error('unknown command');
 }finally{journal.close();}}
if(require.main===module)main(process.argv.slice(2)).catch(e=>{console.error(String(e));process.exitCode=1;});
