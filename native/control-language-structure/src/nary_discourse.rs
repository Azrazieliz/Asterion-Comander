//! Original-source acquired recurrent coordination production. More than
//! two verified relations can be realized together when the original
//! source actually supports the list construction. Each emitted candidate
//! must independently replay every required subject/verb/object and every
//! token; no claim is obtained by grammar compression.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
const SOURCE:&str=include_str!("../assets/native-nary-discourse-profile.json");
fn identity(x:&str)->String{x.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")}
fn cap(x:&str)->String{let mut chars=x.chars();chars.next().map(|c|format!("{}{}",c.to_uppercase(),chars.as_str())).unwrap_or_default()}
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("")}
fn surface(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn child<'a>(ns:&'a[Value],root:u64,role:&'a str)->impl Iterator<Item=&'a Value>{ns.iter().filter(move|n|n["head"].as_u64()==Some(root)&&rel(n)==role)}
fn one(ns:&[Value],root:u64,role:&str)->Option<u64>{let mut a=child(ns,root,role);let id=id(a.next()?)?;a.next().is_none().then_some(id)}
fn nominal(ns:&[Value],root:u64,text:&str)->Option<(String,Value,BTreeSet<u64>)>{
 fn visit(ns:&[Value],root:u64,set:&mut BTreeSet<u64>)->Option<()>{if !set.insert(root){return None;}for n in ns.iter().filter(|n|n["head"].as_u64()==Some(root)){if rel(n)=="punct"&&matches!(surface(n),","|"."){continue;}if !matches!(rel(n).split(':').next()?,"det"|"amod"|"compound"|"flat"|"fixed"|"nummod"|"nmod"|"case"){return None;}visit(ns,id(n)?,set)?;}Some(())}
 let mut set=BTreeSet::new();visit(ns,root,&mut set)?;let mut spans=ns.iter().filter(|n|id(n).is_some_and(|i|set.contains(&i))).map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;spans.sort();if spans.windows(2).any(|p|text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}let a=spans.first()?.0;let b=spans.last()?.1;Some((text.get(a..b)?.to_owned(),json!([a,b]),set))
}
/// Source forms are provided by the existing original finite-morphology
/// inventory. Search at most six complete lexical surfaces per source
/// production and preserve the source witness for every chosen inflection.
pub fn candidates(rows:&[Value],forms:impl Fn(&str,&str)->Vec<Value>)->Result<Vec<Value>,String>{
 let profile:Value=serde_json::from_str(SOURCE).map_err(|e|e.to_string())?;let mut groups=BTreeMap::<String,Vec<(usize,String,String)>>::new();
 for(i,row)in rows.iter().enumerate(){if row["negative"]!=false||row["predicate"]=="be"{continue;}let Some(args)=row["arguments"].as_array()else{continue;};let [a,b]=args.as_slice()else{continue;};let(Some(subject),Some(object),Some(p))=(row["displaySubject"].as_str().or_else(||a.as_str()),row["displayObject"].as_str().or_else(||b.as_str()),row["predicate"].as_str())else{continue;};
  if subject.is_empty()||object.is_empty()||[subject,object,p].iter().any(|v|v.len()>256||!v.chars().all(|c|c.is_alphanumeric()||matches!(c,' '|'-'|'\''|'’'))){continue;}groups.entry(subject.into()).or_default().push((i,p.into(),object.into()));
 }
 let mut all=vec![];
 for (subject,cs)in groups{
  if cs.len()<3{continue;}
  for(pattern,witness)in profile["fitProductions"].as_object().into_iter().flatten(){let Some((middle,last))=pattern.split_once(" -> ")else{continue;};if !matches!(middle,","|"and")||!matches!(last,"and"|", and")||witness["documents"].as_u64().unwrap_or(0)<4||profile["heldoutProductionOccurrences"][pattern]["occurrences"].as_u64().unwrap_or(0)<2{continue;}
   // Every length used by default is present in independent fit documents.
   // Source length transfer is a separate capability, not a measured result.
   let maximum=witness["observedLengths"].as_object().into_iter().flat_map(|m|m.keys()).filter_map(|s|s.parse::<usize>().ok()).max().unwrap_or(0).min(6);
   for n in (3..=maximum.min(cs.len())).rev(){if witness["observedLengths"][&n.to_string()].as_u64().unwrap_or(0)==0{continue;}
    for chunk in cs.windows(n).take(4){let pools=chunk.iter().map(|(_,p,_)|forms(p,&subject).into_iter().filter(|r|r["surface"].as_str().is_some_and(|v|v.chars().all(char::is_alphabetic))).take(3).collect::<Vec<_>>()).collect::<Vec<_>>();if pools.iter().any(Vec::is_empty){continue;}
     let mut variations=vec![vec![0usize;n]];for i in 0..n{if pools[i].len()>1&&variations.len()<6{let mut row=vec![0;n];row[i]=1;variations.push(row);}}
     for choices in variations{let mut text=cap(&subject);let mut claims=vec![];for (i,((idx,p,obj),pool))in chunk.iter().zip(&pools).enumerate(){let f=&pool[choices[i]];let verb=f["surface"].as_str().unwrap();if i>0{let sep=if i+1==n{last}else{middle};if sep.starts_with(','){text.push(',');if sep==", and"{text.push_str(" and");}}else{text.push_str(" and");}}
      text.push_str(&format!(" {verb} {obj}"));claims.push(json!({"edge":idx,"verb":verb,"predicate":p,"object":obj,"sourceFiniteForm":f}));}
      text.push('.');all.push(json!({"text":text,"subject":subject,"claims":claims,"edgeIndices":chunk.iter().map(|r|r.0).collect::<Vec<_>>(),"pattern":pattern,"originalRecurrentProduction":witness,"sourceGrammarRevision":profile["revision"],"heldoutObservedProductionOccurrences":profile["heldoutProductionOccurrences"][pattern]["occurrences"],"generalizationBeyondSourceLengthClaimed":false}));if all.len()>=32{return Ok(all);}
     }
    }
   }
  }
 }
 Ok(all)
}
/// Read a generated candidate as independent structure, not the grammar's
/// own decoding trace. Accept only the complete shared-subject coordination
/// relation graph, the attested additive marker, and exact original spans.
pub fn verify(candidate:&Value,graph:&Value)->Option<Value>{
 let ns=graph["tokens"].as_array()?;let text=candidate["text"].as_str()?;let target=candidate["claims"].as_array()?;if !(3..=6).contains(&target.len()){return None;}let roots=ns.iter().filter(|n|n["head"]==0&&n["partOfSpeech"]=="VERB").collect::<Vec<_>>();let [root]=roots.as_slice()else{return None;};let rid=id(root)?;let subject=one(ns,rid,"nsubj")?;let(declared,ss,mut covered)=nominal(ns,subject,text)?;if identity(&declared)!=identity(candidate["subject"].as_str()?){return None;}
 let mut verbs=vec![*root];let mut k=0;let mut seen=BTreeSet::from([rid]);while k<verbs.len(){let head=id(verbs[k])?;for n in child(ns,head,"conj"){if n["partOfSpeech"]!="VERB"||!seen.insert(id(n)?){return None;}verbs.push(n);}k+=1;}verbs.sort_by_key(|v|v["byteSpan"][0].as_u64());if verbs.len()!=target.len()||id(verbs[0])!=Some(rid){return None;}
 let mut spans=vec![];let mut additive=0;for(i,(verb,t))in verbs.iter().zip(target).enumerate(){let v=id(verb)?;if !surface(verb).eq_ignore_ascii_case(t["verb"].as_str()?)||verb["tag"].as_str().is_some_and(|x|x.contains("Mood=Imp")||x.contains("VerbForm=Ger")||x.contains("Tense=Past")){return None;}if i>0&&child(ns,v,"nsubj").next().is_some(){return None;}let obj=one(ns,v,"obj")?;let (pronounced,span,ids)=nominal(ns,obj,text)?;if identity(&pronounced)!=identity(t["object"].as_str()?){return None;}covered.insert(v);covered.extend(ids);
  for x in child(ns,v,"cc"){if !surface(x).eq_ignore_ascii_case("and")||i==0{return None;}covered.insert(id(x)?);additive+=1;}
  spans.push(json!({"originalEdgeIndex":t["edge"],"subjectSpan":ss,"predicateSpan":verb["byteSpan"],"objectSpan":span,"subjectInherited":i>0,"sourceFiniteForm":t["sourceFiniteForm"]}));}
 for n in ns.iter().filter(|n|rel(n)=="punct"&&matches!(surface(n),","|".")){covered.insert(id(n)?);}if additive==0||ns.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return None;}
 let expected=candidate["pattern"].as_str()?;let expected_and=if expected.starts_with("and ->"){target.len()-1}else{1};if additive!=expected_and{return None;}
 let mut lexical=BTreeSet::new();for n in ns{let a=n["byteSpan"][0].as_u64()?as usize;let b=n["byteSpan"][1].as_u64()?as usize;if text.get(a..b)?!=surface(n)||a>=b||!lexical.insert((a,b)){return None;}}
 if lexical.iter().zip(lexical.iter().skip(1)).any(|(a,b)|a.1>b.0||text.get(a.1..b.0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}if lexical.first().is_none_or(|a|a.0!=0)||lexical.last().is_none_or(|a|a.1!=text.len()){return None;}
 Some(json!({"text":text,"edgeIndices":candidate["edgeIndices"],"sourceGraphCompressionScore":target.len()+1,"exactOriginalRelationalCoverage":true,"originalRhetoricalProduction":candidate["pattern"],"sourceNaryGrammarRevision":candidate["sourceGrammarRevision"],"fitOriginalSourceEvidence":candidate["originalRecurrentProduction"],"heldoutObservedProductionOccurrences":candidate["heldoutObservedProductionOccurrences"],"sourceRoleReplay":spans,"nativeReparsedDependencyGraph":graph,"allWordsCovered":true,"newSourceFactsAsserted":false,"externalEffectsAuthorized":false}))
}

/// A source-grammar segmentation of additive clauses. This is a second,
/// independently replayable reading path when the statistical whole-sentence
/// parser cannot represent many coordinated verbs. Resolve original syntax
/// from the emitted bytes and the original recurrent source production,
/// never from the intended predicate/argument rows.
pub fn source_segments(candidate:&Value)->Option<Vec<(usize,usize)>>{
 let text=candidate["text"].as_str()?;let body=text.strip_suffix('.')?;let (mid,last)=candidate["pattern"].as_str()?.split_once(" -> ")?;let (mid,last)=(match mid{","=>", ","and"=>" and ",_=>return None},match last{"and"=>" and ",", and"=>", and ",_=>return None});let n=candidate["claims"].as_array()?.len();if !(3..=6).contains(&n){return None;}let mut at=0;let mut parts=vec![];
 for i in 0..n-1{let marker=if i+2==n{last}else{mid};let end=at+body.get(at..)?.find(marker)?;let clause=body.get(at..end)?;if clause.is_empty()||clause.contains(',')||clause.contains(" and "){return None;}parts.push((at,end));at=end+marker.len();}
 let rest=body.get(at..)?;if rest.is_empty()||rest.contains(',')||rest.contains(" and "){return None;}parts.push((at,body.len()));Some(parts)
}
fn leaf(graph:&Value,text:&str)->Option<Value>{
 let ns=graph["tokens"].as_array()?;let roots=ns.iter().filter(|n|n["head"]==0&&n["partOfSpeech"]=="VERB").collect::<Vec<_>>();let [root]=roots.as_slice()else{return None;};let rid=id(root)?;if root["tag"].as_str().is_none_or(|t|!t.contains("VerbForm=Fin")||t.contains("Mood=Imp")||t.contains("Tense=Past")){return None;}
 let (subject,object)=(one(ns,rid,"nsubj")?,one(ns,rid,"obj")?);let(a,ap,mut covered)=nominal(ns,subject,text)?;let(b,bp,ids)=nominal(ns,object,text)?;covered.extend(ids);covered.insert(rid);
 for n in ns.iter().filter(|n|rel(n)=="punct"&&surface(n)=="."){covered.insert(id(n)?);}if ns.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return None;}
 let mut last=0;for n in ns{let lo=n["byteSpan"][0].as_u64()?as usize;let hi=n["byteSpan"][1].as_u64()?as usize;if lo<last||hi<=lo||text.get(lo..hi)?!=surface(n)||text.get(last..lo)?.chars().any(|x|!x.is_whitespace()){return None;}last=hi;}if last!=text.len(){return None;}
 Some(json!({"subject":a,"object":b,"surfaceVerb":surface(root),"subjectSpan":ap,"predicateSpan":root["byteSpan"],"objectSpan":bp,"actualNativeStructure":graph}))
}
/// Independently recover the *overt* first subject. A native parser reads the
/// exact first clause and no proposed target; competing subject readings must
/// agree. A separator schedule contributes only the attested grammatical
/// inheritance of this actually recovered source subject.
pub fn initial_segment(candidate:&Value)->Option<String>{let(a,b)=*source_segments(candidate)?.first()?;Some(format!("{}.",candidate["text"].as_str()?.get(a..b)?))}
pub fn inherited_segments(candidate:&Value,first_graphs:&[Value])->Option<Value>{
 let initial=initial_segment(candidate)?;let mut views=BTreeMap::new();for g in first_graphs{if let Some(row)=leaf(g,&initial){views.entry(json!([row["subject"],row["surfaceVerb"],row["object"],row["subjectSpan"],row["predicateSpan"],row["objectSpan"]]).to_string()).or_insert(row);}}
 if views.len()!=1{return None;}let first=views.into_values().next()?;let sb=first["subject"].as_str()?;let text=candidate["text"].as_str()?;let segments=source_segments(candidate)?;let inputs=segments.iter().skip(1).map(|&(a,b)|Some(json!({"exactInheritedReplayText":format!("{sb} {}.",text.get(a..b)?),"originalConjunctSpan":[a,b],"syntheticPrefixBytes":sb.len()+1}))).collect::<Option<Vec<_>>>()?;
 Some(json!({"initialSourceReading":first,"actualRecoveredSubject":sb,"actualInheritedConjunctInputs":inputs,"subjectNotObtainedFromIntendedClaims":true}))
}
pub fn verify_segmented(candidate:&Value,plan:&Value,replayed:&[Vec<Value>])->Option<Value>{
 let target=candidate["claims"].as_array()?;let selected=plan["actualInheritedConjunctInputs"].as_array()?;if replayed.len()!=selected.len()||replayed.len()+1!=target.len(){return None;}let first=&plan["initialSourceReading"];let subject=first["subject"].as_str()?;if identity(subject)!=identity(candidate["subject"].as_str()?){return None;}
 let eq=|row:&Value,t:&Value|identity(row["subject"].as_str().unwrap_or(""))==identity(subject)&&identity(row["object"].as_str().unwrap_or(""))==identity(t["object"].as_str().unwrap_or(""))&&row["surfaceVerb"].as_str().is_some_and(|v|t["verb"].as_str().is_some_and(|x|x.eq_ignore_ascii_case(v)));
 if !eq(first,&target[0]){return None;}let spans=source_segments(candidate)?;let subject_span=first["subjectSpan"].clone();let mut proofs=vec![json!({"originalEdgeIndex":target[0]["edge"],"subjectSpan":subject_span,"predicateSpan":first["predicateSpan"],"objectSpan":first["objectSpan"],"subjectInherited":false,"actualNativeStructure":first["actualNativeStructure"]})];
 for(i,gs)in replayed.iter().enumerate(){let req=&selected[i];let original=req["exactInheritedReplayText"].as_str()?;let (a,b)=spans[i+1];let prefix=req["syntheticPrefixBytes"].as_u64()?as usize;let mut views=BTreeMap::new();
  for g in gs{if let Some(row)=leaf(g,original){views.entry(json!([row["subject"],row["surfaceVerb"],row["object"],row["subjectSpan"],row["predicateSpan"],row["objectSpan"]]).to_string()).or_insert(row);}}
  if views.len()!=1{return None;}let row=views.into_values().next()?;if !eq(&row,&target[i+1]){return None;}
  let shift=|name:&str|->Option<Value>{let start=(row[name][0].as_u64()?as usize).checked_sub(prefix)?.checked_add(a)?;let end=(row[name][1].as_u64()?as usize).checked_sub(prefix)?.checked_add(a)?;if start>=end||end>b{return None;}Some(json!([start,end]))};
  proofs.push(json!({"originalEdgeIndex":target[i+1]["edge"],"subjectSpan":subject_span,"predicateSpan":shift("predicateSpan")?,"objectSpan":shift("objectSpan")?,"subjectInherited":true,"originalConjunctSpan":[a,b],"actualIndependentSegmentReplayText":original,"actualNativeStructure":row["actualNativeStructure"]}));
 }
 Some(json!({"text":candidate["text"],"edgeIndices":candidate["edgeIndices"],"sourceGraphCompressionScore":target.len()+1,"exactOriginalRelationalCoverage":true,"originalRhetoricalProduction":candidate["pattern"],"sourceNaryGrammarRevision":candidate["sourceGrammarRevision"],"fitOriginalSourceEvidence":candidate["originalRecurrentProduction"],"heldoutObservedProductionOccurrences":candidate["heldoutObservedProductionOccurrences"],"sourceRoleReplay":proofs,"independentSourceGrammarSegmentation":true,"wholeStatisticalSentenceParseQualified":false,"allOriginalClauseBytesAndConnectorsAccountedFor":true,"subjectInheritedFromActualOriginalFirstClauseNotIntent":true,"newSourceFactsAsserted":false,"externalEffectsAuthorized":false}))
}

