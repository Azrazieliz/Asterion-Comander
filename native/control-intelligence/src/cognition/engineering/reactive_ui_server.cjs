'use strict';
// Local original source reactive architecture transport. All computation is
// the generated pure program; no external service operation is available.
const http=require('node:http'),fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),{parse,shape,stringify}=require('./interfaces'),{ReactiveSession}=require('./reactive_session.cjs');
const PLAN=parse(fs.readFileSync(path.join(__dirname,'application_ui_plan.json'),'utf8'));
if(PLAN.runtimeMode!=='reactive')throw Error('original reactive UI contract required');
const CONTRACT=parse(fs.readFileSync(path.join(__dirname,'reactive_source_architecture.json'),'utf8'));if(stringify(PLAN.reactiveContract)!==stringify(CONTRACT))throw Error('exact original reactive UI source contract changed');
function typed(spec,value){switch(spec.kind){
 case'integer':case'unsignedInteger':if(typeof value!=='string'||! /^-?[0-9]+$/.test(value))throw Error('exact decimal integer required');return BigInt(value);
 case'number':{const v=parse(value);if(typeof v!=='number'&&typeof v!=='bigint')throw Error('exact original numeric value required');return v;}
 case'any':return parse(value);
 case'union':if(!value||!Number.isInteger(value.branch)||value.branch<0||value.branch>=spec.options.length)throw Error('explicit original representation alternative required');return typed(spec.options[value.branch],value.value);
 case'array':if(!Array.isArray(value))throw Error('original array required');return value.map(v=>typed(spec.items,v));
 case'record':{if(!value||!value.fields||Array.isArray(value.fields)||typeof value.fields!=='object')throw Error('original named record required');const result=Object.create(null);for(const[k,v]of Object.entries(value.fields)){if(!Object.hasOwn(spec.fields,k))throw Error('unknown original named field');result[k]=typed(spec.fields[k],v);}if(spec.additional){const extra=parse(value.additional||'{}');if(!extra||typeof extra!=='object'||Array.isArray(extra))throw Error('additional original fields must be a record');for(const[k,v]of Object.entries(extra)){if(Object.hasOwn(spec.fields,k))throw Error('additional original field collides');result[k]=v;}}return result;}
 default:return value;
}}
function display(v){if(typeof v==='bigint')return v.toString();if(Array.isArray(v))return v.map(display);if(v&&typeof v==='object')return Object.fromEntries(Object.entries(v).map(([k,x])=>[k,display(x)]));return v;}
const opts=Object.create(null);for(let i=2;i<process.argv.length;i+=2){const flag=process.argv[i];if(!['--db','--port','--draft-cache-sessions'].includes(flag)||Object.hasOwn(opts,flag)||typeof process.argv[i+1]!=='string')throw Error('usage: node reactive_ui_server.cjs --db PATH [--port PORT] [--draft-cache-sessions N]');opts[flag]=process.argv[i+1];}
const db=opts['--db'],port=Number(opts['--port']||8765),extent=Number(opts['--draft-cache-sessions']||16);
if(!db||!Number.isInteger(port)||port<1||port>65535||!Number.isSafeInteger(extent)||extent<1)throw Error('explicit valid local original draft settings required');
const sessions=new Map(),token=crypto.randomBytes(32).toString('base64url');
function session(id){if(typeof id!=='string'||!id.trim())throw Error('explicit original draft identity required');let s=sessions.get(id);if(s)sessions.delete(id);else s=new ReactiveSession(db,id);sessions.set(id,s);while(sessions.size>extent){const key=sessions.keys().next().value;sessions.get(key).close();sessions.delete(key);}return s;}
function dispatch(action,body){const id=body.session,s=session(id);if(action==='inspect')return {session:id,...s.inspect()};if(action==='patch-draft'){if(typeof body.expectedRevision!=='string'||!/^\d+$/.test(body.expectedRevision))throw Error('exact original draft revision required');if(!body.set||typeof body.set!=='object'||Array.isArray(body.set))throw Error('typed original input changes required');const changes=Object.create(null);for(const[k,v]of Object.entries(body.set)){if(!Object.hasOwn(PLAN.publicInput.fields,k))throw Error('unknown original reactive input role');changes[k]=typed(PLAN.publicInput.fields[k],v);}return {session:id,...s.patch({expectedRevision:BigInt(body.expectedRevision),set:changes,remove:body.remove})};}throw Error('unknown original reactive source operation');}
function send(res,code,body,kind='application/json; charset=utf-8'){const data=Buffer.isBuffer(body)?body:Buffer.from(JSON.stringify(display(body)));res.writeHead(code,{'Content-Type':kind,'Content-Length':data.length,'Cache-Control':'no-store','X-Content-Type-Options':'nosniff','Content-Security-Policy':"default-src 'self'; frame-ancestors 'none'; base-uri 'none'"});res.end(data);}
const assets={'/':['index.html','text/html'],'/ui.js':['ui.js','application/javascript'],'/style.css':['style.css','text/css']};
http.createServer(async(req,res)=>{try{
 if(!['127.0.0.1:'+port,'localhost:'+port].includes(req.headers.host))return send(res,403,{error:'local host required'});
 if(req.method==='GET'){if(req.url==='/plan')return send(res,200,{plan:PLAN,token});if(!Object.hasOwn(assets,req.url))return send(res,404,{error:'unknown route'});const[file,kind]=assets[req.url];return send(res,200,fs.readFileSync(path.join(__dirname,'application_ui',file)),kind+'; charset=utf-8');}
 const supplied=req.headers['x-local-application-token'];if(req.method!=='POST'||typeof supplied!=='string'||Buffer.byteLength(supplied)!==Buffer.byteLength(token)||!crypto.timingSafeEqual(Buffer.from(supplied),Buffer.from(token)))return send(res,403,{error:'local original draft request not admitted'});
 if(!req.url.startsWith('/operation/'))return send(res,404,{error:'unknown operation'});const n=Number(req.headers['content-length']);if(!Number.isSafeInteger(n)||n<=0||n>2*1024*1024)throw Error('request extent');
 let size=0,chunks=[];for await(const chunk of req){size+=chunk.length;if(size>n)throw Error('request extent');chunks.push(chunk);}if(size!==n)throw Error('request extent');return send(res,200,dispatch(req.url.slice('/operation/'.length),JSON.parse(Buffer.concat(chunks).toString('utf8'))));
 }catch(e){if(!res.headersSent)send(res,400,{error:String(e.message||e)});else res.end();}}).listen(port,'127.0.0.1');
