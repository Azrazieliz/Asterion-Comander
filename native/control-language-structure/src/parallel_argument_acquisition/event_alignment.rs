//! Open-valency event alignment: recover the unique largest assignment of
//! independently anchored original participants, even when original sentences
//! use different grammatical voices, argument order, or numbers of expressed
//! participants. Source relation/case labels are outputs, never matching cues.
use super::*;
type Slots=Vec<(usize,String)>;
fn slot_label(word:&Word,s:&Sentence,at:usize)->String{let mut cases=s.words.iter().filter(|w|w.head==at+1&&w.relation=="case").map(|w|norm(&w.lemma)).filter(|v|!v.is_empty()&&v!="_").collect::<Vec<_>>();cases.sort();if cases.is_empty(){word.relation.clone()}else{format!("{}[{}]",word.relation,cases.join("+"))}}
fn events(s:&Sentence)->Vec<(usize,Slots)>{
 let mut out=vec![];for (i,w)in s.words.iter().enumerate(){if pos(w)!="VERB"{continue;}let slots=s.words.iter().enumerate().filter(|(k,x)|{
  x.head==i+1&&matches!(x.relation.split(':').next(),Some("nsubj"|"csubj"|"obj"|"iobj"|"obl"|"xcomp"|"ccomp"))&&matches!(pos(x),"NOUN"|"PROPN"|"NUM"|"PRON"|"VERB")&&!s.words.iter().any(|z|z.head==*k+1&&z.relation=="conj")
 }).map(|(k,x)|(k,slot_label(x,s,k))).collect::<Vec<_>>();if (2..=6).contains(&slots.len()){out.push((i,slots));}}
 out
}
pub(super) fn document_tokens(s:&Sentence)->BTreeSet<usize>{events(s).into_iter().flat_map(|(i,slots)|std::iter::once(i).chain(slots.into_iter().map(|(j,_)|j))).collect()}
/// Exhaustive maximum-cardinality bipartite matching at at most six slots.
/// A tie between distinct assignments is ambiguity, never permission to pick
/// the first alignment. Partial alignment is explicit and cannot assert that
/// an unmatched participant is absent from the source event.
pub(super) fn unique_partial(matrix:&[Vec<bool>])->Option<Vec<(usize,usize)>>{
 if matrix.is_empty()||matrix.len()>6||matrix[0].is_empty()||matrix[0].len()>6||matrix.iter().any(|r|r.len()!=matrix[0].len()){return None;}
 fn visit(m:&[Vec<bool>],i:usize,used:u8,cur:&mut Vec<(usize,usize)>,best:&mut Vec<(usize,usize)>,tied:&mut bool){
  if cur.len()+m.len()-i<best.len(){return;}if i==m.len(){if cur.len()>best.len(){*best=cur.clone();*tied=false;}else if cur.len()==best.len()&&cur!=best{*tied=true;}return;}
  for(j,&allowed)in m[i].iter().enumerate(){if allowed&&(used&(1<<j))==0{cur.push((i,j));visit(m,i+1,used|(1<<j),cur,best,tied);cur.pop();}}
  visit(m,i+1,used,cur,best,tied)
 }
 let mut best=vec![];let mut tied=false;visit(matrix,0,0,&mut vec![],&mut best,&mut tied);(!tied&&best.len()>=2).then_some(best)
}
pub(super) fn align(foreign:&str,s:&Sentence,t:&Sentence,doc:&str,bank:&mut Sources,c:&AtomicBool)->Result<Vec<Value>>{
 let (a,b)=(events(s),events(t));let mut pairs=vec![];
 for (i,x)in &a{for(j,y)in &b{
  // Preserve the separate binary baseline; these observations must actually
  // exceed its subject/object projection in at least one original sentence.
  if x.len()==2&&y.len()==2&&x.iter().chain(y).all(|(_,r)|matches!(r.as_str(),"nsubj"|"obj"|"nsubj:pass"|"obl:agent")){continue;}
  let Some(predicate)=bank.anchor(foreign,&s.words[*i],&t.words[*j],c)?else{continue;};let mut evidence=vec![];
  for(l,_)in x{let mut row=vec![];for(r,_)in y{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original event-role assignment".into());}row.push(bank.anchor(foreign,&s.words[*l],&t.words[*r],c)?);}evidence.push(row);}
  let matrix=evidence.iter().map(|r|r.iter().map(Option::is_some).collect()).collect::<Vec<_>>();let Some(solution)=unique_partial(&matrix)else{continue;};
  let mapped=solution.iter().map(|&(u,v)|json!({"sourceToken":x[u].0+1,"targetToken":y[v].0+1,"sourceRole":x[u].1,"targetRole":y[v].1,"independentIdentityWitness":evidence[u][v]})).collect::<Vec<_>>();
  let su=solution.iter().map(|(u,_)|*u).collect::<BTreeSet<_>>();let tu=solution.iter().map(|(_,v)|*v).collect::<BTreeSet<_>>();
  let omitted_source=x.iter().enumerate().filter(|(idx,_)|!su.contains(idx)).map(|(_,slot)|json!({"token":slot.0+1,"role":slot.1})).collect::<Vec<_>>();let omitted_target=y.iter().enumerate().filter(|(idx,_)|!tu.contains(idx)).map(|(_,slot)|json!({"token":slot.0+1,"role":slot.1})).collect::<Vec<_>>();
  let row=json!({"document":doc,"sentence":s.source,"sourceTextSha256":sha(s.text.as_bytes()),"targetTextSha256":sha(t.text.as_bytes()),"sourcePredicate":s.words[*i].lemma,"targetPredicate":t.words[*j].lemma,"sourcePredicateToken":i+1,"targetPredicateToken":j+1,"predicateWitness":predicate,"sourceArgumentCount":x.len(),"targetArgumentCount":y.len(),"sourceArgumentRoles":x.iter().map(|(_,r)|r).collect::<Vec<_>>(),"targetArgumentRoles":y.iter().map(|(_,r)|r).collect::<Vec<_>>(),"independentlyAlignedSlots":mapped,"unmatchedSourceParticipants":omitted_source,"unmatchedTargetParticipants":omitted_target,"fullProjection":su.len()==x.len()&&tu.len()==y.len()});
  pairs.push((*i,*j,solution.len(),row));
 }}
 let mut out=vec![];for(i,j,n,r)in &pairs{if pairs.iter().any(|(a,b,m,_)|(i!=a||j!=b)&&(i==a||j==b)&&m>=n){continue;}out.push(r.clone());}Ok(out)
}
pub(super) fn assessment(rows:Vec<Value>)->Value{
 let held=|x:&Value|Sha256::digest(x["document"].as_str().unwrap_or("").as_bytes())[0]%5==0;
 let count=|test:bool,k:&str|rows.iter().filter(|r|held(r)==test).filter(|r|match k{"arity3"=>r["sourceArgumentCount"].as_u64().unwrap_or(0)>2||r["targetArgumentCount"].as_u64().unwrap_or(0)>2,"aligned3"=>r["independentlyAlignedSlots"].as_array().is_some_and(|s|s.len()>2),"different"=>r["sourceArgumentCount"]!=r["targetArgumentCount"],"partial"=>r["fullProjection"]==false,_=>true}).count();
 let summary=|test|json!({"uniqueOriginalEvents":count(test,"all"),"withAtLeastThreeSlots":count(test,"arity3"),"atLeastThreeDoubleAnchors":count(test,"aligned3"),"differentSourceTargetValency":count(test,"different"),"partialCoverageExplicit":count(test,"partial")});
 json!({"schema":"asterion.control.open-valency-parallel-event-assignments/1","fitOriginalDocuments":summary(false),"heldOriginalDocuments":summary(true),"originalWitnesses":rows,"unmatchedDoesNotMeanAbsent":true,"generalEventUnderstandingQualified":false})
}
