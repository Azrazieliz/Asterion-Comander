//! Source-attributed author decision learning. Preferences are relations over
//! arbitrary native criterion meanings, not a fixed personality, response
//! template or world fact. Independent choice observations can qualify a
//! transferable order; conflicting or context-limited evidence cannot.
use super::*;
const FIELD:&str="sourceAuthorDecisionModel";
const SCHEMA:&str="asterion.control.source-author-decision-model/1";
const MAX:usize=96;
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();if let Some(o)=r.as_object_mut(){o.remove("digest");}digest("control.source-author-decision",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["ownerSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["sourceRoots"].as_array().is_some_and(|r|!r.is_empty()&&r.len()<=32)&&v["externalEffectsAuthorized"]==false&&serde_json::to_vec(v).is_ok_and(|v|v.len()<=96<<10)}
fn rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|valid(v)).take(MAX).cloned().collect()}
fn active(rows:&[Value])->Vec<&Value>{let withdrawn=rows.iter().flat_map(|r|r["supersedes"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();rows.iter().filter(|r|r["identity"].as_str().is_some_and(|id|!withdrawn.contains(id))).collect()}
fn feature_key(v:&Value)->Option<String>{
 if v["kind"]=="criterion"{let a=decode::<Atom>(&v["atom"],"author criterion").ok()?;Some(a.key())}
 else if v["kind"]=="nominal"{v["normalizedSourceNominal"].as_str().map(|v|format!("nominal:{v}"))}else{None}
}
fn criterion_feature(mut a:Atom,evidence:Value)->Value{
 if let Some(first)=a.arguments.first_mut(){*first=json!({"var":"alternative"});}
 json!({"kind":"criterion","atom":a,"originalSemanticEvidence":evidence})
}
fn ordered_pair(v:&Value)->Option<(String,String)>{Some((feature_key(&v["preferred"])?,feature_key(&v["disfavored"])?))}
fn same_scope(a:&Value,b:&Value)->bool{
 if a["kind"]!=b["kind"]{return false;}
 match a["kind"].as_str(){Some("declared-unscoped")=>true,Some("task-source")=>a["taskSource"]==b["taskSource"],Some("explicit-context")=>a["context"]==b["context"],Some("single-decision")=>a["decisionSource"]==b["decisionSource"],_=>false}
}
fn normalized(v:&str)->String{v.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|v|!v.is_empty()).collect::<Vec<_>>().join(" ")}
fn graph(records:&[Value])->Value{
 let live=active(records);
 let mut pair_groups=BTreeMap::<(String,String),Vec<&Value>>::new();
 for r in &live{if let Some((a,b))=ordered_pair(r){pair_groups.entry((a,b)).or_default().push(r);}}
 let edges=pair_groups.iter().map(|((a,b),rr)|{
  let positive=rr.iter().filter(|r|r["relation"]=="preferred-over").map(|r|&r["ownerSource"]).collect::<Vec<_>>();
  let opposing=pair_groups.get(&(b.clone(),a.clone())).is_some_and(|v|v.iter().any(|r|r["relation"]=="preferred-over"))||rr.iter().any(|r|r["relation"]=="preference-denied");
  json!({"from":a,"to":b,"ownerSources":positive,"originalScopes":rr.iter().map(|r|&r["scope"]).collect::<Vec<_>>(),"conflictingObservationsRetained":opposing,"worldFactsAsserted":false})
 }).collect::<Vec<_>>();
 json!({"schema":SCHEMA,"activeObservations":live.iter().map(|r|&r["identity"]).collect::<Vec<_>>(),"relations":edges,"scopeMustBeEvaluatedBeforeUse":true,"independentJudgmentPreserved":true,"personalityCopiedFromOwner":false,"externalEffectsAuthorized":false})
}
fn write(s:&mut Interaction,mut records:Vec<Value>){if !s.discourse.is_object(){s.discourse=json!({});}if records.len()>MAX{records.drain(0..records.len()-MAX);}s.discourse["sourceAuthorDecisionGraph"]=graph(&records);s.discourse[FIELD]=json!(records);}
fn add(s:&mut Interaction,mut record:Value)->Result<(),String>{
 let mut records=rows(s);
 let id=digest("control.author-decision-identity",&json!([record["ownerSource"],record["preferred"],record["disfavored"],record["scope"],record["kind"]]))?;
 if records.iter().any(|r|r["identity"]==id){return Ok(());}
 record["schema"]=json!(SCHEMA);record["identity"]=json!(id);record["externalEffectsAuthorized"]=json!(false);
 let mut supersedes=vec![];
 if record["explicitRevision"]==true{
  if let Some((a,b))=ordered_pair(&record){for old in active(&records){
   if same_scope(&old["scope"],&record["scope"])&&ordered_pair(old).is_some_and(|(x,y)|(x==a&&y==b)||(x==b&&y==a)){
    supersedes.push(old["identity"].clone());
   }
  }}
 }
 if record["kind"]=="explicit-decision-priority"&&record["relation"]=="preferred-over"{
  if let Some((a,b))=ordered_pair(&record){
   let mut seen=BTreeSet::new();let independently_prior=active(&records).into_iter().filter(|r|r["kind"]=="explicit-decision-priority"&&r["relation"]=="preferred-over"&&r["contextSource"]!=record["contextSource"]&&r["ownerSource"]!=record["ownerSource"]&&r["contextSignature"]!=record["contextSignature"]).filter(|r|ordered_pair(r).is_some_and(|(x,y)|(x==a&&y==b)||(x==b&&y==a))).filter(|r|r["contextSignature"].as_str().is_some_and(|ctx|seen.insert(ctx.to_owned()))).collect::<Vec<_>>();
   if independently_prior.len()>=2{
    let fit=&independently_prior[..2];
    let expected=ordered_pair(fit[0]);let second=ordered_pair(fit[1]);
    if expected==second{
     let validated=expected==Some((a,b));
     record["transferValidation"]=json!({"state":if validated{"source-disjoint-validated-decision-order"}else{"refuted-by-independent-owner-decision"},"frozenPrediction":expected,"fitSources":fit.iter().map(|r|&r["ownerSource"]).collect::<Vec<_>>(),"fitDecisionSources":fit.iter().map(|r|&r["contextSource"]).collect::<Vec<_>>(),"heldoutSource":record["ownerSource"],"heldoutDecisionSource":record["contextSource"],"noTargetDerivedRefitting":true});
    }
   }
  }
 }
 record["supersedes"]=json!(supersedes);record["worldFactsAsserted"]=json!(false);
 let r=seal(record)?;if valid(&r){records.push(r);write(s,records);}Ok(())
}
fn relation(s:&Interaction,a:Value,b:Value,owner:&str,context:&str,scope:Value,kind:&str,evidence:Value,revision:bool,denied:bool)->Value{
 let mut roots=BTreeSet::from([owner.to_owned()]);if registered_utterance(context){roots.insert(context.to_owned());}
 if let Some(id)=scope["taskSource"].as_str().filter(|v|registered_utterance(v)){roots.insert(id.to_owned());}
 json!({"kind":kind,"ownerSource":owner,"contextSource":context,"ownerText":s.text,"preferred":a,"disfavored":b,"relation":if denied{"preference-denied"}else{"preferred-over"},"scope":scope,"sourceRoots":roots,"originalDecisionEvidence":evidence,"explicitRevision":revision,"externalEffectsAuthorized":false,"identityNotOwnerImitation":true})
}
/// Only an independently replayed choice of the actually offered priorities
/// is admitted. Repeated turns from the same original decision cannot be
/// counted as independent transfer examples.
pub(super) fn observe_priority(s:&mut Interaction,criteria:&[Atom],decisions:&[Value],original:&str)->Result<(),String>{
 for d in decisions{
  let Some(owner)=d["replySource"].as_str().filter(|v|registered_utterance(v)&&*v==s.source)else{continue;};
  let Some(ind)=d["criterionAbove"].as_array().filter(|v|v.len()==2)else{continue;};
  let Some((a,b))=ind[0].as_u64().zip(ind[1].as_u64()).and_then(|(a,b)|criteria.get(a as usize).zip(criteria.get(b as usize)))else{continue;};
  let mut record=relation(s,criterion_feature(a.clone(),json!({"sourceCriterion":d["offeredObjectiveText"]})),criterion_feature(b.clone(),json!({"sourceCriterion":d["otherObjectiveText"]})),owner,original,json!({"kind":"single-decision","decisionSource":original}),"explicit-decision-priority",d.clone(),false,false);
  let mut alternatives=s.meaning["alternatives"].as_array().cloned().unwrap_or_default();alternatives.sort_by_key(Value::to_string);
  let mut criterion_keys=criteria.iter().map(Atom::key).collect::<Vec<_>>();criterion_keys.sort();
  record["contextSignature"]=json!(digest("control.author-decision-context",&json!([criterion_keys,alternatives]))?);
  add(s,record)?;
 }
 Ok(())
}
fn id(v:&Value)->Option<u64>{v["id"].as_u64()}
fn rel(v:&Value)->&str{v["relation"].as_str().unwrap_or_default()}
fn word(v:&Value)->&str{v["surface"].as_str().unwrap_or_default()}
fn children<'a>(nodes:&'a[Value],i:u64)->impl Iterator<Item=&'a Value>{nodes.iter().filter(move|v|v["head"].as_u64()==Some(i))}
fn subtree(nodes:&[Value],i:u64,skip:&BTreeSet<u64>,text:&str)->Option<(String,Value,BTreeSet<u64>)>{
 fn visit(nodes:&[Value],i:u64,skip:&BTreeSet<u64>,seen:&mut BTreeSet<u64>,depth:u8)->Option<()>{if depth>10||!seen.insert(i){return None;}for n in children(nodes,i){let j=id(n)?;if !skip.contains(&j)&&n["partOfSpeech"]!="PUNCT"{visit(nodes,j,skip,seen,depth+1)?;}}Some(())}
 let mut seen=BTreeSet::new();visit(nodes,i,skip,&mut seen,0)?;
 let mut spans=nodes.iter().filter(|n|id(n).is_some_and(|i|seen.contains(&i))).map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;
 spans.sort();if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}
 let a=spans.first()?.0;let b=spans.last()?.1;Some((text.get(a..b)?.to_owned(),json!([a,b]),seen))
}
fn feature(s:&Interaction,text:&str,span:Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if let Some((atom,mut evidence))=super::judgment_dialogue::criterion(s,text,grant,cancel)?{evidence["originalPreferenceSpan"]=span;return Ok(Some(criterion_feature(atom,evidence)));}
 let nominal=normalized(text);if nominal.is_empty()||nominal.len()>256{return Ok(None);}
 // Nominal choices retain their exact source vocabulary. They do not gain
 // an inferred criterion or hidden numerical utility.
 Ok(Some(json!({"kind":"nominal","normalizedSourceNominal":nominal,"originalSourceText":text,"originalSourceSpan":span})))
}
fn comparison_marker(nodes:&[Value],i:u64)->Option<u64>{let markers=children(nodes,i).filter(|n|matches!(rel(n),"case"|"mark")&&matches!(word(n).to_lowercase().as_str(),"to"|"over"|"than")).filter_map(id).collect::<Vec<_>>();if markers.len()==1{Some(markers[0])}else{None}}
fn read_graph(s:&Interaction,nodes:&[Value],model:&control_language_structure::StructureModel,bank:&mut control_language_structure::lexical_knowledge::Bank,anchors:&BTreeSet<String>,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(root)=nodes.iter().find(|r|r["head"]==0&&r["partOfSpeech"]=="VERB")else{return Ok(None);};let Some(rid)=id(root)else{return Ok(None);};
 let owner=children(nodes,rid).filter(|r|rel(r)=="nsubj"&&word(r).eq_ignore_ascii_case("i")).collect::<Vec<_>>();let [owner]=owner.as_slice()else{return Ok(None);};
 let mut lexical=vec![];let mut forms=BTreeSet::from([word(root).to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(word(root)));}
 for form in forms{let ids=bank.original_candidates(&form,"v",cancel)?.into_keys().collect::<BTreeSet<_>>();let shared=ids.intersection(anchors).cloned().collect::<Vec<_>>();if !shared.is_empty(){lexical.push(json!({"sourceLemma":form,"originalSharedPreferenceSynsets":shared}));}}
 if lexical.is_empty(){return Ok(None);}
 let first=children(nodes,rid).filter(|r|matches!(rel(r),"obj"|"xcomp")&&id(r).is_some_and(|i|comparison_marker(nodes,i).is_none())).collect::<Vec<_>>();
 let [first]=first.as_slice()else{return Ok(None);};let Some(firstid)=id(first)else{return Ok(None);};
 let others=nodes.iter().filter(|r|r["head"].as_u64().is_some_and(|v|v==rid||v==firstid)&&matches!(rel(r).split(':').next(),Some("obl"|"advcl"|"xcomp"|"conj"))).filter_map(|r|Some((id(r)?,comparison_marker(nodes,id(r)?)?))).collect::<Vec<_>>();
 let [(secondid,marker)]=others.as_slice()else{return Ok(None);};
 let context=children(nodes,rid).filter_map(|r|{let i=id(r)?;if i==*secondid||!rel(r).starts_with("obl"){return None;}let cases=children(nodes,i).filter(|n|matches!(rel(n),"case"|"mark")&&matches!(word(n).to_lowercase().as_str(),"for"|"in"|"during")).filter_map(id).collect::<Vec<_>>();if cases.len()==1{Some((i,cases[0]))}else{None}}).collect::<Vec<_>>();
 if context.len()>1{return Ok(None);}
 let mut covered=BTreeSet::from([rid,id(owner).unwrap_or_default(),*marker]);let mut denied=false;let mut revision=false;
 for child in children(nodes,rid){
  if matches!(rel(child),"advmod"|"neg")&&matches!(word(child).to_lowercase().as_str(),"not"|"n't"){denied=true;covered.insert(id(child).unwrap_or_default());}
  // A structurally attached discourse repair cue has explicit lineage.
  else if matches!(rel(child),"advmod"|"discourse")&&matches!(word(child).to_lowercase().as_str(),"actually"|"rather"|"correction"){revision=true;covered.insert(id(child).unwrap_or_default());}
 }
 let Some((a,ap,aa))=subtree(nodes,firstid,&BTreeSet::from([*secondid]),&s.text)else{return Ok(None);};
 let Some((b,bp,bb))=subtree(nodes,*secondid,&BTreeSet::from([*marker]),&s.text)else{return Ok(None);};
 covered.extend(aa);covered.extend(bb);
 let scope=if let Some((i,case))=context.first(){
  let Some((raw,span,ids))=subtree(nodes,*i,&BTreeSet::from([*case]),&s.text)else{return Ok(None);};covered.extend(ids);covered.insert(*case);
  let normalized=normalized(&raw);
  if matches!(normalized.as_str(),"this project"|"this task"){
   let projects=s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten().filter(|r|r["taskKind"]=="project-construction").filter_map(|r|r["taskSource"].as_str().filter(|v|registered_utterance(v))).collect::<BTreeSet<_>>();
   let selected=projects.iter().copied().find(|root|s.objective_parent.as_deref()==Some(*root)||s.discourse["source"]==*root).or_else(||(projects.len()==1).then(||*projects.first().unwrap()));
   let Some(source)=selected else{return Ok(None);};
   json!({"kind":"task-source","taskSource":source,"contextSourceSpan":span,"originalContext":raw})
  }else{json!({"kind":"explicit-context","context":normalized,"originalContext":raw,"contextSourceSpan":span})}
 }else{json!({"kind":"declared-unscoped","transferLimitedToMatchingSemanticCriteria":true})};
 if nodes.iter().any(|r|r["partOfSpeech"]!="PUNCT"&&id(r).is_none_or(|i|!covered.contains(&i))){return Ok(None);}
 let Some(a)=feature(s,&a,ap,grant,cancel)?else{return Ok(None);};let Some(b)=feature(s,&b,bp,grant,cancel)?else{return Ok(None);};
 if feature_key(&a)==feature_key(&b){return Ok(None);}
 Ok(Some(relation(s,a,b,&s.source,&s.source,scope,"explicit-owner-comparison",json!({"originalPreferencePredicate":word(root),"sourceLexicalEvidence":lexical,"originalStructuralRoleEvidence":nodes,"completeSourceCoverage":true}),revision,denied)))
}
/// General comparative preference acquisition through original source grammar.
/// No named style dimension, arbitrary project preference or emotional
/// state is invented from the assistant's own outputs.
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||s.text.trim_end().ends_with('?')||s.text.len()>1024{return Ok(false);}
 // Fast structural eligibility avoids loading a model for ordinary requests.
 if !s.text.split_whitespace().any(|v|v.eq_ignore_ascii_case("i"))||!s.text.split_whitespace().any(|v|matches!(v.to_lowercase().as_str(),"to"|"over"|"than")){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/2<min{return Ok(false);}
 let model=match control_language_structure::embedded::model(memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);
 let mut anchors=BTreeSet::new();for lemma in ["prefer","favor"]{anchors.extend(bank.original_candidates(lemma,"v",cancel)?.into_keys());}
 let mut possible=false;for raw in s.text.split_whitespace(){
  let word=raw.trim_matches(|c:char|!c.is_alphabetic()).to_lowercase();if word.is_empty(){continue;}
  let mut lemmas=BTreeSet::from([word.clone()]);if let Some(space)=&model.semantic{lemmas.extend(space.lemmas(&word));}
  for lemma in lemmas{let senses=bank.original_candidates(&lemma,"v",cancel)?.into_keys().collect::<BTreeSet<_>>();if !senses.is_disjoint(&anchors){possible=true;break;}}
  if possible{break;}
 }
 if !possible{return Ok(false);}
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut candidates=BTreeMap::new();
 for graph in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|v|&v["graph"])){let Some(nodes)=graph["tokens"].as_array()else{continue;};if let Some(r)=read_graph(s,nodes,model,&mut bank,&anchors,grant,cancel)?{
  let key=json!([ordered_pair(&r),r["relation"],r["scope"],r["explicitRevision"]]).to_string();candidates.entry(key).or_insert(r);
 }}
 if candidates.len()!=1{return Ok(false);}
 let record=candidates.into_values().next().unwrap();let reply=if record["relation"]=="preference-denied"{"I recorded that this preference does not hold as stated. I won't treat that as a preference for the opposite choice."}else{"I retained that preference with its original scope. I'll use it when the same criteria are genuinely relevant, rather than assuming it applies to unrelated decisions."};
 add(s,record.clone())?;s.meaning=json!({"act":"source-author-preference","source":s.source,"preference":record,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-author-preference-retained","preference":record,"worldFactsAsserted":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":reply}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 experience(s,"language.learned-author-preference-relation",1,Some(true),Value::Null);Ok(true)
}
/// Infer transferable ordering only from an explicit generally stated
/// relation or three independent decision scopes (two fit and one heldout).
/// An opposing active observation blocks global transfer. A task-bound
/// preference applies only when its source identity is explicitly linked.
pub(super) fn order_for(s:&Interaction,criteria:&[Atom])->(Vec<[usize;2]>,Value){
 let rows=rows(s);let active=active(&rows);let keys=criteria.iter().map(|a|feature_key(&criterion_feature(a.clone(),Value::Null)).unwrap_or_default()).collect::<Vec<_>>();
 let mut order=vec![];let mut evidence=vec![];
 for i in 0..keys.len(){for j in 0..keys.len(){if i==j{continue;}
  let matching=active.iter().filter(|r|ordered_pair(r).is_some_and(|(a,b)|a==keys[i]&&b==keys[j])).copied().collect::<Vec<_>>();
  let reverse=active.iter().filter(|r|ordered_pair(r).is_some_and(|(a,b)|a==keys[j]&&b==keys[i])&&r["relation"]=="preferred-over").copied().collect::<Vec<_>>();
  let scope_applies=|r:&&Value|r["scope"]["kind"]=="declared-unscoped"||r["scope"]["kind"]=="task-source"&&r["scope"]["taskSource"].as_str().is_some_and(|root|s.objective_parent.as_deref()==Some(root)||s.meaning["operandSources"].as_array().into_iter().flatten().any(|v|v==root));
  let explicit=matching.iter().filter(|r|r["relation"]=="preferred-over"&&scope_applies(r)).copied().collect::<Vec<_>>();
  let opposing=reverse.iter().any(|r|scope_applies(r))||matching.iter().any(|r|r["relation"]=="preference-denied"&&scope_applies(r));
  if !explicit.is_empty()&&!opposing{order.push([i,j]);evidence.push(json!({"criterionAbove":[i,j],"qualification":"explicit-applicable-owner-relation","ownerSources":explicit.iter().map(|v|&v["ownerSource"]).collect::<Vec<_>>(),"scopeEvidence":explicit.iter().map(|v|&v["scope"]).collect::<Vec<_>>()}));continue;}
  if opposing||!reverse.is_empty()||matching.iter().any(|r|r["relation"]=="preference-denied"){continue;}
  let qualified=matching.iter().filter(|r|r["transferValidation"]["state"]=="source-disjoint-validated-decision-order").find(|r|{
   let fit=r["transferValidation"]["fitSources"].as_array();
   fit.is_some_and(|ids|ids.len()==2&&ids.iter().all(|id|active.iter().any(|prior|prior["ownerSource"]==*id&&ordered_pair(prior).is_some_and(|(a,b)|a==keys[i]&&b==keys[j]))))
  });
  let Some(qualified)=qualified else{continue;};
  order.push([i,j]);evidence.push(json!({"criterionAbove":[i,j],"qualification":"source-disjoint-decision-validated-transfer","fitSources":qualified["transferValidation"]["fitSources"],"heldoutSource":qualified["transferValidation"]["heldoutSource"],"independentDecisionContexts":[qualified["transferValidation"]["fitDecisionSources"][0],qualified["transferValidation"]["fitDecisionSources"][1],qualified["transferValidation"]["heldoutDecisionSource"]],"noNumericalWeightsAssumed":true}));
 }}
 (order,json!(evidence))
}
/// Exact owner-selected architecture proof is retained with actual offered
/// alternatives and source-grounded typed contrast. One choice does not
/// establish a global preference for its machine-selected characteristics.
pub(super) fn attach_task_context(s:&mut Interaction)->Result<(),String>{
 let Some(task)=s.discourse["sourceSemanticTaskContinuity"].as_array().and_then(|v|v.iter().find(|r|r["taskSource"]==s.source)).cloned()else{return Ok(());};
 let mut relevant=vec![];
 for c in task["conditions"].as_array().into_iter().flatten(){
  let Ok(atom)=decode::<Atom>(c.get("qualifiedCanonicalReading").and_then(|r|r.get("atom")).filter(|v|!v.is_null()).unwrap_or(&c["atom"]),"task criterion context")else{continue;};
  relevant.push(atom);
 }
 let(order,evidence)=if relevant.len()>=2{order_for(s,&relevant)}else{(vec![],json!([]))};
 let records=rows(s);let examples=active(&records).into_iter().filter(|r|r["kind"]=="actual-owner-behavior-decision"&&r["partition"]=="fit"&&task["sourceRoots"].as_array().into_iter().flatten().any(|id|id==&r["contextSource"])).map(|r|json!({"originalOwnerSource":r["ownerSource"],"originalProjectSource":r["contextSource"],"component":r["component"],"input":r["input"],"output":r["output"],"partition":"fit","originalEvidenceDigest":r["digest"]})).collect::<Vec<_>>();
 if order.is_empty()&&examples.is_empty(){return Ok(());}
 s.answers["authorDecisionContext"]=json!({"taskSource":s.source,"matchingOriginalSemanticConditions":relevant,"sourceQualifiedPriorityOrder":order,"ownerPreferenceEvidence":evidence,"ownerApprovedFitExamples":examples,"heldoutExamplesNotUsed":true,"advisoryOnly":true,"originalRequirementModified":false,"actualArtifactsModified":false,"independentJudgmentPreserved":true,"externalEffectsAuthorized":false});
 Ok(())
}
pub(super) fn observe_product(s:&mut Interaction)->Result<(),String>{
 if !registered_utterance(&s.source){return Ok(());}
 let draft=s.discourse["productArchitectureDraft"].clone();let body=&draft["body"];
 if body["decision"]["source"]!=s.source&&!matches!(s.meaning["act"].as_str(),Some("product-original-behavior-example"|"invoke"))&&s.answers["status"]!="product-workshop-design-ready"{return Ok(());}
 if body["schema"]!="asterion.control.product-definition-dialogue/1"||draft["digest"]!=digest("control.product-dialogue",body)?{return Ok(());}
 let Some(original)=body["originalSource"].as_str().filter(|v|registered_utterance(v))else{return Ok(());};
 if body["decision"]["source"]==s.source{
  let Some(alternatives)=body["outline"]["alternatives"].as_array().filter(|v|!v.is_empty())else{return Ok(());};
  let selected=body["decision"]["selected"].clone();
  let contrasts=alternatives.iter().map(|v|json!({"candidate":v["name"],"candidateDigest":digest("control.author-reviewed-architecture-candidate",v).ok(),"componentCount":v["components"].as_array().map(Vec::len),"responsibilities":v["components"].as_array().into_iter().flatten().map(|c|&c["responsibilities"]).collect::<Vec<_>>(),"systemDesignDigest":v["systemContract"]["designDigest"],"selectedByOwner":v==&selected})).collect::<Vec<_>>();
  let record=json!({"kind":"actual-owner-architecture-choice","ownerSource":s.source,"contextSource":original,"ownerText":s.text,"sourceRoots":[s.source,original],"scope":{"kind":"task-source","taskSource":original},"selectedCandidate":selected["name"],"selectedCandidateDigest":digest("control.author-reviewed-architecture-candidate",&selected)?,"offeredCandidateContrasts":contrasts,"originalDecisionEvidence":{"source":s.source,"selectedOption":body["decision"]["alternative"],"draftDigest":draft["digest"]},"choiceIsNotGeneralPreference":true,"externalEffectsAuthorized":false});
  add(s,record)?;
 }
 if matches!(s.meaning["act"].as_str(),Some("product-original-behavior-example"|"invoke"))||s.answers["status"]=="product-workshop-design-ready"{
  for(component,examples)in body["behaviorExamples"].as_object().into_iter().flat_map(|m|m.iter()){
   let owner_source=s.source.clone();
   for example in examples.as_array().into_iter().flatten().filter(|r|r["sourceRoot"]==owner_source){
    if example["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||!matches!(example["partition"].as_str(),Some("fit"|"candidate-selection"|"final-evaluation")){continue;}
    let mut roots=BTreeSet::from([s.source.clone(),original.to_owned()]);if let Some(source)=body["decision"]["source"].as_str().filter(|v|registered_utterance(v)){roots.insert(source.to_owned());}
    let record=json!({"kind":"actual-owner-behavior-decision","ownerSource":s.source,"contextSource":original,"ownerText":s.text,"sourceRoots":roots,"scope":{"kind":"task-source","taskSource":original},"component":component,"partition":example["partition"],"input":example["input"],"output":example["output"],"evaluationOnly":example["partition"]!="fit","notAWorldFact":true,"ownerExampleNotGlobalPreference":true,"externalEffectsAuthorized":false});
    add(s,record)?;
   }
  }
 }
 Ok(())
}

pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).iter().flat_map(|r|r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut records=vec![];
 for mut r in rows(s){
  if !r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|id|!removed.contains(id)){continue;}
  if r["transferValidation"]["fitSources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|id|removed.contains(id)){
   r.as_object_mut().map(|m|m.remove("transferValidation"));r["validationWithdrawnWithOriginalDecisionSource"]=json!(true);
  }
  if let Ok(r)=seal(r){records.push(r);}
 }
 json!({(FIELD):records,"sourceAuthorDecisionGraph":graph(&records)})
}

