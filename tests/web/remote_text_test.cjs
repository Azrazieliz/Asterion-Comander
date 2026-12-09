const test=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const app=fs.readFileSync(path.resolve(__dirname,'../../asterion_remote/static/app.js'),'utf8');
const region=app.split('// BEGIN acknowledged remote text submission')[1].split('// END acknowledged remote text submission')[0];
function fixture(send,page='desktop'){
 const field={value:'entered text'},button={disabled:false},calls=[];
 const state={token:'authorized',device:'native',page};
 const ctx=vm.createContext({state,screenVisible:()=>state.visible!==false,$:key=>key.endsWith('-text')?field:button,
   controlInput:async(...args)=>{calls.push(args);return send(...args);},
   request:async(...args)=>{calls.push(args);return send(...args);}});
 vm.runInContext(region+'\nglobalThis.submit=submitRemoteText;',ctx);
 return {field,button,calls,state,submit:ctx.submit};
}
test('exact acknowledged desktop draft is consumed once',async()=>{
 const f=fixture(()=>({ok:true}));
 assert.equal(await f.submit('desktop'),true);
 assert.equal(f.field.value,'');
 assert.equal(await f.submit('desktop'),false);
 assert.equal(f.calls.length,1);
});
test('unknown outcome keeps draft and permits inspection, never automatically repeats',async()=>{
 const f=fixture(()=>{throw Error('outcome unknown');});
 await assert.rejects(f.submit('desktop'),/outcome unknown/);
 assert.equal(f.field.value,'entered text');
 assert.equal(f.calls.length,1);
 assert.equal(f.button.disabled,false);
});
test('unverified acknowledgement does not consume draft',async()=>{
 const f=fixture(()=>({ok:false}),'android');
 await assert.rejects(f.submit('phone'),/not acknowledged/);
 assert.equal(f.field.value,'entered text');
});
test('no overlap and edited text survives late acknowledgement',async()=>{
 let finish;const f=fixture(()=>new Promise(r=>finish=r),'android');
 const first=f.submit('phone');
 assert.equal(await f.submit('phone'),false);
 f.field.value='new draft';finish({ok:true});
 await first;assert.equal(f.field.value,'new draft');assert.equal(f.calls.length,1);
});
test('changed pairing does not consume a new context draft',async()=>{
 let finish;const f=fixture(()=>new Promise(r=>finish=r));
 const first=f.submit('desktop');f.state.token='different';finish({ok:true});
 await first;assert.equal(f.field.value,'entered text');
});

test('a hidden screen cannot send or consume the preserved draft',async()=>{
 const f=fixture(()=>({ok:true}));
 f.state.visible=false;
 await assert.rejects(f.submit('desktop'),/No input was sent/);
 assert.equal(f.calls.length,0);
 assert.equal(f.field.value,'entered text');
});
