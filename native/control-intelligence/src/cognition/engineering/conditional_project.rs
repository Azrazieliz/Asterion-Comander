//! Source-grounded project-scale conditional construction. Original natural
//! language selects previously generated project identities and a typed
//! observable port, not a prewritten domain engine. The architecture and
//! executable source are derived from independently generated source programs.
use super::{analysis,digest,nonempty,program,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn words(s:&str)->Vec<String>{s.to_lowercase().split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|v|!v.is_empty()).map(str::to_owned).collect()}
fn slice_text(w:&[String])->String{w.iter().map(String::as_str).collect::<Vec<_>>().join(" ")}
fn select<'a>(projects:&'a[Value],words:&[String])->Option<&'a Value>{
 let words=if words.first().is_some_and(|x|x=="the"){&words[1..]}else{words};
 let label=slice_text(words);let selected=projects.iter().filter(|v|v["label"].as_str().is_some_and(|x|slice_text(&self::words(x))==label)).collect::<Vec<_>>();
 match selected.as_slice(){[p]=>Some(*p),_=>None}
}
fn validated_project(row:&Value)->Result<&Value,String>{
 let p=&row["candidate"];if p["schema"]!="asterion.control.composed-mechanisms/1"||p["complete"]!=true||p["publicationAuthorized"]!=false||p["externalEffectsAuthorized"]!=false||p["mechanismDigest"]!=digest("control.composite.native-program",&p["program"])?{return Err("E_EVIDENCE: exact original composed project unavailable".into());}
 analysis::pure_closed(&p["program"])?;
 if p["prospectiveEvaluation"].as_array().is_none_or(|v|v.len()<2||v.iter().any(|r|r["matched"]!=true)){return Err("E_EVIDENCE: original project native prospective behavior absent".into());}
 Ok(p)
}
fn ports(p:&Value)->Result<BTreeMap<String,Value>,String>{
 let mut out=BTreeMap::new();for stage in p["architecture"]["stages"].as_array().ok_or("E_COMPOSE: source stage topology")?{
  for port in stage["ports"].as_array().into_iter().flatten(){if let Some(path)=port["externalInput"].as_str(){out.insert(path.into(),port["types"].clone());}}
 }Ok(out)
}
pub(super) fn probe(original:&str,root:&str,projects:&Value,grammar:&Value)->Result<Option<Value>,String>{
 let Some(projects)=projects.as_array()else{return Ok(None);};let w=words(original);
 if w.first().is_none_or(|v|!matches!(v.as_str(),"if"|"when")){return Ok(None);}
 let (Some(otherwise),Some(use_at))=(w.iter().position(|v|v=="otherwise"),w.iter().position(|v|v=="use"))else{return Ok(None);};
 if otherwise<=use_at||w.get(otherwise+1).is_none_or(|v|v!="use"){return Ok(None);}
 let (Some(yes),Some(no))=(select(projects,&w[use_at+1..otherwise]),select(projects,&w[otherwise+2..]))else{return Ok(None);};
 if [yes,no].iter().any(|v|v["candidate"]["schema"]!="asterion.control.composed-mechanisms/1"){return Ok(None);}
 let a=validated_project(yes)?;let b=validated_project(no)?;
 if a["sourceRoot"]==b["sourceRoot"]||ports(a)?!=ports(b)?{return Ok(None);}
 let condition=&w[1..use_at];
 // General observable collection emptiness. Both the semantic port role
 // and owner-stated entity must be present in source evidence.
 let Some(no_at)=condition.iter().position(|v|v=="no")else{return Ok(None);};
 if no_at==0||condition.get(no_at-1).is_none_or(|v|!matches!(v.as_str(),"has"|"have"))||no_at+2!=condition.len(){return Ok(None);}
 let entity=slice_text(&condition[..no_at-1]);let entity=entity.strip_prefix("the ").unwrap_or(&entity);
 let field=&condition[no_at+1];let mut candidates=vec![];
 let clauses=a["contract"]["orderedSourceClauses"].as_array().ok_or("E_COMPOSE: original stage contracts")?;
 for (stage,clause) in a["architecture"]["stages"].as_array().unwrap().iter().zip(clauses){
  let c=&clause["contract"];if c["entity"].as_str().is_none_or(|v|slice_text(&words(v))!=entity)||c["dependencyField"].as_str()!=Some(field){continue;}
  for port in stage["ports"].as_array().into_iter().flatten(){if port["field"]=="dependencyValues"&&port["types"].as_array().is_some_and(|v|v.iter().all(|t|t.as_str().is_some_and(|s|s.starts_with("array<")))){
   if let Some(path)=port["externalInput"].as_str(){candidates.push(path.to_owned());}
  }}
 }
 let [path]=candidates.as_slice()else{return Ok(None);};
 // The source grammar must actually contain the underlying control flow,
 // comparison and length operations previously acquired from owned source.
 let learned=super::grammar::Grammar::read(grammar)?;let mut evidence=BTreeMap::new();
 for op in ["if","compare","length"]{let Some(p)=learned.productions.iter().find(|p|p.template["op"]==op&&(op!="compare"||p.template["operator"]=="eq"))else{return Ok(None);};evidence.insert(op,json!({"productionId":p.id,"sourceRoots":p.source_roots}));}
 Ok(Some(json!({"schema":"asterion.control.original-conditional-project-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"yesSource":a["sourceRoot"],"noSource":b["sourceRoot"],"yesMechanism":a["mechanismDigest"],"noMechanism":b["mechanismDigest"],"condition":{"kind":"original-observable-collection-emptiness","sourceEntity":entity,"sourceField":field,"sourceInputPath":path,"sourceOperatorEvidence":evidence},"sourcePortCompatibility":ports(a)?,"originalObjectiveAllClausesRetained":true,"publicationAuthorized":false})))
}
pub(super) fn construct(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let original=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;
 let Some(contract)=probe(&original,&root,&q["projects"],&q["grammar"])?else{return Ok(json!({"state":"native-conditional-project-objective-unresolved","publicationAuthorized":false}));};
 let projects=q["projects"].as_array().unwrap();let find=|id:&Value|projects.iter().find(|v|v["candidate"]["sourceRoot"]==*id).map(|p|&p["candidate"]).ok_or("E_COMPOSE: original project source");
 let a=find(&contract["yesSource"])?;let b=find(&contract["noSource"])?;
 let (mut functions,aroot)=super::mechanism_linker::link(&a["program"],"conditional-true-project")?;let (other,broot)=super::mechanism_linker::link(&b["program"],"conditional-false-project")?;
 for (k,v) in other{if functions.insert(k,v).is_some(){return Err("E_COMPOSE: independently linked source collision".into());}}
 let path=contract["condition"]["sourceInputPath"].as_str().unwrap();
 let condition=json!({"op":"compare","operator":"eq","args":[{"op":"length","value":{"op":"input","path":path}},{"op":"const","value":0}]});
 let call=|name:String|json!({"op":"call","name":name,"args":[{"op":"input"}]});
 let p=program(json!({"op":"if","condition":condition,"then":call(aroot),"else":call(broot)}),&functions);analysis::pure_closed(&p)?;
 let grant=q["grant"].clone();let available=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: original conditional project source closure")?;
 let mut grant=grant;grant["memoryBytes"]=json!(available);
 let source_rows=a["prospectiveEvaluation"].as_array().unwrap();let n=source_rows.len();let stages=a["architecture"]["stages"].as_array().unwrap();
 let mut examples=vec![];let mut seen=BTreeSet::new();let mut branch_distinguishes=[false;2];
 for rotation in 0..=1{for i in 0..n{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native conditional project prospective behavior".into());}
  let mut fields=BTreeMap::new();
  for (j,stage) in stages.iter().enumerate(){let id=stage["id"].as_str().unwrap();let source=&source_rows[(i+rotation*j)%n]["input"][id];fields.insert(id,source.clone());}
  let input=json!({"problem":fields});let key=input.to_string();if !seen.insert(key){continue;}
  let choose_a=input.pointer(path).and_then(Value::as_array).ok_or("E_COMPOSE: original observed collection port absent")?.is_empty();
  let reference_a=crate::cognition::continuation::run(&a["program"],&input,&grant,c)?;let reference_b=crate::cognition::continuation::run(&b["program"],&input,&grant,c)?;let actual=crate::cognition::continuation::run(&p,&input,&grant,c)?;
  if [reference_a["state"].as_str(),reference_b["state"].as_str(),actual["state"].as_str()].iter().any(|v|*v!=Some("completed")){return Err("E_COMPOSE: original source project behavioral replay unresolved".into());}
  let expected=if choose_a{&reference_a["result"]}else{&reference_b["result"]};if actual["result"]!=*expected{return Err("E_COMPOSE: generated conditional diverged from selected original project".into());}
  if reference_a["result"]!=reference_b["result"]{branch_distinguishes[usize::from(!choose_a)]=true;}
  examples.push(json!({"input":input,"expected":expected,"actual":actual["result"],"matched":true,"selectedSource":if choose_a{&a["sourceRoot"]}else{&b["sourceRoot"]},"generatedByNativeFromOriginalSourceInputPortCombinations":true,"independentlyAuthored":false}));
 }}
 if !branch_distinguishes.into_iter().all(|v|v){return Ok(json!({"state":"native-conditional-project-prospective-coverage-unresolved","complete":true,"contract":contract,"prospectiveEvaluation":examples,"publicationAuthorized":false}));}
 let pin=digest("control.source-conditional-program",&p)?;let class=format!("SourceProject{}",&pin[..12]);let (expression,prelude)=super::python_backend::compile("",&json!({"parameters":["problem"]}),&p)?;
 let file=|path:String,source:String,language:&str|json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source,"language":language});
 let files=vec![file("conditional_project.py".into(),format!("{prelude}\ndef solve(problem):\n    return {expression}\n"),"python"),file(format!("{class}.java"),super::mechanism_java::compile(&p,&class)?,"java"),file("conditional_project.js".into(),super::mechanism_javascript::compile_exact_i64_script(&p)?,"javascript")];
 Ok(json!({"schema":"asterion.control.native-conditional-project/1","state":"native-source-conditional-project-proposed","complete":true,"objectiveComplete":false,"originalObjective":original,"sourceRoot":root,"contract":contract,"program":p,"mechanismDigest":pin,"generatedFiles":files,"prospectiveEvaluation":examples,"originalProjectProgramsIndependentlyDerived":true,"nativeInferredNewConditionalControlFlow":true,"nativeGeneratedBehavioralExamples":true,"bothBranchesDistinguished":true,"independentHostQualification":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false}))
}
