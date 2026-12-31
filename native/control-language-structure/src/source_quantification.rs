//! Original structural quantity reading. A cardinal is not a global count
//! or an instruction: the exact source nominal/role attachment, operators
//! and competing cardinal scopes remain part of the proof carrier.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

fn span(row:&Value)->Option<[usize;2]>{Some([usize::try_from(row["originalSpan"][0].as_u64()?).ok()?,usize::try_from(row["originalSpan"][1].as_u64()?).ok()?])}
fn exact<'a>(text:&'a str,row:&Value)->Option<&'a str>{let [a,b]=span(row)?;let s=text.get(a..b)?;(row["originalText"]==s).then_some(s)}
fn english_word(w:&str)->Option<(u64,bool)>{
 let n=match w{"zero"=>0,"one"|"a"=>1,"two"=>2,"three"=>3,"four"=>4,"five"=>5,"six"=>6,"seven"=>7,"eight"=>8,"nine"=>9,"ten"=>10,"eleven"=>11,"twelve"=>12,"thirteen"=>13,"fourteen"=>14,"fifteen"=>15,"sixteen"=>16,"seventeen"=>17,"eighteen"=>18,"nineteen"=>19,"twenty"=>20,"thirty"=>30,"forty"=>40,"fifty"=>50,"sixty"=>60,"seventy"=>70,"eighty"=>80,"ninety"=>90,"hundred"=>100,"thousand"=>1000,"million"=>1000000,"billion"=>1000000000,"trillion"=>1000000000000,_=>return None};
 Some((n,n>=100))
}
/// Exact standard decimal and compositional cardinal grammar, independent
/// of the domain or operation. Unknown/mixed/ambiguous forms stay unresolved.
pub fn cardinal_value(original:&str,language:&str)->Option<u64>{
 let text=original.trim().to_lowercase();
 if !text.is_empty()&&text.bytes().all(|v|v.is_ascii_digit()){return text.parse().ok();}
 if language!="en"{return None;}
 let words=text.split(|c:char|c.is_whitespace()||c=='-'||c=='–').filter(|v|!v.is_empty()).collect::<Vec<_>>();if words.is_empty(){return None;}
 let mut total=0u64;let mut current=0u64;let mut last_scale=u64::MAX;let mut last_small=None;let mut hundred=false;let mut had_number=false;let mut connector=false;
 for word in &words{
  if *word=="and"{if !had_number||connector||last_small.is_some()&&!hundred&&total==0{return None;}connector=true;continue;}
  let (n,scale)=english_word(word)?;if n==0{return (words.len()==1).then_some(0);}
  if scale{
   if connector{return None;}
   if n==100{if hundred||current==0||current>9{return None;}current=current.checked_mul(100)?;hundred=true;last_small=None;}
   else{if n>=last_scale||current==0{return None;}total=total.checked_add(current.checked_mul(n)?)?;current=0;last_scale=n;last_small=None;hundred=false;}
  }else{
   if let Some(prior)=last_small{if prior<20||prior%10!=0||n>=10{return None;}}
   current=current.checked_add(n)?;last_small=Some(n);connector=false;
  }
  had_number=true;
 }
 if connector||!had_number{None}else{total.checked_add(current)}
}
/// Semantic algebra of original structural quantifiers. Lexical forms
/// identify general grammatical operators, never a requested domain or
/// expected count. Keep language/tag ambiguity unresolved rather than
/// turning an unattested word into a quantity. A dual-total request has
/// both a cardinal presupposition and an exhaustive set obligation.
pub fn original_structural_quantifier(row:&Value,language:&str)->Option<Value>{
 let raw=row["originalText"].as_str()?;let tag=row["observedStructuralTag"].as_str()?;if !matches!(row["partOfSpeech"].as_str(),Some("DET"|"PRON"|"NUM")){return None;}span(row)?;
 let word=raw.to_lowercase();let total=tag.contains("PronType=Tot");let indefinite=tag.contains("PronType=Ind");
 let dual=total&&matches!((language,word.as_str()),("en","both")|("de","beide"|"beiden"|"beides")|("fr","deux"));
 let distributive=total&&matches!((language,word.as_str()),("en","each"|"every")|("fr","chaque")|("de","jede"|"jeder"|"jedes"));
 let alternative=indefinite&&matches!((language,word.as_str()),("en","either"|"any")|("fr","quelconque")|("de","irgendein"|"irgendeine"));
 let cardinal=if tag.contains("NumType=Card")||row["partOfSpeech"]=="NUM"{cardinal_value(raw,language)}else{None};
 let(kind,min,max,exhaustive)=if dual{("dual-total",Some(2),Some(2),true)}else if distributive{("distributive-universal",None,None,true)}else if total{("universal",None,None,true)}else if alternative{("existential-over-original-alternatives",Some(1),None,false)}else if let Some(n)=cardinal{("exact-cardinal",Some(n),Some(n),false)}else{return None;};
 Some(json!({"schema":"asterion.control.original-structural-quantifier/1","actualOriginalQuantifierToken":row,"actualOriginalQuantifierKind":kind,"minimum":min,"maximum":max,"actualExhaustiveOriginalSetRequired":exhaustive,"actualOriginalRoleAttachmentStillRequired":true,"actualObjectiveFulfillmentEstablished":false}))
}
fn negative_determiner(row:&Value,raw:&str,language:&str)->bool{
 if !matches!(row["partOfSpeech"].as_str(),Some("DET"|"PRON"))||!row["dependentRole"].as_str().is_some_and(|v|v.starts_with("det")){return false;}
 let tag=row["observedStructuralTag"].as_str().unwrap_or("");
 tag.contains("PronType=Neg")||tag.contains("Polarity=Neg")||match language{
  "en"=>raw.eq_ignore_ascii_case("no"),"fr"=>matches!(raw.to_lowercase().as_str(),"aucun"|"aucune"|"aucuns"|"aucunes"),
  "de"=>matches!(raw.to_lowercase().as_str(),"kein"|"keine"|"keinen"|"keinem"|"keiner"|"keines"),_=>false
 }
}
fn numeric(row:&Value)->bool{
 let tag=row["observedStructuralTag"].as_str().unwrap_or("");
 !tag.contains("NumType=Ord")&&(tag.contains("NumType=Card")||row["partOfSpeech"]=="NUM"||row["dependentRole"].as_str().is_some_and(|v|v.starts_with("nummod")))
}
fn nominal(row:&Value)->bool{matches!(row["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"PRON"|"ADJ"))}
fn parent(row:&Value)->Option<u64>{row["predictedParent"].as_u64().filter(|v|*v>0)}
fn original_target(id:u64,tokens:&BTreeMap<u64,&Value>)->Option<u64>{
 let mut at=id;let mut seen=BTreeSet::new();while seen.insert(at){
  let row=*tokens.get(&at)?;let next=parent(row)?;if next==at{return None;}let n=*tokens.get(&next)?;
  if !numeric(n)&&nominal(n){return Some(next);}
  if !numeric(n)&&!matches!(n["dependentRole"].as_str(),Some("fixed"|"flat"|"compound"|"goeswith"|"conj")){return None;}
  at=next;
 }None
}
fn attached_to(mut id:u64,target:u64,numerals:&BTreeSet<u64>,tokens:&BTreeMap<u64,&Value>)->bool{let mut seen=BTreeSet::new();while seen.insert(id){if id==target||numerals.contains(&id){return true;}let Some(next)=tokens.get(&id).and_then(|row|parent(row))else{return false;};id=next;}false}
fn operator(prefix:&str)->Option<&'static str>{let p=prefix.to_ascii_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");for (suffix,kind) in [("no fewer than","min"),("not less than","min"),("no more than","max"),("not more than","max"),("at least","min"),("at most","max"),("more than","exclusive-min"),("less than","exclusive-max"),("fewer than","exclusive-max"),("exactly","exact")]{if p.ends_with(suffix){return Some(kind);}}None}
/// Decode cardinal roles from the exact selected structural contract.
/// Count/value interpretation is conditional on the original role, not
/// proof that a document quantity, object or desired effect exists.
pub fn acquire(contract:&Value,source:&str,language:&str)->Value{
 if contract["originalSha256"]!=super::hash(source.as_bytes()){return json!({"state":"original-source-quantity-scope-unavailable","originalQuantityMeaningEstablished":false});}
 let tokens=contract["sourceTokens"].as_array().into_iter().flatten().filter_map(|row|{exact(source,row)?;Some((row["tokenId"].as_u64()?,row))}).collect::<BTreeMap<_,_>>();
 let mut by_target=BTreeMap::<u64,Vec<u64>>::new();let mut unresolved=Vec::new();let mut negatives=BTreeMap::<u64,Vec<u64>>::new();
 for (&id,row) in &tokens{
  let Some(raw)=exact(source,row)else{continue;};
  if negative_determiner(row,raw,language){if let Some(target)=original_target(id,&tokens){negatives.entry(target).or_default().push(id);}else{unresolved.push(json!({"actualOriginalTokenId":id,"originalSpan":row["originalSpan"],"originalText":raw,"reason":"negative-determiner-attachment-unresolved"}));}continue;}
  if !numeric(row){continue;}
  if let Some(target)=original_target(id,&tokens){by_target.entry(target).or_default().push(id);}else{unresolved.push(json!({"actualOriginalTokenId":id,"originalSpan":row["originalSpan"],"originalText":raw,"reason":"original-number-nominal-attachment-unresolved"}));}
 }
 let targets=by_target.keys().chain(negatives.keys()).copied().collect::<BTreeSet<_>>();let mut rows=Vec::new();
 for target in targets{
  let Some(role)=tokens.get(&target)else{continue;};let mut ids=by_target.remove(&target).unwrap_or_default();ids.sort_by_key(|id|span(tokens[id]));
  let neg=negatives.remove(&target).unwrap_or_default();
  let original_role=json!({"actualOriginalTargetTokenId":target,"actualOriginalTargetRoleSpan":role["originalSpan"],"actualOriginalTargetRoleText":role["originalText"],"actualOriginalTargetDependencyRole":role["dependentRole"]});
  if ids.is_empty(){
   if neg.len()==1{let row=tokens[&neg[0]];rows.push(json!({"actualOriginalTargetRole":original_role,"actualOriginalQuantityOperator":"exact-absence","actualOriginalQuantitySpan":row["originalSpan"],"actualOriginalQuantityText":row["originalText"],"actualOriginalQuantityTokenIds":neg,"minimum":0,"maximum":0,"conditionalOriginalNominalQuantity":true,"globalAbsenceEstablished":false,"actualObjectiveFulfillmentEstablished":false}));}
   else{unresolved.push(json!({"actualOriginalTargetRole":original_role,"actualOriginalNegativeDeterminerTokenIds":neg,"reason":"competing-negation-scope"}));}
   continue;
  }
  let mut runs=Vec::<Vec<u64>>::new();
  for id in ids{let Some(p)=span(tokens[&id])else{continue;};
   let contiguous=if let Some(run)=runs.last(){if let(Some(first),Some(last))=(run.first().and_then(|i|span(tokens[i])),run.last().and_then(|i|span(tokens[i]))){
    let middle=source.get(last[1]..p[0]);middle.is_some_and(|v|v.chars().all(|c|c.is_whitespace()||c=='-'||c=='–')||v.trim().eq_ignore_ascii_case("and")&&source.get(first[0]..p[1]).and_then(|v|cardinal_value(v,language)).is_some())
   }else{false}}else{false};
   if contiguous{runs.last_mut().unwrap().push(id);}else{runs.push(vec![id]);}
  }
  // An interval is not two conflicting exact cardinal assignments when
  // both independently attached original numerals are part of an exact
  // source range construction.
  if runs.len()==2&&neg.is_empty()&&language=="en"{
   let a=&runs[0];let b=&runs[1];
   if let(Some(af),Some(al),Some(bf),Some(bl))=(a.first().and_then(|id|span(tokens[id])),a.last().and_then(|id|span(tokens[id])),b.first().and_then(|id|span(tokens[id])),b.last().and_then(|id|span(tokens[id]))){
    let nom_ids=a.iter().chain(b).copied().collect::<BTreeSet<_>>();
    let previous=tokens.range(..*a.first().unwrap()).next_back().and_then(|(&id,row)|{let p=span(row)?;let form=exact(source,row)?;(source.get(p[1]..af[0])?.trim().is_empty()&&attached_to(id,target,&nom_ids,&tokens)).then_some((p,form))});
    let connector=source.get(al[1]..bf[0]).unwrap_or("").trim().to_ascii_lowercase();
    let exact_range=previous.is_some_and(|(_,word)|word.eq_ignore_ascii_case("between")&&connector=="and"||word.eq_ignore_ascii_case("from")&&connector=="to");
    if exact_range{let low=source.get(af[0]..al[1]).and_then(|v|cardinal_value(v,language));let high=source.get(bf[0]..bl[1]).and_then(|v|cardinal_value(v,language));if let (Some(low),Some(high))=(low,high){if low<=high{rows.push(json!({"actualOriginalTargetRole":original_role,"actualOriginalQuantitySpan":[af[0],bl[1]],"actualOriginalQuantityText":source.get(af[0]..bl[1]),"actualOriginalQuantityTokenIds":nom_ids,"actualOriginalQuantityOperator":"closed-range","actualOriginalQuantityOperatorSpan":previous.map(|(p,_)|p),"minimum":low,"maximum":high,"conditionalOriginalNominalQuantity":true,"globalAbsenceEstablished":false,"actualObjectiveFulfillmentEstablished":false}));continue;}}}
   }
  }
  if runs.len()!=1{
   unresolved.push(json!({"actualOriginalTargetRole":original_role,"actualOriginalCardinalTokenRuns":runs,"actualOriginalNegativeDeterminerTokenIds":neg,"reason":"distinct-original-quantity-readings-or-competing-scope","actualOriginalMeaningNotAssumed":true}));continue;
  }
  let run=&runs[0];let (Some(first),Some(last))=(run.first().and_then(|id|span(tokens[id])),run.last().and_then(|id|span(tokens[id])))else{continue;};let Some(raw)=source.get(first[0]..last[1])else{continue;};
  let Some(n)=cardinal_value(raw,language)else{unresolved.push(json!({"actualOriginalTargetRole":original_role,"actualOriginalQuantitySpan":[first[0],last[1]],"actualOriginalQuantityText":raw,"reason":"original-number-composition-unresolved"}));continue;};
  let numeric_ids=run.iter().copied().collect::<BTreeSet<_>>();
  let mut prefix_start=first[0];
  // Recover only qualifiers independently attached to the same numerical
  // or nominal scope, stopping at an unrelated original source token.
  for (&id,row) in tokens.range(..*run.first().unwrap()).rev(){let Some([a,b])=span(row)else{break;};if b>prefix_start||source.get(b..prefix_start).is_none_or(|v|!v.trim().is_empty())||!attached_to(id,target,&numeric_ids,&tokens)||!matches!(row["partOfSpeech"].as_str(),Some("ADV"|"ADP"|"PART"|"DET"|"ADJ"|"SCONJ"|"CCONJ")){break;}prefix_start=a;}
  let prefix=source.get(prefix_start..first[0]).unwrap_or("");let op=if language=="en"{operator(prefix)}else{None};
  if !neg.is_empty()&&!(matches!(op,Some("min"|"max"))&&neg.iter().all(|id|span(tokens[id]).is_some_and(|p|p[0]>=prefix_start&&p[1]<=first[0]))){unresolved.push(json!({"actualOriginalTargetRole":original_role,"actualOriginalCardinalTokenIds":run,"actualOriginalNegativeDeterminerTokenIds":neg,"reason":"positive-cardinal-and-negative-determiner-scope-compete"}));continue;}

  let (min,max)=match op{Some("min")=>(Some(n),None),Some("max")=>(Some(0),Some(n)),Some("exclusive-min")=>(n.checked_add(1),None),Some("exclusive-max")=>(Some(0),n.checked_sub(1)),_=>(Some(n),Some(n))};
  if matches!(op,Some("exclusive-min"))&&min.is_none()||matches!(op,Some("exclusive-max"))&&max.is_none(){unresolved.push(json!({"actualOriginalTargetRole":original_role,"actualOriginalQuantitySpan":[prefix_start,last[1]],"reason":"original-cardinal-bound-not-representable"}));continue;}
  rows.push(json!({"actualOriginalTargetRole":original_role,"actualOriginalQuantitySpan":[first[0],last[1]],"actualOriginalQuantityText":raw,"actualOriginalQuantityTokenIds":run,"actualOriginalQuantityOperatorSpan":[prefix_start,first[0]],"actualOriginalQuantityOperatorText":prefix,"actualOriginalQuantityOperator":op.unwrap_or("exact"),"minimum":min,"maximum":max,"conditionalOriginalNominalQuantity":true,"globalAbsenceEstablished":false,"actualObjectiveFulfillmentEstablished":false}));
 }
 json!({"schema":"asterion.control.original-scoped-quantity-candidates/1","actualOriginalObjectiveSha256":contract["originalSha256"],"actualOriginalSourceStructuralRevision":contract["sourceStructureRevision"],"actualOriginalSourceLanguage":language,"actualOriginalQuantityRoleCandidates":rows,"actualUnresolvedOriginalQuantityScopes":unresolved,"originalQuantityMeaningEstablished":false,"externalEffectsAuthorized":false})
}
