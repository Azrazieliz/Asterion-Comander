//! Independent original-source hierarchical role reference and relationship
//! alignment. Same wording is a candidate reference, not physical identity;
//! local hierarchy/connection/role evidence may disambiguate repeated names.
//! All matching is scope-delimited, no cross-source coordinate merging.
use super::*;
#[derive(Clone)]struct Name{phrase:String,refs:Vec<SourceRef>,anchor:String,authority:String,identifier:bool}
#[derive(Clone)]struct Role{id:String,scope:Scope,root:String,names:Vec<Name>}
#[derive(Clone)]struct Edge{other:String,family:String,outbound:bool,negative:bool,directional:bool,relation:String,refs:Vec<SourceRef>}
#[derive(Clone,Serialize,Deserialize)]struct Pair{a:String,b:String,phrase:String,score:f64,support:Vec<(String,String)>,conflicts:Vec<(String,String)>,name_refs:Vec<SourceRef>,anchors:[String;2],#[serde(default)]contexts:Vec<Value>,#[serde(default)]ambiguous_neighbors:usize,#[serde(default)]identifier:bool}
fn pin(s:&Scope)->Option<&str>{match s{Scope::Raster{pin,..}|Scope::Artifact{pin,..}=>Some(pin),_=>None}}
fn roots(refs:&[SourceRef])->BTreeSet<String>{refs.iter().map(|r|match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>source_root.clone()}).collect()}
// Descriptive terms may be case-folded, but source designators are
// opaque, not natural-language words. Preserve punctuation and case of
// each actual identifier token, including single-character and numeric
// labels; no arbitrary digit/letter equivalence or numeric conversion.
fn designator(s:&str)->bool{
 let count=s.chars().count();count>0&&s.chars().any(|c|c.is_alphanumeric())&&
 s.chars().all(|c|c.is_alphanumeric()||matches!(c,'-'|'_'|'.'|':'|'/'|'#'|'+'|'−'))&&
 (s.chars().any(|c|c.is_numeric()||matches!(c,'_'|':'|'/'|'#'|'+'|'−'))||s.chars().any(char::is_uppercase)&&(!s.chars().any(char::is_lowercase)||s.contains('-')))
}
fn identifier(s:&str)->bool{let whole=s.trim();whole.chars().count()==1&&whole.chars().all(char::is_alphanumeric)||s.split_whitespace().any(designator)}
// A multi-letter printed label might be typography rather than an
// opaque identifier. Keep its weaker descriptive-name alternative without
// changing the exact designator key or reference proof.
fn alphabetic_descriptive_alternative(s:&str)->bool{s.split_whitespace().all(|w|w.chars().count()>1&&w.chars().all(char::is_alphabetic))&&!s.trim().is_empty()}
fn with_descriptive_alternative(mut names:Vec<Name>,text:&str)->Vec<Name>{
 if alphabetic_descriptive_alternative(text){let phrase=text.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");for mut n in names.clone().into_iter().filter(|n|n.identifier){n.phrase=phrase.clone();n.identifier=false;n.authority=format!("descriptive-original-source-reading-alternative:{}",n.authority);names.push(n);}}
 names
}
fn name_phrase(s:&str)->String{s.split_whitespace().map(|w|if designator(w){w.to_owned()}else{w.to_lowercase()}).collect::<Vec<_>>().join(" ")}
fn valid_name(s:&str)->bool{!s.is_empty()&&s.chars().any(|c|c.is_alphanumeric())&&!matches!(s,"source"|"region"|"image"|"document"|"figure"|"object"|"candidate"|"unknown"|"text"|"heading")}
fn exact_original_role_cue(o:&Occurrence,c:&Cue)->bool{
 if !source_role_identity::cue_can_name(o,c)||!c.source_facts.iter().all(|r|o.source_facts.contains(r)){return false;}
 match &o.scope{
  Scope::Artifact{root,pin,..} if root==&o.source_root&&c.authority=="exact-selected-serialized-source-text"=>{
   // Actual selected text fragment must match its immutable byte-span
   // proof, not a normalized or truncated representation. A property
   // literal or arbitrary prose paragraph does not become an entity ID.
   let structured=o.observation_kind.contains("role-mention")||o.observation_kind.contains("label-anchor")||o.observation_kind.contains("vector-text")||o.observation_kind.contains("svg-text");
   structured&&c.source_facts.iter().any(|r|matches!(r,SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span_digest,source_byte_span,..}
    if source_root==root&&source_artifact_sha256==pin&&source_byte_span[1].saturating_sub(source_byte_span[0])==c.text.len() as u64&&source_byte_span_digest==&asterion_store::persistence::hash(c.text.as_bytes())))
  }
  // Raster text is admitted as a label on a distinct projected role only
  // through the current structurally revalidated symbol attachment.
  _=>false
 }
}
fn source_names(o:&Occurrence)->Vec<Name>{
 let prose=o.observation_kind=="exact-selected-original-prose-span";let heading=o.source_attributes.iter().any(|a|matches!(a["actualSourceTextHierarchyRole"].as_str(),Some("heading"|"list-item")));if prose&&!heading{return vec![];}let mut out=vec![];
 for cue in &o.source_cues{if !source_role_identity::cue_can_name(o,cue){continue;}let exact=identifier(&cue.text)&&exact_original_role_cue(o,cue);let phrase=if exact{name_phrase(&cue.text)}else{cue.text.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")};if !valid_name(&phrase)||!exact&&!phrase.chars().any(|c|c.is_alphabetic())||cue.authority.contains("objective")||cue.authority.contains("user")||cue.authority.contains("prior-memory"){continue;}let named=cue.authority.contains("text-geometry")||cue.authority.contains("serialized-source-text")||cue.authority.contains("attributed-original-document-text")||cue.authority.contains("ocr-hypothesis")||cue.authority.contains("class-hypothesis")||cue.authority.contains("conditional-phrase");if !named||identifier(&cue.text)&&!exact&&matches!(cue.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry"|"native-source-original-pixel-ocr-hypothesis"){continue;}if (cue.text.contains('\n')||cue.text.split_whitespace().count()>3&&cue.text.ends_with(['.','!','?']))&&!o.observation_kind.contains("role-mention"){continue;}
 out.extend(with_descriptive_alternative(vec![Name{phrase,refs:cue.source_facts.clone(),anchor:o.id.clone(),authority:cue.authority.clone(),identifier:exact}],&cue.text));}out
}
fn composed_names(scene:&Scene,o:&Occurrence)->Vec<Name>{let Some((cue,refs))=source_symbol_reference::qualified_composed_projected_reference(scene,o)else{return vec![];};let exact=identifier(&cue.text)&&cue.authority!="conditional-native-original-source-lexical-glyph-reading";if identifier(&cue.text)&&!exact{return vec![];}let phrase=name_phrase(&cue.text);if !valid_name(&phrase){return vec![];}with_descriptive_alternative(vec![Name{phrase,refs,anchor:o.id.clone(),authority:cue.authority,identifier:exact}],&cue.text)}
fn attached_names(scene:&Scene,r:&Relation)->Vec<Name>{
 let Some((cue,refs))=source_symbol_reference::qualified_projected_reference(scene,r)else{return vec![];};if scene.occurrences.get(&r.to).is_some_and(|o|!composed_names(scene,o).is_empty()){return vec![];}let phrase=name_phrase(&cue.text);if !valid_name(&phrase)||identifier(&cue.text)&&cue.authority=="conditional-native-original-source-lexical-glyph-reading"{return vec![];}
 with_descriptive_alternative(vec![Name{phrase,refs,anchor:r.from.clone(),authority:format!("conditional-current-original-projected-role-reference:{}",cue.authority),identifier:identifier(&cue.text)}],&cue.text)
}
fn family(r:&Relation)->Option<(String,bool,bool)>{let n=r.source_relation.as_str();let attr=r.source_attributes.iter().find(|a|a["actualNativeSourcePredicate"].is_string());if let Some(a)=attr{if a["actualSourceStatementConditionalOrModal"]==true||r.status==Status::Attributed&&r.source_relation=="source-attributed-native-prose-relation"&&a["actualNativeRoleExtractionSharedAcrossRetainedInterpretations"]!=true{return None;}let p=token(&a["actualNativeSourcePredicate"].as_str()?.replace('_'," ")).join(" ");let neg=a["actualNativeSourceNegativePolarity"]==true;let(f,rev)=match p.as_str(){"contain"|"contains"|"include"|"includes"|"consists of"|"composed of"|"comprise"|"comprises"=>("part",false),"inside"|"within"|"belongs to"|"part of"=>("part",true),"connect"|"connects"|"linked to"|"link"|"connected to"=>("connection",false),"before"|"precedes"|"precede"=>("order",false),"after"|"follows"|"follow"=>("order",true),"left"|"left of"=>("horizontal",false),"right"|"right of"=>("horizontal",true),"above"|"over"=>("vertical",false),"below"|"under"=>("vertical",true),_=>return Some((format!("native-predicate:{p}"),false,neg))};return Some((f.into(),rev,neg));}
 if r.relation==RelationKind::LeftOf{return Some(("horizontal".into(),false,false));}if r.relation==RelationKind::Above{return Some(("vertical".into(),false,false));}if n.contains("text-candidate-region-association")||n.contains("text-region-association")||n.contains("caption")||n.contains("label")||n.contains("text-region"){return None;}if n.contains("undirected-connection")||n.contains("directed-connection")||matches!(r.relation,RelationKind::SourceConnection){return Some(("connection".into(),false,false));}if n.contains("markup")||n.contains("prose-hierarchy")||n.contains("section-heading"){return Some(("presentation-hierarchy".into(),false,false));}if n.contains("group-membership")||n.contains("part")||n.contains("contain")||matches!(r.relation,RelationKind::SourcePart|RelationKind::Contains){return Some(("part".into(),false,false));}if n.contains("successor")||r.relation==RelationKind::EarlierThan{return Some(("order".into(),false,false));}if n.contains("column")||n.contains("row")||n.contains("series")||n.contains("category"){return Some(("field-membership".into(),false,false));}None}
