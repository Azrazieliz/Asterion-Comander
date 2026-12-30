//! Compile application-specific state workspaces from the actual typed source
//! command graph and original owner objective. Dependency graph, state
//! representation and editing complexity determine the visual composition.
//! Navigation is not execution; no inferred relation grants state authority.
use super::*;
use control_source_compiler::value_projection::guaranteed_fields;
use std::collections::VecDeque;
type R<T>=Result<T,String>;
type Adj=BTreeMap<String,BTreeSet<String>>;
fn rows<'a>(v:&'a Value,k:&str)->&'a [Value]{v[k].as_array().map(Vec::as_slice).unwrap_or_default()}
fn h(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;")}
fn pretty(s:&str)->String{let mut out=String::new();let mut lower=false;for c in s.chars(){if c=='_'||c=='-'{out.push(' ');}else{if lower&&c.is_uppercase(){out.push(' ');}out.push(c);}lower=c.is_lowercase();}out.split_whitespace().collect::<Vec<_>>().join(" ")}
fn title(objective:&str,prior:&str)->String{
 let first=objective.split(['.',';','\n']).next().unwrap_or(prior).trim();let mut t=first.split_whitespace().collect::<Vec<_>>();
 while t.first().is_some_and(|s|matches!(s.to_ascii_lowercase().as_str(),"please"|"build"|"create"|"implement"|"write"|"develop"|"design"|"make"|"a"|"an"|"the")){t.remove(0);}
 let end=t.iter().position(|s|matches!(s.to_ascii_lowercase().as_str(),"that"|"which"|"where"|"with"|"using"|"for")).unwrap_or(t.len());let name=t[..end].join(" ");
 if name.trim().is_empty(){prior.chars().take(100).collect()}else{name.chars().take(100).collect()}
}
#[derive(Clone)]struct View{slot:String,route:String,title:String,shape:Value,layout:String}
#[derive(Clone)]struct Command{id:String,route:String,title:String,reads:BTreeMap<String,String>,writes:BTreeMap<String,String>,args:Value,result:Value,original:Value}
fn rb(op:&Value,state:&BTreeMap<String,Value>)->Option<(BTreeMap<String,String>,BTreeMap<String,String>)>{
 if let(Some(read),Some(write))=(op["actualOriginalStateSlotReads"].as_object(),op["actualOriginalStateSlotWrites"].as_object()){
  let reads=read.iter().map(|(f,s)|Some((f.clone(),s.as_str()?.to_owned()))).collect::<Option<BTreeMap<_,_>>>()?;
  let writes=write.iter().map(|(s,p)|Some((s.clone(),p.as_str()?.to_owned()))).collect::<Option<BTreeMap<_,_>>>()?;
  if reads.values().any(|r|!state.contains_key(r))||writes.keys().any(|r|!state.contains_key(r)){return None;}return Some((reads,writes));
 }
 if state.len()==1&&state.contains_key("value"){let formal=op["actualOriginalStateFormal"].as_str()?;let reads=BTreeMap::from([(formal.to_owned(),"value".into())]);let mut writes=BTreeMap::new();if let Some(path)=op["actualOriginalStateReturnProjection"].as_str(){writes.insert("value".into(),path.into());}return Some((reads,writes));}
 None
}
fn add(a:&mut Adj,from:String,to:String){a.entry(to.clone()).or_default();a.entry(from).or_default().insert(to);}
fn reverse(a:&Adj)->Adj{let mut r=a.keys().map(|k|(k.clone(),BTreeSet::new())).collect::<Adj>();for(k,edges)in a{for z in edges{r.entry(z.clone()).or_default().insert(k.clone());}}r}
fn components(a:&Adj)->(Vec<Vec<String>>,BTreeMap<String,usize>){
 // Iterative Kosaraju; a recurring state relation is a component, not a
 // dependency error or an invented mandatory command order.
 let mut seen=BTreeSet::new();let mut finish=vec![];
 for node in a.keys(){if seen.contains(node){continue;}let mut stack=vec![(node.clone(),false)];while let Some((n,exit))=stack.pop(){if exit{finish.push(n);continue;}if !seen.insert(n.clone()){continue;}stack.push((n.clone(),true));for z in a.get(&n).into_iter().flatten().rev(){if !seen.contains(z){stack.push((z.clone(),false));}}}}
 let rev=reverse(a);let mut assigned=BTreeMap::new();let mut out=vec![];
 for n in finish.into_iter().rev(){if assigned.contains_key(&n){continue;}let i=out.len();let mut group=vec![];let mut stack=vec![n];while let Some(k)=stack.pop(){if assigned.contains_key(&k){continue;}assigned.insert(k.clone(),i);group.push(k.clone());stack.extend(rev.get(&k).into_iter().flatten().cloned());}group.sort();out.push(group);}
 (out,assigned)
}
fn levels(a:&Adj,groups:&[Vec<String>],ids:&BTreeMap<String,usize>)->Vec<usize>{
 let mut successors=vec![BTreeSet::new();groups.len()];let mut inbound=vec![0usize;groups.len()];for(n,edges)in a{for z in edges{let(x,y)=(ids[n],ids[z]);if x!=y&&successors[x].insert(y){inbound[y]+=1;}}}
 let mut queue=inbound.iter().enumerate().filter(|(_,n)|**n==0).map(|(i,_)|i).collect::<VecDeque<_>>();let mut level=vec![0usize;groups.len()];
 while let Some(i)=queue.pop_front(){for &z in &successors[i]{level[z]=level[z].max(level[i].saturating_add(1));inbound[z]-=1;if inbound[z]==0{queue.push_back(z);}}}level
}
fn weak(a:&Adj)->Vec<BTreeSet<String>>{
 let rev=reverse(a);let mut seen=BTreeSet::new();let mut out=vec![];for n in a.keys(){if !seen.insert(n.clone()){continue;}let mut group=BTreeSet::from([n.clone()]);let mut stack=vec![n.clone()];while let Some(k)=stack.pop(){for z in a.get(&k).into_iter().flatten().chain(rev.get(&k).into_iter().flatten()){if seen.insert(z.clone()){group.insert(z.clone());stack.push(z.clone());}}}out.push(group);}out
}
fn cp(id:&str)->String{format!("command:{id}")}
fn sp(id:&str)->String{format!("state:{id}")}
fn layout(workspace_views:&[&View],workspace_commands:&[&Command],sequence:&[Value],relations:&[Value],desired:&BTreeSet<String>)->(String,Value){
 let collection=workspace_views.iter().filter(|v|matches!(v.layout.as_str(),"master-detail"|"collection-grid"|"lifecycle-board"|"value-timeline")).count() as i64;
 let observed_board=workspace_views.iter().filter(|v|v.layout=="lifecycle-board").count() as i64;
 let recurring=sequence.iter().filter(|s|s["actualRecurringCommandGroup"]==true).count() as i64;
 let layers=sequence.iter().filter_map(|s|s["level"].as_u64()).collect::<BTreeSet<_>>().len() as i64;
 let cross=relations.iter().filter(|r|r["producerCommands"].as_array().is_some_and(|a|!a.is_empty())&&r["consumerCommands"].as_array().is_some_and(|a|!a.is_empty())).count() as i64;
 let editing=workspace_commands.iter().map(|c|c.args["fields"].as_object().map_or(1,|f|f.len()) as i64).sum::<i64>();
 let mut proposals=vec![
  ("collection-workspace",collection*16+observed_board*18+if desired.contains("browse")||desired.contains("library")||desired.contains("list"){8}else{0},"Make original repeated records and their contextual operations central."),
  ("causal-workspace",layers*14+cross*5-recurring*12+if desired.contains("workflow")||desired.contains("sequence"){10}else{0},"Expose directed original source roles without forcing any operation order."),
  ("coordination-workspace",recurring*24+cross*6+if workspace_views.len()>1{12}else{0}+if desired.contains("dashboard")||desired.contains("overview"){10}else{0},"Keep mutually dependent source state and command groups visible together."),
  ("focused-workspace",20+if workspace_views.len()==1{20}else{0}+if workspace_commands.len()<3{6}else{0}+editing.min(12),"Prioritize the exact original state and relevant typed edits without extra navigation.")];
 proposals.sort_by_key(|r|(std::cmp::Reverse(r.1),r.0));(proposals[0].0.into(),json!(proposals.iter().map(|(l,s,why)|json!({"layout":l,"sourceStructuralScore":s,"actualDesignReason":why})).collect::<Vec<_>>()))
}
fn editor(c:&Command,views:&BTreeMap<String,View>)->Value{
 let fields=c.args["fields"].as_object();let scalar=fields.map_or(0,|f|f.values().filter(|t|matches!(t["kind"].as_str(),Some("string"|"boolean"|"integer"|"unsignedInteger"|"number"|"null"))).count());
 let count=fields.map_or(0,|f|f.len());let nested=count.saturating_sub(scalar);
 let presentation=if count==0{"no-extra-arguments"}else if nested==0&&count>1{"compact-typed-grid"}else if nested>0{"sectioned-typed-editor"}else{"focused-typed-editor"};
 let reads=c.reads.iter().map(|(formal,slot)|json!({"formal":formal,"slot":slot,"title":views[slot].title,"route":views[slot].route,"shape":views[slot].shape})).collect::<Vec<_>>();
 let writes=c.writes.iter().map(|(slot,path)|json!({"slot":slot,"originalResultPath":path,"title":views[slot].title,"route":views[slot].route,"shape":views[slot].shape})).collect::<Vec<_>>();
 json!({"command":c.id,"route":c.route,"title":c.title,"actualOriginalCommandPurpose":c.original["actualSourceOperation"],"actualOriginalRequirement":c.original["originalRequirement"],"actualOriginalRequirementIds":c.original["originalRequirementIds"],"presentation":presentation,"actualTypedArguments":c.args,"actualTypedResult":c.result,"actualCurrentStateReadRoles":reads,"actualProposedStateWriteRoles":writes,"actualCommandNature":if c.writes.is_empty(){"read-only-query"}else if c.reads.is_empty(){"new-state-producer"}else{"state-transition"},"actualNoImplicitCommandSubmission":true,"actualOriginalPreviewIsNotCommitted":true})
}
const CSS:&str=include_str!("application_state_workspace.css");
pub(super) struct Composition{pub plan:Value,pub extra_routes:Vec<Value>,pub html:String,pub css:String,pub javascript:String}
pub(super) fn compile(objective:&str,prior:&str,graph:&Value,routes:&[Value],workflow:&Value)->R<Option<Composition>>{
 if graph["originalObjectiveSha256"]!=hash(objective)||graph["actualExternalEffectsAuthorized"]!=false{return Ok(None);}
 let state=guaranteed_fields(&graph["stateShape"])?;if state.is_empty(){return Ok(None);}
 let view_rows=rows(&graph["actualOriginalStateInteractionPlan"]["body"],"actualTypedApplicationStateViews");
 let mut views=BTreeMap::<String,View>::new();for row in view_rows{
  let(Some(slot),Some(route),Some(name))=(row["actualStateSlot"].as_str(),row["viewId"].as_str(),row["title"].as_str())else{return Ok(None);};
  if state.get(slot)!=Some(&row["typedStateShape"])||!routes.iter().any(|r|r["id"]==route&&r["actualStateView"]==*row){return Ok(None);}
  let layout=row["actualWorkflowSurface"]["layout"].as_str().unwrap_or("structured-detail").to_owned();
  if views.insert(slot.into(),View{slot:slot.into(),route:route.into(),title:pretty(name),shape:row["typedStateShape"].clone(),layout}).is_some(){return Ok(None);}
 }
 if views.len()!=state.len(){return Ok(None);}
 let mut commands=BTreeMap::<String,Command>::new();let mut unresolved=vec![];let mut adj=Adj::new();
 for slot in views.keys(){adj.entry(sp(slot)).or_default();}
 for op in rows(graph,"actualOriginalCommandInterfaces"){let Some(id)=op["actualCommandIdentity"].as_str()else{continue;};let Some(route)=routes.iter().find(|r|r["command"]==id)else{return Ok(None);};let Some(route_id)=route["id"].as_str()else{return Ok(None);};
  let Some((reads,writes))=rb(op,&state)else{unresolved.push(json!({"command":id,"actualExactSourceStateRolesUnresolved":true}));continue;};
  let args=&op["actualOriginalTypedArguments"];let result=&op["actualOriginalSourceReturnShape"];if route["arguments"]!=*args||!source_projection::matches_value_shape(args,&Value::Null).is_ok()||!source_projection::matches_value_shape(result,&Value::Null).is_ok(){unresolved.push(json!({"command":id,"actualExactTypedSourceOperationInterfaceUnresolved":true}));continue;}
  let name=pretty(route["title"].as_str().unwrap_or(id));let cmd=Command{id:id.into(),route:route_id.into(),title:name,reads,writes,args:args.clone(),result:result.clone(),original:op.clone()};
  adj.entry(cp(id)).or_default();for slot in cmd.reads.values(){add(&mut adj,sp(slot),cp(id));}for slot in cmd.writes.keys(){add(&mut adj,cp(id),sp(slot));}
  if commands.insert(id.into(),cmd).is_some(){return Ok(None);}
 }
 if commands.is_empty(){return Ok(None);}
 let (scc,ids)=components(&adj);let layer=levels(&adj,&scc,&ids);
 let desired=words(objective);let display_title=title(objective,prior);let mut workspaces=vec![];let mut extra_routes=vec![];
 for group in weak(&adj){
  let group_views=views.values().filter(|v|group.contains(&sp(&v.slot))).collect::<Vec<_>>();let group_commands=commands.values().filter(|c|group.contains(&cp(&c.id))).collect::<Vec<_>>();
  if group_views.is_empty(){continue;}
  let mut sequence=scc.iter().enumerate().filter_map(|(i,nodes)|{let cs=group_commands.iter().filter(|c|nodes.contains(&cp(&c.id))).map(|c|json!({"command":c.id,"route":c.route,"title":c.title})).collect::<Vec<_>>();if cs.is_empty(){None}else{Some(json!({"level":layer[i],"actualRecurringCommandGroup":cs.len()>1,"commands":cs,"actualSourceOrderIsNavigationHypothesisOnly":true}))}}).collect::<Vec<_>>();
  sequence.sort_by_key(|r|(r["level"].as_u64().unwrap_or(0),r["commands"].to_string()));
  let relations=group_views.iter().map(|v|json!({"slot":v.slot,"title":v.title,"viewRoute":v.route,"producerCommands":group_commands.iter().filter(|c|c.writes.contains_key(&v.slot)).map(|c|json!({"command":c.id,"route":c.route,"title":c.title,"originalResultPath":c.writes[&v.slot]})).collect::<Vec<_>>(),"consumerCommands":group_commands.iter().filter(|c|c.reads.values().any(|s|s==&v.slot)).map(|c|json!({"command":c.id,"route":c.route,"title":c.title,"actualSourceInputFormals":c.reads.iter().filter(|(_,s)|*s==&v.slot).map(|(f,_)|f).collect::<Vec<_>>() })).collect::<Vec<_>>() })).collect::<Vec<_>>();
  let (l,tradeoffs)=layout(&group_views,&group_commands,&sequence,&relations,&desired);
  let name=group_views.iter().map(|v|v.title.as_str()).collect::<Vec<_>>().join(" · ");let route_id=format!("source-workspace-{}",&hash(&group.iter().cloned().collect::<Vec<_>>().join("\n"))[..20]);
  if routes.iter().any(|r|r["id"]==route_id){return Err("E_INTEGRITY: generated source workspace route collision".into());}
  let source_views=group_views.iter().map(|v|json!({"slot":v.slot,"route":v.route,"title":v.title,"shape":v.shape,"layout":v.layout})).collect::<Vec<_>>();
  let display_commands=group_commands.iter().map(|c|json!({"command":c.id,"route":c.route,"title":c.title,"actualStateReads":c.reads,"actualStateWrites":c.writes})).collect::<Vec<_>>();
  let workspace=json!({"id":route_id,"title":name,"layout":l,"actualLayoutDesignAlternatives":tradeoffs,"actualSourceStateViews":source_views,"actualSourceCommands":display_commands,"actualSourceCausalCommandGroups":sequence,"actualCanonicalSourceStateFlow":relations,"actualCommandOrderNotPrescribed":true,"actualSourceMeaningAndVisualQualityUnverified":true});
  extra_routes.push(json!({"id":route_id,"title":name,"actualStateWorkspace":workspace}));workspaces.push(workspace);
 }
 if workspaces.is_empty(){return Ok(None);}
 workspaces.sort_by_key(|w|{let matched=words(w["title"].as_str().unwrap_or("")).intersection(&desired).count();(std::cmp::Reverse(matched),std::cmp::Reverse(rows(w,"actualSourceCommands").len()),w["id"].to_string())});
 let editors=commands.values().map(|c|editor(c,&views)).collect::<Vec<_>>();
 let composition=if workspaces.len()>1{"portfolio"}else{workspaces[0]["layout"].as_str().unwrap_or("focused-workspace")};
 let theme=if desired.contains("light")&&!desired.contains("dark"){"light"}else{"dark"};let accent=if desired.contains("blue"){"blue"}else if desired.contains("purple"){"violet"}else if desired.contains("green")||desired.contains("teal"){"teal"}else if composition=="causal-workspace"{"blue"}else if composition=="coordination-workspace"{"violet"}else{"teal"};
 let qualification=json!({"actualOriginalOwnerPurposeSource":objective,"actualOriginalNavigationAndInteractionChecks":workspaces.iter().map(|w|json!({"workspace":w["id"],"exactOriginalStateViews":rows(w,"actualSourceStateViews").iter().map(|r|&r["route"]).collect::<Vec<_>>(),"exactOriginalCommandRoutes":rows(w,"actualSourceCommands").iter().map(|r|&r["route"]).collect::<Vec<_>>(),"actualIndependentCheckRequired":"inspect layout at phone and large-screen sizes, navigate from original state role to command and result, verify exact typed arguments and unchanged state before explicit queue/process"})).collect::<Vec<_>>(),"actualOriginalIdentityAndUsabilityMustBeIndependentlyReviewed":true,"actualRenderExecuted":false,"actualIndependentUserSatisfactionEstablished":false});
 let plan=json!({"schema":"asterion.control.application-specific-state-workspace/1","originalObjectiveSha256":hash(objective),"actualOriginalTypedStateGraphSha256":hash(&graph.to_string()),"actualOriginalInitialStateShape":graph["stateShape"],"actualOriginalSourceWorkflowSurfaceSha256":hash(&workflow.to_string()),"displayTitle":display_title,"composition":composition,"actualWorkspaceRoutes":workspaces,"actualCompiledCommandEditors":editors,"actualPrimaryWorkspaceRoute":workspaces[0]["id"],"actualOtherSourceCommandRoutesPreserved":unresolved,"theme":theme,"accent":accent,"actualOriginalAssessmentObligations":qualification,"actualOriginalDomainSpecificTemplateUsed":false,"actualOriginalHostVisualQualityEstablished":false,"externalEffectsAuthorized":false});
 let nav=workspaces.iter().map(|w|format!("<a href=\"#{}\">{}</a>",h(w["id"].as_str().unwrap_or("")),h(w["title"].as_str().unwrap_or("")))).collect::<Vec<_>>().join("");
 let html=format!("<!doctype html><html lang=\"en\" data-theme=\"{}\" data-accent=\"{}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{}</title><link rel=\"stylesheet\" href=\"/style.css\"></head><body class=\"state-composition state-{}\"><a class=\"state-skip\" href=\"#content\">Skip to workspace</a><header class=\"state-header\"><div><h1 id=\"title\">{}</h1><p>Original state and related work</p></div><div id=\"status\" role=\"status\" aria-live=\"polite\"></div></header><main class=\"state-main\"><aside class=\"state-sidebar\"><nav id=\"routes\" aria-label=\"Source workspaces\">{}</nav></aside><section id=\"content\" aria-label=\"Current workspace\" tabindex=\"-1\"></section></main><script type=\"module\" src=\"/ui.js\"></script></body></html>",h(theme),h(accent),h(&display_title),h(composition),h(&display_title),nav);
 let compiled_workspaces=workspaces.iter().map(|r|format!("{}:(content)=>renderStateWorkspace(content,parseExactSourceJson({}))",json!(r["id"]),json!(r.to_string()))).collect::<Vec<_>>().join(",");
 let compiled_editors=editors.iter().map(|r|format!("{}:(route,content)=>renderStateCommandEditor(route,content,parseExactSourceJson({}))",json!(r["route"]),json!(r.to_string()))).collect::<Vec<_>>().join(",");
 let javascript=format!("const compiledStateWorkspace=Object.freeze(parseExactSourceJson({}));\nconst compiledStateWorkspaces=Object.freeze({{{compiled_workspaces}}});\nconst compiledStateEditors=Object.freeze({{{compiled_editors}}});\n{}",json!(plan.to_string()),include_str!("application_state_workspace_runtime.js"));
 Ok(Some(Composition{plan,extra_routes,html,css:CSS.into(),javascript}))
}
