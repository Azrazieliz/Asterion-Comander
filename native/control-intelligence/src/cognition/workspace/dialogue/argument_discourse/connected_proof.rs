//! Connected proof-to-discourse planning. A proof DAG determines the
//! discourse sequence, while a referent ledger distinguishes already
//! communicated propositions from new propositions. Exact rule premises,
//! conflict, alternative routes and conditional scope survive compression.
use super::*;
#[derive(Clone)]
struct Segment{kind:Kind,claim_slots:Vec<usize>,parent_slots:Vec<usize>,text:String,receipt:Value}
fn proposition(g:&Graph,slot:usize)->Option<(String,bool)>{let n=g.nodes.get(&slot)?;Some((n.atom.key(),n.conditional))}
fn mark(g:&Graph,slots:&[usize],spoken:&mut BTreeMap<(String,bool),usize>,paragraph:usize){for &slot in slots{if let Some(k)=proposition(g,slot){spoken.entry(k).or_insert(paragraph);}}}
fn references(g:&Graph,slots:&[usize],spoken:&BTreeMap<(String,bool),usize>)->(Vec<usize>,Vec<usize>){
 let mut numbers=BTreeSet::new();let mut missing=vec![];
 for &slot in slots{if let Some(i)=proposition(g,slot).and_then(|k|spoken.get(&k).copied()){numbers.insert(i);}else{missing.push(slot);}}
 (numbers.into_iter().collect(),missing)
}
fn sentence(text:&str)->String{let t=text.trim();if t.ends_with(['.','。','?','!','？','！']){t.into()}else{format!("{t}.")}}
fn prefix(language:&str,status:&str)->&'static str{match(language,status){
 ("fr","supported")=>"Voici ce que les éléments établissent :",("fr","refuted")=>"Les éléments établissent la conclusion contraire :",("fr","conditional")=>"Le résultat est conditionnel :",("fr","inconsistent")=>"Les éléments sont contradictoires :",("fr",_)=>"Voici les éléments disponibles, sans conclusion complète :",
 ("de","supported")=>"Das folgt aus den vorhandenen Belegen:",("de","refuted")=>"Die Belege stützen die gegenteilige Schlussfolgerung:",("de","conditional")=>"Das Ergebnis ist bedingt:",("de","inconsistent")=>"Die Belege widersprechen sich:",("de",_)=>"Das ist belegt, ohne die gesamte Frage zu beantworten:",
 ("ja","supported")=>"根拠から確認できる結論：",("ja","refuted")=>"根拠が支持する反対の結論：",("ja","conditional")=>"条件付きの結果：",("ja","inconsistent")=>"根拠には矛盾があります：",("ja",_)=>"確認できた範囲の根拠：",
 (_,"supported")=>"Here is the established conclusion:",(_,"refuted")=>"The evidence establishes the contrary conclusion:",(_,"conditional")=>"The conclusion is conditional:",(_,"inconsistent")=>"The evidence conflicts:",_=>"Here is what the available evidence establishes, short of a complete answer:"}}
