//! Original-language value-role declarations and constrained type refinement.
//! This representation is not an application/domain schema. The same scalar,
//! collection, record and arithmetic type evidence can enter any source graph.
use super::*;
#[derive(Clone,Debug)]
pub(super) struct Field{pub role:String,pub explicit:Option<Value>,pub span:(usize,usize),pub unique:bool,pub reference:Option<Vec<String>>}
fn type_phrase(words:&[frames::Word])->Option<Value>{
 let words=clean(words);if words.first().is_some_and(|w|matches!(w.word.as_str(),"list"|"array"|"sequence"|"collection")&&words.get(1).is_some_and(|v|v.word=="of")){
  let item=type_phrase(&words[2..])?;return Some(json!({"kind":"array","items":item}));
 }
 let tokens=words.iter().map(|w|w.word.as_str()).collect::<Vec<_>>();Some(match tokens.as_slice(){
  ["int"]|["integer"]|["integers"]|["whole","number"]=>json!({"kind":"integer"}),
  ["positive","integer"]=>json!({"kind":"integer","minimum":1}),
  ["nonnegative","integer"]|["non","negative","integer"]=>json!({"kind":"integer","minimum":0}),
  ["unsigned","integer"]=>json!({"kind":"unsignedInteger"}),
  ["real","number"]|["floating","point","number"]|["numeric"]|["number"]|["float"]|["decimal"]=>json!({"kind":"number"}),
  ["boolean"]|["booleans"]|["bool"]=>json!({"kind":"boolean"}),
  ["string"]|["strings"]|["text"]=>json!({"kind":"string"}),_=>return None})
}
fn clean(tokens:&[frames::Word])->&[frames::Word]{let start=tokens.iter().position(|w|!matches!(w.word.as_str(),"the"|"a"|"an"|"each"|"every"|"all"|"of"|"named"|"called"|"field"|"property")).unwrap_or(tokens.len());&tokens[start..]}
pub(super) fn field(words:&[frames::Word])->Option<Field>{
 let words=clean(words);let first=words.first()?;let last=words.last()?;let span=(first.a,last.z);
 let mut at=0;let mut unique=false;
 // A source uniqueness qualifier applies to the member identity; it is
 // neither part of the role name nor proof that runtime data is unique.
 while words.get(at).is_some_and(|w|matches!(w.word.as_str(),"unique"|"distinct")){unique=true;at+=1;}
 let words=&words[at..];if words.is_empty(){return None;}
 // Ordinary typed collections can declare the role before the type
 // phrase, as in "dependencies, an array of names" or "names list of
 // strings". Resolve reference item types later from the exact declared
 // identity field rather than assigning every named reference a string.
 if let Some(i)=words.iter().enumerate().find(|(i,w)|*i>0&&matches!(w.word.as_str(),"array"|"list"|"sequence"|"collection")&&words.get(i+1).is_some_and(|x|x.word=="of")).map(|(i,_)|i){
  let role=plain_label(&words[..i])?;let inner=clean(&words[i+2..]);
  if let Some(item)=type_phrase(inner){return Some(Field{role,explicit:Some(json!({"kind":"array","items":item})),span,unique,reference:None});}
  let source=inner.iter().map(|w|w.word.clone()).collect::<Vec<_>>();if source.is_empty(){return None;}
  return Some(Field{role,explicit:None,span,unique,reference:Some(source)});
 }
 for i in (1..words.len()).rev(){if let Some(ty)=type_phrase(&words[..i]){if let Some(role)=plain_label(clean(&words[i..])){return Some(Field{role,explicit:Some(ty),span,unique,reference:None});}}}
 for i in 1..words.len(){if matches!(words[i].word.as_str(),"as"|"is"|"of")&&i+1<words.len(){let tail=clean(&words[i+1..]);if let Some(ty)=type_phrase(tail){let role=plain_label(&words[..i])?;return Some(Field{role,explicit:Some(ty),span,unique,reference:None});}}}
 Some(Field{role:plain_label(words)?,explicit:None,span,unique,reference:None})
}
/// Compatible numerical or structural constraints can narrow the same
/// original variable. Unrelated or conflicting type hypotheses remain
/// explicit instead of selecting the first observed value.
pub(super) fn refine(types:&[(Value,Value)])->Option<Value>{
 let mut current=json!({"kind":"any"});for(ty,_)in types{
  if ty["kind"]=="any"{continue;}if current["kind"]=="any"{current=ty.clone();continue;}
  if control_source_compiler::value_projection::implies(&current,ty).unwrap_or(false){continue;}
  if control_source_compiler::value_projection::implies(ty,&current).unwrap_or(false){current=ty.clone();continue;}
  current=crate::cognition::engineering::repository_system_invention::source_shape_intersection(&current,ty,0)?;
 }Some(current)
}
/// Explicit, ordinary named input values need not be provided as formal
/// function signatures. Their positive source declaration and exact entity
/// role are still required; an unsupported field does not become public.
pub(super) fn scalar_inputs(host:&super::super::application_computation_project::HostPlan,parts:&[(usize,usize)],entities:&[Entity],graph:&Value,table:&mut BTreeMap<String,Vec<TypeHypothesis>>,consumed:&mut BTreeSet<(usize,usize)>)->Value{
 let mut evidence=vec![];for &(a,z)in parts{if consumed.contains(&(a,z)){continue;}let text=&host.core[a..z];let tokens=frames::tokens(text);let Some(head)=tokens.first().filter(|w|matches!(w.word.as_str(),"given"|"accept"|"receive"|"take"|"input"|"inputs"))else{continue;};
  let positive=predicate_evidence(host,graph,(a+head.a,a+head.z),&head.word);if positive.is_empty(){continue;}
  let Some(fields)=frames::nominal_groups(text,&tokens[1..]).into_iter().map(field).collect::<Option<Vec<_>>>()else{continue;};if fields.is_empty()||fields.iter().any(|f|f.explicit.is_none()||role_entities(entities,&f.role).len()!=1)||fields.iter().map(|f|&f.role).collect::<BTreeSet<_>>().len()!=fields.len(){continue;}
  for f in fields{let shape=f.explicit.unwrap();let entity=role_entities(entities,&f.role)[0];let proof=json!({"actualOriginalTypedPublicInputRole":f.role,"actualOriginalSemanticEntity":entity.role,"actualOriginalTypedPublicDeclarationSpan":host.span((a+f.span.0,a+f.span.1)),"actualOriginalPublicDeclarationText":&text[f.span.0..f.span.1],"actualOriginalPositiveInputActionEvidence":positive,"actualOriginalPublicInputTypeExplicitlyQualified":true,"actualOriginalPublicInputMeaningIndependentlyEstablished":false});add(table,&f.role,&shape,proof.clone());evidence.push(proof);}
  consumed.insert((a,z));
 }json!(evidence)
}
