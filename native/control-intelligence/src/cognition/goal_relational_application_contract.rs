//! Applicability learned from the actual independently executed source
//! relation interface, not from a developer's predicate dictionary.
//! Slots preserve structural type and co-reference across the WHOLE case;
//! no originally observed entity values or outcome labels are retained.
use crate::cognition::{semantic::Atom,engineering};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
fn pin(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn kind(v:&Value)->&'static str{match v{Value::Null=>"null",Value::Bool(_)=>"bool",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"number",Value::String(_)=>"string",Value::Array(_)=>"array",Value::Object(_)=>"object"}}
fn term(v:&Value,slots:&mut BTreeMap<String,usize>)->Value{
 let next=slots.len();let id=*slots.entry(v.to_string()).or_insert(next);
 let children=match v{Value::Array(a)=>json!(a.iter().map(|x|term(x,slots)).collect::<Vec<_>>()),Value::Object(o)=>json!(o.iter().map(|(k,x)|(k.clone(),term(x,slots))).collect::<BTreeMap<_,_>>()),_=>Value::Null};
 json!({"slot":id,"kind":kind(v),"children":children})
}
fn atom(a:&Atom,slots:&mut BTreeMap<String,usize>)->Value{json!({"predicate":a.predicate,"negative":a.negative,"arguments":a.arguments.iter().map(|v|term(v,slots)).collect::<Vec<_>>()})}
/// Only records projected from genuine original signed relation sources
/// qualify. A table coincidentally possessing fields "facts" and "query"
/// cannot silently become a learned world inference.
pub(super) fn profile(case:&engineering::Observation,mapping:&Value,result:&Value)->Value{
 if case.execution_input.is_some()||case.execution_scope.is_some()||!case.output.is_boolean()||!result.get("actual").is_some_and(Value::is_boolean){return Value::Null;}
 let table=std::iter::once(&mapping["evaluationTable"]).chain(mapping["evaluationTables"].as_array().into_iter().flatten()).find(|t|t["sourceId"]==case.source_root&&t["actualOriginalRowProjection"]["kind"]=="exact-original-signed-relation-to-conditional-computation");
 let Some(table)=table else{return Value::Null;};let projection=&table["actualOriginalRowProjection"];
 if projection["outcomePolaritySuppliedAsInput"]!=false||projection["originalOutcomeProjection"]!="positive-polarity-is-true"||mapping["evaluationOutputField"]!=projection["originalTargetPredicate"]{return Value::Null;}
 let Some(roles)=mapping["inputRoles"].as_array().filter(|a|a.len()==2)else{return Value::Null;};
 let Some(f)=roles.iter().find(|r|r["evaluationField"]=="facts").and_then(|r|r["role"].as_str())else{return Value::Null;};
 let Some(q)=roles.iter().find(|r|r["evaluationField"]=="query").and_then(|r|r["role"].as_str())else{return Value::Null;};
 if case.input.as_object().is_none_or(|o|o.len()!=2)||f==q{return Value::Null;}
 let Ok(query)=serde_json::from_value::<Atom>(case.input[q].clone())else{return Value::Null;};
 let Ok(facts)=serde_json::from_value::<Vec<Atom>>(case.input[f].clone())else{return Value::Null;};
 if query.negative||query.validate(true).is_err()||query.predicate!=projection["originalTargetPredicate"].as_str().unwrap_or("")||projection["originalTargetArity"].as_u64()!=Some(query.arguments.len()as u64)||facts.is_empty()||facts.iter().any(|a|a.validate(true).is_err()||a==&query||a==&query.opposite()){return Value::Null;}
 let mut slots=BTreeMap::new();let head=atom(&query,&mut slots);let body=facts.iter().map(|a|atom(a,&mut slots)).collect::<Vec<_>>();
 let profile=json!({"schema":"asterion.control.typed-signed-relational-application/1","query":head,"premises":body,"factRole":f,"queryRole":q,"originalInputDigest":pin(&case.input),"actualHistoricalValuesRetained":false,"actualHistoricalOutcomeValuesRetained":false,"externalEffectsAuthorized":false});
 json!({"digest":pin(&profile),"body":profile})
}
#[derive(Clone,Default)]
pub(in crate::cognition) struct Correspondence{slots:BTreeMap<u64,Value>,reverse:BTreeMap<String,u64>,pub predicates:BTreeMap<String,String>,reverse_predicates:BTreeMap<String,String>}
fn bind_term(t:&Value,v:&Value,m:&mut Correspondence)->bool{
 if t["kind"]!=kind(v){return false;}let Some(slot)=t["slot"].as_u64()else{return false;};let key=v.to_string();
 if m.slots.get(&slot).is_some_and(|x|x!=v)||m.reverse.get(&key).is_some_and(|x|*x!=slot){return false;}
 m.slots.insert(slot,v.clone());m.reverse.insert(key,slot);
 match v{Value::Array(a)=>t["children"].as_array().is_some_and(|b|a.len()==b.len()&&a.iter().zip(b).all(|(v,t)|bind_term(t,v,m))),
 Value::Object(o)=>t["children"].as_object().is_some_and(|b|b.len()==o.len()&&o.iter().all(|(k,v)|b.get(k).is_some_and(|t|bind_term(t,v,m)))),_=>t["children"].is_null()}
}
impl Correspondence{
 pub(in crate::cognition) fn estimated_resident_bytes(&self)->u64{
  self.slots.values().map(|v|v.to_string().len()as u64+64).sum::<u64>()+
  self.reverse.keys().map(|k|k.len()as u64+64).sum::<u64>()+
  self.predicates.iter().chain(&self.reverse_predicates).map(|(k,v)|(k.len()+v.len())as u64+64).sum::<u64>()
 }
}
pub(in crate::cognition) fn match_atom(t:&Value,a:&Atom,m:&mut Correspondence)->bool{
 let Some(p)=t["predicate"].as_str()else{return false;};if t["negative"]!=a.negative||m.predicates.get(p).is_some_and(|v|v!=&a.predicate)||m.reverse_predicates.get(&a.predicate).is_some_and(|v|v!=p){return false;}
 m.predicates.insert(p.into(),a.predicate.clone());m.reverse_predicates.insert(a.predicate.clone(),p.into());
 t["arguments"].as_array().is_some_and(|b|b.len()==a.arguments.len()&&b.iter().zip(&a.arguments).all(|(t,v)|bind_term(t,v,m)))
}
pub(in crate::cognition) fn valid(p:&Value)->bool{p["digest"]==pin(&p["body"])&&p["body"]["schema"]=="asterion.control.typed-signed-relational-application/1"&&p["body"]["actualHistoricalValuesRetained"]==false&&p["body"]["actualHistoricalOutcomeValuesRetained"]==false&&p["body"]["externalEffectsAuthorized"]==false}
/// Bind only what the current owner has actually specified. Open roles
/// remain unbound until the admitted current premise graph establishes
/// their original co-reference slots. No Cartesian guesses at values.
fn seed_term(t:&Value,v:&Value,m:&mut Correspondence)->bool{
 if crate::cognition::semantic::variables(v).is_empty(){return bind_term(t,v,m);}
 if crate::cognition::semantic::variable(v).is_some(){return true;}
 if t["kind"]!=kind(v){return false;}
 match v{Value::Array(a)=>t["children"].as_array().is_some_and(|b|a.len()==b.len()&&a.iter().zip(b).all(|(v,t)|seed_term(t,v,m))),
 Value::Object(o)=>t["children"].as_object().is_some_and(|b|b.len()==o.len()&&o.iter().all(|(k,v)|b.get(k).is_some_and(|t|seed_term(t,v,m)))),_=>false}
}
pub(in crate::cognition) fn seed_query(t:&Value,a:&Atom,m:&mut Correspondence)->bool{
 let Some(p)=t["predicate"].as_str()else{return false;};if t["negative"]!=a.negative{return false;}
 m.predicates.insert(p.into(),a.predicate.clone());m.reverse_predicates.insert(a.predicate.clone(),p.into());
 t["arguments"].as_array().is_some_and(|b|b.len()==a.arguments.len()&&b.iter().zip(&a.arguments).all(|(t,v)|seed_term(t,v,m)))
}
fn instantiate_term(t:&Value,m:&mut Correspondence)->Option<Value>{
 let slot=t["slot"].as_u64()?;if let Some(v)=m.slots.get(&slot){return Some(v.clone());}
 let value=match t["kind"].as_str()?{
  "array"=>json!(t["children"].as_array()?.iter().map(|x|instantiate_term(x,m)).collect::<Option<Vec<_>>>()?),
  "object"=>json!(t["children"].as_object()?.iter().map(|(k,x)|Some((k.clone(),instantiate_term(x,m)?))).collect::<Option<BTreeMap<_,_>>>()?),
  _=>return None};
 if !bind_term(t,&value,m){return None;}Some(value)
}
pub(in crate::cognition) fn instantiate_query(t:&Value,original:&Atom,m:&mut Correspondence)->Result<Option<Atom>,()>{
 let arguments=t["arguments"].as_array().ok_or(())?.iter().map(|x|instantiate_term(x,m)).collect::<Option<Vec<_>>>().ok_or(())?;
 let candidate=Atom{predicate:original.predicate.clone(),arguments,negative:original.negative};
 if candidate.validate(true).is_err(){return Err(());}if !crate::cognition::semantic::unify_atom(original,&candidate,&mut crate::cognition::semantic::Bindings::new()).map_err(|_|())?{return Ok(None);}Ok(Some(candidate))
}
/// Reopen a separately observed native transfer scope for cumulative
/// competition. The comparable identity is the *original* source case,
/// not a program's private vocabulary, role mapping or predicted result.
pub(in crate::cognition) fn verified_scope_comparison(w:&Value)->Option<(String,BTreeSet<String>,bool)>{
 fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
 fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
 let mut raw=w.clone();let seal=raw.as_object_mut()?.remove("witnessDigest")?;
 if seal!=pin(&raw)||w["kind"]!="native-executable-outcome"||w["independentQualificationEstablished"]!=true||w["historicalValuesRetained"]!=false||w["externalEffectsAuthorized"]!=false{return None;}
 let e=&w["originalEvidenceReceipt"];let c=&e["actualFreshRelationalApplicationComparison"];let case=&c["actualExactIndependentFreshSourceCase"];let b=&case["body"];let id=case["digest"].as_str().filter(|p|hex(p))?;
 let result=c["actualMatched"].as_bool()?;let fit=pins(&e["constructionContentPins"]);let held=pins(&e["independentHeldContentPins"]);let input=pins(&b["actualOriginalPremiseContentPins"]);let outcome=pins(&b["actualOriginalOutcomeContentPins"]);
 let input_roots=pins(&c["actualCurrentInputSourceRoots"]);let outcome_roots=pins(&c["actualIndependentOutcomeSourceRoots"]);let dependencies=pins(&w["sourceDependencies"]);let witness_pins=pins(&b["actualIndependentOutcomeWitnessDigests"]);
 if input_roots.is_empty()||outcome_roots.is_empty()||!input_roots.is_disjoint(&outcome_roots)||!input_roots.is_subset(&dependencies)||!outcome_roots.is_subset(&dependencies)||witness_pins.is_empty()||!witness_pins.iter().all(|p|hex(p))||pins(&w["originalEvidenceContentPins"])!=fit.union(&held).cloned().collect::<BTreeSet<_>>(){return None;}
 if e["actualComparisonDigest"]!=pin(c)||!valid(&e["actualRelationalApplicationProfile"])||c["actualOnlyScopedTransferComparisonEstablished"]!=true||e["actualCaseComparisonOnlyNotWholeProgramQualification"]!=true||id!=pin(b)||
  b["schema"]!="asterion.control.exact-independent-fresh-native-relational-application/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||
  input.is_empty()||outcome.is_empty()||!input.is_subset(&fit)||outcome!=held||!fit.is_disjoint(&held)||!input.is_disjoint(&outcome)||!fit.iter().chain(&held).all(|p|hex(p))||
  c["actualCurrentInputContentPins"]!=b["actualOriginalPremiseContentPins"]||c["actualIndependentOutcomeContentPins"]!=b["actualOriginalOutcomeContentPins"]||
  c["actualCurrentPremiseFactSnapshotDigest"]!=b["actualOriginalPremiseScopeDigest"]||c["actualCurrentCommonValidityDigest"]!=b["actualOriginalCommonValidityDigest"]||
  !["actualOriginalPremiseScopeDigest","actualOriginalCommonValidityDigest","actualOriginalGroundedQueryIdentity","actualObservedCompleteOutcomeDigest"].iter().all(|k|b[*k].as_str().is_some_and(hex))||
  !["actualCurrentInputDigest","actualCurrentExecutionReceiptDigest","actualCurrentTypedPredicateCorrespondenceDigest"].iter().all(|k|c[*k].as_str().is_some_and(hex))||
  !["actualEvaluatedProgramDigest","actualRetainedPrimaryQualificationWitnessDigest","actualRetainedOriginalCaseWitnessDigest"].iter().all(|k|e[*k].as_str().is_some_and(hex))||pins(&b["actualIndependentOutcomeWitnessDigests"]).is_empty()||
  c["actualIndependentOutcomeWitnessDigests"]!=b["actualIndependentOutcomeWitnessDigests"]||w["epistemicState"]!=(if result{"independently-observed-native-relational-application-comparison"}else{"independently-observed-native-relational-application-counterexample"}){return None;}
 Some((id.into(),held,result))
}
/// Validate exactly the value-free reopening inventory created from the
/// original source dependency partition. Historical Work qualification is
/// separately re-opened and never conferred on the ordinary comparison.
pub(in crate::cognition) fn verified_archive_index(w:&Value)->Option<&Value>{
 let _=verified_scope_comparison(w)?;let e=&w["originalEvidenceReceipt"];let index=&e["actualOrdinaryArchiveReopeningIndex"];let b=&index["body"];let c=&e["actualFreshRelationalApplicationComparison"];
 if index["digest"]!=pin(b)||b["schema"]!="asterion.control.ordinary-comparison-reopening-index/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||
 b["actualOriginalCapsuleArtifactDigest"]!=w["artifactIdentity"]||b["actualExactNativeProgramDigest"]!=e["actualEvaluatedProgramDigest"]{return None;}
 let strings=|v:&Value|v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let root=b["actualHistoricalWorkSourceRoot"].as_str()?;if !root.starts_with("reviewed-work:"){return None;}
 let mut expected=BTreeSet::from([root.to_owned()]);
 for (field,roots,content)in [("actualOriginalPremiseSources","actualCurrentInputSourceRoots","actualCurrentInputContentPins"),("actualIndependentOutcomeSources","actualIndependentOutcomeSourceRoots","actualIndependentOutcomeContentPins")]{
  let rows=b[field].as_array()?;let mut found=BTreeSet::new();let mut pins=BTreeSet::new();
  for r in rows{
   let id=r["sourceRoot"].as_str()?;let revision=r["sourceRevision"].as_str()?;let sha=r["sourceSha256"].as_str()?;
   if !id.starts_with("reviewed-project:")||r["sourceKind"]!="document"||sha.len()!=64||revision.len()!=64||!found.insert(id.to_owned()){return None;}
   let scope=asterion_store::operative::digest("control.explanatory.current-original-document",&json!([id,revision,sha])).ok()?;
   if r["actualOriginalDocumentScopeDigest"]!=scope{return None;}pins.insert(sha.to_owned());
  }
  if found.is_empty()||found!=strings(&c[roots])||pins!=strings(&c[content])||!expected.is_disjoint(&found){return None;}expected.extend(found);
 }
 if expected!=strings(&w["sourceDependencies"]){return None;}
 Some(index)
}