fn relation_text(language:&str,kind:Kind,parents:&str,claims:&str,answer_already_spoken:bool,immediate_parents:bool)->String{
 let claims=trim_end(claims);let p=trim_end(parents);
 match(language,kind,answer_already_spoken,immediate_parents){
 ("en",Kind::Premise,_,_)=>sentence(claims),
 ("en",Kind::Entailment,true,true)=>"Those premises satisfy the retained implication, which is why the stated conclusion follows.".into(),
 ("en",Kind::Entailment,true,false)=>format!("The retained implication uses {p}; this establishes the conclusion above."),
 ("en",Kind::Entailment,false,true)=>format!("The retained rule then entails {claims}."),
 ("en",Kind::Entailment,false,false)=>format!("Given {p}, the retained rule entails {claims}."),
 ("en",Kind::Conditional,true,true)=>"The same conclusion follows only under those source conditions; it is not independently established.".into(),
 ("en",Kind::Conditional,_,_)=>if p.is_empty(){format!("The source conditionally supports {claims}.")}else{format!("Under {p}, the rule conditionally supports {claims}.")},
 ("fr",Kind::Premise,_,_)=>sentence(claims),
 ("fr",Kind::Entailment,true,true)=>"Ces prémisses satisfont la règle enregistrée et justifient la conclusion précédente.".into(),
 ("fr",Kind::Entailment,false,true)=>format!("La règle enregistrée permet donc de déduire {claims}."),
 ("fr",Kind::Entailment,true,false)=>format!("La règle s’appuie sur {p} pour établir la conclusion précédente."),
 ("de",Kind::Premise,_,_)=>sentence(claims),
 ("de",Kind::Entailment,true,true)=>"Diese Prämissen erfüllen die gespeicherte Regel und begründen die vorherige Schlussfolgerung.".into(),
 ("de",Kind::Entailment,false,true)=>format!("Daraus folgt nach der gespeicherten Regel: {claims}."),
 ("de",Kind::Entailment,true,false)=>format!("Die Regel stützt sich auf {p} und begründet so die vorherige Schlussfolgerung."),
 ("ja",Kind::Premise,_,_)=>sentence(claims),
 ("ja",Kind::Entailment,true,true)=>"これらの前提は記録された規則を満たし、先の結論を導きます。".into(),
 ("ja",Kind::Entailment,false,true)=>format!("したがって、記録された規則から{claims}と導かれます。"),
 _=>rhetorical(language,kind,p,claims,&Value::Null)
 }
}
fn reference_label(language:&str,segments:&[usize])->String{
 let ids=segments.iter().map(|n|(n+1).to_string()).collect::<Vec<_>>().join(", ");
 match language{"fr"=>format!("les éléments des passages {ids}"),"de"=>format!("die Belege aus Abschnitten {ids}"),"ja"=>format!("第{ids}段落の根拠"),_=>format!("the evidence in passages {ids}")}
}
/// Determine exactly which proof nodes are already communicated before
/// rendering a relation. A prior mention is safe only when it preserves
/// both proposition and conditional scope. Other parent facts remain overt.
pub(super) fn plan(s:&Interaction,g:&Graph,rendered:&BTreeMap<usize,Value>,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if g.roots.is_empty(){return Ok(None);}let mut segments=Vec::<Segment>::new();let mut spoken=BTreeMap::<(String,bool),usize>::new();let mut compose_budget=6usize;
 let status=s.answers["status"].as_str().unwrap_or("unknown");let mut conclusion=g.roots.clone();conclusion.sort_by_key(|i|g.nodes.get(i).map(|n|n.conditional).unwrap_or(true));let mut seen=BTreeSet::new();conclusion.retain(|i|proposition(g,*i).is_some_and(|k|seen.insert(k)));
 // Answer first only when the exact original selected proof supports a
 // scoped answer. Unknown/inconsistent results must not lead with a single
 // affirmative proposition whose qualifiers have not yet been stated.
 if matches!(status,"supported"|"refuted"|"conditional")&&conclusion.len()<=12{
  let (claim,composition)=text_for(s,g,&conclusion,rendered,grant,cancel,&mut compose_budget)?;
  if !claim.is_empty(){let text=format!("{} {}",prefix(&s.language,status),claim);
   mark(g,&conclusion,&mut spoken,segments.len());segments.push(Segment{kind:Kind::Premise,claim_slots:conclusion.clone(),parent_slots:vec![],text:text.clone(),receipt:json!({"operator":"answer-first-original-witnesses","originalAnswerStatus":status,"claimSurfaceComposition":composition,"conditionalScopePreserved":true,"text":text})});
  }
 }
 for m in moves(s,g){
  if cancel.load(Ordering::Acquire){return Ok(None);}
  let (parent_passages,missing_parents)=references(g,&m.premises,&spoken);
  let (claim_passages,new_claims)=references(g,&m.claims,&spoken);
  let already=new_claims.is_empty()&&!m.claims.is_empty()&&claim_passages.len()==1&&claim_passages.first().and_then(|i|segments.get(*i)).is_some_and(|seg|seg.claim_slots.iter().filter_map(|i|proposition(g,*i)).collect::<BTreeSet<_>>()==m.claims.iter().filter_map(|i|proposition(g,*i)).collect::<BTreeSet<_>>());
  if m.kind==Kind::Premise&&already{continue;}
  let chosen=if matches!(m.kind,Kind::Premise|Kind::Entailment|Kind::Conditional)&&!new_claims.is_empty(){new_claims.clone()}else{m.claims.clone()};
  let (claims,claim_comp)=text_for(s,g,&chosen,rendered,grant,cancel,&mut compose_budget)?;
  let predecessor=segments.len().checked_sub(1);
  let immediate=!m.premises.is_empty()&&missing_parents.is_empty()&&parent_passages.len()==1&&predecessor==parent_passages.first().copied()&&predecessor.and_then(|i|segments.get(i)).is_some_and(|seg|{
   let p=m.premises.iter().filter_map(|i|proposition(g,*i)).collect::<BTreeSet<_>>();
   let actual=seg.claim_slots.iter().filter_map(|i|proposition(g,*i)).collect::<BTreeSet<_>>();p==actual
  });
  let (parents,parent_comp)=if immediate{(String::new(),Value::Null)}else if missing_parents.is_empty()&&!parent_passages.is_empty(){
   // Explicit previously spoken paragraph references preserve all original
   // premise IDs without repeating the full proposition wording.
   (reference_label(&s.language,&parent_passages),Value::Null)
  }else{text_for(s,g,&m.premises,rendered,grant,cancel,&mut compose_budget)?};
  let text=if matches!(m.kind,Kind::Premise|Kind::Entailment|Kind::Conditional){relation_text(&s.language,m.kind,&parents,&claims,already,immediate)}
   else{rhetorical(&s.language,m.kind,&parents,&claims,&m.relation)};
  if text.trim().is_empty(){continue;}
  mark(g,&m.claims,&mut spoken,segments.len());
  let receipt=json!({"operator":kname(m.kind),"claims":m.claims,"newlyRenderedClaims":new_claims,"parentClaims":m.premises,"parentPassages":parent_passages,"previousClaimReferenceExact":immediate,"originalParentClaimsNotOmittedFromProof":true,"relationWitness":m.relation,"sourceRoots":m.source_roots,"claimSurfaceComposition":claim_comp,"parentSurfaceComposition":parent_comp,"text":text,"semanticScopePreserved":true,"realWorldCausationNotInferred":true});
  segments.push(Segment{kind:m.kind,claim_slots:m.claims,parent_slots:m.premises,text,receipt});
 }
 if segments.is_empty(){return Ok(None);}
 // Number only if cross-paragraph references were actually necessary. This
 // keeps short natural answers free of artificial enumerations.
 let numbered=segments.iter().any(|r|r.receipt["parentPassages"].as_array().is_some_and(|a|!a.is_empty())&&r.receipt["previousClaimReferenceExact"]!=true);
 let text=segments.iter().enumerate().map(|(i,r)|if numbered{format!("{}. {}",i+1,r.text)}else{r.text.clone()}).collect::<Vec<_>>().join("\n\n");
 let unspoken=g.nodes.values().filter(|n|!spoken.contains_key(&(n.atom.key(),n.conditional))).map(|n|n.slot).collect::<Vec<_>>();
 Ok(Some(json!({"text":text,"rhetoricalMoves":segments.iter().map(|r|&r.receipt).collect::<Vec<_>>(),"sourceProofPresentationLedger":spoken.iter().map(|((atom,conditional),paragraph)|json!({"originalAtomKey":atom,"conditional":conditional,"firstCommunicatedPassage":paragraph})).collect::<Vec<_>>(),"structuredOnlyProofSlots":unspoken,"allOriginalProofNodesRetainedInGraph":true,"explicitPriorPassageReferencesUsed":numbered,"answerFirstScope":matches!(status,"supported"|"refuted"|"conditional"),"newCausalRelationInferred":false,"actualWorldFactsAdded":false})))
}
