'use strict';
// Local canonical process port for the actual generated native coordinator.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),child=require('node:child_process');
const {parse,shape}=require('./interfaces.js'),{wireEncode,wireDecode,WMAX}=require('./component_wire.cjs');
const root=fs.realpathSync(__dirname),bytes=fs.readFileSync(path.join(root,'component_graph.json'));
if(crypto.createHash('sha256').update(bytes).digest('hex')!==EXPECTED_COMPONENT_MANIFEST_SHA)throw Error('generated component manifest identity changed');
const manifest=parse(bytes.toString('utf8')),ports=manifest.ports;
function numericScope(v,extended){if(extended)return true;if(typeof v==='bigint')return v>=-(1n<<63n)&&v<(1n<<63n);if(typeof v==='number')return false;if(Array.isArray(v))return v.every(x=>numericScope(x,false));if(v&&typeof v==='object')return Object.values(v).every(x=>numericScope(x,false));return true;}
function dispatch(name,value){
 if(!Object.hasOwn(ports,name))throw Error('unknown generated component identity');
 const spec=ports[name];if(!shape(spec.input,value)||!numericScope(value,spec.actualExtendedNumericWireSupported))throw Error('component input contract: '+name);
 const directory=fs.realpathSync(path.join(root,spec.package)),relative=path.relative(root,directory);
 if(!relative||relative==='..'||relative.startsWith('..'+path.sep)||path.isAbsolute(relative))throw Error('component path escaped: '+name);
 let executable=spec.runtimeExecutable;
 if(executable==='node')executable=process.execPath;
 else if(executable==='./worker')executable=path.join(directory,process.platform==='win32'?'worker.exe':'worker');
 const argv=spec.runtimeArgv.map(x=>x==='.:mechanism.jar'?['.','mechanism.jar'].join(path.delimiter):x);
 const timeout=Number(process.env.ASTERION_COMPONENT_TIMEOUT_MS||30000);if(!Number.isSafeInteger(timeout)||timeout<=0)throw Error('explicit component timeout extent');
 const now=Date.now(),inherited=Number(process.env.ASTERION_COMPONENT_CALLBACK_DEADLINE_MS||now+timeout),deadline=Math.min(now+timeout,inherited);
 if(!Number.isSafeInteger(deadline)||deadline<=now)throw Error('original component call deadline exhausted');
 const result=child.spawnSync(executable,argv,{input:wireEncode(value),cwd:directory,timeout:deadline-now,maxBuffer:WMAX+1,shell:false,windowsHide:true,env:{...process.env,ASTERION_COMPONENT_CALLBACK_EXECUTABLE:process.execPath,ASTERION_COMPONENT_CALLBACK_DEADLINE_MS:String(deadline)}});
 if(result.error||result.status!==0||!result.stdout||!result.stdout.length||result.stdout.length>WMAX+1)throw Error('component process failure: '+name);
 const status=result.stdout[0],valueOut=wireDecode(result.stdout.subarray(1));if(status!==0)throw Error('component rejected execution: '+name);
 if(!shape(spec.output,valueOut)||!numericScope(valueOut,spec.actualExtendedNumericWireSupported))throw Error('component output contract: '+name);
 return valueOut;
}
function dispatchNested(caller,callee,value){if(!Object.hasOwn(ports,caller)||!Array.isArray(ports[caller].actualNestedComponentPortIds)||!ports[caller].actualNestedComponentPortIds.includes(callee))throw Error("source callback not in reviewed component dependency graph");return dispatch(callee,value);}
module.exports={dispatch,dispatchNested};