/// Discover a possible additive source production directly from the user's
/// words. The placeholders supply only a length licensed by an actual
/// source production; no intended meaning, examples, latent target or
/// known predicate list is accepted by the reader.
pub fn source_reading_candidates(text:&str)->Result<Vec<Value>,String>{
 if text.len()>4096||text.trim()!=text||!text.ends_with('.')||text.contains(['?','!',';']){return Ok(vec![]);}let p:Value=serde_json::from_str(SOURCE).map_err(|e|e.to_string())?;let mut output=BTreeMap::new();
 for(pattern,row)in p["fitProductions"].as_object().into_iter().flatten(){if row["documents"].as_u64().unwrap_or(0)<4||p["heldoutProductionOccurrences"][pattern]["occurrences"].as_u64().unwrap_or(0)<2{continue;}
  for n in row["observedLengths"].as_object().into_iter().flat_map(|m|m.keys()).filter_map(|s|s.parse::<usize>().ok()).filter(|n|(3..=6).contains(n)){
   let proposal=json!({"text":text,"pattern":pattern,"claims":vec![Value::Null;n],"sourceGrammarRevision":p["revision"],"fitOriginalSourceEvidence":row,"heldoutObservedProductionOccurrences":p["heldoutProductionOccurrences"][pattern]["occurrences"],"sourceInterpretationBeforeSemanticTarget":true});
   if let Some(spans)=source_segments(&proposal){output.entry(spans).or_insert(proposal);}
  }
 }
 Ok(output.into_values().collect())
}
/// Interpret source-authored original coordination into exact lexical roles,
/// without comparing to a preselected semantic meaning. The caller must
/// still independently resolve the lexical predicates and reference roles
/// before treating the utterance as an attributed source proposition.
pub fn interpret_source_readings(candidate:&Value,plan:&Value,replayed:&[Vec<Value>])->Option<Value>{
 if candidate["sourceInterpretationBeforeSemanticTarget"]!=true{return None;}let n=candidate["claims"].as_array()?.len();let selected=plan["actualInheritedConjunctInputs"].as_array()?;if !(3..=6).contains(&n)||selected.len()+1!=n||replayed.len()!=selected.len(){return None;}
 let first=&plan["initialSourceReading"];let subject=first["subject"].as_str()?;let partitions=source_segments(candidate)?;let mut clauses=vec![json!({"subject":subject,"object":first["object"],"predicateSurface":first["surfaceVerb"],"subjectSpan":first["subjectSpan"],"predicateSpan":first["predicateSpan"],"objectSpan":first["objectSpan"],"subjectInherited":false,"actualNativeStructure":first["actualNativeStructure"]})];
 for(i,gs)in replayed.iter().enumerate(){let req=&selected[i];let input=req["exactInheritedReplayText"].as_str()?;let (a,b)=partitions[i+1];let prefix=req["syntheticPrefixBytes"].as_u64()?as usize;let mut readings=BTreeMap::new();for graph in gs{if let Some(row)=leaf(graph,input){readings.entry(json!([row["subject"],row["surfaceVerb"],row["object"],row["subjectSpan"],row["predicateSpan"],row["objectSpan"]]).to_string()).or_insert(row);}}
  if readings.len()!=1{return None;}let row=readings.into_values().next()?;if row["subject"]!=subject{return None;}let shift=|name:&str|->Option<Value>{let start=(row[name][0].as_u64()?as usize).checked_sub(prefix)?.checked_add(a)?;let end=(row[name][1].as_u64()?as usize).checked_sub(prefix)?.checked_add(a)?;if start>=end||end>b{return None;}Some(json!([start,end]))};
  clauses.push(json!({"subject":subject,"object":row["object"],"predicateSurface":row["surfaceVerb"],"subjectSpan":first["subjectSpan"],"predicateSpan":shift("predicateSpan")?,"objectSpan":shift("objectSpan")?,"subjectInherited":true,"originalConjunctSpan":[a,b],"actualIndependentSegmentReplayText":input,"actualNativeStructure":row["actualNativeStructure"]}));
 }
 Some(json!({"schema":"asterion.control.independent-source-additive-clause-reading/1","originalText":candidate["text"],"sourceGrammarRevision":candidate["sourceGrammarRevision"],"originalSourceProduction":candidate["pattern"],"fitOriginalSourceEvidence":candidate["fitOriginalSourceEvidence"],"heldoutObservedProductionOccurrences":candidate["heldoutObservedProductionOccurrences"],"sourceClausePartitions":partitions,"independentlyReadLexicalRoles":clauses,"sourceSemanticTargetsNotSupplied":true,"explicitOriginalSubjectRecovered":subject,"allOriginalSourceBytesAccountedFor":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
