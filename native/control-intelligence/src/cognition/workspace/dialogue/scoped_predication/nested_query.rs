//! Native interrogative binders belong to the grammatical roles they query,
//! not to the matrix clause or every occurrence of an interrogative spelling.
//! Embedded/relative content remains attributed. Matching retains an exact
//! renewable agenda over source-qualified tree roles and independent bindings.
use super::*;

#[derive(Clone,Debug)]pub(super) struct Binder{pub variable:String,pub head:u64,pub interrogative:u64,pub path:Vec<String>,pub original:Value}
fn question_root(nodes:&[Value])->Option<&Value>{let rows=nodes.iter().filter(|n|n["head"]==0&&pos(n)=="VERB").collect::<Vec<_>>();if let [n]=rows.as_slice(){Some(*n)}else{None}}
fn overt_int(n:&Value)->bool{feature(tag(n),"PronType").is_some_and(|v|v.split(',').all(|f|f=="Int"))}
fn relation(n:&Value)->&str{rel(n).split(':').next().unwrap_or("")}
fn path_to_root(nodes:&[Value],head:u64,root:u64)->Option<Vec<String>>{let mut path=vec![];let mut current=head;let mut seen=BTreeSet::new();while current!=root{if !seen.insert(current){return None;}let n=nodes.iter().find(|n|id(n)==Some(current))?;path.push(rel(n).into());current=n["head"].as_u64()?;if current==0{return None;}}Some(path)}
/// A source interrogative in a relative clause is not automatically a
/// matrix answer. An overt extracted question may bind a nested nominal
/// argument when the original token precedes the matrix predicate and the
/// dependency path carries that argument through a complement. A contained
/// interrogative is kept as part of the original embedded scope instead.
pub(super) fn binders(nodes:&[Value],ask:bool)->BTreeMap<u64,Binder>{
 if !ask{return BTreeMap::new();}let Some(root)=question_root(nodes)else{return BTreeMap::new();};let Some(root_id)=id(root)else{return BTreeMap::new();};let Some((root_start,_))=span(root)else{return BTreeMap::new();};let mut rows=vec![];
 for token in nodes.iter().filter(|n|overt_int(n)){
  let Some(i)=id(token)else{continue;};let Some((a,_))=span(token)else{continue;};let head=if pos(token)=="DET"&&relation(token)=="det"{token["head"].as_u64().unwrap_or(0)}else{i};
  let Some(n)=nodes.iter().find(|n|id(n)==Some(head))else{continue;};if !matches!(pos(n),"PRON"|"NOUN"|"PROPN")||!matches!(relation(n),"nsubj"|"obj"|"iobj"|"obl"){continue;}
  let Some(path)=path_to_root(nodes,head,root_id)else{continue;};if path.is_empty()||path.iter().any(|r|matches!(r.split(':').next(),Some("acl"|"advcl"|"conj"|"csubj"))){continue;}
  let nested=path.len()>1;
  if nested&&(i!=head||a>=root_start||!path.iter().skip(1).all(|r|matches!(r.split(':').next(),Some("ccomp"|"xcomp")))){continue;}
  rows.push((a,head,i,path,token.clone()));
 }
 rows.sort_by_key(|r|(r.0,r.1));let count=rows.len();let mut result=BTreeMap::new();let mut ambiguous=BTreeSet::new();for (ordinal,(_,head,interrogative,path,original))in rows.into_iter().enumerate(){if result.contains_key(&head){ambiguous.insert(head);continue;}let variable=if count==1{"answer".into()}else{format!("answer_{}",ordinal+1)};result.insert(head,Binder{variable,head,interrogative,path,original});}for head in ambiguous{result.remove(&head);}result
}
pub(super) fn receipt(binders:&BTreeMap<u64,Binder>)->Value{json!(binders.values().map(|b|json!({"actualRequestedVariable":b.variable,"actualGrammaticalRoleHead":b.head,"actualOriginalInterrogativeToken":b.original,"actualOriginalInterrogativeId":b.interrogative,"actualDependencyRolePathToMatrix":b.path,"actualNestedRoleNotEmbeddedWorldAssertion":true})).collect::<Vec<_>>())}

