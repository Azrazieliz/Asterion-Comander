//! Native multilingual verbal composition over proof-backed original meaning.
//! Surface candidates are generated from independently acquired source
//! function-word inventory, then decoded as one complete graph. Each clause
//! is projected from the *combined* parse, not re-read in isolation to evade
//! role, negation, or connective-scope failures.
use super::*;
#[path="multilingual_discourse/group.rs"] mod group;
pub(super) use group::{compose_group,compose_tree,TreeNode,GroupResult};
#[derive(Clone,Copy,PartialEq,Eq)]pub(super) enum Relation{All,Any,Conditional,Explanation,Contrast,Before,After,Overlap}
impl Relation{
 fn label(self)->&'static str{match self{Self::All=>"conjunction",Self::Any=>"disjunction",Self::Conditional=>"conditional-trigger",Self::Explanation=>"logical-proof-explanation",Self::Contrast=>"reported-contrast",Self::Before=>"main-before-subordinate",Self::After=>"subordinate-before-main",Self::Overlap=>"temporal-overlap"}}
 fn coordination(self)->bool{matches!(self,Self::All|Self::Any)}
 fn subordinate(self)->&'static str{if self==Self::Explanation{"subordinate-reported-explanation"}else{self.label()}}
 fn marker(self,language:&str,n:&Value)->bool{if self.coordination(){composed_scope::original_operator(language,n)==Some(if self==Self::All{"all"}else{"any"})}else{control_language_structure::conceptual_roles::subordinate_marker_candidates(language,n,false)==vec![self.subordinate()]}}
}
#[derive(Clone)]struct Clause{surface:String,atom:Atom,receipt:Value}
/// Exact current semantic leaf and acquired target grammar are separate
/// from structural wording or an attributed original source quotation.
pub(super) fn qualified_leaf_replay(row:&Value,atom:&Atom)->bool{
 if row["meaning"]["atoms"]!=json!([atom])||row["actualSourceLanguageFallback"]==true||row["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true||!(row["exactSemanticReplay"]==true||row["exactRoleAndPolarityReplay"]==true&&row["speechForcePreserved"]==true){return false;}
 let canonical=&row["meaning"]["atoms"][0];let target=row.get("actualReplayedSurfaceAtom").or_else(||row.get("realizedTargetAtom")).unwrap_or(canonical);
 if target!=canonical&&(row["originalSemanticScopePreserved"]!=true||!row["independentlyQualifiedSourceRoleMapping"].is_object()&&!row["ownerQualifiedLocalSourceRoleMapping"].is_object()&&!row["actualQualifiedCurrentClassCorrectionSurface"].is_object()){return false;}
 decode::<Atom>(target,"exact native target leaf replay").is_ok_and(|target|target.validate(true).is_ok())&&row["text"].as_str().is_some_and(|text|!text.trim().is_empty())
}
impl Clause{
 fn from_replay(row:&Value)->Option<Self>{let canonical=&row["meaning"]["atoms"][0];let target=row.get("actualReplayedSurfaceAtom").or_else(||row.get("realizedTargetAtom")).unwrap_or(canonical);let atom=decode::<Atom>(target,"actual target verbal proposition").ok()?;atom.validate(true).ok()?;if row["meaning"]["atoms"].as_array()?.len()!=1||row["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true||!(row["exactSemanticReplay"]==true||row["exactRoleAndPolarityReplay"]==true&&row["speechForcePreserved"]==true){return None;}if target!=canonical&&(row["originalSemanticScopePreserved"]!=true||!row["independentlyQualifiedSourceRoleMapping"].is_object()&&!row["ownerQualifiedLocalSourceRoleMapping"].is_object()&&!row["actualQualifiedCurrentClassCorrectionSurface"].is_object()){return None;}let text=row["text"].as_str()?.trim_end_matches(['.','!','?','。','！','？']).trim();if text.is_empty(){return None;}Some(Self{surface:text.into(),atom,receipt:row.clone()})}
 fn variants(&self,subordinate:bool)->Vec<String>{let mut out=vec![self.surface.clone()];if !subordinate{return out;}
  // Search a second exact token order in addition to the observed order.
  // This is a permutation of the exact source-replayed finite predicate and
  // other role spans; a grammar, not this proposal, decides admissibility.
  let p=&self.receipt["sourceSurfaceEvidence"]["sourcePredicateSpan"];if let Some((a,b))=p[0].as_u64().zip(p[1].as_u64()).and_then(|(a,b)|Some((usize::try_from(a).ok()?,usize::try_from(b).ok()?))){if a<b&&b<self.surface.len(){if let(Some(prefix),Some(predicate),Some(suffix))=(self.surface.get(..a),self.surface.get(a..b),self.surface.get(b..)){let candidate=[prefix.trim(),suffix.trim(),predicate].into_iter().filter(|v|!v.is_empty()).collect::<Vec<_>>().join(" ");if candidate!=self.surface{out.push(candidate);}}}}
  out
 }
}
#[derive(Clone)]struct Candidate{text:String,main:[usize;2],sub:[usize;2],marker:[usize;2]}
fn proposal(language:&str,main:&str,sub:&str,marker:&str,front:bool,coordinate:bool)->Candidate{
 let sep=if language=="ja"{""}else{" "};let punctuation=if language=="ja"{"。"}else{"."};let comma=if language=="ja"{"、"}else{", "};let mut text=String::new();
 let mut emit=|v:&str|{let a=text.len();text.push_str(v);[a,text.len()]};
 let (main_span,sub_span,marker_span)=if front{let p=emit(marker);emit(sep);let s=emit(sub);emit(comma);let m=emit(main);(m,s,p)}else{let m=emit(main);emit(if coordinate{sep}else{comma});let p=emit(marker);emit(sep);let s=emit(sub);(m,s,p)};emit(punctuation);
 Candidate{text,main:main_span,sub:sub_span,marker:marker_span}
}
fn span(n:&Value)->Option<[usize;2]>{Some([usize::try_from(n["byteSpan"][0].as_u64()?).ok()?,usize::try_from(n["byteSpan"][1].as_u64()?).ok()?])}
fn inside(n:&Value,range:[usize;2])->bool{span(n).is_some_and(|[a,b]|range[0]<=a&&a<b&&b<=range[1])}
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn root_for(nodes:&[Value],range:[usize;2])->Option<u64>{let ids=nodes.iter().filter(|n|inside(n,range)).filter_map(id).collect::<BTreeSet<_>>();let roots=nodes.iter().filter(|n|inside(n,range)&&!ids.contains(&n["head"].as_u64().unwrap_or(0))&&n["partOfSpeech"]!="PUNCT").filter_map(id).collect::<Vec<_>>();if let [head]=roots.as_slice(){Some(*head)}else{None}}
fn projected(graph:&Value,range:[usize;2],root:u64)->Option<Value>{let nodes=graph["tokens"].as_array()?;let mut selected=Vec::new();let ids=nodes.iter().filter(|n|inside(n,range)).filter_map(id).collect::<BTreeSet<_>>();
 for n in nodes.iter().filter(|n|inside(n,range)){
  let mut token=n.clone();let [a,b]=span(n)?;token["byteSpan"]=json!([a-range[0],b-range[0]]);let at=id(n)?;if at==root{token["head"]=json!(0);token["relation"]=json!("root");}else if !ids.contains(&n["head"].as_u64()?){return None;}selected.push(token);
 }
 Some(json!({"tokens":selected,"root":root,"frames":[]}))
}
fn clause_readings(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,text:&str,graph:&Value,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut rows=foreign_roles::derive_force(s,text,&pack.model.language,pack,graph,0,false);
 if graph["tokens"].as_array().is_some_and(|tokens|tokens.iter().any(|r|r["head"]==0&&matches!(r["partOfSpeech"].as_str(),Some("NOUN"|"ADJ")))){
  let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
  rows.extend(interlingual_class::derive_text(s,text,&pack.model.language,pack,graph,&mut bank,c)?);
 }
 Ok(rows)
}
fn replay_clause(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,full:&str,graph:&Value,range:[usize;2],root:u64,expected:&Clause,memory:u64,c:&AtomicBool)->Option<Value>{
 let text=full.get(range[0]..range[1])?;let projected=projected(graph,range,root)?;
 let rows=clause_readings(s,pack,text,&projected,memory,c).ok()?;
 if rows.is_empty()||rows.iter().any(|r|r["meaning"]["atoms"]!=json!([expected.atom])){return None;}
 let evidence=rows[0].get("sourceEvidence").unwrap_or(&rows[0]["meaning"]["originalForeignClassEvidence"]);
 Some(json!({"exactGeneratedClauseSpan":range,"actualReplayedTargetAtom":expected.atom,"actualCombinedGraphClauseRoot":root,"actualClauseReplayEvidence":evidence,"actualIndependentStandaloneReplay":expected.receipt}))
}
fn verify(s:&Interaction,pack:&control_language_structure::multilingual_pack::Pack,q:&Candidate,graph:&Value,main:&Clause,sub:&Clause,relation:Relation,memory:u64,c:&AtomicBool)->Option<Value>{
 let nodes=graph["tokens"].as_array()?;let marker=nodes.iter().filter(|n|span(n)==Some(q.marker)).collect::<Vec<_>>();let [marker]=marker.as_slice()else{return None;};if !relation.marker(&pack.model.language,marker){return None;}
 let m=root_for(nodes,q.main)?;let n=root_for(nodes,q.sub)?;if m==n||marker["head"].as_u64()!=Some(n){return None;}
 let main_root=nodes.iter().find(|r|id(r)==Some(m))?;let sub_root=nodes.iter().find(|r|id(r)==Some(n))?;
 if main_root["head"]!=0||sub_root["head"].as_u64()!=Some(m)||sub_root["relation"].as_str()?.split(':').next()!=Some(if relation.coordination(){"conj"}else{"advcl"}){return None;}
 // No content token can escape the two independently replayed clauses and
 // the single checked operator. A punctuation token alone carries no new
 // semantic role, and any extra operator child disqualifies this reading.
 if nodes.iter().any(|v|v["partOfSpeech"]!="PUNCT"&&!inside(v,q.main)&&!inside(v,q.sub)&&span(v)!=Some(q.marker))||nodes.iter().any(|v|v["head"].as_u64()==id(marker)&&v["partOfSpeech"]!="PUNCT"){return None;}
 let a=replay_clause(s,pack,&q.text,graph,q.main,m,main,memory,c)?;let b=replay_clause(s,pack,&q.text,graph,q.sub,n,sub,memory,c)?;
 Some(json!({"actualCombinedStructuralReplay":graph,"actualMainClause":a,"actualSubordinateClause":b,"actualSourceOperator":marker,"actualSemanticOperator":relation.label(),"exactCompleteClauseCoverage":true,"originalPolarityAndParticipantBindingsPreserved":true}))
}
/// Realize a relation only after the caller supplies the actual independently
/// checked source/proof relation. Candidate connective forms are acquired
/// source words and their grammatical scope is verified in the final text.
pub(super) fn compose(s:&Interaction,left:&Value,right:&Value,relation:Relation,witness:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !matches!(s.language.as_str(),"fr"|"de")||!witness.is_object()||grant["work"].as_u64().unwrap_or(0)<128{return Ok(None);}
 let(Some(main),Some(sub))=(Clause::from_replay(left),Clause::from_replay(right))else{return Ok(None);};if main.atom==sub.atom||relation==Relation::All&&main.atom.opposite()==sub.atom{return Ok(None);}
 let _independent_surface_scope=control_language_structure::joint_structure::qualified_role_scope("",vec![]);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let pack=match control_language_structure::multilingual_pack::get(&s.language,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let inventory=control_language_structure::discourse_function_inventory::forms(&pack.model,c)?;let markers=inventory.iter().filter(|v|{let mut n=(**v).clone();n["relation"]=json!(if relation.coordination(){"cc"}else{"mark"});relation.marker(&s.language,&n)}).collect::<Vec<_>>();
 let mut attempts=0u64;let maximum=grant["work"].as_u64().unwrap_or(0)/128;for marker in markers{let Some(form)=marker["surface"].as_str()else{continue;};for subordinate in sub.variants(!relation.coordination()){
  for front in [false,true]{if relation.coordination()&&front{continue;}if attempts>=maximum{return Ok(None);}if c.load(Ordering::Acquire){return Err("E_CANCELLED: native multilingual discourse composition".into());}attempts+=1;
   let q=proposal(&s.language,&main.surface,&subordinate,form,front,relation.coordination());let graph=match control_language_structure::analyze(&pack.model,&q.text,memory/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
   let Some(proof)=verify(s,pack,&q,&graph,&main,&sub,relation,memory/2,c)else{continue;};
   let decisive=graph["tokens"].as_array().is_some_and(|tokens|tokens.iter().filter(|n|matches!(n["relation"].as_str(),Some("root"|"nsubj"|"obj"|"obl"|"obl:arg"|"advcl"|"conj"|"mark"|"cc"))).all(|n|n["decisionMargin"].as_i64().unwrap_or(0)>256));
   let mut alternative_receipts=Vec::new();if !decisive{
    // Use at most one bounded competing structural lattice for an otherwise
    // exact generated candidate. Any alternative complete clause reading
    // with different argument/polarity/scope rejects the composition.
    let lattice=match control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&q.text,4,4,memory/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
    for row in lattice["hypotheses"].as_array().into_iter().flatten(){let other=&row["graph"];let Some(tokens)=other["tokens"].as_array()else{continue;};let(Some(m),Some(n))=(root_for(tokens,q.main),root_for(tokens,q.sub))else{continue;};let(Some(a),Some(b))=(projected(other,q.main,m),projected(other,q.sub,n))else{continue;};
     let x=clause_readings(s,pack,q.text.get(q.main[0]..q.main[1]).unwrap_or(""),&a,memory/2,c)?;let y=clause_readings(s,pack,q.text.get(q.sub[0]..q.sub[1]).unwrap_or(""),&b,memory/2,c)?;if x.is_empty()||y.is_empty(){continue;}
     let Some(alternative)=verify(s,pack,&q,other,&main,&sub,relation,memory/2,c)else{return Ok(None);};alternative_receipts.push(alternative);
    }
   }
   return Ok(Some(json!({"schema":"asterion.control.native-multilingual-composed-discourse/1","text":q.text,"actualOriginalRelationProof":witness,"actualSourceAcquiredConnective":marker,"actualNativeScopeReplay":proof,"actualDecisiveStructuralMargins":decisive,"independentBoundedCompleteAlternativeReplays":alternative_receipts,"actualLanguageModelRevision":pack.model.revision,"actualSurfaceCandidatesAttempted":attempts,"allOriginalSemanticClausesPreserved":true,"logicalRelationNotPhysicalCausalIdentification":true,"externalModel":false})));
  }
 }}Ok(None)
}
