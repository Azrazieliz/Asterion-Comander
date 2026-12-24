//! Derive fictional event prerequisites/means from ORIGINAL lexical event
//! definitions rather than treating adjacent narrative actions as causal.
//! A user-specified beginning and goal jointly select a source lexical sense
//! which explicitly references the beginning and names a temporal/means
//! intermediate event. Role bindings are new fictional construction.
use super::{Result,StructureModel,lexical_knowledge::Bank};use serde_json::{json,Value};use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Token{form:String,start:usize,end:usize}
fn tokens(text:&str)->Vec<Token>{let mut out=vec![];let mut iter=text.char_indices().peekable();while let Some((a,c))=iter.next(){if !c.is_alphabetic(){continue;}let mut b=a+c.len_utf8();while let Some(&(i,c))=iter.peek(){if c.is_alphabetic()||c=='-'||c=='\''||c=='’'{iter.next();b=i+c.len_utf8();}else{break;}}out.push(Token{form:text[a..b].to_lowercase(),start:a,end:b});}out}
fn lemmas(model:&StructureModel,form:&str)->BTreeSet<String>{let mut set=BTreeSet::from([form.to_lowercase()]);if let Some(space)=&model.semantic{set.extend(space.lemmas(form));}set}
fn original_senses(bank:&mut Bank,lemma:&str,context:&str,cancel:&AtomicBool)->Result<Vec<Value>>{let r=bank.lookup(lemma,Some("VERB"),context,cancel)?;Ok(r["senses"].as_array().cloned().unwrap_or_default())}
fn transitive(row:&Value)->bool{row["lexicalSense"]["subcat"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|s.starts_with("vt"))}
fn definite(object:&str)->String{let mut words=object.split_whitespace();let first=words.next().unwrap_or("");if matches!(first,"a"|"an"){format!("the {}",words.collect::<Vec<_>>().join(" "))}else{object.to_owned()}}
fn role_marker(sense:&Value)->Option<(String,String)>{let members=sense["originalSynset"]["members"].as_array()?;for member in members.iter().filter_map(Value::as_str){let words=member.split_whitespace().collect::<Vec<_>>();if let [verb,prep]=words.as_slice(){if matches!(*prep,"for"|"after"|"at"|"to"|"with")&&verb.chars().all(char::is_alphabetic){return Some(((*verb).into(),(*prep).into()));}}}None}
fn has_word(tokens:&[Token],word:&str)->bool{tokens.iter().any(|t|t.form==word)}
/// Learn a new goal-specific event dependency from original lexical source
/// glosses. Temporal/means markers are semantic operator types; no particular
/// start/goal verb pair is hardcoded or preselected.
pub fn construct(model:&StructureModel,actor:&str,object:&str,start:&str,goal:&str,memory:u64,cancel:&AtomicBool)->Result<Value>{
 if actor.is_empty()||object.is_empty()||start==goal{return Err("E_LANGUAGE: distinct explicit fictional event endpoints".into())};let minimum=super::lexical_knowledge::minimum_verification_memory()?;if memory<minimum{return Err("E_RESOURCE: native fictional lexical event source memory".into());}let mut bank=Bank::new(memory);
 let start_senses=original_senses(&mut bank,start,&format!("{actor} {start} {object}"),cancel)?;let goal_senses=original_senses(&mut bank,goal,&format!("{actor} {goal} {object}"),cancel)?;let mut beginning_aliases=BTreeSet::from([start.to_owned()]);for r in &start_senses{for member in r["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){if member.split_whitespace().count()==1{beginning_aliases.insert(member.into());}}}
 let mut candidates=vec![];for goal_sense in &goal_senses{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native lexical fictional plan".into());}if !transitive(goal_sense){continue;}
  for gloss in goal_sense["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str){let tt=tokens(gloss);let mut prior=vec![];for t in &tt{let ls=lemmas(model,&t.form);let shared=ls.intersection(&beginning_aliases).cloned().collect::<Vec<_>>();if !shared.is_empty(){prior.push(json!({"sourceSurface":t.form,"sourceSpan":[t.start,t.end],"initialEventLemmaCandidates":shared,"exactInitialLemma":ls.contains(start)}));}}
   if prior.is_empty(){continue;}let direct_start=prior.iter().any(|r|r["exactInitialLemma"]==true);
   for (i,t) in tt.iter().enumerate(){if !matches!(t.form.as_str(),"after"|"by"|"through"|"upon"){continue;}let next=tt[i+1..].iter().take(3).find(|v|v.form.ends_with("ing"));let Some(next)=next else{continue;};let ls=lemmas(model,&next.form);
    for intermediate in ls.iter().filter(|v|v.as_str()!=start&&v.as_str()!=goal&&v.chars().all(char::is_alphabetic)){
     let senses=original_senses(&mut bank,intermediate,&format!("{actor} {intermediate} {object}"),cancel)?;for sense in senses.iter().filter(|r|r["lexicalSense"]["lemma"]==intermediate.as_str()&&transitive(r)){
      let gloss_tokens=sense["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(tokens).collect::<Vec<_>>();let pursuit=["try","attempt","seek","locate","discover","establish"].iter().any(|word|has_word(&gloss_tokens,word));
      let mut realized_lemma=intermediate.to_owned();let mut complement=Value::Null;let mut theme=object.to_owned();let mut role_basis="source-transitive-lexical-frame";
      if pursuit{if let Some((verb,prep))=role_marker(sense){realized_lemma=verb;complement=json!(prep);role_basis="source-attested-multiword-goal-role";}}
      // A means expression can introduce a distinct explicitly mentioned
      // part of the user's fictional target rather than incorrectly applying
      // the operation to the entire object. It is an inferred fictional role.
      if matches!(t.form.as_str(),"by"|"through"){if let Some(at)=tt.iter().position(|v|v.start==next.start){let tail=tt[at+1..].iter().take(3).map(|v|v.form.as_str()).collect::<Vec<_>>();if tail.as_slice().starts_with(&["a","part"])||tail.as_slice().starts_with(&["the","part"]){theme=format!("a part of {}",definite(object));role_basis="original-means-definition-part-whole-role";}}}
      let score=(if direct_start{4}else{1})+(if pursuit{2}else{0})+(if complement.is_string(){1}else{0})+(if role_basis=="original-means-definition-part-whole-role"{2}else{0});
      candidates.push(json!({"score":score,"startEventReferenceEvidence":prior,"goalLexicalSense":goal_sense,"originalGoalDefinition":gloss,"sourceTemporalOrMeansMarker":t.form,"sourceMarkerSpan":[t.start,t.end],"intermediateSourceSurface":next.form,"intermediateSourceSpan":[next.start,next.end],"intermediateLemma":intermediate,"intermediateLexicalSense":sense,"realizedIntermediatePredicate":realized_lemma,"intermediateComplementMarker":complement,"fictionalIntermediateObject":theme,"roleBindingBasis":role_basis,"sourceLexicalDependencyIndependentlyDerived":true,"causalNecessityForRealWorldQualified":false}));
     }
    }
   }
  }
 }
 candidates.sort_by(|a,b|b["score"].as_i64().cmp(&a["score"].as_i64()).then(a["intermediateLemma"].as_str().cmp(&b["intermediateLemma"].as_str())));let mut plans=vec![];let mut seen=BTreeSet::new();for row in candidates.into_iter().take(12){let pred=row["realizedIntermediatePredicate"].as_str().unwrap_or("");let key=json!([pred,row["intermediateComplementMarker"],row["fictionalIntermediateObject"]]).to_string();if !seen.insert(key){continue;}plans.push(json!({"fictionalEvents":[{"ordinal":0,"actor":actor,"predicate":start,"object":object,"fictionalWorldOnly":true},{"ordinal":1,"actor":actor,"predicate":pred,"object":row["fictionalIntermediateObject"],"objectCase":row["intermediateComplementMarker"],"sourceLexicallyDerivedEvent":true,"fictionalWorldOnly":true},{"ordinal":2,"actor":actor,"predicate":goal,"object":object,"fictionalWorldOnly":true}],"lexicalGoalDependency":row,"independentStructuralChecks":{"explicitBeginningPreserved":true,"explicitGoalPreserved":true,"allActorsSameRequestedProtagonist":true,"newIntermediateFromOriginalGoalDefinition":true,"sourceDefinitionExplicitlyReferencesBeginning":true,"fictionalRoleBindingOnly":true},"sourceStoryProseCopied":false,"worldFactsAsserted":false,"generalCreativeQualityQualified":false}));}
 Ok(json!({"schema":"asterion.control.native-fictional-lexical-event-plan/1","objective":{"actor":actor,"object":object,"startAction":start,"goalAction":goal},"plans":plans,"originalLexicalSourceRoot":super::lexical_knowledge::SOURCE_ROOT,"sourceDefinitionEventPlanning":true,"externalModel":false,"worldFactsAsserted":false,"generalCreativeQualityQualified":false}))
}
