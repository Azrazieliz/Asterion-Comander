// Actual source interpreter assessment; no browser, raster or device claim.
const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict'),path=require('node:path');
const root=path.resolve(__dirname,'../../native/control-intelligence/src/cognition/engineering/visual_output');
const ctx=vm.createContext({console});
for(const f of ['visual_objective_constraints.js','visual_constraint_graph.js','visual_conceptual.js','visual_storyboard.js'])vm.runInContext(fs.readFileSync(path.join(root,f),'utf8'),ctx,{filename:f});
vm.runInContext('globalThis.engine={CVConceptual,CVStoryboard}',ctx);
const {CVConceptual:C,CVStoryboard:S}=ctx.engine,receipts=[];
// Attribute-bearing mentions must survive every event operand position and
// share the SAME semantic actor, including unfamiliar abstract intentions.
for(const noun of ['disk','square','reservoir','signal relay','memory archive','weather observatory']){
 const raw=`Frame 1: A red ${noun} enters the scene. Draw a blue beacon.\nFrame 2: The red ${noun} moves to the left of the blue beacon.\nFrame 3: The red ${noun} approaches the blue beacon.\nFrame 4: The red ${noun} leaves the scene.`;
 const n=S.derive({brief:'Original conceptual sequence',source:{title:'Continuity',prose:raw}});
 assert.equal(n.frames[0].events[0].kind,'enter');assert.equal(n.actors.length,2);const id=n.actors.find(a=>a.key===noun).id;
 assert.equal(n.frames[1].events[0].actorId,id);assert.equal(n.frames[2].events[0].actorId,id);assert.equal(n.frames[3].events[0].actorId,id);
 assert(!n.frames[3].visible.includes(id));
 assert(n.frames[1].events[0].originalActorBindingEvidence.every(r=>r.uniqueSourceBindingEstablished));
 receipts.push({semanticIdentity:noun,actorId:id,actualFrames:n.frames.length,attributeBearingTemporalBindingsRetained:true});
}
const nodes=[{id:'one',normalized:'signal relay',aliases:['signal relay','relay'],modifiers:['red']},{id:'two',normalized:'optical relay',aliases:['optical relay','relay'],modifiers:['blue']}];
assert.equal(C.bindMention(nodes,'the relay').node,null);
assert.equal(C.bindMention(nodes,'the blue relay').node.id,'two');
assert.equal(C.bindMention(nodes,'the green relay').node,null);
assert.equal(C.bindMention(nodes,'the bright red signal relay').node.id,'one');
console.log(JSON.stringify({schema:'asterion.control.source-mention-generalization-assessment/1',sourceFiles:['visual_conceptual.js','visual_storyboard.js'],actualSourceInterpreter:true,receipts,ambiguousBareAliasRejected:true,appearanceQualifiedAliasResolved:true,incompatibleAppearanceRejected:true,rasterQualityEstablished:false,deviceQualified:false},null,2));
