const test=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const app=fs.readFileSync(path.resolve(__dirname,'../../asterion_remote/static/app.js'),'utf8');
const region=app.split('// BEGIN acknowledged remote text submission')[1].split('// END acknowledged remote text submission')[0];
function fixture(send,page='desktop'){
 const field={value:'entered text'},button={disabled:false},calls=[],status={},counter={};
 const state={token:'authorized',device:'native',page};
 const els={'#desktop-text':field,'#android-text':field,'#desktop-type':button,'#android-type':button,
   '#desktop-draft-status':status,'#desktop-draft-count':counter};
 const ctx=vm.createContext({state,screenVisible:()=>state.visible!==false,$:key=>els[key],
   controlInput:async(...args)=>{calls.push(args);return send(...args);},
   request:async(...args)=>{calls.push(args);return send(...args);}});
 const draftDecl=app.slice(app.indexOf('const DESKTOP_TEXT_LIMIT='),app.indexOf('let desktopZoom='));
 const draftFunctions=app.slice(app.indexOf('function updateDesktopDraft('),app.indexOf('function clearPendingInputs('));
 vm.runInContext(draftDecl+draftFunctions+region+'\nglobalThis.submit=submitRemoteText;',ctx);
 return {field,button,calls,state,status,submit:ctx.submit,editDesktop:text=>{
   field.value=text;vm.runInContext('desktopDraftRevision++;updateDesktopDraft()',ctx);
 }};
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

test('an acknowledged draft is consumed across view changes without sending twice',async()=>{
 let finish;const f=fixture(()=>new Promise(r=>finish=r));
 const first=f.submit('desktop');f.state.page='diagnostics';finish({ok:true});
 await first;assert.equal(f.field.value,'');
 f.state.page='desktop';assert.equal(await f.submit('desktop'),false);
 assert.equal(f.calls.length,1);
});
test('a same-text edit is a new draft and is not reported as sent',async()=>{
 let finish;const f=fixture(()=>new Promise(r=>finish=r));
 const first=f.submit('desktop');f.editDesktop('entered text');finish({ok:true});
 await first;assert.equal(f.field.value,'entered text');
 assert.match(f.status.textContent,/new draft retained/i);
});
