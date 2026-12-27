//! Original ordinary geometric objectives enter the constructive renderer
//! through independently acquired native source roles. The existing actual
//! Boolean geometry operators are reused; no named-form template, invented
//! owner value, or generated answer establishes the original meaning.
use super::*;

fn span(row:&Value)->Option<[usize;2]>{Some([usize::try_from(row["originalSpan"][0].as_u64()?).ok()?,usize::try_from(row["originalSpan"][1].as_u64()?).ok()?])}
fn exact<'a>(s:&'a str,row:&Value)->Option<&'a str>{let [a,b]=span(row)?;let text=s.get(a..b)?;(row["originalText"]==text).then_some(text)}
fn source_piece(s:&str,span:[usize;2])->Value{json!({"text":s.get(span[0]..span[1]).unwrap_or(""),"start":span[0],"end":span[1],"coordinate":"original-utf8-byte-span"})}
fn reaches(mut id:u64,target:u64,tokens:&BTreeMap<u64,&Value>)->bool{let mut seen=BTreeSet::new();while seen.insert(id){if id==target{return true;}let Some(parent)=tokens.get(&id).and_then(|r|r["predictedParent"].as_u64()).filter(|v|*v>0)else{return false;};id=parent;}false}
fn ontology()->Value{
 let rows=[
  ("create",&[("create","v"),("draw","v"),("construct","v"),("design","v"),("make","v")][..]),
  ("shape:disk",&[("disk","n"),("disc","n"),("circle","n"),("circular","a")][..]),
  ("shape:ellipse",&[("ellipse","n"),("oval","n"),("elliptical","a")][..]),
  ("shape:rectangle",&[("rectangle","n"),("square","n"),("rectangular","a")][..]),
  ("shape:triangle",&[("triangle","n"),("triangular","a")][..]),
  ("shape:diamond",&[("diamond","n"),("rhombus","n")][..]),
  ("shape:polygon",&[("polygon","n"),("hexagon","n"),("hexagonal","a")][..]),
  ("shape:star",&[("star","n")][..]),("shape:ring",&[("ring","n"),("annular","a")][..]),
  ("shape:crescent",&[("crescent","n")][..]),("shape:capsule",&[("capsule","n")][..]),
  ("shape:teardrop",&[("teardrop","n")][..]),
  ("feature:subtract",&[("hole","n"),("opening","n"),("cutout","n"),("aperture","n"),("void","n")][..]),
  ("feature:slot",&[("slot","n")][..]),("feature:subtract-open",&[("notch","n")][..]),
  ("feature:union",&[("attachment","n"),("appendage","n")][..]),("feature:tab",&[("tab","n")][..]),("feature:fin",&[("fin","n")][..]),("feature:spoke",&[("spoke","n")][..]),
  ("placement:center",&[("center","n"),("central","a"),("centered","a")][..]),
  ("placement:radial",&[("radial","a"),("radially","r"),("circumferential","a")][..]),
  ("placement:linear",&[("row","n"),("linear","a"),("horizontal","a")][..]),
  ("placement:vertical",&[("column","n"),("vertical","a")][..]),
  ("appearance:wide",&[("wide","a"),("broad","a"),("horizontal","a")][..]),
  ("appearance:tall",&[("tall","a"),("slender","a"),("upright","a")][..]),
  ("appearance:bilateral",&[("symmetrical","a"),("bilateral","a"),("symmetric","a")][..]),
  ("appearance:asymmetric",&[("asymmetric","a"),("asymmetrical","a")][..]),
  ("color:copper",&[("copper","n"),("copper","a")][..]),
  ("color:ochre",&[("ochre","n"),("ochre","a")][..]),
  ("color:gold",&[("gold","n"),("golden","a")][..]),
  ("color:silver",&[("silver","n"),("silver","a")][..]),
  ("color:teal",&[("teal","n"),("teal","a")][..]),
  ("color:turquoise",&[("turquoise","n"),("turquoise","a")][..]),
  ("color:blue",&[("blue","n"),("blue","a")][..]),
  ("color:navy",&[("navy","n"),("navy","a")][..]),
  ("color:purple",&[("purple","n"),("purple","a")][..]),
  ("color:violet",&[("violet","n"),("violet","a")][..]),
  ("color:green",&[("green","n"),("green","a")][..]),
  ("color:red",&[("red","n"),("red","a")][..]),
  ("color:coral",&[("coral","n"),("coral","a")][..]),
  ("color:black",&[("black","n"),("black","a")][..]),
  ("color:cream",&[("cream","n"),("cream","a")][..]),
  ("color:white",&[("white","n"),("white","a")][..]),
  ("color:rose",&[("rose","n"),("rose","a")][..]),
  ("color:orange",&[("orange","n"),("orange","a")][..]),
  ("color:gray",&[("gray","n"),("gray","a"),("grey","a")][..])
 ];
 Value::Array(rows.into_iter().map(|(id,anchors)|json!({"operationId":id,"anchorConcepts":anchors.iter().map(|(lemma,pos)|json!({"lemma":lemma,"partOfSpeech":pos,"sourceRole":"any"})).collect::<Vec<_>>()})).collect())
}
pub(super) fn acquire(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(10000);
 let text=&s.text;
 // A cheap initial eligibility check selects only the actual family of
 // supported geometry primitives. It never establishes source intent.
 let words=text.to_lowercase().split(|c:char|!c.is_alphanumeric()).map(str::to_owned).collect::<BTreeSet<_>>();
 if !["circle","disk","disc","rectangle","square","ellipse","oval","triangle","diamond","polygon","hexagon","star","ring","crescent","capsule","teardrop","circular","rectangular"].iter().any(|v|words.contains(*v)){return Ok(None);}
 let language=if s.language=="auto"{"en"}else{s.language.as_str()};if language!="en"{return Ok(None);}
 let model=match control_language_structure::embedded::model(memory/2){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let existing=&s.objective_analysis["sourceObligationContract"];
 let contract=if existing["originalSha256"]==asterion_store::persistence::hash(text.as_bytes())&&existing["sourceStructureRevision"]==model.revision{existing.clone()}else{
  let graph=if let Ok(boundary)=control_language_structure::embedded_boundary::model(memory/4){control_language_structure::discourse::analyze_document(model,boundary,text,memory/2,c)}else{control_language_structure::analyze(model,text,memory/2,c)};
  let graph=match graph{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(None)};
  control_language_structure::objective::source_contract_from_graph(model,text,&graph,&Value::Null)?
 };
 let grounded=match control_language_structure::operation_grounding::acquire(model,text,&contract,&ontology(),None,work/3,memory/3,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(None)};
 let tokens=contract["sourceTokens"].as_array().into_iter().flatten().filter_map(|row|{exact(text,row)?;Some((row["tokenId"].as_u64()?,row))}).collect::<BTreeMap<_,_>>();
 let mut creation=BTreeSet::<u64>::new();let mut operations=BTreeMap::<u64,BTreeSet<String>>::new();let mut witnesses=BTreeMap::<u64,Vec<Value>>::new();
 for clause in grounded["actualNativeOperationReadings"].as_array().into_iter().flatten(){
  if clause["actualOriginalNegativeDirective"]==true{continue;}
  for op in clause["candidateOperations"].as_array().into_iter().flatten(){let Some(id)=op["operationId"].as_str()else{continue;};
   for w in op["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten(){
    let Some(token)=w["actualOriginalTokenId"].as_u64()else{continue;};let Some(t)=tokens.get(&token)else{continue;};
    if w["actualOriginalRoleAttachment"]=="competing-original-structural-role-head"||!w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty())||!(w["exactSourceConceptLabel"]==true||w["uniqueOriginalSourceSense"]==true){continue;}
    if id=="create"{if w["actualSourceRole"]=="predicate"&&clause["actualOriginalDirectiveMorphology"]==true&&t["partOfSpeech"]=="VERB"{creation.insert(token);}continue;}
    operations.entry(token).or_default().insert(id.into());witnesses.entry(token).or_default().push(w.clone());
   }
  }
 }
 if creation.is_empty(){return Ok(None);}
 let first_category=|id:u64,prefix:&str|->Vec<String>{operations.get(&id).into_iter().flatten().filter_map(|v|v.strip_prefix(prefix).map(str::to_owned)).collect()};
 let feature_ids=operations.keys().copied().filter(|id|!first_category(*id,"feature:").is_empty()).collect::<BTreeSet<_>>();
 let mut bases=Vec::<u64>::new();let mut unknown=Vec::<Value>::new();
 for (&id,token) in &tokens{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original geometry".into());}let kinds=first_category(id,"shape:");if kinds.is_empty(){continue;}
  if feature_ids.iter().any(|f|reaches(id,*f,&tokens)){continue;}if !creation.iter().any(|v|reaches(id,*v,&tokens)){continue;}if token["partOfSpeech"]!="NOUN"&&token["partOfSpeech"]!="PROPN"{continue;}
  if kinds.len()!=1{unknown.push(json!({"actualOriginalSpan":token["originalSpan"],"actualOriginalText":token["originalText"],"actualCompetingShapes":kinds,"reason":"original-geometric-base-concept-competing"}));continue;}bases.push(id);
 }
 if bases.is_empty(){return Ok(None);}
 let mut unique=BTreeSet::new();let quantities=contract["actualOriginalScopedQuantityCandidates"]["actualOriginalQuantityRoleCandidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut forms=Vec::new();let mut feature_owners=BTreeMap::<u64,u64>::new();
 let negative_modifier=|id:u64|tokens.values().any(|t|t["predictedParent"].as_u64()==Some(id)&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Polarity=Neg"))||t["predictedParent"].as_u64()==Some(id)&&t["dependentRole"]=="neg");

 for &feature in &feature_ids{let mut owners=bases.iter().copied().filter(|id|reaches(feature,*id,&tokens)).collect::<Vec<_>>();if owners.is_empty(){owners=bases.iter().copied().filter(|id|creation.iter().any(|c|reaches(feature,*c,&tokens)&&reaches(*id,*c,&tokens))).collect();}
  if owners.len()==1{feature_owners.insert(feature,owners[0]);}else if let Some(t)=tokens.get(&feature){unknown.push(json!({"actualOriginalSpan":t["originalSpan"],"actualOriginalText":t["originalText"],"actualCompetingOwnerRoles":owners,"reason":"original-feature-owner-unresolved"}));}
 }
 for base in bases{let t=tokens[&base];let Some(raw)=exact(text,t)else{continue;};let Some(bs)=span(t)else{continue;};let name=if unique.insert(raw.to_lowercase()){raw.to_owned()}else{format!("{raw} [{}]",bs[0])};let base_kind=first_category(base,"shape:")[0].clone();
  let mut requirements=Vec::<Value>::new();
  if negative_modifier(base){unknown.push(json!({"actualOriginalSpan":bs,"reason":"original-base-concept-is-negated"}));}
  let local_attributes=tokens.keys().copied().filter(|id|*id!=base&&reaches(*id,base,&tokens)&&!feature_ids.iter().any(|f|reaches(*id,*f,&tokens))).collect::<Vec<_>>();
  let mut colors=BTreeSet::<String>::new();let mut excluded_colors=BTreeSet::<String>::new();let mut appearance=BTreeSet::<String>::new();let mut appearance_receipts=Vec::new();
  for id in &local_attributes{
   let color=first_category(*id,"color:");let attr=first_category(*id,"appearance:");
   if negative_modifier(*id){excluded_colors.extend(color.iter().cloned());if !attr.is_empty(){unknown.push(json!({"actualOriginalSpan":tokens[id]["originalSpan"],"reason":"original-negated-appearance-scope-unresolved","actualAppearanceCandidates":attr}));}}
   else{colors.extend(color.iter().cloned());appearance.extend(attr.iter().cloned());}
   if !color.is_empty()||!attr.is_empty(){appearance_receipts.extend(witnesses.get(id).into_iter().flatten().cloned());}
   else if tokens[id]["partOfSpeech"]=="ADJ"&&tokens[id]["dependentRole"]=="amod"&&first_category(*id,"shape:").is_empty(){unknown.push(json!({"actualOriginalSpan":tokens[id]["originalSpan"],"actualOriginalText":tokens[id]["originalText"],"reason":"original-geometric-appearance-attribute-unsupported"}));}
  }
  if colors.len()>1||colors.iter().any(|c|excluded_colors.contains(c)){unknown.push(json!({"actualOriginalSpan":bs,"actualCompetingColors":colors,"actualExcludedColors":excluded_colors,"reason":"competing-original-color-scope"}));}
  if appearance.contains("wide")&&appearance.contains("tall")||appearance.contains("bilateral")&&appearance.contains("asymmetric"){unknown.push(json!({"actualOriginalSpan":bs,"actualCompetingAppearance":appearance,"reason":"competing-original-appearance-scope"}));}
  let aspect=if appearance.contains("wide"){1.5}else if appearance.contains("tall"){0.65}else{1.0};let symmetry=if appearance.contains("bilateral"){"bilateral"}else if appearance.contains("asymmetric"){"none"}else{"unresolved"};

  for (&feature,&owner) in &feature_owners{if owner!=base{continue;}let token=tokens[&feature];let Some(fs)=span(token)else{continue;};let kinds=first_category(feature,"feature:");if kinds.len()!=1{unknown.push(json!({"actualOriginalSpan":fs,"reason":"original-feature-operation-competing","actualCompetingOperations":kinds}));continue;}
   let attached=tokens.keys().copied().filter(|id|*id!=feature&&reaches(*id,feature,&tokens)).collect::<Vec<_>>();
   let shapes=attached.iter().flat_map(|id|first_category(*id,"shape:")).collect::<BTreeSet<_>>();let placements=attached.iter().flat_map(|id|first_category(*id,"placement:")).collect::<BTreeSet<_>>();
   if shapes.len()>1||placements.len()>1{unknown.push(json!({"actualOriginalSpan":fs,"reason":"competing-original-geometry-feature-attributes","actualShapes":shapes,"actualPlacements":placements}));continue;}
   let found=quantities.iter().filter(|q|q["actualOriginalTargetRole"]["actualOriginalTargetTokenId"].as_u64()==Some(feature)).collect::<Vec<_>>();
   let excluded=tokens.iter().any(|(&id,t)|attached.contains(&id)&&t["dependentRole"]=="case"&&["without","excluding"].contains(&t["originalText"].as_str().unwrap_or("").to_ascii_lowercase().as_str()));
   let singular=token["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Number=Sing"));
   let (min,max,quantity_receipt)=if found.len()==1{let q=found[0];(q["minimum"].as_u64(),q["maximum"].as_u64(),q.clone())}else if found.is_empty()&&excluded{(Some(0),Some(0),json!({"actualOriginalExclusionScope":true,"actualOriginalOwnerFeatureToken":feature}))}else if found.is_empty()&&singular{(Some(1),Some(1),json!({"actualOriginalSingularSourceRole":token}))}else{(None,None,Value::Null)};
   let(Some(min),Some(max))=(min,max)else{unknown.push(json!({"actualOriginalSpan":fs,"reason":"original-feature-cardinality-unresolved-or-unbounded","actualCompetingQuantityScopes":found}));continue;};
   if min>max{unknown.push(json!({"actualOriginalSpan":fs,"reason":"contradictory-original-feature-cardinality"}));continue;}
   let operation=match kinds[0].as_str(){"slot"=>"subtract","tab"|"fin"|"spoke"=>"union",other=>other};let role=match kinds[0].as_str(){"slot"=>Some("slot"),"tab"=>Some("tab"),"fin"=>Some("fin"),"spoke"=>Some("spoke"),_=>None};
   let mut extent=fs;for id in &attached{if let Some(sp)=span(tokens[id]){extent[0]=extent[0].min(sp[0]);extent[1]=extent[1].max(sp[1]);}}let source=source_piece(text,extent);
   requirements.push(json!({"selector":{"operation":operation,"role":role,"kind":shapes.iter().next(),"placement":placements.iter().next()},"quantity":{"min":min,"max":max,"mode":"original-native-scoped-cardinal","explicit":true,"actualOriginalQuantityReceipt":quantity_receipt},"source":source,"origin":"actual-native-original-geometry-role","actualSourceOperationWitnesses":witnesses.get(&feature)}));
  }
  forms.push(json!({"name":name,"base":base_kind,"aspect":aspect,"symmetry":symmetry,"actualOriginalColorCandidate":colors.iter().next(),"actualOriginalExcludedColorCandidates":excluded_colors,"actualOriginalAppearanceRoleWitnesses":appearance_receipts,"source":raw,"sourceSpan":bs,"actualOriginalBaseTokenId":base,"actualOriginalBaseConceptWitnesses":witnesses.get(&base),"requirements":requirements}));
 }
 if !grounded["complete"].as_bool().unwrap_or(false){unknown.push(json!({"reason":"original-source-operation-acquisition-incomplete","actualUnresolvedOriginalClauseScopes":grounded["actualUnresolvedOriginalClauseScopes"]}));}
 let plan=json!({"schema":"asterion.control.native-original-constructive-geometry/1","originalObjective":text,"originalObjectiveSha256":asterion_store::persistence::hash(text.as_bytes()),"originalSourceStructureRevision":model.revision,"forms":forms,"actualExplicitOriginalRelationText":if forms.len()>1{text.as_str()}else{""},"unresolved":unknown,"actualSourceGroundedConstructionCandidate":true,"actualNativeGeometrySearchWorkGrant":work,"actualCompleteOriginalIntentIndependentlyEstablished":false,"actualOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
 Ok(Some((text.clone(),json!({"kind":"constructive-illustration","title":"Original geometric composition","prose":text,"nativeConstruction":plan}))))
}
