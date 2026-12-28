//! Independent finite coordination over original source clauses. Only
//! conjuncts with their own finite predicate and explicit subject are
//! separated. Disjunction, conditionals, reported speech and incomplete
//! ellipsis remain on their scoped semantic routes.
use super::*;
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn finite(nodes:&[Value],n:&Value)->bool{
 let tag=n["tag"].as_str().unwrap_or("");
 pos(n)=="VERB"&&(tag.contains("VerbForm=Fin")||tag.contains("Mood=Imp"))||id(n).is_some_and(|id|children(nodes,id).any(|q|matches!(rel(q),"aux"|"cop")&&q["tag"].as_str().is_some_and(|t|t.contains("VerbForm=Fin")||t.contains("Mood=Ind"))))
}
fn own_clause(nodes:&[Value],root:u64,all_roots:&BTreeSet<u64>,excluded:&BTreeSet<u64>)->BTreeSet<u64>{
 let mut row=BTreeSet::new();let mut frontier=vec![root];while let Some(i)=frontier.pop(){if row.insert(i){frontier.extend(children(nodes,i).filter_map(id).filter(|v|!all_roots.contains(v)&&!excluded.contains(v)));}}row
}
fn reading(source:&str,g:&Value,language:&str)->Option<(Vec<Span>,Value)>{
 let nodes=g["tokens"].as_array()?;let root=nodes.iter().find(|n|n["head"]==0)?;let rid=id(root)?;
 if !finite(nodes,root){return None;}
 let mut roots=vec![rid];let mut connectors=vec![];let mut posn=0;
 while posn<roots.len(){let head=roots[posn];posn+=1;
  for n in children(nodes,head).filter(|n|rel(n)=="conj"&&finite(nodes,n)){
   let child=id(n)?;let marks=children(nodes,child).filter(|m|rel(m)=="cc"&&pos(m)=="CCONJ").collect::<Vec<_>>();let [mark]=marks.as_slice()else{return None;};
   let conjunction=mark["surface"].as_str()?.to_lowercase();
   // Only truth-preserving conjunction and contrast permit independent
   // clauses. Do not separate logical alternatives or exclusions.
   let contrast=language=="en"&&conjunction=="but";if super::super::composed_scope::original_operator(language,mark)!=Some("all")&&!contrast{return None;}
   if children(nodes,id(mark)?).next().is_some()||roots.contains(&child){return None;}
   roots.push(child);connectors.push(json!({"parentRoot":head,"childRoot":child,"connectorId":id(mark)?,"surface":mark["surface"],"sourceSpan":mark["byteSpan"],"relation":if contrast{"contrast"}else{"conjunction"}}));
  }
 }
 if roots.len()<2{return None;}
 // A matrix-level subordinate condition, purpose, reported content or
 // adverbial may constrain several conjuncts. Keep that whole utterance
 // on its independent scoped reasoning route rather than detach an arm.
 if roots.iter().any(|r|children(nodes,*r).any(|n|rel(n)=="advcl")){return None;}
 let root_set=roots.iter().copied().collect::<BTreeSet<_>>();let excluded=connectors.iter().filter_map(|m|m["connectorId"].as_u64()).collect::<BTreeSet<_>>();
 let mut spans=vec![];let mut witness=vec![];let mut covered=excluded.clone();
 for rid in &roots{
  let local=own_clause(nodes,*rid,&root_set,&excluded);
  // Nested conditional or complement syntax must stay in the local
  // clause. A local clause may itself be complex, but each independently
  // segmented arm has explicit grammatical subject and finite operator.
  let subjects=children(nodes,*rid).filter(|n|matches!(rel(n),"nsubj"|"csubj")).filter_map(id).collect::<Vec<_>>();let directive=nodes.iter().find(|n|id(n)==Some(*rid)).is_some_and(|n|n["tag"].as_str().is_some_and(|tag|tag.contains("Mood=Imp")))||g["frames"].as_array().into_iter().flatten().any(|f|f["head"].as_u64()==Some(*rid)&&f["directiveMorphology"]==true);if subjects.len()>1||subjects.first().is_some_and(|id|!local.contains(id))||subjects.is_empty()&&!directive{return None;}
  let mut tokens=nodes.iter().filter(|n|id(n).is_some_and(|v|local.contains(&v))).collect::<Vec<_>>();
  tokens.sort_by_key(|r|r["byteSpan"][0].as_u64());
  // Detach punctuation separators as source boundaries, never synthesize
  // terminal punctuation inside an independently understood clause.
  while tokens.first().is_some_and(|n|pos(n)=="PUNCT"&&matches!(n["surface"].as_str(),Some(","|";"))){tokens.remove(0);}
  while tokens.last().is_some_and(|n|pos(n)=="PUNCT"&&matches!(n["surface"].as_str(),Some(","|";"))){tokens.pop();}
  if tokens.is_empty(){return None;}
  let start=tokens.first()?["byteSpan"][0].as_u64()?as usize;let end=tokens.last()?["byteSpan"][1].as_u64()?as usize;
  let text=source.get(start..end)?;
  for pair in tokens.windows(2){let a=pair[0]["byteSpan"][1].as_u64()?as usize;let b=pair[1]["byteSpan"][0].as_u64()?as usize;if a>b||!source.get(a..b)?.chars().all(char::is_whitespace){return None;}}
  if local.iter().any(|i|!covered.insert(*i)){return None;}
  let wh=tokens.iter().filter(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))).count();
  // Interrogative force is independently carried by the arm; ordinary
  // statements must not inherit the final neighboring question force.
  let question=text.ends_with('?')||wh>0;
  if wh>1{return None;}
  spans.push(Span{start,end,text:text.into(),independent_question_arm:question});
  witness.push(json!({"sourceSpan":[start,end],"clauseRoot":rid,"explicitSourceSubject":subjects.first(),"independentDirectiveMorphology":directive,"ownSourceTokenIds":local,"independentInterrogativeForce":question,"finiteSourcePredicate":true}));
 }
 if nodes.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return None;}
 spans.sort_by_key(|r|r.start);if spans.windows(2).any(|r|r[0].end>r[1].start){return None;}
 let mut boundaries=vec![];let mut start=0;
 for span in &spans{let raw=source.get(start..span.start)?;if !raw.is_empty(){boundaries.push(json!({"span":[start,span.start],"originalText":raw}));}start=span.end;}
 if start<source.len(){boundaries.push(json!({"span":[start,source.len()],"originalText":source.get(start..)?}));}
 Some((spans,json!({"independentFiniteClauseWitnesses":witness,"actualSourceConnectives":connectors,"sourceBoundaries":boundaries,"originalDependencyGraph":g,"allOriginalSourceBytesPreserved":true,"logicalAlternativesNotSeparated":true,"speakerAssertionsIndependentlyScoped":true})))
}
pub(super) fn split(source:&str,language:&str,memory:u64,cancel:&AtomicBool)->Option<(Vec<Span>,Value)>{
 if !source.split(|c:char|!c.is_alphabetic()).any(|w|super::super::composed_scope::original_operator(language,&json!({"surface":w,"relation":"cc","partOfSpeech":"CCONJ"}))==Some("all")||language=="en"&&w.eq_ignore_ascii_case("but")){return None;}
 let model=if language=="en"{control_language_structure::embedded::model(memory).ok()?}else{&control_language_structure::multilingual_pack::get(language,memory).ok().flatten()?.model};let baseline=control_language_structure::analyze(model,source,memory,cancel).ok()?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,source,6,8,memory/4,cancel).ok()?;
 let mut readings=BTreeMap::<String,(Vec<Span>,Value)>::new();
 for g in std::iter::once(&baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])){
  if let Some((spans,w))=reading(source,g,language){readings.entry(json!(&spans).to_string()).or_insert((spans,w));}
 }
 if readings.len()==1{readings.into_values().next()}else{None}
}
