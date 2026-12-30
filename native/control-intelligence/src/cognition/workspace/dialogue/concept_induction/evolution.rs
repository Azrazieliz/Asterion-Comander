//! Gap-driven native concept self-development. Independently contradicted
//! acquired relational definitions create an actual resumable challenger
//! acquisition obligation. The ordinary owner interaction is untouched.
//! Previous construction, held observations and actual correction cases
//! are fitting-only; an untouched canonical source cohort is reserved
//! before running the native discovery/anti-unification search.
use super::*;
const FIELD:&str="sourceNativeConceptEvolution";
const VERSION:&str="asterion.control.ordinary-source-concept-evolution/1";
#[derive(Clone,Serialize,Deserialize)]
struct Gap{id:String,class:String,source:String,feedback_pins:BTreeSet<String>,prior_roots:BTreeSet<String>,prior_definitions:BTreeSet<String>}
#[derive(Clone,Default,Serialize,Deserialize)]
struct Snapshot{revision:String,stage:String,next:usize,#[serde(default)]inventory:Vec<String>,#[serde(default)]streamed:bool,#[serde(default)]inventory_size:usize,
 names:BTreeSet<String>,roots:BTreeSet<String>,pins:BTreeMap<String,String>,context_pin:String,#[serde(default)]time:Option<i64>,#[serde(default)]latest_validated_time:Option<i64>,
 #[serde(default)]context_pins:BTreeMap<String,String>,#[serde(default)]frozen_context_pin:String,#[serde(default)]validation_revision:String}
#[derive(Clone,Serialize,Deserialize)]
struct Job{schema:String,project:Option<String>,gap:Gap,consumed_roots:BTreeSet<String>,consumed_content:BTreeSet<String>,active_roots:BTreeSet<String>,active_content:BTreeSet<String>,
 snapshot:Snapshot,plan:Option<inductive_search::EvolutionPartitionPlan>,cursor:Value,last_class_pin:String,last_revision:String,#[serde(default)]last_content_pin:String,#[serde(default)]last_relevant_roots:BTreeSet<String>,last_turn:u64,state:String,last_receipt:Value,source_sha:String}
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn pack(job:&Job)->Result<Value,String>{let body=json!(job);Ok(json!({"body":body,"digest":digest("control.source-native-concept-evolution-job",&body)?}))}
fn unpack(row:&Value)->Option<Job>{if row["digest"].as_str()!=digest("control.source-native-concept-evolution-job",&row["body"]).ok().as_deref(){return None;}let job=decode::<Job>(&row["body"],"native concept evolution source continuation").ok()?;(job.schema==VERSION).then_some(job)}
fn project(s:&Interaction)->Option<String>{super::super::super::meaning_context::project_identity(s)}
fn actual(f:&Fact,s:&Interaction)->bool{matches!(f.epistemic,Epistemic::Observed|Epistemic::Trusted)&&f.valid.contains(s.time)&&!f.sources.is_empty()}
fn fact_pin(f:&Fact)->Result<String,String>{digest("control.original-concept-source-fact",&witness(f))}
fn feedback_roots(v:&Value)->BTreeSet<String>{
 fn walk(v:&Value,out:&mut BTreeSet<String>){match v{Value::Array(a)=>for x in a{walk(x,out);},Value::Object(o)=>for(k,x)in o{
  if k=="newSource"{if let Some(root)=x.as_str(){out.insert(root.into());}}else if k=="sources"{out.extend(strings(x));}else{walk(x,out);}
 },_=>{}}}let mut out=BTreeSet::new();walk(v,&mut out);out
}
fn gaps(s:&Interaction)->Result<BTreeMap<String,Gap>,String>{
 let scope=project(s);let mut classes=BTreeMap::<String,Gap>::new();
 for(_,r)in s.discourse[CATALOG].as_object().into_iter().flatten(){
  if r["schema"]!=SCHEMA||r["actualConceptProjectIdentity"]!=json!(scope){continue;}let Some(class)=r["class"].as_str().filter(|v|!v.is_empty())else{continue;};
  let row=classes.entry(class.into()).or_insert_with(||Gap{id:String::new(),class:class.into(),source:String::new(),feedback_pins:BTreeSet::new(),prior_roots:BTreeSet::new(),prior_definitions:BTreeSet::new()});
  for h in r["hypotheses"].as_array().into_iter().flatten(){
   row.prior_roots.extend(strings(&h["fitSourceRoots"]));row.prior_roots.extend(strings(&h["heldoutSourceRoots"]));
   if let Some(pin)=h["actualFrozenFitOnlyDefinitionDigest"].as_str().filter(|v|hex(v)){row.prior_definitions.insert(pin.into());}
   for feedback in h["feedback"].as_array().into_iter().flatten(){
    // Every prior consumed observation is excluded from new qualification,
    // including corroboration and previously failed challenger outcomes.
    row.prior_roots.extend(feedback_roots(feedback));
    if h["status"]!="refuted-by-independent-source-observation"||feedback["independentOfOriginalFitAndHeldout"]!=true||
       !matches!(feedback["status"].as_str(),Some("negative-example-refutes-definition"|"positive-example-refutes-definition")){continue;}
    let Some(source)=feedback["newSource"].as_str().filter(|p|registered_utterance(p))else{continue;};
    if row.source.is_empty()||source==s.source{row.source=source.into();}
    row.feedback_pins.insert(hash(feedback));
   }
  }
 }
 let mut result=BTreeMap::new();for(_,mut gap)in classes{if gap.feedback_pins.is_empty()||gap.source.is_empty(){continue;}
  gap.id=digest("control.native-source-concept-evolution-gap",&json!([scope,gap.class,gap.feedback_pins]))?;
  let key=digest("control.native-source-concept-evolution-target",&json!([scope,gap.class]))?;result.insert(key,gap);
 }Ok(result)
}
pub(super) fn canonical(s:&Interaction)->Result<BTreeMap<String,BTreeSet<String>>,String>{
 let mut out=BTreeMap::<String,BTreeSet<String>>::new();let live=s.evidence.roots().collect::<BTreeSet<_>>();
 if let Some(graph)=super::super::super::meaning_context::retained(s)?{
  for pin in graph.sources.values(){
   if registered_utterance(&pin.root)&&pin.sha256_kind.as_deref()!=Some("original-utterance-bytes"){continue;}
   if !registered_utterance(&pin.root)&&!live.contains(pin.root.as_str()){continue;}
   if let Some(sha)=pin.sha256.as_deref().filter(|v|hex(v)){out.entry(pin.root.clone()).or_default().insert(sha.into());}
  }
 }
 if registered_utterance(&s.source){out.entry(s.source.clone()).or_default().insert(asterion_store::persistence::hash(s.text.as_bytes()));}
 for row in super::super::conversation_graph::entries(s){if row["actualOriginalProjectIdentity"]!=json!(project(s)){continue;}
  let(Some(root),Some(text),Some(pin))=(row["originalSource"].as_str().filter(|v|registered_utterance(v)),row["originalText"].as_str(),row["actualOriginalTextSha256"].as_str().filter(|p|hex(p)))else{continue;};
  if asterion_store::persistence::hash(text.as_bytes())==pin{out.entry(root.into()).or_default().insert(pin.into());}
 }

 // Reopened, sealed prior native source qualification retains the
 // original bytes identity (not historical source values). It can
 // recognize a copied original case even when the text itself has been
 // omitted from the current working language context.
 let memory=&s.discourse["sourceUnifiedContinualExperience"];
 if memory["digest"]==hash(&memory["body"]){for w in memory["body"]["witnesses"].as_array().into_iter().flatten().filter(|w|w["historicalValuesRetained"]==false&&w["externalEffectsAuthorized"]==false&&w["independentQualificationEstablished"]==true){
  let mut body=w.clone();let Some(seal)=body.as_object_mut().and_then(|b|b.remove("witnessDigest"))else{continue;};if seal!=hash(&body){continue;}
  let e=&w["originalEvidenceReceipt"];
  for row in e["actualOriginalSourceIdentities"].as_array().into_iter().flatten().chain(e["actualOriginalCorrectionSourceIdentities"].as_array().into_iter().flatten()){
   if let(Some(root),Some(sha))=(row["sourceRoot"].as_str(),row["sourceSha256"].as_str().filter(|p|hex(p))){out.entry(root.into()).or_default().insert(sha.into());}
  }
 }}
 Ok(out)
}
fn member_atom(a:&Atom,class:&str)->bool{a.predicate=="be"&&a.arguments.len()==2&&a.arguments[1].as_str()==Some(class)&&a.arguments[0].is_string()}
fn mentions(v:&Value,names:&BTreeSet<String>)->bool{match v{Value::String(s)=>names.contains(s),Value::Array(a)=>a.iter().any(|v|mentions(v,names)),Value::Object(o)=>o.values().any(|v|mentions(v,names)),_=>false}}
fn mentions_entity(atom:&Atom,names:&BTreeSet<String>)->bool{atom.arguments.iter().enumerate().any(|(i,v)|(atom.predicate!="be"||i==0)&&mentions(v,names))}
fn admitted(f:&Fact,s:&Interaction,live:&BTreeSet<&str>)->bool{actual(f,s)&&f.sources.iter().all(|r|registered_utterance(r)||live.contains(r.as_str()))}
fn new_snapshot(s:&Interaction,memory:u64)->Snapshot{
 let n=s.knowledge.bases.len();let streamed=(n as u64).saturating_mul(192)>memory/4;
 Snapshot{revision:s.knowledge.revision.clone(),stage:"labels".into(),time:s.time,latest_validated_time:s.time,inventory:if streamed{vec![]}else{s.knowledge.bases.iter().map(|f|f.id.clone()).collect()},streamed,inventory_size:n,..Default::default()}
}
fn scope_pin(s:&Interaction,roots:&BTreeSet<String>)->Result<String,String>{
 let roots=roots.iter().map(String::as_str).collect::<BTreeSet<_>>();
 relational_features::context_pin(s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)),&roots)
}
fn content_pin(job:&Job,canonical:&BTreeMap<String,BTreeSet<String>>)->String{
 hash(&json!(job.gap.prior_roots.iter().chain(job.consumed_roots.iter()).chain(job.last_relevant_roots.iter()).map(|r|(r,canonical.get(r))).collect::<BTreeMap<_,_>>()))
}
fn retire_attempt(job:&mut Job){
 job.consumed_roots.extend(std::mem::take(&mut job.active_roots));job.consumed_content.extend(std::mem::take(&mut job.active_content));
 job.snapshot=Snapshot::default();job.cursor=Value::Null;job.plan=None;
}
fn new_job(gap:Gap,s:&Interaction,old:Option<Job>)->Job{
 let (mut consumed_roots,mut consumed_content)=old.map_or((BTreeSet::new(),BTreeSet::new()),|mut j|{retire_attempt(&mut j);(j.consumed_roots,j.consumed_content)});
 consumed_roots.extend(gap.prior_roots.iter().cloned());
 Job{schema:VERSION.into(),project:project(s),gap,consumed_roots,consumed_content:std::mem::take(&mut consumed_content),active_roots:BTreeSet::new(),active_content:BTreeSet::new(),snapshot:Snapshot::default(),plan:None,cursor:Value::Null,last_class_pin:String::new(),last_revision:String::new(),last_content_pin:String::new(),last_relevant_roots:BTreeSet::new(),last_turn:0,state:"awaiting-fresh-original-source-cohort".into(),last_receipt:Value::Null,source_sha:String::new()}
}
/// Incremental original fact index: first actual class labels, then their
/// direct source roles, then same-source adjacent observations. No stored
/// source values are copied into a second learning archive.
fn scan(job:&mut Job,s:&Interaction,maximum:u64,memory:u64,c:&AtomicBool)->Result<u64,String>{
 if job.snapshot.stage.is_empty()||job.snapshot.stage!="complete"&&job.snapshot.time!=s.time||
    job.snapshot.streamed&&job.snapshot.stage!="complete"&&job.snapshot.stage!="validate-context"&&job.snapshot.revision!=s.knowledge.revision{
  job.snapshot=new_snapshot(s,memory);
 }
 let mut work=0u64;let live=s.evidence.roots().collect::<BTreeSet<_>>();
 let current=if job.snapshot.streamed||matches!(job.snapshot.stage.as_str(),"validate-context"|"complete"){BTreeMap::new()}else{s.knowledge.bases.iter().map(|f|(f.id.as_str(),f)).collect::<BTreeMap<_,_>>()};
 while work<maximum&&job.snapshot.stage!="complete"{
  if c.load(Ordering::Acquire){break;}
  if work%64==0&&crate::cognition::workspace::serialized_extent(&job.snapshot)?.saturating_mul(8)>memory{job.state="source-snapshot-memory-deferred".into();break;}
  if job.snapshot.stage=="validate-context"{
   if job.snapshot.validation_revision!=s.knowledge.revision{job.snapshot.validation_revision=s.knowledge.revision.clone();job.snapshot.next=0;job.snapshot.context_pins.clear();}
   if let Some(f)=s.knowledge.bases.get(job.snapshot.next){
    work+=1;job.snapshot.next+=1;
    if !f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.iter().any(|r|job.snapshot.roots.contains(r)){job.snapshot.context_pins.insert(f.id.clone(),fact_pin(f)?);}
    continue;
   }
   let current=context_digest(&job.snapshot.roots,&job.snapshot.context_pins)?;
   if current!=job.snapshot.frozen_context_pin||job.snapshot.pins.iter().any(|(id,pin)|job.snapshot.context_pins.get(id)!=Some(pin)){job.snapshot=new_snapshot(s,memory);return Ok(work);}
   job.snapshot.context_pin=current;job.snapshot.context_pins.clear();job.snapshot.revision=s.knowledge.revision.clone();job.snapshot.stage="complete".into();continue;
  }
  let f=if job.snapshot.next>=job.snapshot.inventory_size{None}else if job.snapshot.streamed{
   s.knowledge.bases.get(job.snapshot.next)
  }else{
   let Some(id)=job.snapshot.inventory.get(job.snapshot.next)else{return Err("E_INTEGRITY: frozen original fact inventory extent".into());};
   let Some(f)=current.get(id.as_str()).copied()else{job.snapshot=new_snapshot(s,memory);return Ok(work.saturating_add(1));};Some(f)
  };
  let Some(f)=f else{
   job.snapshot.next=0;job.snapshot.stage=match job.snapshot.stage.as_str(){
    "labels"=>"direct","direct"=>"context","context"=>{
     let frozen=context_digest(&job.snapshot.roots,&job.snapshot.context_pins)?;
     if job.snapshot.pins.iter().any(|(id,pin)|job.snapshot.context_pins.get(id)!=Some(pin)){job.snapshot=new_snapshot(s,memory);return Ok(work);}
     job.snapshot.frozen_context_pin=frozen.clone();job.snapshot.inventory.clear();job.snapshot.context_pins.clear();
     if job.snapshot.revision==s.knowledge.revision{job.snapshot.context_pin=frozen;"complete"}
     else{job.snapshot.validation_revision=s.knowledge.revision.clone();"validate-context"}
    },_=>return Err("E_STATE: native concept evolution source indexing".into())
   }.into();continue;
  };
  job.snapshot.next+=1;work+=1;
  if job.snapshot.stage=="context"&&!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.iter().any(|r|job.snapshot.roots.contains(r)){
   job.snapshot.context_pins.insert(f.id.clone(),fact_pin(f)?);
  }
  if !admitted(f,s,&live){continue;}
  let keep=match job.snapshot.stage.as_str(){
   "labels"=>{if member_atom(&f.atom,&job.gap.class){job.snapshot.names.insert(f.atom.arguments[0].as_str().unwrap_or("").into());true}else{false}},
   "direct"=>mentions_entity(&f.atom,&job.snapshot.names),
   "context"=>f.sources.iter().all(|r|job.snapshot.roots.contains(r)),
   _=>false,
  };
  if keep{if job.snapshot.stage!="context"{job.snapshot.roots.extend(f.sources.iter().cloned());}job.snapshot.pins.insert(f.id.clone(),fact_pin(f)?);}
 }
 Ok(work)
}
fn context_digest(roots:&BTreeSet<String>,pins:&BTreeMap<String,String>)->Result<String,String>{
 digest("control.relational-concept-complete-original-source-context",&json!([roots,pins]))
}

