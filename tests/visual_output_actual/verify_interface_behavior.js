// One bounded independent execution of actual objective compiler and behavior
// runtime. This is not a browser-layout or native-host qualification.
const fs=require('fs'),vm=require('vm'),path=require('path'),assert=require('assert');
const base=path.resolve(__dirname,'../../native/control-intelligence/src/cognition/engineering/visual_output');
const sandbox={};vm.createContext(sandbox);vm.runInContext(['visual_objective_constraints.js','visual_interface_goal.js','visual_interface_runtime.js'].map(x=>fs.readFileSync(path.join(base,x),'utf8')).join('\n')+'\nthis.compile=CVInterfaceGoal.compile;this.runtime=CVInterfaceRuntime.create;',sandbox);
const prose='Record samples with name required, status (Pending, Verified), amount, collection date, notes. Record sites with name required, capacity. Each sample belongs to a site. Users can review samples, edit samples, search samples, filter samples by status, compare samples. Summarize samples by status. Users can view sites. Never remove samples. Users can remove sites.';
const m=sandbox.compile({brief:'Design a dark interactive interface titled "Field observations"',source:{prose,title:'Field observations'}});
const sample=m.entities.find(e=>e.id==='sample'),site=m.entities.find(e=>e.id==='site'),field=(entity,label)=>entity.fields.find(f=>f.label===label).id;
assert(sample&&site&&m.relations.length===1&&m.state==='interpreted');
assert(m.routes.some(r=>r.entity==='sample'&&r.kind==='table')&&m.routes.some(r=>r.role==='aggregate')&&m.routes.some(r=>r.entity==='site'&&r.kind==='detail-list'));
assert(m.requirements.every(r=>!r.source?.start&&r.source?.start!==0||prose.slice(r.source.start,r.source.end)===r.source.text));
const rt=sandbox.runtime(m);
const name=field(sample,'Name'),status=field(sample,'Status'),amount=field(sample,'Amount'),ref=sample.fields.find(f=>f.referenceEntity==='site').id;
const invalid=rt.dispatch({kind:'create',entity:'sample',values:{[name]:'River edge',[status]:'Pending',[amount]:'3'}});
assert(!invalid.ok&&invalid.fieldErrors[ref]&&rt.state.revision===0);
const a=rt.dispatch({kind:'create',entity:'site',values:{[field(site,'Name')]:'West plot'}});
const b=rt.dispatch({kind:'create',entity:'sample',values:{[name]:'River edge',[status]:'Pending',[amount]:'3',[ref]:a.receipt.id}});
assert(a.ok&&b.ok);
assert(!rt.dispatch({kind:'update',entity:'sample',id:b.receipt.id,values:{[status]:'Unknown'}}).ok);
const u=rt.dispatch({kind:'update',entity:'sample',id:b.receipt.id,values:{[status]:'Verified'}});
assert(u.ok&&rt.aggregate('sample',status).groups[0].value==='Verified'&&rt.view('sample',{query:'River',filterField:status,filterValue:'Verified'}).length===1);
assert(!rt.dispatch({kind:'remove',entity:'sample',id:b.receipt.id,confirmed:true}).ok&&!rt.dispatch({kind:'remove',entity:'site',id:a.receipt.id,confirmed:true}).ok);
rt.dispatch({kind:'navigate',route:'view-site'});assert(rt.dispatch({kind:'back'}).ok&&rt.state.route==='view-sample');
assert(rt.dispatch({kind:'undo'}).ok&&rt.state.records.sample[0].values[status]==='Pending');
// Independent objective chooses a stage workflow instead of a comparison grid.
const second=sandbox.compile({brief:'Design a spacious interactive interface titled "Studio requests"',source:{title:'Studio requests',prose:'Record requests with title required, stage (Draft, Ready, Closed), description. Users may review requests and update requests by stage. Filter requests by stage.'}});
assert(second.state==='interpreted'&&second.routes[0].kind==='board');
const rr=sandbox.runtime(second),e=second.entities[0],x=rr.dispatch({kind:'create',entity:e.id,values:{title:'Sound check',stage:'Draft',description:'Original local entry'}});
assert(x.ok&&rr.dispatch({kind:'update',entity:e.id,id:x.receipt.id,values:{stage:'Ready'}}).ok);
assert(!rr.dispatch({kind:'update',entity:e.id,id:x.receipt.id,values:{title:'Not in scope'}}).ok);
console.log('PASS actual original objective decomposition, distinct derived surfaces, linked local records, validation, negative scope, field-scoped update, navigation and undo. No browser/native-host claim.');