fn independent(a:&Role,b:&Role)->bool{a.root!=b.root&&a.scope!=b.scope&&pin(&a.scope).zip(pin(&b.scope)).is_some_and(|(x,y)|x!=y)}
fn compatible(a:&Edge,b:&Edge)->Option<bool>{if a.family!=b.family{return None;}if a.family=="connection"{return Some(a.negative==b.negative&&(!a.directional||!b.directional||a.outbound==b.outbound));}Some(a.negative==b.negative&&a.outbound==b.outbound)}
fn same_name(a:&Role,b:&Role)->bool{a.names.iter().any(|x|b.names.iter().any(|y|x.phrase==y.phrase&&x.identifier==y.identifier))}
fn exact_names(o:&Occurrence)->bool{o.observation_kind.contains("text-anchor")||o.observation_kind.contains("text-line")||o.observation_kind.contains("prose-role-mention")||o.observation_kind.contains("prose-span")||o.observation_kind.contains("ocr-region-text")}
fn add_name(role:&mut Role,n:Name){if !role.names.iter().any(|x|x.phrase==n.phrase&&x.identifier==n.identifier&&x.anchor==n.anchor&&x.refs==n.refs){role.names.push(n);}}
fn relation_independent(r:&Relation,scene:&Scene)->bool{scene.occurrences.get(&r.from).zip(scene.occurrences.get(&r.to)).is_some_and(|(a,b)|a.scope==b.scope&&a.source_root==b.source_root)&&!r.source_facts.is_empty()}
fn collect(scene:&Scene)->(BTreeMap<String,Role>,BTreeMap<String,Vec<Edge>>){let mut roles=scene.occurrences.values().filter(|o|pin(&o.scope).is_some()).map(|o|(o.id.clone(),Role{id:o.id.clone(),scope:o.scope.clone(),root:o.source_root.clone(),names:source_names(o)})).collect::<BTreeMap<_,_>>();for c in &scene.concepts{if c.authority.contains("prior")||c.authority.contains("transfer")||c.qualified_prior_reference.is_some(){continue;}let phrase=c.phrase.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");if valid_name(&phrase)&&phrase.chars().any(|v|v.is_alphabetic())&&(!identifier(&c.phrase)||c.authority!="conditional-source-symbol-attachment-role"){if let Some(r)=roles.get_mut(&c.occurrence){add_name(r,Name{phrase,refs:c.source_facts.clone(),anchor:c.occurrence.clone(),authority:c.authority.clone(),identifier:false});}}}
 for r in scene.relations.values(){for n in attached_names(scene,r){if let Some(role)=roles.get_mut(&r.to){add_name(role,n);}}}for o in scene.occurrences.values(){for n in composed_names(scene,o){if let Some(role)=roles.get_mut(&o.id){add_name(role,n);}}}
 for r in scene.relations.values().filter(|r|relation_independent(r,scene)){let source=r.source_relation.as_str();if !(source.contains("text-candidate-region-association")||source.contains("raster-text-region-association")||source.contains("caption-panel-association")||source.contains("prose-label-description")){continue;}let leading=r.source_attributes.iter().any(|v|v["conditionalLeadingAttachment"]==true||v["conditionalLeadingCaptionAssociation"]==true)||source.contains("prose-label-description");if !leading{continue;}let Some(a)=roles.get(&r.from)else{continue};let mut names=a.names.clone();if names.is_empty(){let o=&scene.occurrences[&r.from];for v in &o.source_attributes{if let Some(t)=v["actualLocalOcrCandidateTextWitness"]["actualConditionalOcrText"].as_str(){let p=name_phrase(t);if valid_name(&p)&&!identifier(t){names.push(Name{phrase:p,refs:o.source_facts.clone(),anchor:o.id.clone(),authority:"conditional-local-source-ocr".into(),identifier:false});}}}}if let Some(b)=roles.get_mut(&r.to){for mut n in names.into_iter().filter(|n|!n.identifier){n.refs.extend(r.source_facts.clone());n.refs.extend(scene.occurrences[&r.to].source_facts.clone());n.refs.sort();n.refs.dedup();n.authority=format!("conditional-source-label-attachment:{}",n.authority);add_name(b,n);}}}
 let label_anchors=scene.relations.values().filter(|r|source_symbol_reference::qualified_projected_reference(scene,r).is_some()).map(|r|r.from.clone()).collect::<BTreeSet<_>>();
 let mut graph=BTreeMap::<String,Vec<Edge>>::new();for r in scene.relations.values().filter(|r|relation_independent(r,scene)){let Some((family,reverse,negative))=family(r)else{continue};let(a,b)=if reverse{(&r.to,&r.from)}else{(&r.from,&r.to)};let directional=!r.source_relation.contains("undirected")&&!r.source_relation.contains("direction-unresolved");if !roles.contains_key(a)||!roles.contains_key(b){continue;}if matches!(family.as_str(),"horizontal"|"vertical")&&(label_anchors.contains(a)||label_anchors.contains(b)||!roles.get(a).is_some_and(|r|!r.names.is_empty())||!roles.get(b).is_some_and(|r|!r.names.is_empty())||!matches!(r.status,Status::Measured|Status::Attributed|Status::Derived)&&observed_relation_meaning(scene,r).is_none()){continue;}graph.entry(a.clone()).or_default().push(Edge{other:b.clone(),family:family.clone(),outbound:true,negative,directional,relation:r.id.clone(),refs:r.source_facts.clone()});graph.entry(b.clone()).or_default().push(Edge{other:a.clone(),family,outbound:false,negative,directional,relation:r.id.clone(),refs:r.source_facts.clone()});}
 // Prefer source-bound shape role over duplicated label anchor in the same
 // scope; retain the exact label node as evidence and not a separate object.
 let mut linked=label_anchors;for r in roles.values(){if !exact_names(&scene.occurrences[&r.id]){for n in &r.names{if n.anchor!=r.id{linked.insert(n.anchor.clone());}}}}roles.retain(|id,r|(!r.names.is_empty()||graph.get(id).is_some_and(|v|!v.is_empty()))&&(!linked.contains(id)||graph.get(id).is_some_and(|v|!v.is_empty())));(roles,graph)}
/// Preserve actual linked roles through unnamed hierarchical contexts;
/// matching repeated labels by Cartesian edge count is not evidence that
/// they refer to the same entity. Search the original structural graph to
/// independently named context anchors, and match each anchor at most once.
#[derive(Clone)]struct ContextPath{end:String,edges:Vec<Edge>,nodes:Vec<String>}
fn contexts(start:&Role,roles:&BTreeMap<String,Role>,graph:&BTreeMap<String,Vec<Edge>>,remaining:&mut u64,c:&AtomicBool)->Result<Option<Vec<ContextPath>>,String>{
 let mut out=Vec::new();let mut queue=std::collections::VecDeque::from([(start.id.clone(),Vec::<Edge>::new(),vec![start.id.clone()])]);let mut seen=BTreeSet::<(String,Vec<(String,bool,bool)>)>::new();
 while let Some((at,path,nodes))=queue.pop_front(){stop(c)?;for e in graph.get(&at).into_iter().flatten(){if *remaining==0{return Ok(None);}*remaining-=1;if nodes.contains(&e.other){continue;}let Some(target)=roles.get(&e.other)else{continue;};if target.scope!=start.scope||target.root!=start.root{continue;}
  let mut next=path.clone();next.push(e.clone());let mut chain=nodes.clone();chain.push(e.other.clone());
  // A named anchor terminates this structural context path. Intermediate
  // unnamed grouping nodes retain their canonical occurrence and relation
  // identity; arbitrary semantic/connection traversal is not hierarchy.
  if !target.names.is_empty(){out.push(ContextPath{end:target.id.clone(),edges:next.clone(),nodes:chain.clone()});}
  if !target.names.is_empty()||!matches!(e.family.as_str(),"part"|"presentation-hierarchy"|"field-membership")||e.negative{continue;}
  let sig=next.iter().map(|x|(x.family.clone(),x.outbound,x.negative)).collect::<Vec<_>>();if seen.insert((target.id.clone(),sig)){queue.push_back((target.id.clone(),next,chain));}
 }}Ok(Some(out))
}
fn compare(a:&Role,b:&Role,phrase:&str,identifier_key:bool,roles:&BTreeMap<String,Role>,graph:&BTreeMap<String,Vec<Edge>>,remaining:&mut u64,c:&AtomicBool)->Result<Option<Pair>,String>{
 let(Some(x),Some(y))=(a.names.iter().find(|n|n.phrase==phrase&&n.identifier==identifier_key),b.names.iter().find(|n|n.phrase==phrase&&n.identifier==identifier_key))else{return Ok(None)};if x.identifier!=y.identifier||!roots(&x.refs).is_disjoint(&roots(&y.refs)){return Ok(None);}
 let(Some(left),Some(right))=(contexts(a,roles,graph,remaining,c)?,contexts(b,roles,graph,remaining,c)?)else{return Ok(None)};
 let mut matches=BTreeMap::<(String,String),Vec<(&ContextPath,&ContextPath,bool)>>::new();
 for p in &left{for q in &right{stop(c)?;if *remaining==0{return Ok(None);}*remaining-=1;let(ra,rb)=(&roles[&p.end],&roles[&q.end]);if !same_name(ra,rb)||!independent(ra,rb)||p.edges.len()!=q.edges.len(){continue;}
  let mut agreement=true;let mut comparable=true;for(u,v)in p.edges.iter().zip(&q.edges){match compatible(u,v){Some(true)=>{},Some(false)=>agreement=false,None=>{comparable=false;break;}}}if comparable{matches.entry((p.end.clone(),q.end.clone())).or_default().push((p,q,agreement));}
 }}
 let mut l=BTreeMap::<String,BTreeSet<String>>::new();let mut r=BTreeMap::<String,BTreeSet<String>>::new();for ((a,b),rows) in &matches{if !rows.is_empty(){l.entry(a.clone()).or_default().insert(b.clone());r.entry(b.clone()).or_default().insert(a.clone());}}
 let mut support=BTreeSet::new();let mut conflicts=BTreeSet::new();let mut refs=x.refs.clone();refs.extend(y.refs.clone());let mut evidence=Vec::new();let mut ambiguous=0usize;let mut corroborating=0usize;let mut opposing=0usize;
 for((p,q),rows)in matches{stop(c)?;let unique=l.get(&p).is_some_and(|v|v.len()==1&&v.contains(&q))&&r.get(&q).is_some_and(|v|v.len()==1&&v.contains(&p));let named_left=&roles[&p];let named_right=&roles[&q];let independent_name=named_left.names.iter().any(|a|named_right.names.iter().any(|b|a.phrase==b.phrase&&a.identifier==b.identifier&&roots(&a.refs).is_disjoint(&roots(&b.refs))));if !independent_name{continue;}
  // Distinct repeated anchor occurrences remain unresolved, not multiple
  // votes. A contradictory role path is retained for a unique matched
  // anchor; differently structured presentations are not negations.
  if !unique{if rows.iter().any(|(_,_,a)|*a){ambiguous+=1;}continue;}
  let agree=rows.iter().any(|(_,_,a)|*a);let oppose=rows.iter().any(|(_,_,a)|!*a);if agree{corroborating+=1;}if oppose{opposing+=1;}
  for(u,v,positive)in rows{let pair=(u.edges.last().unwrap().relation.clone(),v.edges.last().unwrap().relation.clone());if positive{support.insert(pair);}else{conflicts.insert(pair);}let mut local=u.edges.iter().chain(&v.edges).flat_map(|x|x.refs.iter().cloned()).collect::<Vec<_>>();for a in &named_left.names{for b in &named_right.names{if a.phrase==b.phrase&&a.identifier==b.identifier&&roots(&a.refs).is_disjoint(&roots(&b.refs)){local.extend(a.refs.clone());local.extend(b.refs.clone());}}}local.sort();local.dedup();refs.extend(local.clone());evidence.push(json!({"actualIndependentNamedContextAnchorOccurrences":[p,q],"actualFirstAndSecondOriginalContextOccurrencePaths":[u.nodes,v.nodes],"actualFirstAndSecondOriginalContextRelationPaths":[u.edges.iter().map(|e|&e.relation).collect::<Vec<_>>(),v.edges.iter().map(|e|&e.relation).collect::<Vec<_>>()],"actualOriginalContextRelationFamilies":u.edges.iter().map(|e|(&e.family,e.outbound,e.negative)).collect::<Vec<_>>(),"actualOriginalContextPathAgreement":positive,"actualUniqueConditionalContextAnchorCorrespondence":true,"actualOriginalSourceFactReferences":local}));
  }
 }
 refs.sort();refs.dedup();let specificity=(phrase.split_whitespace().count()as f64).ln_1p();let score=1.+specificity*0.18+(corroborating as f64).ln_1p()*0.9-(opposing as f64).ln_1p()*0.85;
 Ok(Some(Pair{a:a.id.clone(),b:b.id.clone(),phrase:phrase.into(),score,support:support.into_iter().collect(),conflicts:conflicts.into_iter().collect(),name_refs:refs,anchors:[x.anchor.clone(),y.anchor.clone()],contexts:evidence,ambiguous_neighbors:ambiguous,identifier:x.identifier&&y.identifier}))
}
/// Exact source-scope pairing is competitive and one-to-one only when each
/// side has a unique leading candidate. Ambiguous alternatives are retained;
/// no omitted competitor can establish uniqueness.
pub(super) fn analyze(scene:&mut Scene,objective:&str,grant:&Value,prior:&Value,c:&AtomicBool)->Result<Value,String>{let (roles,graph)=collect(scene);let mut remaining=grant["work"].as_u64().unwrap_or(10000)/7;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let q=terms0(objective);let mut by_name=BTreeMap::<(String,bool),Vec<String>>::new();for (id,r)in &roles{for n in &r.names{let v=by_name.entry((n.phrase.clone(),n.identifier)).or_default();if !v.contains(id){v.push(id.clone());}}}let mut groups=by_name.into_iter().filter(|(_,r)|r.len()>1).collect::<Vec<_>>();groups.sort_by_key(|((name,exact),ids)|std::cmp::Reverse((terms0(name).intersection(&q).count(),*exact,ids.len().min(2),name.split_whitespace().count())));let inventory=fingerprint(&("cross-media-hierarchy/3",objective,roles.values().map(|r|(&r.id,&r.scope,&r.root,r.names.iter().map(|n|(&n.phrase,&n.anchor,&n.refs,&n.authority,n.identifier)).collect::<Vec<_>>())).collect::<Vec<_>>(),graph.iter().map(|(id,edges)|(id,edges.iter().map(|e|(&e.relation,&e.other,&e.family,e.outbound,e.negative,e.directional,&e.refs)).collect::<Vec<_>>())).collect::<Vec<_>>()));let current=prior["schema"]=="asterion.control.cross-media-hierarchy-reference-cursor/1"&&prior["inventoryDigest"]==inventory;let mut pairs=BTreeMap::<(String,String),Pair>::new();if current{for r in prior["evaluatedRolePairs"].as_array().into_iter().flatten(){if let Ok(p)=serde_json::from_value::<Pair>(r.clone()){if roles.contains_key(&p.a)&&roles.contains_key(&p.b){pairs.insert((p.a.clone(),p.b.clone()),p);}}}}let start_group=if current{prior["nextGroupOrdinal"].as_u64().unwrap_or(0)as usize}else{0};let start_first=if current{prior["nextFirstRoleOrdinal"].as_u64().unwrap_or(0)as usize}else{0};let start_second=if current{prior["nextSecondRoleOrdinal"].as_u64().unwrap_or(1)as usize}else{1};let mut cursor=None;let mut pending=Vec::new();let mut incomplete_scopes=BTreeSet::<Scope>::new();let mut pending_pair_count=0usize;for(group,((phrase,identifier_key),ids))in groups.into_iter().enumerate().skip(start_group){stop(c)?;let mut suspended=None;let first=if group==start_group{start_first}else{0};for(i,a)in ids.iter().enumerate().skip(first){if remaining==0{suspended=Some((i,i+1));break;}let second=if group==start_group&&i==start_first{start_second.max(i+1)}else{i+1};for(j,b)in ids.iter().enumerate().skip(second){let (x,y)=(&roles[a],&roles[b]);if !independent(x,y){continue;}if remaining==0{suspended=Some((i,j));break;}remaining-=1;let (x,y)=if x.scope<y.scope{(x,y)}else{(y,x)};let Some(p)=compare(x,y,&phrase,identifier_key,&roles,&graph,&mut remaining,c)?else{if remaining==0{suspended=Some((i,j));break;}continue;};let k=(p.a.clone(),p.b.clone());if pairs.get(&k).is_none_or(|old|p.identifier&&!old.identifier||p.identifier==old.identifier&&p.score>old.score){pairs.insert(k,p);}}if suspended.is_some(){break;}}if let Some((i,j))=suspended{if cursor.is_none(){cursor=Some((group,i,j));}incomplete_scopes.extend(ids.iter().map(|id|roles[id].scope.clone()));let tail=ids.len().saturating_sub(i+1);let upper=ids.len().saturating_sub(j).saturating_add(tail.saturating_mul(tail.saturating_sub(1))/2);pending_pair_count=pending_pair_count.saturating_add(upper);pending.push(json!({"actualSharedNameCandidate":phrase,"actualOrderedOriginalSourceRoleOccurrences":ids,"nextFirstRoleOrdinal":i,"nextSecondRoleOrdinal":j,"actualRemainingPotentialRolePairsUpperBound":upper}));}}
 let mut by_left=BTreeMap::<(String,Scope),Vec<&Pair>>::new();let mut by_right=BTreeMap::<(Scope,String),Vec<&Pair>>::new();for p in pairs.values(){by_left.entry((p.a.clone(),roles[&p.b].scope.clone())).or_default().push(p);by_right.entry((roles[&p.a].scope.clone(),p.b.clone())).or_default().push(p);}for v in by_left.values_mut().chain(by_right.values_mut()){v.sort_by(|a,b|b.score.total_cmp(&a.score));}let mut receipts=vec![];let mut admitted=Vec::new();let mut bytes=0u64;for p in pairs.values(){stop(c)?;let(a,b)=(&roles[&p.a],&roles[&p.b]);let left=&by_left[&(p.a.clone(),b.scope.clone())];let right=&by_right[&(a.scope.clone(),p.b.clone())];let complete=!incomplete_scopes.contains(&a.scope)&&!incomplete_scopes.contains(&b.scope)&&(!p.identifier||complete_identifier_scope(scene,a)&&complete_identifier_scope(scene,b));let unique=complete&&left.first().is_some_and(|x|x.b==p.b)&&right.first().is_some_and(|x|x.a==p.a)&&left.get(1).is_none_or(|x|p.score-x.score>0.20)&&right.get(1).is_none_or(|x|p.score-x.score>0.20);let meaningful=unique&&!p.support.is_empty()&&p.conflicts.is_empty();let r=json!({"actualIndependentSourceRoleOccurrences":[p.a,p.b],"actualIndependentSourceRoots":[a.root,b.root],"actualSourceScopes":[a.scope,b.scope],"actualSharedNormalizedSourceName":p.phrase,"actualOpaqueOriginalRoleIdentifierReference":p.identifier,"actualOriginalIdentifierCaseAndPunctuationPreserved":p.identifier,"actualIndependentSourceNameAnchors":p.anchors,"actualIndependentOriginalSourceFactReferences":p.name_refs,"actualCorroboratingLocalRelationPairs":p.support,"actualConflictingLocalRelationPairs":p.conflicts,"actualIndependentOriginalHierarchicalContextPathAlignments":p.contexts,"actualAmbiguousRepeatedContextAnchorPairCount":p.ambiguous_neighbors,"heuristicCrossSourceRoleScore":p.score,"actualCompetingLeftRoleOccurrences":left.iter().filter(|x|x.b!=p.b).map(|x|(&x.b,x.score)).collect::<Vec<_>>(),"actualCompetingRightRoleOccurrences":right.iter().filter(|x|x.a!=p.a).map(|x|(&x.a,x.score)).collect::<Vec<_>>(),"actualCompleteCandidateScopeComparison":complete,"conditionalMutuallyLeadingNameReference":unique,"conditionalHierarchicallyCorroboratedCrossSourceReference":meaningful,"physicalIdentityOrIndependentSourceTruthEstablished":false});let size=crate::cognition::engineering::resident_bytes(&r)?.saturating_mul(2);if bytes.saturating_add(size)>memory{pending.push(json!({"actualSourceRolePair":[p.a,p.b],"reason":"cross-source-relationship-receipt-memory"}));continue;}bytes+=size;if unique{admitted.push((p.a.clone(),p.b.clone(),meaningful,p.name_refs.clone(),r.clone()));}receipts.push(r);}
 for(a,b,strong,refs,r)in admitted{let kind=if strong{"source-conditional-cross-media-hierarchical-role-reference"}else{"source-conditional-cross-media-name-reference"};if let Some(id)=scene.relation(&a,&b,RelationKind::RoleRecurrence,kind,Status::Conditional,refs,vec![]){if let Some(link)=scene.relations.get_mut(&id){link.source_attributes.push(r);}}}
 let continuation=if let Some((group,i,j))=cursor{let rows=pairs.values().collect::<Vec<_>>();let v=json!({"schema":"asterion.control.cross-media-hierarchy-reference-cursor/1","inventoryDigest":inventory,"nextGroupOrdinal":group,"nextFirstRoleOrdinal":i,"nextSecondRoleOrdinal":j,"evaluatedRolePairs":rows});if crate::cognition::engineering::resident_bytes(&v)?.saturating_mul(2)<=memory{v}else{Value::Null}}else{Value::Null};let mut pending_receipts=vec![];let mut pending_bytes=0u64;let pending_count=pending.len();for r in pending{let size=crate::cognition::engineering::resident_bytes(&r).unwrap_or(u64::MAX);if pending_bytes.saturating_add(size)<=memory/4{pending_bytes+=size;pending_receipts.push(r);}}Ok(json!({"schema":"asterion.control.source-cross-media-hierarchical-reference/1","actualSourceRoleCount":roles.len(),"actualConditionalCrossSourceRoleAssociations":receipts,"actualResourceDeferredCrossSourceScopes":incomplete_scopes,"actualResourceDeferredCandidateCount":pending_count,"actualRemainingPotentialSourceRolePairsUpperBound":pending_pair_count,"actualDeferredCandidateReferencesWithinGrant":pending_receipts,"actualCrossSourceWorkRemaining":remaining,"actualSourceCrossMediaReferenceContinuation":continuation,"priorExactSourceRolePairContinuationReused":current,"sourceScopeCoordinatesNotMerged":true,"physicalIdentityOrCausalTruthEstablished":false,"newCaptureOrExecutionAuthorized":false}))}

pub(super) fn prior(s:&Interaction)->&Value{&s.discourse["nativeCrossMediaHierarchyProgress"]}
pub(super) fn remember(s:&mut Interaction,state:&Value){if state["candidateProjectionOnly"]==true{return;}let v=&state["actualCrossMediaHierarchicalSourceReferences"]["actualSourceCrossMediaReferenceContinuation"];if v["schema"]!="asterion.control.cross-media-hierarchy-reference-cursor/1"{return;}if s.discourse.is_null(){s.discourse=json!({});}s.discourse["nativeCrossMediaHierarchyProgress"]=v.clone();}

/// Re-open the exact source-role identifier witnesses for a proposed
/// cross-media mapping. A conditional projected reference never becomes a
/// physical object identity, and a distinct source ID is not a class name.
pub(super) fn current_identifier_reference(scene:&Scene,r:&Relation,w:&Value)->bool{
 if w["actualOpaqueOriginalRoleIdentifierReference"]!=true||w["actualOriginalIdentifierCaseAndPunctuationPreserved"]!=true{return false;}
 let Some(name)=w["actualSharedNormalizedSourceName"].as_str().filter(|s|identifier(s))else{return false;};
 let Some(anchors)=w["actualIndependentSourceNameAnchors"].as_array().filter(|a|a.len()==2)else{return false;};
 [(&r.from,&anchors[0]),(&r.to,&anchors[1])].into_iter().all(|(id,anchor)|{
  let Some(o)=scene.occurrences.get(id)else{return false;};let mut names=source_names(o);names.extend(composed_names(scene,o));
  for x in scene.relations.values().filter(|x|x.to==*id){names.extend(attached_names(scene,x));}
  names.iter().any(|n|n.identifier&&n.phrase==name&&anchor==&json!(n.anchor)&&n.refs.iter().all(|f|r.source_facts.contains(f)))
 })
}

fn current_path_edge(scene:&Scene,id:&str,from:&str,to:&str,refs:&[SourceRef])->Option<Edge>{
 let r=scene.relations.get(id)?;if !relation_independent(r,scene)||!r.source_facts.iter().all(|f|refs.contains(f)){return None;}
 let (family,reverse,negative)=family(r)?;
 let (a,b)=if reverse{(&r.to,&r.from)}else{(&r.from,&r.to)};
 let outbound=if a==from&&b==to{true}else if b==from&&a==to{false}else{return None;};
 let directional=!r.source_relation.contains("undirected")&&!r.source_relation.contains("direction-unresolved");
 Some(Edge{other:to.into(),family,outbound,negative,directional,relation:id.into(),refs:r.source_facts.clone()})
}
fn current_local_names(scene:&Scene,id:&str)->Vec<Name>{
 let Some(o)=scene.occurrences.get(id)else{return vec![];};let mut names=source_names(o);names.extend(composed_names(scene,o));
 for x in scene.relations.values().filter(|x|x.to==id){names.extend(attached_names(scene,x));}
 for c in scene.concepts.iter().filter(|c|c.occurrence==id&&c.qualified_prior_reference.is_none()&&!c.authority.contains("prior")&&!c.authority.contains("transfer")&&!identifier(&c.phrase)){
  let phrase=c.phrase.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");if valid_name(&phrase)&&!c.source_facts.is_empty(){names.push(Name{phrase,refs:c.source_facts.clone(),anchor:id.into(),authority:c.authority.clone(),identifier:false});}
 }
 names
}
/// Exact current context relation families and signed arguments, rather
/// than retained opaque path flags, corroborate an identifier assignment.
pub(super) fn current_context_relation_comparison(scene:&Scene,r:&Relation,row:&Value)->bool{
 let (Some(left),Some(right),Some(le),Some(re),Some(types))=(row["actualFirstAndSecondOriginalContextOccurrencePaths"][0].as_array(),row["actualFirstAndSecondOriginalContextOccurrencePaths"][1].as_array(),row["actualFirstAndSecondOriginalContextRelationPaths"][0].as_array(),row["actualFirstAndSecondOriginalContextRelationPaths"][1].as_array(),row["actualOriginalContextRelationFamilies"].as_array())else{return false;};
 if le.is_empty()||le.len()!=re.len()||le.len()!=types.len()||left.len()!=le.len()+1||right.len()!=re.len()+1{return false;}
 let (Some(a),Some(b))=(row["actualIndependentNamedContextAnchorOccurrences"][0].as_str(),row["actualIndependentNamedContextAnchorOccurrences"][1].as_str())else{return false;};
 if left.last().and_then(Value::as_str)!=Some(a)||right.last().and_then(Value::as_str)!=Some(b){return false;}
 let (left_names,right_names)=(current_local_names(scene,a),current_local_names(scene,b));
 if !left_names.iter().any(|a|right_names.iter().any(|b|a.phrase==b.phrase&&a.identifier==b.identifier&&roots(&a.refs).is_disjoint(&roots(&b.refs))&&a.refs.iter().chain(&b.refs).all(|f|r.source_facts.contains(f)))){return false;}
 let mut agreement=true;
 for i in 0..le.len(){
  let (Some(lid),Some(rid),Some(la),Some(lb),Some(ra),Some(rb))=(le[i].as_str(),re[i].as_str(),left[i].as_str(),left[i+1].as_str(),right[i].as_str(),right[i+1].as_str())else{return false;};
  let (Some(a),Some(b))=(current_path_edge(scene,lid,la,lb,&r.source_facts),current_path_edge(scene,rid,ra,rb,&r.source_facts))else{return false;};
  if types[i]!=json!([a.family,a.outbound,a.negative]){return false;}
  let Some(fits)=compatible(&a,&b)else{return false;};agreement&=fits;
 }
 row["actualOriginalContextPathAgreement"]==agreement
}
fn complete_identifier_scope(scene:&Scene,r:&Role)->bool{
 let a=&scene.admission;let missing=a["actualResourceDeferredOriginalGraphNodes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 if a["actualResourceDeferredOriginalGraphProjectionCount"].as_u64().unwrap_or(0)>missing.len() as u64||missing.iter().any(|m|m["actualSourceRoot"]==r.root){return false;}
 let artifact=&a["actualAdaptiveOriginalArtifactProjection"];
 let coord=match &r.scope{Scope::Raster{coordinates,..}|Scope::Artifact{coordinates,..}=>coordinates,_=>return false};
 let cursors=artifact["referenceCursor"]["scopeCursors"].as_array().into_iter().flatten().filter(|v|v["scope"]==coord.as_str()).collect::<Vec<_>>();
 if cursors.is_empty(){return artifact["actualRemainingObservations"].as_u64().unwrap_or(0)==0;}
 cursors.iter().all(|v|v["actualRemainingObservationCount"].as_u64()==Some(0)&&v["actualRemainingRelationCount"].as_u64()==Some(0))
}