/// The exact native tree is used as the constraint carrier. Only an overt
/// bound source interrogative may create a variable. Named/nominal/literal
/// source answers remain scoped to this source role, not separate facts.
fn is_nominal_tree(v:&Value)->bool{matches!(v["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"NUM"))}
fn source_operand(v:&Value)->Option<(Value,bool)>{
 let forms=v["lexicalIdentity"]["alternatives"].as_array()?;if forms.is_empty(){return None;}
 let children=v["children"].as_array()?;let pos=v["partOfSpeech"].as_str()?;let grammatical_only=children.iter().all(|n|matches!(n["relation"].as_str(),Some("case"|"punct"|"mark")));
 if pos=="PROPN"&&grammatical_only&&forms.len()==1{return Some((forms[0].clone(),false));}
 if pos=="NUM"&&grammatical_only&&forms.len()==1{let scalar=serde_json::from_str::<Value>(forms[0].as_str()?).ok()?.as_number()?.clone();return Some((Value::Number(scalar),false));}
 if pos=="NOUN"{return Some((json!({"descriptionHead":v["lexicalIdentity"],"descriptionConstraints":children}),true));}
 None
}
#[derive(Clone,Serialize,Deserialize)]enum Task{Pair{source:Value,query:Value},Set{source:Vec<Value>,query:Vec<Value>,used:BTreeSet<usize>,at:usize,next:usize}}
#[derive(Clone,Serialize,Deserialize)]struct Alternative{tasks:Vec<Task>,bindings:Bindings,identity_unresolved:bool,proofs:Vec<Value>}
#[derive(Clone,Serialize,Deserialize)]pub(super) struct Join{frontier:Vec<Alternative>}
pub(super) enum Progress{Pending,Binding{bindings:Bindings,unresolved:bool,proofs:Vec<Value>},Complete}
fn varying(query:&Value)->bool{!semantic::variables(query).is_empty()}
/// Non-variable predicate/operator fields cannot be broadened by a nested
/// query. Trees with requested roles become separate exact set joins.
pub(super) fn start(source:&Value,query:&Value,negative:bool)->Option<Join>{
 let mut tasks=vec![];for field in ["aspectAlternatives","actualFiniteRootMood","auxiliaryOperators","mandatorySourceModifiers","mandatoryEmbeddedClauseScopes","particleOperators","actualNegationAttachesToRoot"]{
  let(a,b)=(&source[field],&query[field]);if a==b{continue;}if !matches!(field,"mandatoryEmbeddedClauseScopes"|"mandatorySourceModifiers"){return None;}let(a,b)=(a.as_array()?,b.as_array()?);if a.len()!=b.len(){return None;}tasks.push(Task::Set{source:a.clone(),query:b.clone(),used:BTreeSet::new(),at:0,next:0});
 }
 if negative&&source["tenseAlternatives"]!=query["tenseAlternatives"]||!negative&&nonempty(&query["tenseAlternatives"])&&source["tenseAlternatives"]!=query["tenseAlternatives"]{return None;}
 Some(Join{frontier:vec![Alternative{tasks,bindings:Bindings::new(),identity_unresolved:false,proofs:vec![]}]})
}
fn shape_eligible(source:&Value,query:&Value)->bool{
 if source==query{return true;}if query["actualRequestedNestedRole"].is_object(){return source["relation"]==query["relation"]&&is_nominal_tree(source);}
 if query["actualEmbeddedSourceScope"].is_object(){return source["role"]==query["role"]&&source["embeddedWorldTruthNotAsserted"]==query["embeddedWorldTruthNotAsserted"];}
 query.is_object()&&source.is_object()&&source["relation"]==query["relation"]&&source["partOfSpeech"]==query["partOfSpeech"]
}
/// Independent lexical scope is not changed by adjective agreement
/// inflection in another native language. The actual dependency role must
/// agree; semantic number/tense/polarity/quantifier features on other
/// grammatical roles are not ignored.
fn grammatical_equivalence(source:&Value,query:&Value)->Option<Value>{
 let left=source["sourceGrammaticalFeatures"].as_array()?;let right=query["sourceGrammaticalFeatures"].as_array()?;
 let lf=left.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();let rf=right.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 if lf.len()!=left.len()||rf.len()!=right.len(){return None;}if lf==rf{return Some(Value::Null);}
 if source["lexicalIdentity"]["language"]==query["lexicalIdentity"]["language"]||source["relation"]!="amod"||query["relation"]!="amod"||source["partOfSpeech"]!="ADJ"||query["partOfSpeech"]!="ADJ"{return None;}
 if lf.iter().copied().filter(|v|!v.starts_with("Case=")&&!v.starts_with("Number=")).collect::<BTreeSet<_>>()!=rf.iter().copied().filter(|v|!v.starts_with("Case=")&&!v.starts_with("Number=")).collect::<BTreeSet<_>>(){return None;}
 Some(json!({"actualOriginalSourceAgreementFeatures":lf,"actualOriginalQueryAgreementFeatures":rf,"actualSameNativeAdjectivalModificationRole":true,"actualOnlyAgreementMorphologyExcludedFromSemanticEquality":true,"actualNoSemanticQuantifierOrTemporalFeatureIgnored":true}))
}
impl Join{
 pub(super) fn step(&mut self,banks:&mut concept_projection::Banks,c:&AtomicBool)->Result<Progress,String>{
  if c.load(Ordering::Acquire){return Ok(Progress::Pending);}let Some(mut branch)=self.frontier.pop()else{return Ok(Progress::Complete);};let Some(task)=branch.tasks.pop()else{return Ok(Progress::Binding{bindings:branch.bindings,unresolved:branch.identity_unresolved,proofs:branch.proofs});};
  match task{
   Task::Pair{source,query}=>{
    if source==query{self.frontier.push(branch);return Ok(Progress::Pending);}
    if !shape_eligible(&source,&query){return Ok(Progress::Pending);}
    if let Some(var)=semantic::variable(&query["actualRequestedNestedRole"]){
     let Some((value,uncertain))=source_operand(&source)else{return Ok(Progress::Pending);};
     let Some(wanted_children)=query["children"].as_array()else{return Ok(Progress::Pending);};let Some(source_children)=source["children"].as_array()else{return Ok(Progress::Pending);};
     if wanted_children.iter().any(|n|!matches!(n["relation"].as_str(),Some("case"|"punct"|"mark"))){return Ok(Progress::Pending);}let actual_grammar=source_children.iter().filter(|n|matches!(n["relation"].as_str(),Some("case"|"punct"|"mark"))).cloned().collect::<Vec<_>>();if actual_grammar.len()!=wanted_children.len(){return Ok(Progress::Pending);}if !wanted_children.is_empty(){branch.tasks.push(Task::Set{source:actual_grammar,query:wanted_children.clone(),used:BTreeSet::new(),at:0,next:0});}
     if !semantic::unify(&json!({"var":var}),&value,&mut branch.bindings)?{return Ok(Progress::Pending);}branch.identity_unresolved|=uncertain;branch.proofs.push(json!({"actualOriginalNestedRequestedVariable":var,"actualSourceScopedBoundRoleTree":source,"actualNativeRequestedRoleTree":query,"actualSourceScopePreserved":true,"actualEntityIdentityStillUnresolved":uncertain,"actualNestedWorldFactNotAsserted":true}));self.frontier.push(branch);return Ok(Progress::Pending);
    }
    if query["actualEmbeddedSourceScope"].is_object(){branch.tasks.push(Task::Pair{source:source["actualEmbeddedSourceScope"].clone(),query:query["actualEmbeddedSourceScope"].clone()});self.frontier.push(branch);return Ok(Progress::Pending);}
    let Some(grammar)=grammatical_equivalence(&source,&query)else{return Ok(Progress::Pending);};if grammar.is_object(){branch.proofs.push(grammar);}
    if source["lexicalIdentity"]!=query["lexicalIdentity"]{let part=query["partOfSpeech"].as_str().unwrap_or("");match banks.exact_tree_lexical(&source["lexicalIdentity"],&query["lexicalIdentity"],part,c){
     Ok(Some(proof))=>branch.proofs.push(json!({"actualNativeNestedTreeRole":query["relation"],"actualIndependentlyQualifiedNestedLexicalTransfer":proof})),Ok(None)=>return Ok(Progress::Pending),Err(e)=>{branch.tasks.push(Task::Pair{source,query});self.frontier.push(branch);return Err(e);}
    }}
    let Some(a)=source["children"].as_array()else{return Ok(Progress::Pending);};let Some(b)=query["children"].as_array()else{return Ok(Progress::Pending);};if a.len()!=b.len(){return Ok(Progress::Pending);}branch.tasks.push(Task::Set{source:a.clone(),query:b.clone(),used:BTreeSet::new(),at:0,next:0});self.frontier.push(branch);
   },
   Task::Set{source,mut query,used,at,next}=>{
    if at>=query.len(){self.frontier.push(branch);return Ok(Progress::Pending);}
    if at==0&&next==0{query.sort_by_key(varying);}
    if next>=source.len(){return Ok(Progress::Pending);}
    let candidate=source[next].clone();let wanted=query[at].clone();let available=!used.contains(&next)&&shape_eligible(&candidate,&wanted)&&!(0..next).any(|i|!used.contains(&i)&&source[i]==candidate);
    let mut continuation=branch.clone();continuation.tasks.push(Task::Set{source:source.clone(),query:query.clone(),used:used.clone(),at,next:next+1});self.frontier.push(continuation);
    if available{let mut taken=used;taken.insert(next);branch.tasks.push(Task::Set{source,query,used:taken,at:at+1,next:0});branch.tasks.push(Task::Pair{source:candidate,query:wanted});self.frontier.push(branch);}
   },
  }Ok(Progress::Pending)
 }
}