/// Read-only preference context for actual candidate feature labels. This
/// accepts only exact nominal meanings from explicit owner comparisons,
/// not generated candidate rankings, inferred style or anonymous UI events.
pub(super) fn nominal_orders(s:&Interaction,features:&[String])->Value{
 let rows=rows(s);let active=active(&rows);
 let keys=features.iter().map(|v|format!("nominal:{}",normalized(v))).collect::<Vec<_>>();
 let mut orders=vec![];
 let applies=|r:&Value|r["kind"]=="explicit-owner-comparison"&&(r["scope"]["kind"]=="declared-unscoped"||r["scope"]["kind"]=="task-source"&&r["scope"]["taskSource"].as_str().is_some_and(|root|s.objective_parent.as_deref()==Some(root)||s.meaning["operandSources"].as_array().into_iter().flatten().any(|v|v==root)));
 for i in 0..keys.len(){for j in 0..keys.len(){if i==j||keys[i]==keys[j]{continue;}
  let mut sources=BTreeSet::new();let mut contradictory=false;
  for r in active.iter().copied().filter(|r|applies(r)){
   if let Some((a,b))=ordered_pair(r){
    if a==keys[i]&&b==keys[j]{if r["relation"]=="preferred-over"{if let Some(source)=r["ownerSource"].as_str(){sources.insert(source.to_owned());}}else if r["relation"]=="preference-denied"{contradictory=true;}}
    if a==keys[j]&&b==keys[i]&&r["relation"]=="preferred-over"{contradictory=true;}
   }
  }
  if !contradictory&&!sources.is_empty(){orders.push(json!({"preferredFeature":features[i],"otherFeature":features[j],"preferredIndex":i,"otherIndex":j,"ownerSources":sources,"qualification":"explicit-applicable-owner-nominal-relation","candidateTruthOrQualityNotInferred":true}));}
 }}
 json!({"schema":SCHEMA,"orders":orders,"exactOwnerMeaningOnly":true,"automaticCandidateSelectionsNotLearned":true,"externalEffectsAuthorized":false})
}
