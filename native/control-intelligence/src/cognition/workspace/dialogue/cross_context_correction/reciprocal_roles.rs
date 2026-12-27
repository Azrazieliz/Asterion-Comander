//! Source-qualified reciprocal relational interpretation. English is a
//! lexical concept bridge, not the privileged language of a proposition.
//! Each side retains its original native role and competing meanings.
use super::*;
fn relation(p:&str)->Option<(&str,&str)>{match p.split_once(':'){Some((l,w))if matches!(l,"fr"|"de"|"ja")&&!w.is_empty()&&!w.contains(':')=>Some((l,w)),None if !p.is_empty()&&p!="be"=>Some(("en",p)),_=>None}}
fn reciprocal(a:&Atom,b:&Atom)->bool{relation(&a.predicate).zip(relation(&b.predicate)).is_some_and(|((l,_),(r,_))|r!="en"&&l!=r)&&a.arguments.len()==2&&b.arguments.len()==2}
struct Resolver{inter:control_language_structure::interlingual_bank::Bank,english:control_language_structure::lexical_knowledge::Bank,memory:u64,work:u64,used:u64,relations:BTreeMap<(String,String),Vec<Value>>,nominals:BTreeMap<(String,String,String,String),Option<Value>>}
impl Resolver{
 fn new(grant:&Value)->Result<Self,String>{let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Err("E_RESOURCE: reciprocal original role evidence".into());}Ok(Self{inter:control_language_structure::interlingual_bank::Bank::new(memory/2),english:control_language_structure::lexical_knowledge::Bank::new(memory/4),memory,work:grant["work"].as_u64().unwrap_or(0),used:0,relations:BTreeMap::new(),nominals:BTreeMap::new()})}
 fn spend(&mut self,c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: reciprocal source role alternatives".into());}if self.work==0{return Err("E_RESOURCE: reciprocal source role alternatives remain".into());}self.work-=1;Ok(())}
 fn admit(&mut self,v:&Value)->Result<(),String>{self.used=self.used.saturating_add(crate::cognition::workspace::serialized_extent(v)?.saturating_mul(8));if self.used>self.memory/4{return Err("E_RESOURCE: reciprocal original role evidence remains unadmitted".into());}Ok(())}
 fn relation_witnesses(&mut self,a:&str,b:&str,c:&AtomicBool)->Result<Vec<Value>,String>{let key=(a.to_owned(),b.to_owned());if let Some(v)=self.relations.get(&key){return Ok(v.clone());}self.spend(c)?;
  let Some(((l,x),(r,y)))=relation(a).zip(relation(b))else{return Ok(vec![]);};let right=self.inter.english_senses(r,y,Some("VERB"),c)?;let left=if l=="en"{vec![]}else{self.inter.english_senses(l,x,Some("VERB"),c)?};let mut rows=vec![];
  for rw in &right{let Some(concept)=rw["englishSourceSynset"].as_str()else{continue;};let ls=if l=="en"{vec![Value::Null]}else{left.iter().filter(|v|v["englishSourceSynset"]==concept).cloned().collect::<Vec<_>>()};if ls.is_empty(){continue;}
   for lw in ls{let members=if l=="en"{vec![x.to_owned()]}else{marker_members(rw)};let mut unique=BTreeSet::new();for member in members{if !unique.insert(member.clone()){continue;}self.spend(c)?;let Some(role)=super::super::interlingual_dialogue::english_role_witness(&mut self.english,&member,concept,c)?else{continue;};
    let prior=independent_parallel_roles(r,y,&member,self.memory/4)?;let current=if l=="en"{Some(json!({"actualNativeEnglishOriginalRole":role}))}else{independent_parallel_roles(l,x,&member,self.memory/4)?};
    let row=json!({"actualOriginalCurrentPredicate":a,"actualOriginalPriorPredicate":b,"actualSharedOriginalConceptId":concept,"actualCurrentOriginalLexicalWitness":lw,"actualPriorOriginalLexicalWitness":rw,"actualNativeConceptRoleWitness":role,"actualCurrentIndependentRoleEvidence":current,"actualPriorIndependentRoleEvidence":prior,"actualIndependentSameRoleOrientation":current.is_some()&&prior.is_some(),"universalBilingualRoleMappingNotEstablished":true});self.admit(&row)?;rows.push(row);
   }}
  }
  self.relations.insert(key,rows.clone());Ok(rows)
 }
 fn nominal(&mut self,l:&str,r:&str,a:&str,b:&str,c:&AtomicBool)->Result<Option<Value>,String>{let key=(l.into(),r.into(),a.into(),b.into());if let Some(v)=self.nominals.get(&key){return Ok(v.clone());}self.spend(c)?;let value=if l=="en"{nominal_alignment::project_between(r,l,b,a,&mut self.inter,&mut self.english,c)?}else{nominal_alignment::project_between(l,r,a,b,&mut self.inter,&mut self.english,c)?};if let Some(row)=&value{self.admit(row)?;}self.nominals.insert(key,value.clone());Ok(value)}
 fn candidate(&mut self,current:&Atom,prior:&Atom,c:&AtomicBool)->Result<Option<Value>,String>{if !reciprocal(current,prior){return Ok(None);}self.spend(c)?;let relations=self.relation_witnesses(&current.predicate,&prior.predicate,c)?;if relations.is_empty(){return Ok(None);}
  let ((l,_),(r,_))=relation(&current.predicate).zip(relation(&prior.predicate)).unwrap();let mut nominals=vec![];for (a,b)in current.arguments.iter().zip(&prior.arguments){let(Some(a),Some(b))=(a.as_str(),b.as_str())else{return Ok(None);};let Some(n)=self.nominal(l,r,a,b,c)?else{return Ok(None);};if !head_overlap(&n){return Ok(None);}nominals.push(n);}
  let independent=relations.iter().filter(|v|v["actualIndependentSameRoleOrientation"]==true).filter_map(|v|v["actualSharedOriginalConceptId"].as_str()).collect::<BTreeSet<_>>();let qualified=independent.len()==1&&nominals.iter().all(|n|n["exactSourceLabel"]==true||n["fullLexicalComponentCoverage"]==true&&n["uniqueComponentRoleAlignment"]==true);
  Ok(Some(json!({"actualReciprocalNativeRoleMapping":true,"originalForeignAtom":current,"actualOriginalPriorAtom":prior,"actualCurrentOriginalLanguage":l,"actualPriorOriginalLanguage":r,"actualCompetingSharedRoleConceptWitnesses":relations,"actualOriginalDirectionalNominalRoleWitnesses":nominals,"actualIndependentSourceRoleOrientationAndCompleteNominalScope":qualified,"requiresOwnerConfirmation":!qualified,"universalIdentityNotAsserted":true})))
 }
}
/// All plausible current and opposing tuples participate in ambiguity.
/// No answer polarity or outcome chooses a linguistic identity.
pub(super) fn candidates<'a>(s:&Interaction,current:&Atom,rows:impl IntoIterator<Item=&'a Fact>,grant:&Value,c:&AtomicBool)->Result<Vec<(&'a Fact,Value)>,String>{
 let rows=rows.into_iter().filter(|f|reciprocal(current,&f.atom)).collect::<Vec<_>>();if rows.is_empty(){return Ok(vec![]);}let mut resolver=Resolver::new(grant)?;let mut results=vec![];let mut tuples=BTreeSet::new();let mut seen=BTreeSet::new();
 for f in rows{if !seen.insert(f.id.clone()){continue;}let Some(w)=resolver.candidate(current,&f.atom,c)?else{continue;};tuples.insert(json!([f.atom.predicate,f.atom.arguments]).to_string());if f.atom.negative!=current.negative{resolver.admit(&w)?;results.push((f,w));}}
 // Current owner statements not in the reviewed historical scope still
 // count as possible competing referents; they are never imported.
 for f in s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&reciprocal(current,&f.atom)){if !seen.insert(f.id.clone()){continue;}if resolver.candidate(current,&f.atom,c)?.is_some(){tuples.insert(json!([f.atom.predicate,f.atom.arguments]).to_string());}}
 let unique=tuples.len()==1;for(_,w)in &mut results{w["actualCompleteReciprocalTupleSearch"]=json!(true);w["actualUniqueOriginalRetainedRelationTuple"]=json!(unique);w["requiresOwnerConfirmation"]=json!(!unique||w["actualIndependentSourceRoleOrientationAndCompleteNominalScope"]!=true);}
 Ok(results)
}
pub(super) fn local(s:&Interaction,current:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{Ok(candidates(s,current,s.knowledge.bases.iter().filter(|f|owner_target(f,s)),grant,c)?.into_iter().map(|(f,w)|json!({"priorFactId":f.id,"priorAtom":f.atom,"priorSources":f.sources,"replacementAtom":f.atom.opposite(),"sourceDisjointValidated":w["requiresOwnerConfirmation"]==false,"sourceLexicalMapping":w})).collect())}
