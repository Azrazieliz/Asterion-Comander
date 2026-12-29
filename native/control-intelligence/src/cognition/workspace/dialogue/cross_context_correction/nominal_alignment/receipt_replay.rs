//! Independent replay of immutable original lexical-role attachment receipts.
//! A qualified learned transform cannot use a status flag to stand in for the
//! original source component occurrences, lexical witnesses, or bijection.
use super::*;
use sha2::{Digest,Sha256};
use std::{io::{self,Write},sync::{Mutex,OnceLock}};
struct HashWriter(Sha256);
impl Write for HashWriter{fn write(&mut self,bytes:&[u8])->io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->io::Result<()>{Ok(())}}
fn wire_hash(value:&Value)->Option<String>{let mut out=HashWriter(Sha256::new());serde_json::to_writer(&mut out,value).ok()?;Some(format!("{:x}",out.0.finalize()))}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit()))}
fn normalized(v:&str)->String{v.replace('_'," ").split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn source_span<'a>(text:&'a str,span:&Value)->Option<&'a str>{let a=usize::try_from(span[0].as_u64()?).ok()?;let b=usize::try_from(span[1].as_u64()?).ok()?;text.get(a..b).filter(|v|!v.is_empty())}
fn original_concept(row:&Value,id:&str)->bool{row["synset"]==id&&row["sourceRoot"]==control_language_structure::lexical_knowledge::SOURCE_ROOT&&pin(&row["originalSynsetFileSha256"])&&row["originalSynset"].is_object()}
fn lexical_sense(row:&Value,lang:&str,form:&str,lexical_part:&str,id:&str,legacy:bool)->bool{
 if lang=="en"{
  if row["actualNativeEnglishOriginalConceptId"]!=id{return false;}let concept=&row["actualNativeEnglishOriginalConcept"];if concept.is_null(){return legacy;}
  let original=&concept["originalSynset"];return original_concept(concept,id)&&row["sourceLanguage"]=="en"&&original["members"].as_array().is_some_and(|v|v.iter().filter_map(Value::as_str).any(|w|normalized(w)==normalized(form)))&&original["partOfSpeech"].as_str().is_some_and(|p|p==lexical_part||lexical_part=="a"&&p=="s");
 }
 let Some(ili)=row["ili"].as_str()else{return false;};let original=&row["englishOriginalConcept"];
 row["sourceLanguage"]==lang&&row["englishSourceSynset"]==id&&row["partOfSpeech"]==lexical_part&&row["exactSharedOriginalIli"]==true&&original_concept(original,id)&&original["originalSynset"]["ili"]==ili&&row["foreignSourceRows"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|r["ili"]==ili&&r["partOfSpeech"]==lexical_part&&r["foreignSourceSynset"].is_string()&&r["englishSourceSynsets"].as_array().is_some_and(|v|v.iter().any(|s|s==id))&&r["foreignSourceSurface"].as_str().is_some_and(|v|normalized(v)==normalized(form))))
}
fn exact_structure(text:&str,language:&str,components:&[Component],functions:&[Value],tokens:&[Value])->bool{
 let mut all=BTreeMap::<u64,(usize,&Value)>::new();let mut spans=vec![];
 for(i,n)in tokens.iter().enumerate(){let Some(id)=n["id"].as_u64()else{return false;};if id==0||all.insert(id,(i,n)).is_some(){return false;}let Some(raw)=source_span(text,&n["byteSpan"])else{return false;};if normalized(raw)!=normalized(n["surface"].as_str().unwrap_or("")){return false;}let(a,b)=(n["byteSpan"][0].as_u64().unwrap_or(0)as usize,n["byteSpan"][1].as_u64().unwrap_or(0)as usize);spans.push((a,b));}
 spans.sort_unstable();let mut previous=0usize;for(a,b)in spans{if a<previous||text.get(previous..a).is_none_or(|v|!v.chars().all(char::is_whitespace)){return false;}previous=b;}if text.get(previous..).is_none_or(|v|!v.chars().all(char::is_whitespace)){return false;}
 let content=components.iter().map(|r|(r.token,r.index)).collect::<BTreeMap<_,_>>();if content.len()!=components.len(){return false;}
 let nearest=|start:u64|->Option<Option<usize>>{let mut current=start;let mut seen=BTreeSet::new();while current!=0{if !seen.insert(current){return None;}if let Some(i)=content.get(&current){return Some(Some(*i));}current=all.get(&current)?.1["head"].as_u64()?;}Some(None)};
 let mut covered=BTreeSet::new();for row in components{let Some((i,n))=all.get(&row.token).copied()else{return false;};let Some(head)=n["head"].as_u64()else{return false;};let Some(parent)=nearest(head)else{return false;};if i!=row.index||!covered.insert(i)||!row.qualified_structure||row.parent!=parent||row.head!=(parent.is_none())||row.span!=n["byteSpan"]||row.surface!=source_span(text,&row.span).unwrap_or("").to_lowercase()||row.role!=role(n)||n["partOfSpeech"]!=row.pos||!row.forms.contains(&row.surface){return false;}}
 let mut required=BTreeMap::<usize,Vec<Value>>::new();for f in functions{let Some((i,n))=f["originalTokenId"].as_u64().and_then(|id|all.get(&id)).copied()else{return false;};let Some(head)=n["head"].as_u64()else{return false;};let Some(parent)=nearest(head)else{return false;};if !covered.insert(i)||f["sourceTokenIndex"]!=i||f["originalHeadTokenId"]!=head||f["actualOriginalContentParentIndex"]!=json!(parent)||f["originalSpan"]!=n["byteSpan"]||f["surface"]!=source_span(text,&f["originalSpan"]).unwrap_or("").to_lowercase()||f["originalPredictedRole"]!=role(n)||f["originalPredictedPartOfSpeech"]!=n["partOfSpeech"]{return false;}
  let pos=n["partOfSpeech"].as_str().unwrap_or("");let tag=n["tag"].as_str().unwrap_or("");let profiles=&f["actualOriginalMorphologicalProfiles"];let feature=|key:&str|control_language_structure::source_morphosyntax::unique_feature(profiles,key).or_else(||tag.split('|').find_map(|v|v.split_once('=').filter(|(k,_)|*k==key).map(|(_,v)|v.to_owned())));
  let article_type=feature("Definite").is_some()||feature("PronType").as_deref()==Some("Art")||language=="en"&&pos=="DET"&&role(n)=="det"&&matches!(f["surface"].as_str(),Some("a"|"an"|"the"));let quantified=foreign_roles::quantified_operator(n)||feature("Poss").as_deref()==Some("Yes")||feature("NumType").is_some()||feature("PronType").as_deref().is_some_and(|v|matches!(v,"Dem"|"Neg"|"Tot"|"Int"|"Rel"))||control_language_structure::role_normalization::explicitly_quantified(n)&&!article_type;let article=pos=="DET"&&role(n)=="det"&&!quantified&&article_type;
  if f["actualOriginalArticleMorphology"]!=article||f["actualOriginalGrammaticalPunctuation"]!=(pos=="PUNCT")||f["actualOriginalSemanticOperatorScopeRequired"]!=(!article&&pos!="PUNCT"){return false;}
  let mut path=vec![];let mut next=head;let mut seen=BTreeSet::new();while next!=0&&!content.contains_key(&next){if !seen.insert(next){return false;}let Some((_,node))=all.get(&next).copied()else{return false;};path.push(json!([node["surface"].as_str().unwrap_or("").to_lowercase(),node["relation"],node["partOfSpeech"]]));let Some(head)=node["head"].as_u64()else{return false;};next=head;}
  if f["actualOriginalFunctionParentPath"]!=json!(path){return false;}if f["actualOriginalSemanticOperatorScopeRequired"]==true{let Some(parent)=parent else{return false;};required.entry(parent).or_default().push(f.clone());}
 }
 covered.len()==tokens.len()&&components.iter().all(|row|required.get(&row.index).map(Vec::as_slice).unwrap_or(&[])==row.operator_scope.as_slice())
}
fn new_receipt(receipt:&Value,source:&str,target:&str,sl:&str,tl:&str)->bool{
 let input=&receipt["actualNominalAttachmentProofInput"];if input["schema"]!="asterion.control.original-nominal-attachment-replay/1"||input["sourceTextSha256"]!=asterion_store::persistence::hash(source.as_bytes())||input["targetTextSha256"]!=asterion_store::persistence::hash(target.as_bytes())||input["sourceLanguage"]!=sl||input["targetLanguage"]!=tl||!input["sourceModelRevision"].is_string()||!input["targetModelRevision"].is_string(){return false;}
 let(Ok(a),Ok(b))=(serde_json::from_value::<Vec<Component>>(input["sourceComponents"].clone()),serde_json::from_value::<Vec<Component>>(input["targetComponents"].clone()))else{return false;};let(Some(at),Some(bt),Some(af),Some(bf))=(input["sourceOriginalTokens"].as_array(),input["targetOriginalTokens"].as_array(),receipt["foreignOriginalGrammaticalTokens"].as_array(),receipt["canonicalOriginalGrammaticalTokens"].as_array())else{return false;};
 if !exact_structure(source,sl,&a,af,at)||!exact_structure(target,tl,&b,bf,bt){return false;}
 let al=a.iter().map(|x|(x.index,x)).collect::<BTreeMap<_,_>>();let bl=b.iter().map(|x|(x.index,x)).collect::<BTreeMap<_,_>>();let mut edges=BTreeMap::<usize,BTreeSet<usize>>::new();let Some(rows)=receipt["actualOriginalLexicalOverlap"].as_array()else{return false;};
 for row in rows{let(Some(i),Some(j))=(row["foreignOriginalTokenIndex"].as_u64().and_then(|v|usize::try_from(v).ok()),row["canonicalOriginalTokenIndex"].as_u64().and_then(|v|usize::try_from(v).ok()))else{return false;};let(Some(x),Some(y))=(al.get(&i),bl.get(&j))else{return false;};if !compatible(x,y)||row["foreignOriginalRole"]!=x.role||row["canonicalOriginalRole"]!=y.role||row["actualSourceHeadAlignment"]!=(x.head&&y.head){return false;}
  if row["actualExactSameOriginalComponent"]==true{if x.surface!=y.surface||row["foreignSourceWord"]!=x.surface||row["canonicalSourceWord"]!=y.surface||sl!=tl&&(x.pos!="PROPN"||y.pos!="PROPN"){return false;}}
  else{let(Some(xf),Some(yf),Some(part),Some(id))=(row["foreignSourceWord"].as_str(),row["canonicalSourceWord"].as_str(),row["actualSharedOriginalLexicalCategory"].as_str(),row["originalSharedIli"]["englishSourceSynset"].as_str())else{return false;};if !x.forms.contains(xf)||!y.forms.contains(yf)||row["foreignOriginalSpan"]!=x.span||row["canonicalOriginalSpan"]!=y.span||!lexical_sense(&row["originalSharedIli"],sl,xf,part,id,false)||!lexical_sense(&row["actualTargetOriginalConceptWitness"],tl,yf,part,id,false){return false;}}
  edges.entry(i).or_default().insert(j);
 }
 let extent=crate::cognition::workspace::serialized_extent(receipt).unwrap_or(0);let mut work=extent.saturating_mul(64);let cancel=AtomicBool::new(false);let Ok(Some((mapping,true,proof)))=attachment_assignment::complete(&a,&b,&edges,sl,tl,&mut work,extent.saturating_mul(16),&cancel)else{return false;};
 receipt["actualOriginalRoleAssignment"]==json!(mapping)&&receipt["actualParentPreservingRoleAssignment"]==proof&&receipt["foreignContentTokenIndices"]==json!(a.iter().map(|v|v.index).collect::<Vec<_>>())&&receipt["canonicalContentTokenIndices"]==json!(b.iter().map(|v|v.index).collect::<Vec<_>>())&&receipt["actualSourceHeadsAligned"]==true
}
/// Retain historical explicitly owner-validated role examples under their
/// previous evidence standard, but independently reconstruct the entire old
/// flat assignment from its actual exact lexical edges and occurrence sets.
/// No historical receipt is misrepresented as a new attachment proof.
fn legacy_receipt(receipt:&Value,source:&str,target:&str,sl:&str,tl:&str)->bool{
 let Ok(map)=serde_json::from_value::<BTreeMap<usize,usize>>(receipt["actualOriginalRoleAssignment"].clone())else{return false;};let(Some(left),Some(right),Some(rows))=(receipt["foreignContentTokenIndices"].as_array(),receipt["canonicalContentTokenIndices"].as_array(),receipt["actualOriginalLexicalOverlap"].as_array())else{return false;};let l=left.iter().filter_map(Value::as_u64).map(|v|v as usize).collect::<BTreeSet<_>>();let r=right.iter().filter_map(Value::as_u64).map(|v|v as usize).collect::<BTreeSet<_>>();if map.is_empty()||l.len()!=left.len()||r.len()!=right.len()||map.keys().copied().collect::<BTreeSet<_>>()!=l||map.values().copied().collect::<BTreeSet<_>>()!=r||map.len()!=r.len(){return false;}
 for(i,j)in map{if !rows.iter().any(|w|{
  if w["foreignOriginalTokenIndex"]!=i||w["canonicalOriginalTokenIndex"]!=j{return false;}
  let(Some(x),Some(y))=(w["foreignSourceWord"].as_str(),w["canonicalSourceWord"].as_str())else{return false;};if w["actualExactSameOriginalComponent"]==true{return x==y&&normalized(source).contains(&normalized(x))&&normalized(target).contains(&normalized(y));}
  let(Some(part),Some(id))=(w["actualSharedOriginalLexicalCategory"].as_str(),w["originalSharedIli"]["englishSourceSynset"].as_str())else{return false;};source_span(source,&w["foreignOriginalSpan"]).is_some()&&source_span(target,&w["canonicalOriginalSpan"]).is_some()&&lexical_sense(&w["originalSharedIli"],sl,x,part,id,true)&&lexical_sense(&w["actualTargetOriginalConceptWitness"],tl,y,part,id,true)
 }){return false;}}receipt["actualSourceHeadsAligned"]==true
}
struct Cache{age:u64,rows:BTreeMap<String,(bool,u64)>}
static CACHE:OnceLock<Mutex<Cache>>=OnceLock::new();
pub(super) fn checked(receipt:&Value,source:&str,target:&str,sl:&str,tl:&str)->bool{
 if receipt["fullLexicalComponentCoverage"]!=true||receipt["uniqueComponentRoleAlignment"]!=true||receipt["actualSourceHeadsAligned"]!=true{return false;}
 let languages=|a:&str,b:&str|receipt["actualSourceLanguage"].as_str().is_none_or(|v|v==a)&&receipt["actualTargetSourceLanguage"].as_str().is_none_or(|v|v==b);let orientation=if receipt["foreign"]==source&&receipt["canonical"]==target&&languages(sl,tl){(source,target,sl,tl)}else if receipt["foreign"]==target&&receipt["canonical"]==source&&languages(tl,sl){(target,source,tl,sl)}else{return false;};let(source,target,sl,tl)=orientation;
 if receipt["exactSourceLabel"]==true{return normalized(source)==normalized(target)&&(receipt["actualSameOriginalLanguageWholeLabel"]!=true||sl==tl&&receipt["actualSourceLanguage"]==sl&&receipt["actualTargetSourceLanguage"]==tl);}
 if receipt["actualSourceLanguage"]!=sl||receipt["actualTargetSourceLanguage"]!=tl{return false;}
 let Some(identity)=wire_hash(receipt)else{return false;};let cache=CACHE.get_or_init(||Mutex::new(Cache{age:0,rows:BTreeMap::new()}));if let Ok(mut c)=cache.lock(){c.age=c.age.saturating_add(1);let age=c.age;if let Some((result,seen))=c.rows.get_mut(&identity){*seen=age;return *result;}}
 let result=if receipt["actualNominalAttachmentProofInput"].is_object(){new_receipt(receipt,source,target,sl,tl)}else{legacy_receipt(receipt,source,target,sl,tl)};
 // A cache eviction only replays immutable evidence later. It cannot
 // remove a learned role competency or cap the supported source extent.
 if let Ok(mut c)=cache.lock(){c.age=c.age.saturating_add(1);let age=c.age;while c.rows.len().saturating_mul(192)>512*1024{let Some(key)=c.rows.iter().min_by_key(|(_,(_,a))|*a).map(|(k,_)|k.clone())else{break;};c.rows.remove(&key);}c.rows.insert(identity,(result,age));}result
}
