//! Source-grounded propositional reference to retained conversational
//! intentions. Compare independently acquired predicate/argument trees,
//! not isolated topic words, and never turn a matching goal into fact or
//! authority. Full lexical/role/scope coverage is distinct from a partial
//! or ambiguous proposal; actual prior objective identity resolves only
//! the current conversational reference.
use super::*;
const FIELD:&str="pendingSourceIntentPropositionalAlignment";
const SCHEMA:&str="asterion.control.source-intent-propositional-alignment/1";
#[derive(Clone,Serialize,Deserialize)]
struct Tree{token:Value,relation:String,children:Vec<Tree>,features:BTreeMap<String,String>,root:bool}
#[derive(Clone,Serialize,Deserialize)]
struct Frame{language:String,source_hash:String,revision:String,root:Tree,original_scope:Value}
#[derive(Clone,Serialize,Deserialize)]
struct PriorFrames{frames:Vec<Frame>,complete:bool}
#[derive(Clone,Serialize,Deserialize)]
struct Match{level:u8,proof:Value}
#[derive(Clone,Serialize,Deserialize)]
struct Inventory{forms:BTreeMap<String,Value>,concepts:BTreeSet<String>,complete:bool,source_witnesses:Vec<Value>}
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{schema:String,binding:String,witness:Value,source_rows:Vec<(String,String)>,index:usize,choices:Vec<Value>,source_frames:Vec<Frame>,target_memo:BTreeMap<String,Value>,lexical_memo:BTreeMap<String,Inventory>,pair_memo:BTreeMap<String,Option<Match>>,work:u64}
pub(super) enum Progress{Complete(Vec<Value>,u64),Pending(Value,u64)}
struct Engine<'a>{memory:u64,remaining:u64,used:u64,english:control_language_structure::lexical_knowledge::Bank,foreign:control_language_structure::interlingual_bank::Bank,lexical:&'a mut BTreeMap<String,Inventory>,pairs:&'a mut BTreeMap<String,Option<Match>>,cancel:&'a AtomicBool}
fn part(token:&Value)->&str{token["partOfSpeech"].as_str().unwrap_or("")}
fn tag(token:&Value)->&str{token["observedStructuralTag"].as_str().unwrap_or("")}
fn rel(token:&Value)->&str{token["dependentRole"].as_str().unwrap_or("")}
fn parent(token:&Value)->Option<u64>{token["predictedParent"].as_u64()}
fn id(token:&Value)->Option<u64>{token["tokenId"].as_u64()}
fn surface(token:&Value)->&str{token["originalText"].as_str().unwrap_or("")}
fn span(token:&Value)->Option<(usize,usize)>{Some((token["originalSpan"][0].as_u64()?.try_into().ok()?,token["originalSpan"][1].as_u64()?.try_into().ok()?))}
fn feature<'a>(tag:&'a str,k:&str)->Option<&'a str>{tag.split('|').find_map(|s|s.split_once('=').filter(|(key,_)|*key==k).map(|(_,v)|v))}
fn source_tokens(contract:&Value)->Option<(String,BTreeMap<u64,Value>,BTreeMap<u64,Vec<u64>>)>{
 let text=contract["originalObjective"].as_str()?.to_owned();if contract["originalSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return None;}
 let mut tokens=BTreeMap::new();let mut children=BTreeMap::<u64,Vec<u64>>::new();
 for token in contract["sourceTokens"].as_array()?{let (a,b)=span(token)?;let i=id(token)?;let p=parent(token)?;if a>=b||text.get(a..b)!=Some(surface(token))||tokens.insert(i,token.clone()).is_some(){return None;}if p!=0{children.entry(p).or_default().push(i);}}
 if tokens.is_empty()||tokens.values().any(|t|parent(t).is_none_or(|p|p!=0&&!tokens.contains_key(&p))){return None;}Some((text,tokens,children))
}
fn descendants(root:u64,children:&BTreeMap<u64,Vec<u64>>)->Option<BTreeSet<u64>>{let mut out=BTreeSet::new();let mut agenda=vec![root];while let Some(n)=agenda.pop(){if !out.insert(n){return None;}agenda.extend(children.get(&n).into_iter().flatten().copied());}Some(out)}
fn scope_markers(contract:&Value,root:u64)->Vec<Value>{contract["originalStructuralScopeGraph"]["scopeEdges"].as_array().into_iter().flatten().filter(|r|r["parentClauseTokenId"].as_u64()==Some(root)).cloned().collect()}
fn conjunctive_children(contract:&Value,tokens:&BTreeMap<u64,Value>,root:u64,language:&str)->Vec<u64>{
 let mut out=vec![];for edge in scope_markers(contract,root){if edge["actualPredictedAttachment"]!="conj"{continue;}let Some(child)=edge["childClauseTokenId"].as_u64()else{continue;};let Some(markers)=edge["originalOperatorMarkers"].as_array()else{continue;};let [marker]=markers.as_slice()else{continue;};let Some(token)=marker["originalMarker"]["tokenId"].as_u64().and_then(|i|tokens.get(&i))else{continue;};
  let node=json!({"relation":rel(token),"partOfSpeech":part(token),"surface":surface(token)});
  if super::super::composed_scope::original_operator(language,&node)==Some("all")&&marker["originalMarkerModifiers"].as_array().is_some_and(|v|v.is_empty()){out.push(child);}
 }out
}
fn features(node:&Value,is_root:bool)->BTreeMap<String,String>{
 let mut out=BTreeMap::new();
 for key in ["Polarity","Aspect","Tense","Voice","Number","Definite","PronType","Poss","NumType","Person","Degree","Reflex"]{
  // Predicate voice is normalized by independently observed grammatical
  // subject/agent roles below; its semantic polarity/aspect stay exact.
  if is_root&&matches!(key,"Voice"|"Number"|"Person"){continue;}if part(node)=="DET"&&key=="Number"&&!tag(node).contains("Poss=Yes"){continue;}
  if let Some(v)=feature(tag(node),key){out.insert(key.into(),v.into());}
 }
 out
}
fn grammatical_connector(t:&Value,p:&Value,root:bool)->bool{
 if part(t)=="PUNCT"{return true;}
 if root&&rel(t)=="aux:pass"&&!tag(t).contains("Polarity=Neg"){return true;}
 if root&&rel(t)=="mark"&&matches!(part(t),"PART"|"ADP")&&tag(p).contains("VerbForm=Inf")&&!tag(t).contains("Polarity=Neg"){return true;}
 false
}
fn tree(root:u64,tokens:&BTreeMap<u64,Value>,children:&BTreeMap<u64,Vec<u64>>,split:&BTreeSet<u64>,active:&mut BTreeSet<u64>,is_root:bool,passive:bool)->Option<Tree>{
 let token=tokens.get(&root)?.clone();if !active.insert(root){return None;}
 let relation=if is_root{"predicate".into()}else if passive&&rel(&token)=="nsubj:pass"{"obj".into()}else if passive&&rel(&token)=="obl:agent"{"nsubj".into()}else{rel(&token).into()};
 let source_passive=children.get(&root).into_iter().flatten().filter_map(|i|tokens.get(i)).any(|t|matches!(rel(t),"nsubj:pass"|"aux:pass"));
 let mut sub=vec![];for i in children.get(&root).into_iter().flatten(){let child=tokens.get(i)?;
  if split.contains(i)||grammatical_connector(child,&token,is_root)||passive&&rel(&token)=="obl:agent"&&rel(child)=="case"&&children.get(i).is_none_or(Vec::is_empty){continue;}
  let node=tree(*i,tokens,children,split,active,false,source_passive)?;sub.push(node);
 }
 active.remove(&root);
 Some(Tree{features:features(&token,is_root),token,relation,children:sub,root:is_root})
}
fn frame_roots(contract:&Value,language:&str,initial:&[u64])->Option<Vec<Frame>>{
 let(_,tokens,children)=source_tokens(contract)?;
 let mut roots=initial.to_vec();let mut added=roots.iter().copied().collect::<BTreeSet<_>>();let partial=contract["actualSourceGoalComponentWasPartiallyRevised"]==true;let mut at=0;while at<roots.len(){for child in conjunctive_children(contract,&tokens,roots[at],language){if !partial&&added.insert(child){roots.push(child);}}at+=1;}
 let mut frames=vec![];for r in roots{let node=tokens.get(&r)?;if !matches!(part(node),"VERB"|"AUX"|"ADJ"|"NOUN"){return None;}let mut split=conjunctive_children(contract,&tokens,r,language).into_iter().collect::<BTreeSet<_>>();
  if rel(node)=="conj"{for i in children.get(&r).into_iter().flatten(){let Some(marker)=tokens.get(i)else{continue;};let value=json!({"relation":rel(marker),"partOfSpeech":part(marker),"surface":surface(marker)});if super::super::composed_scope::original_operator(language,&value)==Some("all"){split.insert(*i);}}}
  let mut active=BTreeSet::new();let root=tree(r,&tokens,&children,&split,&mut active,true,false)?;
  frames.push(Frame{language:language.into(),source_hash:contract["originalSha256"].as_str()?.into(),revision:contract["sourceStructureRevision"].as_str()?.into(),root,original_scope:json!({"actualOriginalClauseRootTokenId":r,"actualOriginalScopeEdges":scope_markers(contract,r),"actualIndependentlySplitSourceConjunctions":split,"actualOriginalClauseObligation":contract["candidateObligations"].as_array().into_iter().flatten().find(|o|o["clauseId"].as_u64()==Some(r))})});}
 Some(frames)
}
/// The matrix discourse operation owns the request, while embedded content
/// names the original goal. Only actual structural attachments and a
/// complete source clause graph admit this reading; a separate temporal
/// or hypothetical clause is never swallowed as a reference.
pub(super) fn target_content(contract:&Value,matrix:u64,language:&str)->Option<Value>{
 let(text,tokens,children)=source_tokens(contract)?;let mut selected=vec![];let mut seen=BTreeSet::new();
 for edge in contract["originalStructuralScopeGraph"]["scopeEdges"].as_array()?{
  let Some(child)=edge["childClauseTokenId"].as_u64()else{continue;};
  if !matches!(edge["actualPredictedAttachment"].as_str(),Some("ccomp"|"xcomp"|"acl"|"acl:relcl")){continue;}
  if !tokens.get(&child).is_some_and(|t|matches!(part(t),"VERB"|"AUX"|"ADJ")){continue;}
  let Some(parent_clause)=edge["parentClauseTokenId"].as_u64()else{continue;};
  if parent_clause!=matrix{continue;}
  if edge["originalOperatorMarkers"].as_array().is_some_and(|markers|markers.iter().any(|m|m["candidateOperatorMeanings"].as_array().is_some_and(|v|v.iter().any(|w|matches!(w.as_str(),Some("conditional-trigger"|"exception-condition"|"subordinate-reported-explanation"|"reported-contrast")))))){continue;}
  if seen.insert(child){selected.push((child,edge.clone()));}
 }
 if selected.is_empty(){return None;}let ids=selected.iter().map(|(i,_)|*i).collect::<Vec<_>>();let mut all=BTreeSet::new();
 for root in &ids{all.extend(descendants(*root,&children)?);}
 let frames=frame_roots(contract,language,&ids)?;if frames.is_empty(){return None;}
 let mut outer=BTreeMap::<u64,Value>::new();for root in &ids{let mut cursor=*root;let mut path=BTreeSet::new();while path.insert(cursor){let Some(parent)=tokens.get(&cursor).and_then(parent).filter(|v|*v!=0&&*v!=matrix)else{break;};if let Some(noun)=tokens.get(&parent).filter(|t|matches!(part(t),"NOUN"|"PROPN")){
   for child in children.get(&parent).into_iter().flatten().filter(|i|!all.contains(i)){let Some(t)=tokens.get(child)else{continue;};if !matches!(part(t),"PROPN"|"NOUN"|"ADJ"|"NUM")||!matches!(rel(t).split(':').next(),Some("compound"|"flat"|"amod"|"nmod"|"nummod")){continue;}
    outer.insert(*child,json!({"actualOriginalOuterReferenceModifier":t,"actualOriginalReferenceHead":noun,"actualOuterReferenceAttachment":rel(t)}));
   }
  }cursor=parent;}}
 let original_spans=all.iter().filter_map(|i|tokens.get(i)).filter_map(|t|{let(a,b)=span(t)?;Some(json!({"actualOriginalTokenId":id(t),"actualOriginalSourceSpan":[a,b],"actualOriginalSourceText":text.get(a..b)?}))}).collect::<Vec<_>>();
 Some(json!({"actualOriginalReferentialContentClauseIds":ids,"actualOriginalMatrixClauseId":matrix,"actualNativeSourceAttachmentWitnesses":selected,"actualOriginalReferentialContentTokenIds":all,"actualExactOriginalContentSpans":original_spans,"actualOriginalContentFrames":frames,"actualOuterReferenceConstraintTokens":outer.into_values().collect::<Vec<_>>(),"actualOriginalSourceTextSha256":contract["originalSha256"],"originalSourceLanguage":language,"actualPriorIntentCandidateNotNewActionAuthority":true}))
}
pub(super) fn reading_key(v:&Value)->Value{
 fn key(t:&Tree)->Value{let mut children=t.children.iter().map(key).collect::<Vec<_>>();children.sort_by_key(Value::to_string);json!([t.relation,t.token["originalSpan"],t.token["partOfSpeech"],t.features,children])}
 let rows=decode::<Vec<Frame>>(&v["actualOriginalContentFrames"],"original reference-content meaning key").unwrap_or_default();
 json!([rows.iter().map(|f|key(&f.root)).collect::<Vec<_>>(),v["actualOuterReferenceConstraintTokens"]])
}
fn model(language:&str,memory:u64)->Result<Option<&'static control_language_structure::StructureModel>,String>{if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>Ok(Some(m)),Err(e)if e.starts_with("E_RESOURCE")=>Err(e),Err(e)=>Err(e)}}else{Ok(control_language_structure::multilingual_pack::get(language,memory)?.map(|p|&p.model))}}
fn part_code(pos:&str)->Option<&'static str>{match pos{"VERB"|"AUX"=>Some("v"),"NOUN"=>Some("n"),"ADJ"=>Some("a"),"ADV"=>Some("r"),_=>None}}
fn qualified_forms(forms:&BTreeMap<String,Value>)->BTreeSet<String>{let actual=forms.iter().filter(|(_,r)|r["basis"]!="exact-original-surface").map(|(s,_)|s.clone()).collect::<BTreeSet<_>>();if actual.is_empty(){forms.keys().cloned().collect()}else{actual}}
impl Engine<'_>{
 fn charge(&mut self,work:u64)->Result<(),String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source intent proposition alignment".into());}if self.remaining<work{return Err("E_RESOURCE: renewable source intent proposition alignment work".into());}self.remaining-=work;self.used=self.used.saturating_add(work);Ok(())}
 fn inventory(&mut self,f:&Frame,node:&Tree)->Result<Inventory,String>{let key=json!([f.language,f.revision,node.token]).to_string();if let Some(row)=self.lexical.get(&key){return Ok(row.clone());}self.charge(1)?;
  let Some(m)=model(&f.language,self.memory)?else{return Err("E_SOURCE: source intent native language model unavailable".into());};if m.revision!=f.revision{return Err("E_SOURCE: original source intent grammar revision changed".into());}
  let forms=super::super::source_lexical_forms::token_forms(m,&node.token,self.memory/2)?;let mut concepts=BTreeSet::new();let mut complete=true;let mut witnesses=vec![];
  if let Some(pos)=part_code(part(&node.token)){for form in qualified_forms(&forms){self.charge(1)?;
   if f.language=="en"{let rows=self.english.original_candidates(&form,pos,self.cancel)?;complete&=!rows.is_empty();concepts.extend(rows.keys().cloned());witnesses.push(json!({"actualOriginalSourceLemma":form,"actualOriginalLexicalSenseOrdinals":rows}));}
   else{let kind=match pos{"v"=>"VERB","a"=>"ADJ","r"=>"ADV",_=>"NOUN"};let source=self.foreign.source_lemma_evidence(&f.language,&form,Some(kind),self.cancel)?;let rows=self.foreign.english_senses(&f.language,&form,Some(kind),self.cancel)?;let ids=rows.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();complete&=!ids.is_empty()&&source["originalUnmappedSourceSenseRows"].as_array().is_some_and(|v|v.is_empty());concepts.extend(ids);witnesses.push(json!({"actualOriginalSourceLemma":form,"actualOriginalMappedSourceSenses":rows,"actualOriginalSourceLexicalInventory":source}));}
  }}else{complete=false;}
  let result=Inventory{forms,concepts,complete,source_witnesses:witnesses};self.lexical.insert(key,result.clone());Ok(result)
 }
 fn orientation(&mut self,f:&Frame,node:&Tree,synset:&str,inventory:&Inventory)->Result<BTreeMap<String,Value>,String>{
  let arity=if node.children.iter().any(|c|c.relation=="obj"){2}else{1};let mut out=BTreeMap::new();
  for lemma in qualified_forms(&inventory.forms){self.charge(1)?;if f.language=="en"{if let Some(w)=self.english.original_verb_role_witness(&lemma,synset,arity,self.cancel)?{out.insert(lemma,w);}continue;}
   let Some(concept)=self.english.original_concept(synset,self.cancel)?else{continue;};let members=concept["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|s|s.to_lowercase().replace('_'," ")).collect::<BTreeSet<_>>();
   for member in members{self.charge(1)?;let Some(frame)=self.english.original_verb_role_witness(&member,synset,arity,self.cancel)?else{continue;};
    let lookup=match control_language_structure::parallel_argument_runtime::lookup(&f.language,&lemma,&member,self.memory/4){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)};let Some(source)=lookup else{continue;};
    let docs=source["actualSourceExamples"]["shownEvents"].as_array().into_iter().flatten().filter_map(|row|{let mapped=|role:&str|row["roles"].as_array().into_iter().flatten().any(|w|w["sourceRole"]==role&&w["targetRole"]==role&&(w["independentAnchor"].is_object()||w["independentIdentityWitness"].is_object()));if mapped("nsubj")&&(arity==1||mapped("obj")){row["document"].as_str()}else{None}}).collect::<BTreeSet<_>>();
    if docs.len()>=2{out.insert(member,json!({"actualOriginalEnglishVerbFrame":frame,"actualIndependentParallelSourceRoleWitnesses":source,"actualIndependentOriginalDocumentIdentities":docs}));}
   }
  }Ok(out)
 }
 fn lexical_match(&mut self,a:&Frame,x:&Tree,b:&Frame,y:&Tree)->Result<Option<Match>,String>{
  self.charge(1)?;let(xp,yp)=(part(&x.token),part(&y.token));if xp!=yp&&!(matches!(xp,"NOUN"|"PROPN")&&matches!(yp,"NOUN"|"PROPN"))&&!(x.root&&y.root&&matches!(xp,"VERB"|"AUX")&&matches!(yp,"VERB"|"AUX")){return Ok(None);}
  let raw_a=normalize(surface(&x.token));let raw_b=normalize(surface(&y.token));
  if matches!(xp,"PROPN"|"NUM")||matches!(yp,"PROPN"|"NUM"){return Ok((raw_a==raw_b&&xp==yp).then_some(Match{level:2,proof:json!({"actualExactOriginalNamedOrNumericSourceValue":raw_a})}));}
  if matches!(xp,"PRON"|"DET")&&xp==yp{
   if xp=="PRON"&&(!matches!(feature(tag(&x.token),"Person"),Some("1"|"2"))||feature(tag(&x.token),"Person")!=feature(tag(&y.token),"Person")){return Ok((a.language==b.language&&raw_a==raw_b).then_some(Match{level:0,proof:json!({"actualIdenticalOriginalUnresolvedPronoun":raw_a,"referentIdentityNotEstablished":true})}));}
   if !x.features.is_empty()&&x.features==y.features{return Ok(Some(Match{level:2,proof:json!({"actualOriginalGrammaticalRoleFeatures":x.features,"sourceParticipantOrDeterminerScopePreserved":true})}));}
  }
  if a.language==b.language&&raw_a==raw_b{return Ok(Some(Match{level:2,proof:json!({"actualExactOriginalLexicalSurface":raw_a,"actualSameSourceLanguage":a.language,"universalMeaningNotAsserted":true})}));}
  if part_code(xp).is_none()||part_code(yp).is_none(){return Ok(None);}
  let xi=self.inventory(a,x)?;let yi=self.inventory(b,y)?;let xf=qualified_forms(&xi.forms);let yf=qualified_forms(&yi.forms);
  if a.language==b.language&&!xf.is_disjoint(&yf){let common=xf.intersection(&yf).cloned().collect::<Vec<_>>();return Ok(Some(Match{level:if xf==yf||common.len()==1&&xf.len()==1&&yf.len()==1{2}else{1},proof:json!({"actualSharedOriginalMorphologicalLemmas":common,"actualSourceMorphology":xi.forms,"actualTargetMorphology":yi.forms})}));}
  let common=xi.concepts.intersection(&yi.concepts).cloned().collect::<Vec<_>>();if common.is_empty(){return Ok(None);}
  let mut level=if xi.complete&&yi.complete&&common.len()==1{1}else{0};let mut orientation=Value::Null;
  if x.root&&y.root&&matches!(xp,"VERB"|"AUX"){
   if let [concept]=common.as_slice(){let left=self.orientation(a,x,concept,&xi)?;let right=self.orientation(b,y,concept,&yi)?;
    let shared=left.keys().filter(|k|right.contains_key(*k)).cloned().collect::<Vec<_>>();
    // Native English verb-frame witnesses for two source synonyms can
    // share the exact original concept and transitive frame, rather than
    // a spelling. A foreign role projection requires independent corpus
    // orientation to the same original English predicate member.
    let native_pair=a.language=="en"&&b.language=="en"&&!left.is_empty()&&!right.is_empty();if shared.is_empty()&&!native_pair{level=0;}
    orientation=json!({"actualOriginalSourceRoleOrientation":left,"actualOriginalTargetRoleOrientation":right,"actualSharedCanonicalRoleMembers":shared,"actualSameOriginalEnglishVerbFrameDomain":native_pair});
   }else{level=0;}
  }
  Ok(Some(Match{level,proof:json!({"actualSharedOriginalLexicalConceptAlternatives":common,"actualOriginalSourceInventory":xi,"actualOriginalTargetInventory":yi,"actualIndependentPredicateRoleOrientation":orientation,"actualContextQualifiedSenseNotUniversalLexicalIdentity":true})}))
 }
 fn tree_match(&mut self,a:&Frame,x:&Tree,b:&Frame,y:&Tree)->Result<Option<Match>,String>{
  let key=digest("control.source-intent-structural-pair",&json!([a.language,a.source_hash,a.revision,x,b.language,b.source_hash,b.revision,y]))?;if let Some(v)=self.pairs.get(&key){return Ok(v.clone());}
  self.charge(1)?;let result=self.tree_uncached(a,x,b,y)?;self.pairs.insert(key,result.clone());Ok(result)
 }
 fn tree_uncached(&mut self,a:&Frame,x:&Tree,b:&Frame,y:&Tree)->Result<Option<Match>,String>{
  if x.relation!=y.relation||x.children.len()!=y.children.len(){return Ok(None);}
  let mut feature_level=2;for key in x.features.keys().chain(y.features.keys()).collect::<BTreeSet<_>>(){match(x.features.get(key),y.features.get(key)){(Some(a),Some(b))if a!=b=>return Ok(None),(Some(_),None)|(None,Some(_))=>{feature_level=0;},_=>{}}}
  let Some(lexical)=self.lexical_match(a,x,b,y)?else{return Ok(None);};
  let mut edges=BTreeMap::<usize,Vec<(usize,Match)>>::new();
  for(i,l)in x.children.iter().enumerate(){for(j,r)in y.children.iter().enumerate(){if l.relation!=r.relation{continue;}if let Some(m)=self.tree_match(a,l,b,r)?{edges.entry(i).or_default().push((j,m));}}}
  let Some((assignment,level,unique))=assignment(&edges,x.children.len(),self)?else{return Ok(None);};
  let witnesses=assignment.iter().map(|(i,j,m)|json!({"actualOriginalSourceChild":x.children[*i].token,"actualOriginalTargetChild":y.children[*j].token,"actualSourceSemanticRole":x.children[*i].relation,"actualIndependentChildAlignment":m.proof,"actualAlignmentLevel":m.level})).collect::<Vec<_>>();
  Ok(Some(Match{level:lexical.level.min(feature_level).min(level).min(if unique{2}else{0}),proof:json!({"actualOriginalSourceRoleToken":x.token,"actualOriginalTargetRoleToken":y.token,"actualMatchedDependencyRole":x.relation,"actualLexicalMeaningBridge":lexical.proof,"actualOriginalSourceScopeFeatures":x.features,"actualOriginalTargetScopeFeatures":y.features,"actualCompleteChildRoleAlignment":witnesses,"actualUniqueWholeRoleAssignment":unique,"allOriginalChildRolesAccountedFor":true})}))
 }
}
/// Polynomial augmenting source-role assignment. Complete matching at the
/// strongest available evidence level precedes any incomplete proposal.
fn perfect(edges:&BTreeMap<usize,Vec<(usize,Match)>>,size:usize,min:u8,banned:Option<(usize,usize)>,e:&mut Engine<'_>)->Result<Option<Vec<usize>>,String>{
 fn augment(i:usize,edges:&BTreeMap<usize,Vec<(usize,Match)>>,min:u8,banned:Option<(usize,usize)>,seen:&mut BTreeSet<usize>,owners:&mut BTreeMap<usize,usize>,e:&mut Engine<'_>)->Result<bool,String>{
  for (j,m) in edges.get(&i).into_iter().flatten(){e.charge(1)?;if m.level<min||banned==Some((i,*j))||!seen.insert(*j){continue;}let previous=owners.get(j).copied();if previous.is_none()||augment(previous.unwrap(),edges,min,banned,seen,owners,e)?{owners.insert(*j,i);return Ok(true);}}Ok(false)
 }
 let mut owners=BTreeMap::new();for i in 0..size{if !augment(i,edges,min,banned,&mut BTreeSet::new(),&mut owners,e)?{return Ok(None);}}let mut result=vec![0;size];for(j,i)in owners{result[i]=j;}Ok(Some(result))
}
fn assignment(edges:&BTreeMap<usize,Vec<(usize,Match)>>,size:usize,e:&mut Engine<'_>)->Result<Option<(Vec<(usize,usize,Match)>,u8,bool)>,String>{
 for level in [2,1,0]{let Some(path)=perfect(edges,size,level,None,e)?else{continue;};let mut unique=true;let mut rows=vec![];for(i,j)in path.into_iter().enumerate(){let Some((_,m))=edges.get(&i).and_then(|v|v.iter().find(|(k,_)|*k==j))else{return Err("E_INTEGRITY: source role assignment edge".into());};rows.push((i,j,m.clone()));if perfect(edges,size,level,Some((i,j)),e)?.is_some(){unique=false;}}return Ok(Some((rows,level,unique)));}Ok(None)
}
fn record_key(row:&Value)->String{json!([row["kind"],row["identity"],row["originalSource"]]).to_string()}
fn outer_constraints_match(row:&Value,w:&Value)->bool{
 let label=normalize(row["originalText"].as_str().unwrap_or(""));let words=label.split_whitespace().collect::<Vec<_>>();let source_language=w["sourceLanguage"].as_str().unwrap_or("");let target_language=row["originalSourceLanguage"].as_str().unwrap_or("");
 let exact_label=|raw:&str|{let v=normalize(raw);let phrase=v.split_whitespace().collect::<Vec<_>>();!phrase.is_empty()&&(words.windows(phrase.len()).any(|x|x==phrase.as_slice())||row["entities"].as_array().into_iter().flatten().any(|e|e.as_str().is_some_and(|t|normalize(t)==v)))};
 for reference in w["actualPropositionalReferenceContent"]["actualOuterReferenceConstraintTokens"].as_array().into_iter().flatten(){let token=&reference["actualOriginalOuterReferenceModifier"];
  // An acquired temporal reference operator is already enforced by the
  // original conversation chronology, not by repeating its spelling.
  if w["acquiredTemporalReferenceWitnesses"].as_object().into_iter().flatten().any(|(_,v)|v["sourceSpan"]==token["originalSpan"]){continue;}
  if source_language!=target_language&&part(token)!="PROPN"||!exact_label(surface(token)){return false;}
 }
 true
}
fn record_rows(s:&Interaction,w:&Value)->Vec<Value>{
 let op=w["operation"].as_str().unwrap_or("");let chronology=super::super::conversation_graph::retained_source_order(s);
 let active=s.discourse[super::FIELD]["currentIntentIdentities"].as_array().cloned().unwrap_or_default();
 let anchor=rows(s).iter().filter(|r|active.contains(&r["identity"])).filter_map(|r|r["originalSource"].as_str().and_then(|v|chronology.iter().position(|p|p==v))).min().or_else(||(!chronology.is_empty()).then_some(0));
 let temporal=w["temporalReferenceScope"].as_str().unwrap_or("unspecified");
 rows(s).into_iter().filter(|r|super::context_resume::eligibility(op,r)&&r["originalSource"]!=s.source&&outer_constraints_match(r,w)).filter(|r|{
  let current=active.contains(&r["identity"]);let position=r["originalSource"].as_str().and_then(|v|chronology.iter().position(|p|p==v));
  match temporal{"current"=>current,"prior"|"previous"=>!current&&position.is_some_and(|p|anchor.is_some_and(|a|p>a)),"latest"=>position.is_some(),_=>true}
 }).collect()
}
fn binding(s:&Interaction,witness:&Value,rows:&[(String,String)])->Result<String,String>{digest("control.source-intent-propositional-alignment-current",&json!([s.source,s.source_text_origin_offset,asterion_store::persistence::hash(s.text.as_bytes()),super::super::super::meaning_context::project_identity(s),s.knowledge.revision,witness,rows]))}
fn seal(p:&Cursor)->Result<Value,String>{let body=json!(p);Ok(json!({"body":body,"digest":digest("control.source-intent-propositional-alignment-state",&body)?}))}
fn current_cursor(s:&Interaction)->Option<Cursor>{let value=&s.discourse[FIELD];if value["digest"].as_str()!=digest("control.source-intent-propositional-alignment-state",&value["body"]).ok().as_deref(){return None;}let p=decode::<Cursor>(&value["body"],"source intent proposition reference continuation").ok()?;let current=record_rows(s,&p.witness).iter().map(|r|(record_key(r),r["digest"].as_str().unwrap_or("").to_owned())).collect::<Vec<_>>();if p.schema!=SCHEMA||p.source_rows!=current||p.binding!=binding(s,&p.witness,&current).ok()?||p.index>p.source_rows.len(){return None;}Some(p)}
pub(super) fn pending_witness(s:&Interaction)->Option<Value>{current_cursor(s).map(|p|p.witness)}
pub(super) fn retain(s:&mut Interaction,value:Value){s.discourse[FIELD]=value;}
pub(super) fn clear(s:&mut Interaction){s.discourse.as_object_mut().map(|m|m.remove(FIELD));}
pub(super) fn roots_pending(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();if let Some(cursor)=current_cursor(s){out.insert(s.source.clone());let selected=cursor.source_rows.iter().map(|(key,_)|key.clone()).collect::<BTreeSet<_>>();for row in rows(s){if selected.contains(&record_key(&row)){out.extend(row["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}}out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{if current_cursor(s).is_some()&&roots_pending(s).is_disjoint(removed){s.discourse[FIELD].clone()}else{Value::Null}}
fn original_component_authorized(s:&Interaction,row:&Value,contract:&Value)->bool{
 let Some(text)=contract["originalObjective"].as_str().filter(|v|!v.is_empty())else{return false;};if contract["originalSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return false;}
 if row["originalText"].as_str().is_some_and(|v|row["originalTextSha256"]==asterion_store::persistence::hash(v.as_bytes())&&(v==text||v.match_indices(text).count()==1)){return true;}
 let Some(source)=contract["actualComponentOriginalSource"].as_str().or_else(||row["originalSource"].as_str()).filter(|v|registered_utterance(v)&&row["sourceRoots"].as_array().is_some_and(|roots|roots.iter().any(|r|r==*v)))else{return false;};
 super::super::conversation_graph::entries(s).into_iter().any(|entry|entry["originalSource"]==source&&entry["originalText"].as_str().is_some_and(|v|v==text||v.match_indices(text).count()==1))
}
fn desired_predicates(row:&Value)->BTreeSet<String>{
 row["conditions"].as_array().into_iter().flatten().filter(|r|matches!(r["kind"].as_str(),Some("desired-goal-condition"|"conditional-desired-goal-content"|"question-content"|"original-task-condition"))).filter_map(|r|decode::<Atom>(&r["atom"],"actual retained original desired relation").ok()).filter_map(|a|{
  if a.predicate=="source_scoped_predication"{a.arguments.first()?.get("lemma")?.as_str().map(str::to_owned)}
  else if a.predicate.starts_with("event_"){None}else{Some(a.predicate.rsplit(':').next().unwrap_or(&a.predicate).to_owned())}
 }).collect()
}
fn roots_for_record(e:&mut Engine<'_>,row:&Value,contract:&Value,language:&str)->Result<Vec<u64>,String>{
 let Some((_,tokens,_))=source_tokens(contract)else{return Ok(vec![]);};let obligations=contract["candidateObligations"].as_array().cloned().unwrap_or_default();
 let roots=obligations.iter().filter_map(|r|r["clauseId"].as_u64()).filter(|i|tokens.get(i).is_some_and(|t|parent(t)==Some(0))).collect::<Vec<_>>();if let Some(spans)=contract["actualActiveGoalPredicateSpans"].as_array().filter(|v|!v.is_empty()){let active=obligations.iter().filter(|r|spans.contains(&r["predicateSpan"])).filter_map(|r|r["clauseId"].as_u64()).collect::<Vec<_>>();if !active.is_empty()||contract["actualSourceGoalComponentWasPartiallyRevised"]==true{return Ok(active);}}if contract["actualSourceGoalComponentWasPartiallyRevised"]==true{return Ok(vec![]);}
 let desired=desired_predicates(row);if desired.is_empty(){return Ok(roots);}
 // A volitional wrapper is not itself a desired action when the retained
 // native goal/query has an independently admitted action predicate.
 let mut actual=vec![];let Some(m)=model(language,e.memory)?else{return Ok(roots);};
 for r in &obligations{let Some(i)=r["clauseId"].as_u64()else{continue;};let Some(t)=tokens.get(&i)else{continue;};e.charge(1)?;
  let raw=normalize(surface(t));let forms=super::super::source_lexical_forms::token_forms(m,t,e.memory/2)?;
  if desired.contains(&raw)||qualified_forms(&forms).iter().any(|f|desired.contains(f)){actual.push(i);}
 }
 // The complete actual target content may already be represented by its
 // native goal predicates. Do not separately count their nested clauses.
 let chosen=if actual.is_empty(){roots}else{let set=actual.iter().copied().collect::<BTreeSet<_>>();actual.into_iter().filter(|i|{
  let mut cursor=*i;let mut seen=BTreeSet::new();while seen.insert(cursor){let Some(p)=tokens.get(&cursor).and_then(parent).filter(|v|*v!=0)else{return true;};if set.contains(&p){return false;}cursor=p;}false
 }).collect()};Ok(chosen)
}
fn prior_frames(s:&Interaction,row:&Value,e:&mut Engine<'_>)->Result<PriorFrames,String>{
 let Some(default_language)=row["originalSourceLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja"))else{return Ok(PriorFrames{frames:vec![],complete:false});};let original=&row["originalSourceObligationContract"];let mut contracts=vec![];let mut complete=true;
 let component_count=original["actualExpectedOriginalGoalComponentCount"].as_u64();let received=original["sourceComponentContracts"].as_array().map(Vec::len).unwrap_or(0);
 if component_count.is_some_and(|v|v>received as u64){complete=false;}
 for contract in std::iter::once(original).chain(original["sourceComponentContracts"].as_array().into_iter().flatten()){
  let language=contract["actualComponentOriginalLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or(default_language);
  if !original_component_authorized(s,row,contract){if contract["originalObjective"].is_string(){complete=false;}continue;}
  let Some(m)=model(language,e.memory)?else{complete=false;continue;};if contract["sourceStructureRevision"]==m.revision&&source_tokens(contract).is_some(){contracts.push((language.to_owned(),contract.clone()));}
  else if let Some(text)=contract["originalObjective"].as_str(){e.charge(32)?;let graph=control_language_structure::analyze(m,text,e.memory,e.cancel)?;let mut current=control_language_structure::objective::source_contract_from_graph(m,text,&graph,&Value::Null)?;
   for key in ["actualComponentOriginalSource","actualComponentOriginalLanguage","actualActiveOriginalGoalAtoms","actualActiveGoalPredicateSpans","actualSourceGoalComponentWasPartiallyRevised"]{if let Some(v)=contract.get(key){current[key]=v.clone();}}contracts.push((language.to_owned(),current));}
 }
 if contracts.is_empty(){if component_count.is_some_and(|v|v>1){return Ok(PriorFrames{frames:vec![],complete:false});}let Some(text)=row["originalText"].as_str().filter(|v|!v.is_empty()&&row["originalTextSha256"]==asterion_store::persistence::hash(v.as_bytes()))else{return Ok(PriorFrames{frames:vec![],complete:false});};
  let Some(m)=model(default_language,e.memory)?else{return Ok(PriorFrames{frames:vec![],complete:false});};e.charge(32)?;let graph=control_language_structure::analyze(m,text,e.memory,e.cancel)?;contracts.push((default_language.to_owned(),control_language_structure::objective::source_contract_from_graph(m,text,&graph,&Value::Null)?));
 }
 let mut frames=vec![];let mut seen=BTreeSet::new();for(language,contract)in &contracts{let roots=roots_for_record(e,row,contract,language)?;if roots.is_empty(){complete=false;continue;}let Some(mut current)=frame_roots(contract,language,&roots)else{complete=false;continue;};
  for f in current.drain(..){let key=json!([f.source_hash,f.original_scope["actualOriginalClauseRootTokenId"]]).to_string();if seen.insert(key){frames.push(f);}}
 }Ok(PriorFrames{complete:complete&&!frames.is_empty(),frames})
}
fn match_frames(e:&mut Engine<'_>,source:&[Frame],target:&[Frame],target_complete:bool)->Result<Option<Value>,String>{
 if source.is_empty()||target.is_empty()||source.len()>target.len(){return Ok(None);}
 let mut edges=BTreeMap::<usize,Vec<(usize,Match)>>::new();
 for(i,a)in source.iter().enumerate(){for(j,b)in target.iter().enumerate(){if let Some(m)=e.tree_match(a,&a.root,b,&b.root)?{edges.entry(i).or_default().push((j,m));}}}
 let Some((assignment,level,unique))=assignment(&edges,source.len(),e)?else{return Ok(None);};
 let mut matched=BTreeSet::new();let rows=assignment.into_iter().map(|(i,j,m)|{matched.insert(j);json!({"actualCurrentOriginalContentFrame":source[i],"actualRetainedOriginalObjectiveFrame":target[j],"actualNativeWholeScopeRoleAlignment":m.proof,"actualLexicalSemanticAlignmentLevel":m.level})}).collect::<Vec<_>>();
 let remaining=target.iter().enumerate().filter(|(i,_)|!matched.contains(i)).map(|(_,f)|f).collect::<Vec<_>>();
 let full=remaining.is_empty()&&target_complete;Ok(Some(json!({"actualWholeSourceReferentialContentAlignment":rows,"actualAllCurrentClauseRolesAndScopesAccountedFor":true,"actualAllRetainedObjectiveFramesCovered":full,"actualUnmentionedRetainedObjectiveFrames":remaining,"actualPriorSourceObjectiveScopeAcquisitionComplete":target_complete,"actualCompleteUniqueRoleAndClauseAssignment":unique,"actualSourceLexicalAlignmentLevel":level,"actualSourceContextQualifiedReference":level>=1&&unique&&full,"actualTargetContentNotNewTaskAuthority":true,"worldFactsAsserted":false})))
}
pub(super) fn resolve(s:&Interaction,witness:&Value,grant:&Value,c:&AtomicBool)->Result<Progress,String>{
 let records=record_rows(s,witness);let pins=records.iter().map(|r|(record_key(r),r["digest"].as_str().unwrap_or("").to_owned())).collect::<Vec<_>>();let pin=binding(s,witness,&pins)?;
 let mut p=if let Some(p)=current_cursor(s){p}else{let source_frames=decode::<Vec<Frame>>(&witness["actualPropositionalReferenceContent"]["actualOriginalContentFrames"],"actual source content frames for prior intent")?;Cursor{schema:SCHEMA.into(),binding:pin,witness:witness.clone(),source_rows:pins,index:0,choices:vec![],source_frames,target_memo:BTreeMap::new(),lexical_memo:BTreeMap::new(),pair_memo:BTreeMap::new(),work:0}};
 let work=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let resident=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(4).saturating_sub(crate::cognition::workspace::serialized_extent(&s.discourse[FIELD])?.saturating_mul(4));
 let available=memory.saturating_sub(resident);let mut used=0u64;let mut memory_gap=None;
 while p.index<records.len(){
  if used>=work||c.load(Ordering::Acquire){break;}
  let extent=crate::cognition::workspace::serialized_extent(&p)?.saturating_mul(8);if extent>available/3{memory_gap=Some(resident.saturating_add(extent.saturating_mul(3)));break;}
  let memory=available.saturating_sub(extent).max(1);let mut e=Engine{memory,remaining:work.saturating_sub(used),used:0,english:control_language_structure::lexical_knowledge::Bank::new(memory/4),foreign:control_language_structure::interlingual_bank::Bank::new(memory/3),lexical:&mut p.lexical_memo,pairs:&mut p.pair_memo,cancel:c};
  let row=&records[p.index];let key=record_key(row);let result=(||->Result<Option<Value>,String>{
   let frames=if let Some(v)=p.target_memo.get(&key){decode::<PriorFrames>(v,"retained exact source objective frames")?}else{let frames=prior_frames(s,row,&mut e)?;p.target_memo.insert(key.clone(),json!(frames));frames};
   match_frames(&mut e,&p.source_frames,&frames.frames,frames.complete)
  })();
  used=used.saturating_add(e.used.max(1).min(work.saturating_sub(used)));
  match result{
   Ok(Some(proof))=>{let strict=proof["actualSourceContextQualifiedReference"]==true;let position=row["originalSource"].as_str().and_then(|v|super::super::conversation_graph::retained_source_order(s).iter().position(|r|r==v));p.choices.push(json!({"record":row,"actualNativePropositionalReferenceAlignment":proof,"sourceLexicalTopicProposals":if strict{json!([])}else{json!([proof])},"actualRetainedConversationPosition":position,"actualSourceContextOnlyNotActionAuthority":true}));p.index+=1;},
   Ok(None)=>p.index+=1,
   Err(error)if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>{if error.starts_with("E_RESOURCE")&&e.remaining>0{memory_gap=Some(memory.saturating_mul(2).saturating_add(resident));}break;},
   Err(error)if error.starts_with("E_SOURCE")=>{p.index+=1;},Err(error)=>return Err(error)
  }
 }
 p.work=p.work.saturating_add(used);
 if p.index<records.len(){let mut state=seal(&p)?;state["blocker"]=if let Some(bytes)=memory_gap{json!({"kind":"memory","minimumMemoryBytes":bytes})}else{json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"},"minimumWork":work.saturating_mul(2).max(1)})};state["actualCompletedOriginalIntentRecords"]=json!(p.index);return Ok(Progress::Pending(state,used));}
 let mut choices=p.choices;
 if s.discourse[super::FIELD]["actualDeferredIntentIndexReferences"].as_array().is_some_and(|v|!v.is_empty()){for row in &mut choices{row["actualNativePropositionalReferenceAlignment"]["actualSourceContextQualifiedReference"]=json!(false);row["actualNativePropositionalReferenceAlignment"]["actualPriorIntentIndexDeferredByMemory"]=json!(true);row["sourceLexicalTopicProposals"]=json!([row["actualNativePropositionalReferenceAlignment"]]);}}
 let temporal=witness["temporalReferenceScope"].as_str().unwrap_or("");if matches!(temporal,"previous"|"latest")&&witness["operation"]!="compare"{if let Some(nearest)=choices.iter().filter_map(|r|r["actualRetainedConversationPosition"].as_u64()).min(){choices.retain(|r|r["actualRetainedConversationPosition"].as_u64()==Some(nearest));}}
 choices.sort_by_key(|r|(r["actualNativePropositionalReferenceAlignment"]["actualSourceContextQualifiedReference"]!=true,r["record"]["kind"]!="goal",r["record"]["originalSource"].to_string(),r["record"]["identity"].to_string()));
 choices.dedup_by(|a,b|a["record"]["identity"]==b["record"]["identity"]&&a["record"]["kind"]==b["record"]["kind"]||a["record"]["originalSource"]==b["record"]["originalSource"]&&[&a["record"]["kind"],&b["record"]["kind"]].into_iter().all(|k|matches!(k.as_str(),Some("task"|"goal")))&&a["actualNativePropositionalReferenceAlignment"]["actualSourceContextQualifiedReference"]==true&&b["actualNativePropositionalReferenceAlignment"]["actualSourceContextQualifiedReference"]==true);
 Ok(Progress::Complete(choices,used))
}
fn tree_span(t:&Tree,text:&str)->Option<(usize,usize)>{let mut agenda=vec![t];let mut ranges=vec![];while let Some(n)=agenda.pop(){ranges.push(span(&n.token)?);agenda.extend(&n.children);}ranges.sort();let &(start,mut end)=ranges.first()?;for(a,b)in ranges.into_iter().skip(1){if a<end||!text.get(end..a)?.chars().all(char::is_whitespace){return None;}end=b;}Some((start,end))}
fn role_delta(e:&mut Engine<'_>,old:&Frame,new:&Frame,old_text:&str,new_text:&str)->Result<Vec<Value>,String>{
 e.charge(1)?;let a=&old.root;let b=&new.root;
 let predicate=e.lexical_match(old,a,new,b)?;let same_predicate=predicate.as_ref().is_some_and(|p|p.level>=1);
 let mut edges=BTreeMap::<usize,Vec<(usize,Match)>>::new();
 for(i,x)in a.children.iter().enumerate(){for(j,y)in b.children.iter().enumerate(){if x.relation!=y.relation{continue;}if let Some(m)=e.tree_match(old,x,new,y)?{edges.entry(i).or_default().push((j,m));}}}
 let unchanged=|rows:&[(usize,usize,Match)]|rows.iter().map(|(i,j,m)|json!({"actualRetainedOriginalRole":a.children[*i],"actualCurrentCorrectionRole":b.children[*j],"actualSourceRoleMeaningAlignment":m.proof,"actualSemanticAlignmentLevel":m.level})).collect::<Vec<_>>();
 let mut out=vec![];
 // A new predicate or explicit source scope feature can replace the
 // prior one only when all other original roles remain exactly aligned.
 if a.children.len()==b.children.len()&&!a.children.is_empty(){
  if let Some((roles,level,unique))=assignment(&edges,a.children.len(),e)?{
   if unique&&level>=1{
    let features=a.features==b.features;
    if !same_predicate&&predicate.is_none()&&features{
     if let (Some((x,y)),Some((u,v)))=(span(&a.token),span(&b.token)){out.push(json!({"kind":"predicate-replacement","actualOldSourceFrame":old,"actualNewCorrectionFrame":new,"actualUnchangedRoleAlignments":unchanged(&roles),"actualChangedOldSourceSpan":[x,y],"actualChangedNewSourceSpan":[u,v],"actualOldSourceText":old_text.get(x..y),"actualReplacementSourceText":new_text.get(u..v),"actualSingleSemanticSlotChanged":true}));}
    }else if same_predicate&&!features{
     let differences=a.features.keys().chain(b.features.keys()).collect::<BTreeSet<_>>().into_iter().filter(|k|a.features.get(*k)!=b.features.get(*k)).collect::<Vec<_>>();
     if differences.len()==1&&matches!(differences[0].as_str(),"Polarity"|"Aspect"|"Tense"){out.push(json!({"kind":"predicate-scope-revision","actualOldSourceFrame":old,"actualNewCorrectionFrame":new,"actualUnchangedRoleAlignments":unchanged(&roles),"actualIndependentPredicateAlignment":predicate,"actualChangedScopeFeature":differences[0],"actualPriorScopeFeatures":a.features,"actualReplacementScopeFeatures":b.features,"actualSingleSemanticSlotChanged":true,"actualSurfaceSpliceRequiresSeparateMorphologicalReplay":true}));}
    }
   }
  }
 }
 if !same_predicate||a.features!=b.features{return Ok(out);}
 // Match all unchanged original roles, permitting only one explicitly
 // supplied changed role. Absence of an earlier role does not authorize
 // deleting it. A new role can be an additive requirement.
 for old_index in 0..a.children.len(){
  for new_index in 0..b.children.len(){e.charge(1)?;
   if a.children.len()!=b.children.len()||a.children[old_index].relation!=b.children[new_index].relation||edges.get(&old_index).is_some_and(|v|v.iter().any(|(j,m)|*j==new_index&&m.level>=1)){continue;}
   let left=(0..a.children.len()).filter(|i|*i!=old_index).collect::<Vec<_>>();let right=(0..b.children.len()).filter(|i|*i!=new_index).collect::<Vec<_>>();if left.is_empty(){continue;}
   let mut remaining=BTreeMap::new();for(i,old_i)in left.iter().enumerate(){for(j,new_i)in right.iter().enumerate(){if let Some((_,m))=edges.get(old_i).and_then(|v|v.iter().find(|(k,_)|k==new_i)){remaining.entry(i).or_insert_with(Vec::new).push((j,m.clone()));}}}
   let Some((roles,level,unique))=assignment(&remaining,left.len(),e)?else{continue;};if level<1||!unique{continue;}
   let roles=roles.into_iter().map(|(i,j,m)|(left[i],right[j],m)).collect::<Vec<_>>();
   let x=&a.children[old_index];let y=&b.children[new_index];let old_span=tree_span(x,old_text);let new_span=tree_span(y,new_text);
   out.push(json!({"kind":"argument-or-restriction-replacement","actualOldSourceFrame":old,"actualNewCorrectionFrame":new,"actualChangedSourceRole":x.relation,"actualOldSourceRole":x,"actualNewCorrectionRole":y,"actualIndependentPredicateAlignment":predicate,"actualUnchangedRoleAlignments":unchanged(&roles),"actualChangedOldSourceSpan":old_span.map(|(a,b)|[a,b]),"actualChangedNewSourceSpan":new_span.map(|(a,b)|[a,b]),"actualOldSourceText":old_span.and_then(|(a,b)|old_text.get(a..b)),"actualReplacementSourceText":new_span.and_then(|(a,b)|new_text.get(a..b)),"actualSingleSemanticSlotChanged":true}));
  }
 }
 if b.children.len()==a.children.len().saturating_add(1)&&!a.children.is_empty(){
  for added in 0..b.children.len(){let right=(0..b.children.len()).filter(|i|*i!=added).collect::<Vec<_>>();let mut remaining=BTreeMap::new();
   for i in 0..a.children.len(){for(j,new_i)in right.iter().enumerate(){if let Some((_,m))=edges.get(&i).and_then(|v|v.iter().find(|(k,_)|k==new_i)){remaining.entry(i).or_insert_with(Vec::new).push((j,m.clone()));}}}
   let Some((roles,level,unique))=assignment(&remaining,a.children.len(),e)?else{continue;};if level<1||!unique{continue;}let roles=roles.into_iter().map(|(i,j,m)|(i,right[j],m)).collect::<Vec<_>>();
   out.push(json!({"kind":"explicit-additional-source-constraint","actualOldSourceFrame":old,"actualNewCorrectionFrame":new,"actualAddedSourceRole":b.children[added],"actualIndependentPredicateAlignment":predicate,"actualUnchangedRoleAlignments":unchanged(&roles),"actualPriorSourceRolesAllPreserved":true,"actualSingleSemanticSlotChanged":true,"actualSurfaceSpliceRequiresSeparateGrammarReplay":true}));
  }
 }
 Ok(out)
}
pub(super) fn revision_delta(s:&Interaction,prior:&Value,prior_language:&str,next:&Value,next_language:&str,repair:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(old_text)=prior["originalObjective"].as_str()else{return Ok(None);};let Some(new_text)=next["originalObjective"].as_str()else{return Ok(None);};
 let Some((_,_old_tokens,_))=source_tokens(prior)else{return Ok(None);};let Some((_,new_tokens,_))=source_tokens(next)else{return Ok(None);};
 let old_ids=prior["candidateObligations"].as_array().into_iter().flatten().filter_map(|r|r["clauseId"].as_u64()).collect::<Vec<_>>();
 let mut new_ids=next["candidateObligations"].as_array().into_iter().flatten().filter_map(|r|r["clauseId"].as_u64()).filter(|i|new_tokens.get(i).is_some_and(|t|parent(t)==Some(0))).collect::<Vec<_>>();
 if let Some(matrix)=new_ids.first().copied(){if let Some(content)=target_content(next,matrix,next_language){let explicit=content["actualOriginalReferentialContentClauseIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<Vec<_>>();if !explicit.is_empty()&&repair["originalDelimitedScopeStart"].as_u64().is_some_and(|start|new_tokens.get(&matrix).and_then(span).is_some_and(|(_,b)|b as u64<=start)){new_ids=explicit;}}}
 let Some(old_frames)=frame_roots(prior,prior_language,&old_ids)else{return Ok(None);};let Some(mut new_frames)=frame_roots(next,next_language,&new_ids)else{return Ok(None);};if old_frames.is_empty()||new_frames.is_empty(){return Ok(None);}
 if let Some(end)=repair["originalDelimitedScopeStart"].as_u64(){for frame in &mut new_frames{frame.root.children.retain(|n|span(&n.token).is_none_or(|(_,b)|b as u64>end));}}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut lexical=BTreeMap::new();let mut pairs=BTreeMap::new();let mut e=Engine{memory,remaining:grant["work"].as_u64().unwrap_or(0),used:0,english:control_language_structure::lexical_knowledge::Bank::new(memory/4),foreign:control_language_structure::interlingual_bank::Bank::new(memory/3),lexical:&mut lexical,pairs:&mut pairs,cancel:c};
 let mut candidates=BTreeMap::<usize,Vec<(usize,Match)>>::new();let mut alternatives=vec![];
 for(i,new)in new_frames.iter().enumerate(){for(j,old)in old_frames.iter().enumerate(){let deltas=role_delta(&mut e,old,new,old_text,new_text)?;if let [delta]=deltas.as_slice(){candidates.entry(i).or_default().push((j,Match{level:2,proof:delta.clone()}));}else if !deltas.is_empty(){alternatives.extend(deltas);}}}
 let assignment=assignment(&candidates,new_frames.len(),&mut e)?;
 let mut actual=vec![];let mut unique=false;if let Some((rows,level,one))=assignment{unique=level>=1&&one&&alternatives.is_empty();actual=rows.into_iter().map(|(i,j,m)|json!({"actualCorrectionSourceClauseOrdinal":i,"actualPriorSourceClauseOrdinal":j,"actualSourceSemanticDelta":m.proof})).collect();}
 // Native graph matching proposals never mutate a host task or promote
 // a desired condition to factual knowledge. Cross-language deltas
 // preserve both literal originals; a byte splice is same-language only.
 Ok(Some(json!({"actualOriginalPriorObjectiveSha256":prior["originalSha256"],"actualOriginalCorrectionSourceSha256":next["originalSha256"],"actualOriginalCorrectionSource":repair["actualOriginalOwnerCorrectionSource"].as_str().filter(|v|registered_utterance(v)).unwrap_or(&s.source),"actualPriorSourceLanguage":prior_language,"actualCorrectionSourceLanguage":next_language,"actualCompleteUniqueTypedObjectiveRevision":unique,"actualSourceQualifiedClauseDeltas":actual,"actualCompetingTypedDeltas":alternatives,"actualAllOtherOriginalObjectiveClausesPreserved":true,"actualSameLanguageSurfaceSplicePermitted":unique&&prior_language==next_language,"actualSourceOwnerRepairWitness":repair,"actualSourceSemanticWork":e.used,"externalEffectsAuthorized":false,"hostObjectiveChanged":false})))
}
