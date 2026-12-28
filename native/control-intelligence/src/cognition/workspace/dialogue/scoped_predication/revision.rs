//! Slot-level source correction. A complete independently read replacement
//! may revise one exactly identified role or scope operand, rather than
//! retracting every statement sharing a predicate or noun.
use super::*;

fn canonical_operand(v:&Value)->Value{let mut v=v.clone();if let Some(row)=v.as_object_mut(){row.remove("display");row.remove("actualNominalHeadPartOfSpeech");}v}
fn exact_entity(operand:&Value)->bool{matches!(operand["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"source-literal"))&&!operand["term"].is_null()}
fn roles(a:&Atom)->Option<BTreeMap<String,Vec<Value>>>{
 let mut out=BTreeMap::<String,Vec<Value>>::new();
 for r in a.arguments.get(1)?["roles"].as_array()?{out.entry(r["role"].as_str()?.into()).or_default().push(r["operand"].clone());}
 Some(out)
}
pub(super) fn slots(a:&Atom,b:&Atom)->Option<Value>{
 let (p,q)=(a.arguments.first()?,b.arguments.first()?);
 let predicate=evaluation::predicate_identity(p,q)?;
 let (ar,br)=(roles(a)?,roles(b)?);if ar.keys().ne(br.keys()){return None;}
 let (mut unchanged,mut changes,mut anchors)=(vec![],vec![],vec![]);
 for (role,left) in &ar{let right=br.get(role)?;if left.len()!=right.len(){return None;}
  let mut remaining=right.clone();let mut old=vec![];
  for l in left{if let Some(at)=remaining.iter().position(|r|canonical_operand(l)==canonical_operand(r)){
    let r=remaining.remove(at);let receipt=json!({"role":role,"actualPriorOperand":l,"actualReplacementOperand":r});
    if exact_entity(l)&&exact_entity(&r){anchors.push(receipt.clone());}unchanged.push(receipt);
   }else{old.push(l.clone());}}
  if !old.is_empty(){let [l]=old.as_slice()else{return None;};let [r]=remaining.as_slice()else{return None;};changes.push(json!({"kind":"argument-role","role":role,"actualPriorOperand":l,"actualReplacementOperand":r}));}
 }
 let old_scope=&a.arguments[1]["scope"];let new_scope=&b.arguments[1]["scope"];let (old,new)=(old_scope.as_object()?,new_scope.as_object()?);if old.keys().ne(new.keys()){return None;}
 for (field,l) in old{let r=new.get(field)?;if l!=r{changes.push(json!({"kind":"predication-scope","role":field,"actualPriorOperand":l,"actualReplacementOperand":r}));}}
 if a.negative!=b.negative{changes.push(json!({"kind":"polarity","actualPriorOperand":a.negative,"actualReplacementOperand":b.negative}));}
 let [change]=changes.as_slice()else{return None;};if anchors.is_empty(){return None;}
 // Do not casually rewrite a quantifier restriction, ambiguous description,
 // modal/nested operator scope, or change event polarity and participants
 // together. The original complete source reading controls all other slots.
 if change["kind"]=="argument-role"&&(!exact_entity(&change["actualPriorOperand"])||!exact_entity(&change["actualReplacementOperand"])){return None;}
 if change["kind"]=="predication-scope"&&!matches!(change["role"].as_str(),Some("tenseAlternatives"|"aspectAlternatives"|"mandatorySourceModifiers"|"particleOperators")){return None;}
 Some(json!({"actualSharedPredicateIdentity":predicate,"actualExactUnchangedOriginalArgumentRoles":unchanged,"actualUnchangedEntityIdentityAnchors":anchors,"actualSingleChangedSourceSlot":change,"actualNoOtherSourceMeaningChanged":true}))
}
/// Current source correction marker and exact independently read replacement
/// are both compulsory. Earlier conversation source continuity is an
/// admissible disambiguator, but not permission to change facts. A more
/// recent unrelated topic never automatically selects a correction target.
pub(super) fn candidate(s:&Interaction,replacement:&Atom,repair:&Value)->Result<Option<Value>,String>{
 if repair.is_null()||!registered_utterance(&s.source){return Ok(None);}
 let mut found=vec![];
 for f in s.knowledge.bases.iter().filter(|f|f.atom.predicate==PREDICATE&&!f.epistemic.conditional()&&f.valid.contains(s.time)){
  let Some(owner)=f.sources.first().filter(|v|registered_utterance(v)&&v.as_str()!=s.source.as_str())else{continue;};
  if owner_statement_id(owner,&f.atom)?.as_str()!=f.id{continue;}
  let Some(delta)=slots(&f.atom,replacement)else{continue;};
  found.push(json!({"priorFactId":f.id,"actualOriginalPriorAtom":f.atom,"actualOriginalPriorSources":f.sources,"actualCurrentScopedReplacement":replacement,"actualOriginalCurrentRepairOperator":repair,"actualExactSourceSlotRevision":delta,"actualNoOtherScopeRevised":true,"actualOriginalSourceOccurrenceIdentity":f.atom.arguments[1]["actualSourceEventIdentity"]}));
 }
 if found.len()==1{return Ok(found.pop());}
 // If the original scope has multiple plausible targets, retain ambiguity.
 // Neither a rank heuristic nor recency resolves distinct source claims.
 Ok(None)
}
fn display(v:&Value)->Option<&str>{v["display"].as_str().filter(|v|!v.is_empty()).or_else(||v.as_str())}
pub(super) fn explanation(revision:&Value,language:&str)->Option<String>{
 let change=&revision["actualExactSourceSlotRevision"]["actualSingleChangedSourceSlot"];
 if change["kind"]!="argument-role"{return None;}
 let old=display(&change["actualPriorOperand"])?;let new=display(&change["actualReplacementOperand"])?;
 if old==new{return None;}
 Some(match language{"fr"=>format!("Je remplace donc {old} par {new} dans cet énoncé, sans modifier les autres éléments."),"de"=>format!("Ich ersetze also in dieser Aussage {old} durch {new}; die übrigen Angaben bleiben unverändert."),"ja"=>format!("この記述の「{old}」を「{new}」に訂正し、ほかの内容は変更しません。"),_=>format!("I've corrected that statement from {old} to {new}, keeping the other details unchanged.")})
}
