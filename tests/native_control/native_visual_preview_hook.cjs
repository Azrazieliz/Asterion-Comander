// Actual Blob and host staging script behavior, independent of Android WebView.
// This does not claim that a native visual rendered or that device I/O succeeded.
const assert=require('node:assert/strict');
const fs=require('node:fs');const path=require('node:path');
const java=fs.readFileSync(path.join(__dirname,'../../android/app/src/main/java/com/asterion/control/NativeVisualDocumentPreview.java'),'utf8');
const hook=java.split('static String hook(long budget){return """')[1].split('""".formatted(budget);')[0].replace('%d','1024');
let actualDownloads=0;globalThis.window=globalThis;
class Anchor{constructor(href,download){this.href=href;this.download=download;}click(){actualDownloads++;}}
globalThis.HTMLAnchorElement=Anchor;globalThis.document={addEventListener(){}};
class LocalFileReader{readAsDataURL(blob){blob.arrayBuffer().then(raw=>{this.result='data:'+blob.type+';base64,'+Buffer.from(raw).toString('base64');this.onload();},()=>this.onerror());}}
globalThis.FileReader=LocalFileReader;
(async()=>{
 assert.equal(eval(hook),true);
 const content='<svg xmlns="http://www.w3.org/2000/svg"><text>é</text></svg>',blob=new Blob([content],{type:'image/svg+xml;charset=utf-8'}),url=URL.createObjectURL(blob);
 assert.equal(window.__controlLocalVisual.manifest().files.length,0); // merely creating Blob is no export
 new Anchor(url,'result.svg').click();URL.revokeObjectURL(url);
 const manifest=window.__controlLocalVisual.manifest();assert.equal(manifest.files.length,1);assert.equal(manifest.files[0].filename,'result.svg');assert.equal(manifest.files[0].bytes,Buffer.byteLength(content));assert.equal(actualDownloads,0);
 assert.equal(window.__controlLocalVisual.start(0),true);while(window.__controlLocalVisual.length()<0)await new Promise(r=>setTimeout(r,1));
 assert.equal(Buffer.from(window.__controlLocalVisual.chunk(0,window.__controlLocalVisual.length()),'base64').toString('utf8'),content);
 window.__controlLocalVisual.clear();assert.equal(window.__controlLocalVisual.length(),-1);
 const bad=URL.createObjectURL(new Blob(['bad name'],{type:'text/plain'}));new Anchor(bad,'../escape.txt').click();URL.revokeObjectURL(bad);assert.equal(window.__controlLocalVisual.manifest().files.length,1);assert.equal(actualDownloads,0);
 window.__controlLocalVisual.clearOutputs();assert.equal(window.__controlLocalVisual.manifest().files.length,0);
 console.log('Actual Blob staging, explicit click capture, exact UTF-8 output, refusal of invalid path, and no direct download passed (host component, not WebView rendering).');
})().catch(err=>{console.error(err);process.exitCode=1;});