fn selected<'a>(job:&mut Job,s:&'a Interaction)->Result<Option<Vec<&'a Fact>>,String>{
 let live=s.evidence.roots().collect::<BTreeSet<_>>();
 let mut facts=BTreeMap::new();for f in s.knowledge.bases.iter(){if job.snapshot.pins.contains_key(&f.id){facts.insert(f.id.as_str(),f);}}
 if facts.len()!=job.snapshot.pins.len(){return Ok(None);}
 for f in facts.values(){if !admitted(f,s,&live){return Ok(None);}}
 if job.snapshot.revision!=s.knowledge.revision||job.snapshot.latest_validated_time!=s.time{
  if scope_pin(s,&job.snapshot.roots)?!=job.snapshot.context_pin{return Ok(None);}
  for(id,pin)in &job.snapshot.pins{let f=facts[id.as_str()];if !admitted(f,s,&live)||fact_pin(f)?!=*pin{return Ok(None);}}
  job.snapshot.revision=s.knowledge.revision.clone();job.snapshot.latest_validated_time=s.time;
 }
 Ok(Some(facts.into_values().collect()))
}
fn plan(job:&Job,source_content:&BTreeMap<String,BTreeSet<String>>)->inductive_search::EvolutionPartitionPlan{
 let fit_only=job.gap.prior_roots.union(&job.consumed_roots).cloned().collect::<BTreeSet<_>>();
 let mut known=job.consumed_content.clone();let mut complete=true;let mut pins=BTreeMap::new();
 for root in fit_only.iter().chain(job.snapshot.roots.iter()){
  if let Some(values)=source_content.get(root).filter(|v|!v.is_empty()){if fit_only.contains(root){known.extend(values.iter().cloned());}pins.insert(root.clone(),values.clone());}
  else if fit_only.contains(root){complete=false;}
 }
 inductive_search::EvolutionPartitionPlan{fit_only_roots:fit_only,known_prior_content:known,source_content:pins,prior_content_complete:complete}
}
/// Run a real native source-gap correction, but leave the ordinary
/// owner's response, observed facts, and incumbent hypotheses unchanged.
pub(super) fn observe(s:&mut Interaction,budget:u64,c:&AtomicBool)->Result<(),String>{
 if budget==0||s.phase!="done"||!registered_utterance(&s.source)||c.load(Ordering::Acquire){return Ok(());}
 let gaps=gaps(s)?;if gaps.is_empty(){if let Some(row)=s.discourse.as_object_mut(){row.remove(FIELD);}return Ok(());}let canonical=canonical(s)?;
 let old=s.discourse[FIELD].as_object().cloned().unwrap_or_default();let mut jobs=BTreeMap::<String,Job>::new();
 for(key,gap)in gaps{let prior=old.get(&key).and_then(unpack).filter(|j|j.project==project(s));
  let job=if prior.as_ref().is_some_and(|j|j.gap.id==gap.id){let mut previous=prior.unwrap();previous.gap=gap;previous}else{new_job(gap,s,prior)};jobs.insert(key,job);}
 let mut order=jobs.keys().cloned().collect::<Vec<_>>();order.sort_by_key(|key|jobs[key].last_turn);
 let total=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};
 let resident=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_sub(crate::cognition::workspace::serialized_extent(&s.discourse[FIELD])?.saturating_mul(8));
 let memory=total.saturating_sub(resident);if memory==0{return Ok(());}
 let mut minimal=0u64;for job in jobs.values(){let mut compact=job.clone();retire_attempt(&mut compact);compact.last_receipt=Value::Null;minimal=minimal.saturating_add(crate::cognition::workspace::serialized_extent(&compact)?.saturating_mul(8));}
 if minimal>memory{return Ok(());}
 let mut work=0u64;let mut receipt=None;
 for key in order{
  let Some(job)=jobs.get_mut(&key)else{continue;};if c.load(Ordering::Acquire)||work>=budget{break;}
  let sha=canonical.get(&job.gap.source).filter(|p|p.len()==1).and_then(|p|p.first()).cloned();let Some(sha)=sha else{job.state="awaiting-original-correction-source-identity".into();continue;};
  if !job.source_sha.is_empty()&&job.source_sha!=sha{retire_attempt(job);job.last_revision=String::new();}
  job.source_sha=sha;
  let known_content=content_pin(job,&canonical);
  if job.snapshot.stage.is_empty()&&job.last_revision==s.knowledge.revision&&job.last_content_pin==known_content{continue;}
  job.last_turn=s.turn;work=work.saturating_add(scan(job,s,budget.saturating_sub(work),memory,c)?);
  if job.snapshot.stage!="complete"||job.snapshot.context_pin.is_empty(){job.state="indexing-current-original-source-cohort".into();receipt=Some(json!({"actualGapIdentity":job.gap.id,"state":job.state,"actualOriginalFactsIndexed":job.snapshot.pins.len()}));break;}
  let label_pin=hash(&json!(job.snapshot.pins));job.last_relevant_roots=job.snapshot.roots.clone();
  let known_content=content_pin(job,&canonical);
  if job.plan.is_none(){
   if job.last_class_pin==label_pin&&job.last_content_pin==known_content&&job.state!="original-source-cohort-changed-reconstruct"{
    job.last_revision=s.knowledge.revision.clone();job.snapshot=Snapshot::default();continue;
   }
   let frozen=plan(job,&canonical);
   if !frozen.prior_content_complete{job.state="awaiting-prior-original-source-content-identity".into();job.last_class_pin=label_pin;job.last_revision=s.knowledge.revision.clone();job.last_content_pin=content_pin(job,&canonical);job.snapshot=Snapshot::default();continue;}
   job.plan=Some(frozen);
  }
  let Some(facts)=selected(job,s)?else{retire_attempt(job);job.state="original-source-cohort-changed-reconstruct".into();job.last_revision=String::new();continue;};
  let frozen=job.plan.as_ref().unwrap();
  if frozen.source_content.iter().any(|(r,p)|canonical.get(r).is_some_and(|now|!p.is_subset(now)))||
     job.gap.prior_roots.iter().any(|r|job.snapshot.roots.contains(r)&&!frozen.fit_only_roots.contains(r)){
   retire_attempt(job);job.state="original-source-cohort-changed-reconstruct".into();job.last_revision=String::new();continue;
  }
  let scope=digest("control.native-concept-evolution-frozen-cohort",&json!([job.gap.id,job.project,job.gap.class,job.snapshot.pins,job.snapshot.context_pin,frozen,job.snapshot.time,job.source_sha]))?;
  let grant=budget.saturating_sub(work);if grant==0{break;}
  let result=inductive_search::evolve_step(s,&job.gap.class,&job.gap.source,&job.source_sha,&scope,&job.cursor,&facts,frozen,grant,memory,c)?;
  work=work.saturating_add(result.work);job.last_receipt=result.receipt.clone();job.cursor=result.continuation;
  // Only a genuinely attempted frozen cohort becomes historical fitting
  // evidence. A one-sided waiting cohort can acquire its counterpart
  // later without contaminating its still-unopened held partition.
  if result.receipt["actualNativeResourceBlocker"]["actualNoChallengerFittingAttempted"]!=true&&
     matches!(result.receipt["actualCurrentNativeEvolutionStage"].as_str(),Some("search"|"assessment"|"relational"|"alternative-definitions"|"done")){
   job.active_roots.extend(strings(&result.receipt["actualFitSourceRoots"]));job.active_roots.extend(strings(&result.receipt["actualNewHeldSourceRoots"]));
   for root in &job.active_roots{if let Some(pins)=frozen.source_content.get(root){job.active_content.extend(pins.iter().cloned());}}
  }
  if result.complete{
   if let Some(mut record)=result.record{
    record["actualNativeEvolutionGapIdentity"]=json!(job.gap.id);record["actualEarlierOriginalDefinitionsAvailableForCompetition"]=json!(job.gap.prior_definitions);
    record["actualIndependentObservedCorrectionWitnessDigests"]=json!(job.gap.feedback_pins);record["actualPriorIncumbentNotReplacedByThisChallenger"]=json!(true);
    let id=digest("control.native-concept-evolution-retained-candidate",&json!([job.gap.id,scope]))?;
    let old_catalog=&s.discourse[CATALOG];let mut catalog=old_catalog.as_object().cloned().unwrap_or_default();catalog.entry(id).or_insert(record);
    let total=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};
    let resident=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_sub(crate::cognition::workspace::serialized_extent(old_catalog)?.saturating_mul(8));
    let needed=resident.saturating_add(crate::cognition::workspace::serialized_extent(&catalog)?.saturating_mul(8));
    if needed<=total{
     s.discourse[CATALOG]=json!(catalog);job.state="new-qualified-challenger-awaiting-cumulative-competition".into();job.last_receipt["actualNewChallengerRetained"]=json!(true);retire_attempt(job);job.last_class_pin=label_pin;job.last_revision=s.knowledge.revision.clone();job.last_content_pin=content_pin(job,&canonical);
    }else{
     // Preserve the already completed exact native search cursor; next
     // grant only needs to reopen its record, never repeat construction.
     job.state="qualified-challenger-retention-deferred".into();job.last_receipt["actualRetainedCandidateResourceBoundary"]=json!({"minimumMemoryBytes":needed,"actualNewChallengerRetained":false});
    }
   }else{job.state=if result.receipt["actualNativeResourceBlocker"]["actualNoChallengerFittingAttempted"]==true{"awaiting-fresh-contrasting-source-cohort".into()}else{"frozen-challenger-not-independently-qualified".into()};
    retire_attempt(job);job.last_class_pin=label_pin;job.last_revision=s.knowledge.revision.clone();job.last_content_pin=content_pin(job,&canonical);}
  }else{job.state="native-gap-driven-challenger-construction".into();}
  receipt=Some(json!({"actualGapIdentity":job.gap.id,"state":job.state,"actualNativeSourceEvolutionReceipt":job.last_receipt,"actualPriorIncumbentPreserved":true,"externalEffectsAuthorized":false}));break;
 }
 // Retain every consumed original source lineage before optional bulky
 // search cursors. Resource deferral can delay acquisition, never make an
 // already used held source appear new again.
 let resident=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_sub(crate::cognition::workspace::serialized_extent(&s.discourse[FIELD])?.saturating_mul(8));
 let memory=total.saturating_sub(resident);
 let mut persisted=serde_json::Map::new();let mut retained=0u64;let mut sizes=BTreeMap::<String,u64>::new();
 for(key,job)in &jobs{let mut compact=job.clone();if !compact.snapshot.stage.is_empty()||!compact.cursor.is_null()||compact.plan.is_some(){
   retire_attempt(&mut compact);compact.state="source-evolution-cursor-deferred".into();compact.last_revision=String::new();compact.last_class_pin=String::new();
  }
  compact.last_receipt=json!({"actualOriginalConsumedSourceLineageRetained":true,"actualWorkingCursorDeferred":true});
  let row=pack(&compact)?;let cost=crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8);retained=retained.saturating_add(cost);sizes.insert(key.clone(),cost);persisted.insert(key.clone(),row);
 }
 let mut order=jobs.keys().cloned().collect::<Vec<_>>();order.sort_by_key(|key|std::cmp::Reverse(jobs[key].last_turn));
 // Source dependency manifests are mandatory. If resources have shrunk
 // below even these compact records, keep them and stop new work until
 // admission increases; the host's normal memory accounting sees the
 // exact retained extent. No scope can silently lose its used-source set.
 for key in order{let row=pack(&jobs[&key])?;let cost=crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8);let without=retained.saturating_sub(sizes[&key]);if without.saturating_add(cost)<=memory{retained=without.saturating_add(cost);persisted.insert(key,row);}}

 s.discourse[FIELD]=Value::Object(persisted);s.total_work=s.total_work.saturating_add(work);
 if let Some(mut r)=receipt{r["actualOriginalInteractionPreserved"]=json!(true);if s.answers.is_object(){s.answers["nativeConceptSelfDevelopment"]=r;}}
 Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();for job in s.discourse[FIELD].as_object().into_iter().flatten().filter_map(|(_,r)|unpack(r)){out.insert(job.gap.source);out.extend(job.gap.prior_roots);out.extend(job.consumed_roots);out.extend(job.active_roots);out.extend(job.snapshot.roots);}out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let rows=s.discourse[FIELD].as_object().into_iter().flatten().filter(|(_,r)|unpack(r).is_some_and(|j|!removed.contains(&j.gap.source)&&j.gap.prior_roots.is_disjoint(removed)&&j.consumed_roots.is_disjoint(removed)&&j.active_roots.is_disjoint(removed)&&j.snapshot.roots.is_disjoint(removed))).map(|(k,r)|(k.clone(),r.clone())).collect::<serde_json::Map<_,_>>();
 if rows.is_empty(){Value::Null}else{Value::Object(rows)}
}
