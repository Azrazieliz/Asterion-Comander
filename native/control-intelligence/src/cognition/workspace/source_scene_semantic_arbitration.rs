//! Coupled source-conditioned scene explanations. Evidence from different
//! observers of the same pixels does not become an independent class vote.
//! Compare semantic role assignments together with spatial organization, retain
//! incompatible local alternatives, and separate source layout form from
//! what that layout depicts. No source acquisition or execution.
use super::*;

#[derive(Clone)]
struct Region<'a>{n:&'a Node,b:[f64;4],proof:String,text:Vec<String>,cues:Vec<Cue>}
#[derive(Clone)]
struct Cue{name:String,authority:String,witness:String,weight:u32,transfer:bool}
#[derive(Clone)]
struct Assignment{choices:Vec<(usize,Option<usize>)>,score:i32}
fn area(b:[f64;4])->f64{(b[2]-b[0])*(b[3]-b[1])}
fn inter(a:[f64;4],b:[f64;4])->f64{(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.)}
fn center(b:[f64;4])->[f64;2]{[(b[0]+b[2])*0.5,(b[1]+b[3])*0.5]}
fn b4(v:&Value)->Option<[f64;4]>{let b:[f64;4]=serde_json::from_value(v.clone()).ok()?;(b.iter().all(|v|v.is_finite()&&*v>=0.&&*v<=1.)&&b[0]<b[2]&&b[1]<b[3]).then_some(b)}
fn text_authority(k:&str)->bool{k=="original-document-text-geometry"||k.contains("ocr-hypothesis")||k=="native-source-recording-visual-text-recognition-hypothesis"}
fn concept_authority(k:&str)->bool{(k.contains("class-hypothesis")||k.contains("crop-conditional-phrase-hypothesis")||k.contains("conditional-visual-role-hypothesis"))&&!k.contains("whole-source")&&!k.contains("objective")}
fn clean(s:&str)->String{token(s).join(" ")}
fn collect<'a>(g:&'a Graph,goal:&Value,c:&AtomicBool)->Result<BTreeMap<(String,String),Vec<Region<'a>>>,String>{
 let mut out=BTreeMap::<(String,String),Vec<Region>>::new();
 let mut transferred=BTreeMap::<String,Vec<Cue>>::new();
 for r in goal["actualOpenPerceptualConceptContext"]["conditionalFrozenOpenConceptNewSourceTransfer"].as_array().into_iter().flatten(){
  if r["conditionalUniqueLeadingNewSourceStructureCandidate"]!=true||r["priorOriginalSourceEvidenceRevalidated"]!=true{continue;}
  let(Some(name),Some(id),Some(first))=(r["conditionalPriorOriginalSourceConceptPhrase"].as_str(),r["actualPriorQualifiedSourceConceptId"].as_str(),r["actualCurrentConditionalConceptRegionAlternatives"].as_array().and_then(|v|v.first()))else{continue;};
  let Some(node)=first["actualCurrentSourceRegionWitness"]["actualSourceNode"].as_str()else{continue;};
  transferred.entry(node.into()).or_default().push(Cue{name:name.into(),authority:"source-disjoint-qualified-structural-association-not-class-truth".into(),witness:id.into(),weight:3,transfer:true});
 }
 for n in g.nodes.values(){stop(c)?;if n.id==n.source||n.id.contains(":measured-part:"){continue;}
  let mut cues=transferred.remove(&n.id).unwrap_or_default();
  let texts=n.labels.iter().filter(|l|text_authority(&l.kind)).map(|l|l.value.clone()).take(4).collect::<Vec<_>>();
  for (i,l) in n.labels.iter().filter(|l|concept_authority(&l.kind)).take(5).enumerate(){if l.value.len()>100||clean(&l.value).is_empty(){continue;}
   if !cues.iter().any(|a|clean(&a.name)==clean(&l.value)){cues.push(Cue{name:l.value.clone(),authority:l.kind.clone(),witness:l.witness.clone(),weight:if i==0{2}else{1},transfer:false});}
  }
  for m in n.measurements.iter().filter(|m|m["kind"]=="source-relative-image-region-box"){
   let(Some(pin),Some(scope),Some(proof),Some(b))=(m["actualOriginalRasterSha256"].as_str(),m["exactNativeOriginalSourceRasterCoordinateIdentity"].as_str().or_else(||m["sourceCoordinateSpace"].as_str()),m["sourceWitnessFactId"].as_str(),b4(&m["normalizedBounds"]))else{continue;};
   if pin.len()!=64||area(b)>0.88||area(b)<1e-5{continue;}
   let rows=out.entry((pin.into(),scope.into())).or_default();if rows.len()>=160||rows.iter().any(|r|r.n.id==n.id&&r.b==b){continue;}
   rows.push(Region{n,b,proof:proof.into(),text:texts.clone(),cues:cues.clone()});
  }
 }
 Ok(out)
}
fn local(r:&Region)->Value{json!({"actualSourceNode":r.n.id,"actualSourceRoot":r.n.source,"actualSourceBoxWitnessFactId":r.proof,"actualSourceProjectedBounds":r.b,"conditionalOriginalTextOrRecognitionCandidates":r.text})}
fn overlap(a:&Region,b:&Region)->bool{inter(a.b,b.b)/area(a.b).max(area(b.b))>0.72}
fn rank(r:&Region,q:&BTreeSet<String>)->(usize,u32,u32){let hit=r.cues.iter().flat_map(|x|terms(&x.name)).filter(|w|q.contains(w)).count();(hit,r.cues.iter().map(|x|x.weight).max().unwrap_or(0),(area(r.b).sqrt()*1000.)as u32)}
fn distinct<'a>(rows:&'a[Region<'a>],q:&BTreeSet<String>)->Vec<Vec<&'a Region<'a>>>{
 let mut sorted=rows.iter().collect::<Vec<_>>();sorted.sort_by_key(|r|std::cmp::Reverse(rank(r,q)));
 let mut groups=Vec::<Vec<&Region>>::new();for r in sorted{if let Some(g)=groups.iter_mut().find(|g|g.iter().all(|p|overlap(p,r))){if g.len()<4{g.push(r);}continue;}if groups.len()<24{groups.push(vec![r]);}}
 groups
}
fn relation(a:&Region,b:&Region)->Option<&'static str>{
 let common=inter(a.b,b.b);if common/area(b.b)>0.94&&area(a.b)>area(b.b)*1.3{return Some("contains");}
 if common/area(a.b)>0.94&&area(b.b)>area(a.b)*1.3{return Some("inside");}
 if common>0.{return Some("overlaps");}
 let ca=center(a.b);let cb=center(b.b);let dx=ca[0]-cb[0];let dy=ca[1]-cb[1];
 if dx.abs()>dy.abs()*1.5{return Some(if dx<0.{"left of"}else{"right of"});}
 if dy.abs()>dx.abs()*1.5{return Some(if dy<0.{"above"}else{"below"});}None
}
fn measured_edges(g:&Graph,groups:&[Vec<&Region>])->Vec<(usize,usize,String,Vec<String>)>{
 let mut index=BTreeMap::<&str,usize>::new();for(i,rs)in groups.iter().enumerate(){for r in rs{index.insert(&r.n.id,i);}}
 let mut out=Vec::new();for l in &g.links{let(Some(&a),Some(&b))=(index.get(l.from.as_str()),index.get(l.to.as_str()))else{continue;};if a==b||l.witnesses.is_empty()||!l.kind.contains("source"){continue;}if !out.iter().any(|r:&(usize,usize,String,Vec<String>)|r.0==a&&r.1==b&&r.2==l.relation){out.push((a,b,l.relation.clone(),l.witnesses.clone()));}if out.len()>=48{break;}}
 out
}
fn scene_form(groups:&[Vec<&Region>],edges:&[(usize,usize,String,Vec<String>)])->Vec<Value>{
 // Independently counted paired projected layout cues; no assumed
 // photographic origin merely because text has not been recognized.
 let mut text=Vec::new();let mut regions=Vec::new();
 for(i,g)in groups.iter().enumerate(){if let Some(r)=g.iter().find(|r|!r.text.is_empty()){text.push((i,*r));}else{regions.push((i,g[0]));}}
 let mut rows=0;let mut columns=0;let mut nesting=0;let mut layout_witnesses=Vec::new();
 for(i,(a,ar))in text.iter().enumerate(){for(b,br)in text.iter().skip(i+1){let ac=center(ar.b);let bc=center(br.b);let h=((ar.b[3]-ar.b[1])+(br.b[3]-br.b[1]))*0.5;let aligned_y=(ac[1]-bc[1]).abs()<h*0.5;let aligned_x=(ar.b[0]-br.b[0]).abs()<0.025;
  if aligned_y&&inter(ar.b,br.b)==0.{rows+=1;}if aligned_x&&inter(ar.b,br.b)==0.{columns+=1;}
  if (aligned_y||aligned_x)&&layout_witnesses.len()<12{layout_witnesses.push(json!({"actualRegionIndices":[a,b],"conditionalAlignedTextRow":aligned_y,"conditionalAlignedTextColumn":aligned_x,"actualSourceWitnessFacts":[ar.proof,br.proof]}));}
 }}
 for(_,a)in &regions{for(_,b)in &text{if relation(a,b)==Some("contains"){nesting+=1;}}}
 let structural=edges.iter().filter(|e|e.2.contains("contain")||e.2.contains("connect")||e.2.contains("panel")).count();
 vec![
 json!({"conditionalSceneOrganization":"structured text or information layout","actualTextRegionCount":text.len(),"actualAlignedTextColumnPairs":columns,"actualAlignedTextRowPairs":rows,"actualTextAlignmentWitnesses":layout_witnesses,"relativeStructuralSupport":(text.len().min(8)+rows.min(5)+columns.min(5)),"sourceDocumentPageOrDisplayIdentityEstablished":false}),
 json!({"conditionalSceneOrganization":"mixed visual and text regions","actualDistinctTextRegionCount":text.len(),"actualOtherRegionCount":regions.len(),"actualProjectedTextInsideOtherRegionCount":nesting,"actualGraphConnectionOrContainmentCount":structural,"relativeStructuralSupport":if text.is_empty(){0}else{(text.len().min(5)+regions.len().min(5)+nesting.min(5))},"semanticFunctionEstablished":false}),
 json!({"conditionalSceneOrganization":"primarily non-text visual region arrangement","actualOtherRegionCount":regions.len(),"actualRecognizedTextRegionCount":text.len(),"relativeStructuralSupport":regions.len().min(8).saturating_sub(text.len().min(8)),"absenceOfRecognitionNotProofOfNoText":true,"physicalSceneOrPhotographEstablished":false})
 ]
}
struct SemanticConstraint{a:String,b:String,subject:String,object:String,predicate:String,witness:Value,transfer:bool}
fn constraints(goal:&Value,pin:&str,scope:&str)->Vec<SemanticConstraint>{
 let mut out=Vec::new();let context=&goal["actualPerceptualNativeSemanticPropositionContext"];
 for r in context["actualConditionalNativeSourcePropositionRoleBindings"].as_array().into_iter().flatten(){
  let p=&r["actualConditionallyBoundSourceParticipantRoleRelationWitness"];let st=&r["actualOriginalSourceNativeStatement"];
  if p["actualSharedOriginalRasterSha256"]!=pin||p["actualSharedSourceCoordinateScope"]!=scope{continue;}
  let(Some(a),Some(b),Some(pred),Some(sub),Some(obj))=(p["actualFirstSourceRoleNode"].as_str(),p["actualSecondSourceRoleNode"].as_str(),st["nativeSourcePredicate"].as_str(),st["nativeSourceSubject"].as_str(),st["nativeSourceObject"].as_str())else{continue;};
  out.push(SemanticConstraint{a:a.into(),b:b.into(),subject:sub.into(),object:obj.into(),predicate:pred.into(),witness:r.clone(),transfer:false});
 }
 for r in context["conditionalPreviouslyQualifiedNativeSourceRelationTransfer"].as_array().into_iter().flatten(){
  if r["actualCurrentOriginalSourceRasterSha256"]!=pin||r["actualCurrentSourceCoordinateScope"]!=scope||r["actualPriorSourceReferencesRevalidated"]!=true{continue;}
  let Some(rows)=r["conditionalNativeSourcePropositionRoleBindings"].as_array()else{continue;};let Some(a)=rows.first()else{continue;};
  if rows.get(1).is_some_and(|b|a["actualFrozenFeatureMatchCount"]==b["actualFrozenFeatureMatchCount"]){continue;}
  let(Some(x),Some(y),Some(p))=(a["conditionalSubjectSourceRoleNode"].as_str(),a["conditionalObjectSourceRoleNode"].as_str(),r["nativeSourcePredicate"].as_str())else{continue;};
  let text=|key:&str|a[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");
  out.push(SemanticConstraint{a:x.into(),b:y.into(),subject:text("conditionalSubjectSourceCueTerms"),object:text("conditionalObjectSourceCueTerms"),predicate:p.into(),witness:a.clone(),transfer:true});
 }out.truncate(12);out
}
fn constraint_score(r:&Region,rc:Option<&Cue>,b:&Region,bc:Option<&Cue>,rules:&[SemanticConstraint])->i32{
 let (Some(x),Some(y))=(rc,bc)else{return 0;};let mut best=0;
 for v in rules{let (a,z)=if v.a==r.n.id&&v.b==b.n.id{(&v.subject,&v.object)}else if v.b==r.n.id&&v.a==b.n.id{(&v.object,&v.subject)}else{continue;};
 if !terms(a).is_disjoint(&terms(&x.name))&&!terms(z).is_disjoint(&terms(&y.name)){best=best.max(if v.transfer{2}else{1});}}
 best
}
fn cue_row(c:&Cue)->Value{json!({"conditionalSourceSemanticRole":c.name,"sourceCueAuthority":c.authority,"actualSourceOrQualifiedConceptWitness":c.witness,"priorSourceDisjointStructuralTransfer":c.transfer,"semanticRoleGroundTruthEstablished":false})}
pub(super) fn analyze(g:&Graph,goal:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 if !token(objective).iter().any(|w|matches!(w.as_str(),"scene"|"visual"|"image"|"video"|"photo"|"screen"|"document"|"what"|"meaning"|"describe"|"identify"|"interpret"|"objects"|"object"|"relationship"|"relationships")){return Ok(Value::Null);}
 let q=terms(objective);let scopes=collect(g,goal,c)?;let mut receipt=Vec::new();let mut roots=BTreeSet::<String>::new();
 let mut scopes=scopes.into_iter().collect::<Vec<_>>();scopes.sort_by_key(|(_,rows)|std::cmp::Reverse((rows.iter().filter(|r|r.cues.iter().any(|c|c.transfer)).count(),rows.iter().map(|r|rank(r,&q).0).sum::<usize>(),rows.len().min(24))));
 for ((pin,scope),rs) in scopes.into_iter().take(24){stop(c)?;let groups=distinct(&rs,&q);if groups.len()<2{continue;}
  let edges=measured_edges(g,&groups);let rules=constraints(goal,&pin,&scope);let mut forms=scene_form(&groups,&edges);forms.sort_by_key(|x|std::cmp::Reverse(x["relativeStructuralSupport"].as_u64().unwrap_or(0)));
  // A beam over competing local region alternatives, each with a genuine
  // unknown role. Scores are structural selection costs, not probabilities.
  let mut beam=vec![Assignment{choices:vec![],score:0}];for (i,group)in groups.iter().take(12).enumerate(){stop(c)?;let mut next=Vec::new();for prior in &beam{
   for(j,r)in group.iter().enumerate(){let mut opts=vec![None];opts.extend((0..r.cues.len().min(3)).map(Some));
    for opt in opts{let mut h=prior.clone();h.choices.push((j,opt));let mut score=opt.map_or(0,|x|r.cues[x].weight as i32);
     for(k,(p,other))in prior.choices.iter().enumerate(){let b=groups[k][*p];if overlap(r,b){score-=4;}if let(Some(a),Some(bi))=(opt,*other){if clean(&r.cues[a].name)==clean(&b.cues[bi].name)&&inter(r.b,b.b)/area(r.b).min(area(b.b))>0.80{score-=2;}}
      // Exact graph evidence can support a particular region organization,
      // but does not independently confirm labels of the participants.
      score+=constraint_score(r,opt.map(|a|&r.cues[a]),b,other.map(|a|&b.cues[a]),&rules);
      if edges.iter().any(|e|(e.0==k&&e.1==i)||(e.1==k&&e.0==i))&&relation(r,b).is_some(){score+=1;}
     }h.score+=score;next.push(h);}
   }
  }next.sort_by_key(|a|std::cmp::Reverse(a.score));next.truncate(20);beam=next;}
  let mut alternatives=Vec::new();for h in beam.iter().take(3){let mut participants=Vec::new();let mut relations=Vec::new();for(i,(j,k))in h.choices.iter().enumerate(){let r=groups[i][*j];roots.insert(r.n.source.clone());for p in &groups[i]{roots.insert(p.n.source.clone());}
   participants.push(json!({"sourceRegionGroupIndex":i,"actualChosenSourceRegionWitness":local(r),"conditionalAssignedSemanticRole":k.map(|k|cue_row(&r.cues[k])),"actualCompetingRegionAndRoleHypotheses":groups[i].iter().map(|p|json!({"actualSourceRegion":local(p),"conditionalSemanticRoleAlternatives":p.cues.iter().map(cue_row).collect::<Vec<_>>()})).collect::<Vec<_>>() }));
   for(k,(p,_))in h.choices.iter().take(i).enumerate(){let b=groups[k][*p];if let Some(rel)=relation(r,b){if relations.len()<24{relations.push(json!({"sourceRoleGroupIndices":[i,k],"actualProjectedSpatialRelation":rel,"actualSourceRegionWitnessFacts":[r.proof,b.proof],"physicalRelationEstablished":false}));}}}
  }
  alternatives.push(json!({"relativeHeuristicJointSelectionScore":h.score,"actualJointSourceRoleAssignments":participants,"actualJointProjectedRelationships":relations,"sourceGraphRelationshipConstraintWitnesses":edges.iter().map(|e|json!({"roleGroupIndices":[e.0,e.1],"relation":e.2,"actualFactIds":e.3})).collect::<Vec<_>>(),"conditionalSceneTypeAlternatives":forms,"actualSourceSemanticConstraintContext":rules.iter().filter(|v|h.choices.iter().enumerate().any(|(i,(j,_))|groups[i][*j].n.id==v.a)&&h.choices.iter().enumerate().any(|(i,(j,_))|groups[i][*j].n.id==v.b)).map(|v|json!({"actualSubjectRoleNode":v.a,"actualObjectRoleNode":v.b,"conditionalNativeSourcePredicate":v.predicate,"priorSourceDisjointRelationTransfer":v.transfer,"actualConditionalConstraintWitness":v.witness})).collect::<Vec<_>>(),"physicalSceneTypeOrRoleTruthEstablished":false}));}
  let supported=groups.iter().filter(|r|r.iter().any(|p|p.cues.iter().any(|c|c.transfer))).count();
  receipt.push(json!({"actualOriginalRasterSha256":pin,"actualSourceCoordinateScope":scope,"actualDistinctProjectedRegionGroupCount":groups.len(),"actualQualifiedTransferRoleGroupCount":supported,"actualCompetingCoupledSceneExplanations":alternatives,"conditionalLeadingExplanationTied":beam.get(1).is_some_and(|b|b.score==beam[0].score),"unrecognizedRolesRetained":true,"sourceOverlapGroupingNotPhysicalObjectDeduplication":true}));
  if receipt.len()>=5{break;}
 }
 if receipt.is_empty(){return Ok(Value::Null);}
 let result=json!({"schema":"asterion.control.source-scene-semantic-arbitration/1","actualSourceRoots":roots,"actualSourceScopedSceneExplanations":receipt,"originalNaturalLanguageObjective":objective,"sameRasterCorrelatedWitnessesNotIndependentVotes":true,"sceneOrganizationNotMediaOriginOrPurpose":true,"newCaptureOrExecutionAuthorized":false});
 if crate::cognition::engineering::resident_bytes(&result)?.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(Value::Null);}Ok(result)
}
pub(super) fn statements(v:&Value)->Vec<String>{let mut out=Vec::new();for r in v["actualSourceScopedSceneExplanations"].as_array().into_iter().flatten().take(2){let Some(h)=r["actualCompetingCoupledSceneExplanations"].as_array().and_then(|v|v.first())else{continue;};let forms=&h["conditionalSceneTypeAlternatives"];let first=forms[0]["conditionalSceneOrganization"].as_str().unwrap_or("unresolved");let second=forms[1]["conditionalSceneOrganization"].as_str().unwrap_or("other organization");let tied=forms[0]["relativeStructuralSupport"]==forms[1]["relativeStructuralSupport"];
 let mut roles=Vec::new();for p in h["actualJointSourceRoleAssignments"].as_array().into_iter().flatten(){let a=&p["conditionalAssignedSemanticRole"];if let Some(n)=a["conditionalSourceSemanticRole"].as_str(){let area=p["actualChosenSourceRegionWitness"]["actualSourceProjectedBounds"].as_array();if let Some(b)=area.and_then(|_|b4(&p["actualChosenSourceRegionWitness"]["actualSourceProjectedBounds"])){let c=center(b);roles.push(format!("{} candidate ‘{}’{}",if c[0]<0.33{"left"}else if c[0]>0.67{"right"}else{"central"},n,if a["priorSourceDisjointStructuralTransfer"]==true{" (prior source-qualified structural match)"}else{""}));}}}
 let label=if roles.is_empty(){"No semantic role is resolved.".into()}else{format!("Proposed role meanings: {}. These remain conditional.",roles.into_iter().take(5).collect::<Vec<_>>().join("; "))};
 out.push(format!("The measured arrangement {} ‘{first}’; ‘{second}’ remains a competing organization. {label}{}",if tied{"does not distinguish"}else{"more strongly supports"},if r["conditionalLeadingExplanationTied"]==true{" Competing joint role assignments have equal structural scores."}else{""}));
 }out}
