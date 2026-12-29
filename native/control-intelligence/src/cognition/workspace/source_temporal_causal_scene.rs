//! Causal scene explanation from actual original source transitions, role
//! references, exact within-source time order and explicit attributed document
//! claims. A temporal path, repeated succession, visual semantic label, or
//! document statement is not an independently established physical cause.
use super::*;

struct Event<'a>{
 node:&'a Node,kind:String,desc:String,transition:Option<&'a Value>,time:&'a Value,
 timeline:String,start:i64,end:i64,guard:i64,unit:&'static str,roles:BTreeSet<String>,role_witnesses:Vec<Value>,appearance_alternatives:Vec<Value>
}
fn temporal(n:&Node)->Option<(&Value,String,i64,i64,i64,&'static str)>{
 for m in &n.measurements{
  if m["kind"]=="source-presentation-time-interval-us"{let (Some(pin),Some(a),Some(b))=(m["sourceTimelineReceiptSha256"].as_str(),m["sourceStartUs"].as_i64(),m["sourceEndUs"].as_i64())else{continue;};if a>=b{continue;}let guard=m["sourceTimingGuardUs"].as_u64().unwrap_or(0).min(i64::MAX as u64)as i64;return Some((m,format!("presentation:{pin}"),a,b,guard,"original-source-microseconds"));}
 }
 for m in &n.measurements{
  if m["kind"]=="source-supported-temporal-interval"{let(Some(scope),Some(a),Some(b))=(m["sourceTemporalCoordinateSpace"].as_str(),m["firstOrdinal"].as_u64().and_then(|v|i64::try_from(v).ok()),m["lastOrdinal"].as_u64().and_then(|v|i64::try_from(v).ok()))else{continue;};if a>=b{continue;}return Some((m,format!("source-ordinal:{scope}"),a,b,0,"original-source-sample-ordinal"));}
 }
 None
}
fn relevant_terms(s:&str)->BTreeSet<String>{terms(s).into_iter().filter(|v|!matches!(v.as_str(),"actual"|"original"|"source"|"conditional"|"candidate"|"event"|"events"|"geometry"|"frame"|"frames"|"recording"|"native"|"projected"|"hypothesis"|"physical"|"meaning"|"verified")).collect()}
fn source_label(l:&Label)->bool{
 !l.kind.contains("user")&&!l.kind.contains("objective")&&!l.kind.contains("prior-memory")&&l.value.len()<=256&&l.value.len()>1
}
fn role_link(l:&Link)->bool{matches!(l.relation.as_str(),"conditional_event_role"|"derived_event_role_with_actual_original_semantic_reinspection"|"conditional_native_event_role"|"source_event_region_role_candidate")||l.relation.contains("event_role")}
fn appearance_alternatives(n:&Node,transition:Option<&Value>,timeline:&str,start:i64,end:i64,g:&Graph)->Vec<Value>{
 let mut exact_endpoints=BTreeMap::<u64,String>::new();
 if let Some(t)=transition{if t["derivedProxyGeometryOnly"]==true{for r in t["actualOriginalToDerivedSourceEndpointFrameProjections"].as_array().into_iter().flatten(){if let(Some(o),Some(p))=(r["sourceOrdinal"].as_u64(),r["actualOriginalHighResolutionRasterSha256"].as_str()){exact_endpoints.insert(o,p.to_owned());}}}else{for r in t["actualSourceEndpointFramePins"].as_array().into_iter().flatten(){if let(Some(o),Some(p))=(r["ordinal"].as_u64(),r["rasterSha256"].as_str()){exact_endpoints.insert(o,p.to_owned());}}for r in t["actualOriginalSourceConfigurationEndpointFramePins"].as_array().into_iter().flatten(){if let(Some(o),Some(p))=(r["ordinal"].as_u64(),r["actualOriginalRasterSha256"].as_str()){exact_endpoints.insert(o,p.to_owned());}}}}
 let mut out=Vec::new();for other in g.nodes.values(){if other.id==n.id{continue;}for m in other.measurements.iter().filter(|m|m["kind"]=="actual-original-source-visibility-and-image-plane-registration"){
  let (Some(a),Some(b),Some(ap),Some(bp))=(m["actualEarlierOriginalSourceOrdinal"].as_u64(),m["actualLaterOriginalSourceOrdinal"].as_u64(),m["actualEarlierOriginalSourceRasterSha256"].as_str(),m["actualLaterOriginalSourceRasterSha256"].as_str())else{continue;};
  let exact=exact_endpoints.get(&a).is_some_and(|p|p==ap)&&exact_endpoints.get(&b).is_some_and(|p|p==bp);
  let clock=other.measurements.iter().find(|r|r["kind"]=="source-presentation-time-interval-us"&&r["sourceTimelineReceiptSha256"].as_str().is_some_and(|p|timeline==format!("presentation:{p}"))&&r["sourceStartUs"].as_i64().zip(r["sourceEndUs"].as_i64()).is_some_and(|(x,y)|x<end&&y>start));
  if !exact&&clock.is_none(){continue;}
  let reg=&m["conditionalOriginalSourceImagePlaneRegistrationContext"];let supported=reg["actualConditionalImagePlaneRegistrationAlternatives"].as_array().into_iter().flatten().filter(|r|r["conditionalDistributedImagePlaneRegistrationSupported"]==true).take(2).map(|r|json!({"conditionalImagePlaneRegistrationModelFamily":r["conditionalImagePlaneRegistrationModelFamily"],"conditionalOriginalSourceAffinePixelMap":r["conditionalOriginalSourceAffinePixelMap"],"conditionalOriginalSourceNormalizedProjectivePixelMap":r["conditionalOriginalSourceNormalizedProjectivePixelMap"],"actualOriginalProjectiveNormalizationExtent":r["actualOriginalProjectiveNormalizationExtent"],"actualOriginalProjectiveHeldInlierSourceSupportHull":r["actualOriginalProjectiveHeldInlierSourceSupportHull"],"actualProjectiveMapOnlyApplicableWithinObservedHeldSupportForRolePrediction":r["actualProjectiveMapOnlyApplicableWithinObservedHeldSupportForRolePrediction"],"actualFitPatchInlierCount":r["actualFitPatchInlierCount"],"actualFitMedianResidualPixels":r["actualFitMedianResidualPixels"],"actualReservedPatchInlierCount":r["actualReservedPatchInlierCount"],"actualReservedMedianResidualPixels":r["actualReservedMedianResidualPixels"],"actualReservedSpatialTileSupportCount":r["actualReservedSpatialTileSupportCount"],"actualReservedSourceRegistrationWitnesses":r["actualReservedSourceRegistrationWitnesses"].as_array().into_iter().flatten().take(4).cloned().collect::<Vec<_>>(),"actualLocalizedResidualSourcePatchCandidates":r["actualLocalizedResidualSourcePatchCandidates"].as_array().into_iter().flatten().take(4).cloned().collect::<Vec<_>>(),"reservedSourcePatchesNotUsedInModelFit":true,"physicalCameraMotionOrObjectMotionEstablished":false})).collect::<Vec<_>>();
  let photometric=m["conditionalDistributedPhotometricMapping"]["distinctDistributedSourceAppearanceMappingSupported"]==true;
  out.push(json!({"actualAlternativeSourceRoot":other.source,"actualAlternativeSourceNode":other.id,"actualMatchingOriginalSourceEndpointRasterPins":exact,"actualSameOriginalRecordingClockOverlapReceipt":clock,"actualSourceVisibilityAndRegistrationMeasurementWitness":{"actualEarlierOriginalSourceOrdinal":a,"actualLaterOriginalSourceOrdinal":b,"actualEarlierOriginalSourceRasterSha256":ap,"actualLaterOriginalSourceRasterSha256":bp,"actualReciprocalOriginalSourcePatchWitnessCount":m["actualReciprocalOriginalSourcePatchWitnessCount"],"actualOriginalSourceUnresolvedPatchCount":m["actualOriginalSourceUnresolvedPatchCount"],"conditionalDistributedPhotometricMapping":m["conditionalDistributedPhotometricMapping"],"sourceWitnessFactId":m["sourceWitnessFactId"]},"actualExactOriginalRecordingWorkingClockAssociation":other.measurements.iter().find(|r|r["kind"]=="actual-original-source-visibility-recording-clock-receipt"),"conditionalDistributedImagePlaneRegistrationAlternatives":supported,"actualDistributedPhotometricMappingSupported":photometric,"sourceWideImagePlaneOrAppearanceAlternativeNotVerifiedCameraLightingOrObjectCause":true}));
 }}out.truncate(3);out
}
fn event_rows<'a>(g:&'a Graph,objective:&str)->Vec<Event<'a>>{
 let q=relevant_terms(objective);let mut out=Vec::new();
 for n in g.nodes.values(){
  let transition=n.measurements.iter().find(|m|m["kind"]=="actual-original-visual-source-projected-event-transition"||m["kind"]=="actual-original-acoustic-source-transition"||m["kind"]=="actual-original-source-part-configuration-transition");
  let temporal_label=n.labels.iter().any(|l|l.kind.contains("temporal-geometry")||l.kind.contains("temporal-phrase")||l.kind.contains("source-visual-temporal")||l.kind.contains("native-source-coarse-acoustic-event")||l.kind.contains("actual-native-acoustic-change-hypothesis")||l.kind.contains("source-temporal-event"));
  if transition.is_none()&&!temporal_label{continue;}
  let Some((time,timeline,start,end,guard,unit))=temporal(n)else{continue;};
  let kind=transition.and_then(|m|m["actualNativeSourceEvent"]["kind"].as_str().or_else(||m["actualAcousticSourceEvent"]["candidateAcousticEventKind"].as_str()).or_else(||m["actualConfigurationCandidate"]["conditionalConfigurationInterpretation"].as_str())).map(str::to_owned).or_else(||n.labels.iter().find(|l|source_label(l)).map(|l|l.value.clone())).unwrap_or_else(||"conditional source event".into());
  let mut labels=n.labels.iter().filter(|l|source_label(l)).map(|l|l.value.clone()).collect::<BTreeSet<_>>();
  let mut roles=BTreeSet::new();let mut role_witnesses=Vec::new();
  for l in g.links.iter().filter(|l|l.from==n.id){let Some(other)=g.nodes.get(&l.to)else{continue;};
   if role_link(l){roles.insert(other.id.clone());let r=other.labels.iter().filter(|l|source_label(l)).map(|l|l.value.clone()).take(4).collect::<Vec<_>>();labels.extend(r.iter().cloned());role_witnesses.push(json!({"actualEventToConditionalRoleSourceLink":l,"actualRoleSourceNode":other.id,"actualRoleSourceRoot":other.source,"conditionalSourceRoleLabels":r,"physicalRoleIdentityNotEstablished":true}));}
   else if l.relation.contains("context_not_temporal_event_verification")||l.relation.contains("event_language")||l.relation.contains("semantic_event_context")||l.relation.contains("language_context_not_event_verification"){labels.extend(other.labels.iter().filter(|l|source_label(l)).map(|l|l.value.clone()).take(4));}
  }
  for l in g.links.iter().filter(|l|l.to==n.id&&l.relation=="source_part_relative_configuration_evidence"){if let Some(other)=g.nodes.get(&l.from){roles.insert(other.id.clone());let r=other.labels.iter().filter(|l|source_label(l)).map(|l|l.value.clone()).take(4).collect::<Vec<_>>();labels.extend(r.iter().cloned());role_witnesses.push(json!({"actualEventToConditionalRoleSourceLink":l,"actualRoleSourceNode":other.id,"actualRoleSourceRoot":other.source,"conditionalSourceRoleLabels":r,"physicalRoleIdentityNotEstablished":true}));}}
  let desc=labels.into_iter().take(10).collect::<Vec<_>>().join("; ");let appearance_alternatives=appearance_alternatives(n,transition,&timeline,start,end,g);out.push(Event{node:n,kind,desc,transition,time,timeline,start,end,guard,unit,roles,role_witnesses,appearance_alternatives});
 }
 out.sort_by_key(|e|std::cmp::Reverse((e.transition.is_some(),relevant_terms(&e.desc).intersection(&q).count(),e.roles.len().min(4))));
 // Do not count a second observer's interval-only view of the same
 // projected source-kind/time extent as an independent additional event.
 let mut retained=Vec::<Event>::new();for e in out{if e.transition.is_none()&&retained.iter().any(|r|r.transition.is_some()&&r.timeline==e.timeline&&r.start==e.start&&r.end==e.end&&token(&r.kind)==token(&e.kind)){continue;}retained.push(e);}
 retained.sort_by_key(|e|std::cmp::Reverse((relevant_terms(&e.desc).intersection(&q).count(),e.transition.is_some(),e.roles.len().min(4))));retained.truncate(48);retained
}
fn witness(e:&Event)->Value{let class=if e.transition.is_some_and(|r|r["kind"]=="actual-original-acoustic-source-transition"){"actual-coarse-acoustic-source-transition-hypothesis"}else if e.transition.is_some_and(|r|r["kind"]=="actual-original-source-part-configuration-transition"){"actual-relative-source-part-configuration-transition-hypothesis"}else if e.transition.is_some_and(|r|r["derivedProxyGeometryOnly"]==true){"actual-original-source-with-derived-proxy-geometry-transition"}else if e.transition.is_some(){"actual-source-projected-geometric-transition"}else{"source-interval-or-relative-semantic-transition-hypothesis-only"};json!({"actualSourceEventEvidenceClass":class,"actualSourceRoot":e.node.source,"actualSourceEventNode":e.node.id,"conditionalSourceEventKind":e.kind,"actualOrConditionalSourceEventDescription":e.desc,"actualSourceProjectedTransitionReceipt":e.transition,"actualSourceClockOrOrdinalMeasurement":e.time,"sourceTimelineScope":e.timeline,"sourceTimingUnit":e.unit,"actualCandidateSourceRoleReferences":e.roles,"actualSourceRoleWitnesses":e.role_witnesses,"actualSourceRegistrationOrPhotometricAlternativeEvidence":e.appearance_alternatives,"actualSourceEventWitnessFactIds":e.node.witnesses,"physicalEventIdentityOrCauseNotEstablished":true})}
fn order(a:&Event,b:&Event)->&'static str{
 if a.timeline!=b.timeline{return "different-source-timeline-not-comparable";}
 if a.end.saturating_add(a.guard)<b.start.saturating_sub(b.guard){"actual-source-first-before-second"}
 else if b.end.saturating_add(b.guard)<a.start.saturating_sub(a.guard){"actual-source-second-before-first"}
 else{"actual-source-interval-overlap-or-timing-uncertainty"}
}
type LinkIndex<'a>=BTreeMap<(String,String),Vec<&'a Link>>;
fn pair_key(a:&str,b:&str)->(String,String){if a<=b{(a.to_owned(),b.to_owned())}else{(b.to_owned(),a.to_owned())}}
fn link_indexes(g:&Graph)->(LinkIndex<'_>,LinkIndex<'_>){
 let mut roles=LinkIndex::new();let mut temporal=LinkIndex::new();for l in &g.links{let key=pair_key(&l.from,&l.to);if l.relation.contains("correspondence")||l.relation.contains("overlapping_source_view"){roles.entry(key.clone()).or_default().push(l);}if l.relation.contains("temporal")||l.relation.contains("before")||l.relation.contains("after")||l.relation.contains("succession")||l.kind.contains("timing"){temporal.entry(key).or_default().push(l);}}(roles,temporal)
}
fn role_context<'g>(a:&Event,b:&Event,index:&LinkIndex<'g>)->(usize,Vec<&'g Link>){
 let common=a.roles.intersection(&b.roles).count();let mut rows=Vec::new();
 for x in &a.roles{for y in &b.roles{if x==y{continue;}if let Some(values)=index.get(&pair_key(x,y)){rows.extend(values.iter().copied().take(8usize.saturating_sub(rows.len())));}}}
 (common,rows)
}
fn namespace(n:&Node)->Option<&str>{n.id.rsplit_once(":source-event-dependency:").map(|r|r.0.strip_suffix(":dependency-context").unwrap_or(r.0))}
fn matches_dependency(e:&Event,w:&Value,ns:&str)->bool{
 let Some(t)=e.transition else{return false;};let actual=&t["actualNativeSourceEvent"];
 t["actualNativeSourceEventNamespace"].as_str().is_some_and(|s|s==ns)&&actual["eventId"]==w["sourceEventId"]&&actual["sourceStartOrdinal"]==w["actualSourceStartOrdinal"]&&actual["sourceEndOrdinal"]==w["actualSourceEndOrdinal"]&&actual["kind"]==w["sourceEventKind"]
}
struct Dependency<'a>{source:&'a Node,measurement:&'a Value,row:&'a Value}
fn dependency_index(g:&Graph)->BTreeMap<String,Vec<Dependency<'_>>>{
 let mut out=BTreeMap::<String,Vec<Dependency>>::new();for n in g.nodes.values(){let Some(ns)=namespace(n)else{continue;};for m in n.measurements.iter().filter(|m|m["kind"]=="conditional-source-event-dependency-comparison"){out.entry(ns.to_owned()).or_default().push(Dependency{source:n,measurement:m,row:&m["actualSourceEventDependencyComparisonWitness"]});}}out
}
fn dependency_matches<'a,'g>(a:&Event,b:&Event,index:&'a BTreeMap<String,Vec<Dependency<'g>>>)->Vec<(&'a Dependency<'g>,&'g Value)>{
 let Some(ns)=a.transition.and_then(|m|m["actualNativeSourceEventNamespace"].as_str())else{return vec![];};let mut out=Vec::new();
 for d in index.get(ns).into_iter().flatten(){if let Some(actual)=d.row["actualNonoverlappingObservedSuccessionWitnesses"].as_array().into_iter().flatten().find(|r|matches_dependency(a,&r["actualEarlierSourceEvent"],ns)&&matches_dependency(b,&r["actualLaterSourceEvent"],ns)){out.push((d,actual));}}
 out
}
fn dependency_receipt(d:&Dependency,actual:&Value)->Value{let row=d.row;json!({"actualDependencySourceRoot":d.source.source,"actualDependencySourceNode":d.source.id,"actualExactEventSuccessionWitness":actual,"actualComparableEarlierEventWithoutDetectedLaterKindWindows":row["actualComparableEarlierEventWithoutDetectedLaterKindWindows"],"actualOtherPrecedingEventBeforeSameLaterKindWindows":row["actualAlternativeEarlierEventBeforeSameLaterKindWindows"],"actualReverseOrderSourceWindows":row["actualReverseOrderSourceWindows"],"actualNonoverlappingObservedSuccessionCount":row["actualNonoverlappingObservedSuccessionCount"],"conditionalSourceSuccessionPatternState":row["conditionalSourceDependencyInterpretationState"],"derivedProxyGeometryOnly":d.measurement["derivedProxyGeometryOnly"],"actualRepeatedSuccessionAndComparisonWindowsNotCauseProof":true})}
#[derive(Clone)]struct Edge{a:usize,b:usize,score:f64,receipt:Value,qualified:bool}
fn evidence_edges(events:&[Event],g:&Graph,c:&AtomicBool)->Result<Vec<Edge>,String>{
 let (role_index,temporal_index)=link_indexes(g);let dep_index=dependency_index(g);let mut out=Vec::new();
 for(j,b)in events.iter().enumerate(){stop(c)?;let mut candidates=Vec::<(f64,usize,bool)>::new();
  for(i,a)in events.iter().enumerate(){if i==j||order(a,b)!="actual-source-first-before-second"{continue;}
   let(shared,conditional)=role_context(a,b,&role_index);let dep=dependency_matches(a,b,&dep_index);let explicit=temporal_index.get(&pair_key(&a.node.id,&b.node.id));let gap=b.start.saturating_sub(a.end).max(0);let scale=a.end.saturating_sub(a.start).max(b.end.saturating_sub(b.start)).max(1)as f64;let proximity=1./(1.+gap as f64/scale);
   let qualified=!dep.is_empty()||shared>0||!conditional.is_empty();let score=proximity+shared.min(3)as f64*0.7+conditional.len().min(3)as f64*0.25+if dep.is_empty(){0.}else{2.0}+if explicit.is_some(){0.3}else{0.};candidates.push((score,i,qualified));
  }
  candidates.sort_by(|x,y|y.0.total_cmp(&x.0));for(score,i,qualified)in candidates.into_iter().take(6){let a=&events[i];let (shared,conditional)=role_context(a,b,&role_index);let dep=dependency_matches(a,b,&dep_index);let explicit=temporal_index.get(&pair_key(&a.node.id,&b.node.id)).into_iter().flatten().copied().take(4).collect::<Vec<_>>();let gap=b.start.saturating_sub(a.end).max(0);
   let actual_counter=dep.iter().any(|(d,_)|["actualComparableEarlierEventWithoutDetectedLaterKindWindows","actualAlternativeEarlierEventBeforeSameLaterKindWindows","actualReverseOrderSourceWindows"].iter().any(|k|d.row[*k].as_array().is_some_and(|v|!v.is_empty())));
   let state=if !dep.is_empty()&&actual_counter{"source-succession-with-actual-competing-comparison-windows"}else if !dep.is_empty(){"actual-source-succession-with-role-coverage-but-no-cause-proof"}else if shared>0||!conditional.is_empty(){"same-source-order-with-conditional-role-continuity"}else{"source-temporal-order-alone"};
   out.push(Edge{a:i,b:j,score,qualified,receipt:json!({"actualEarlierSourceEvent":witness(a),"actualLaterSourceEvent":witness(b),"actualSourceTimelineScope":a.timeline,"actualObservedSourceOrder":order(a,b),"actualSourceTimeOrOrdinalGap":gap,"sourceTimingUnit":a.unit,"actualSameCandidateRoleReferenceCount":shared,"actualConditionalCrossEpochRoleContinuityReceipts":conditional.iter().map(|l|json!({"actualConditionalRoleContinuitySourceLink":l,"roleContinuityNotVerifiedPhysicalIdentity":true})).collect::<Vec<_>>(),"actualOriginalSourceSuccessionDependencyComparisons":dep.iter().map(|(d,w)|dependency_receipt(d,w)).collect::<Vec<_>>(),"actualAdditionalSourceTemporalLinks":explicit,"conditionalCauseEffectHypothesisEvidenceState":state,"physicalCauseEstablished":false})});
  }
 }
 Ok(out)
}
#[derive(Clone)]struct Chain{events:Vec<usize>,edges:Vec<usize>,score:f64,qualified:usize}
fn chains_for(outcome:usize,edges:&[Edge])->Vec<Chain>{
 let mut beam=vec![Chain{events:vec![outcome],edges:vec![],score:0.,qualified:0}];let mut actual=Vec::new();
 for _ in 0..3{let mut next=Vec::new();for path in &beam{let first=path.events[0];for(index,e)in edges.iter().enumerate().filter(|(_,r)|r.b==first){if path.events.contains(&e.a){continue;}let mut n=path.clone();n.events.insert(0,e.a);n.edges.insert(0,index);n.score+=e.score-0.18*n.edges.len()as f64;n.qualified+=usize::from(e.qualified);next.push(n);}}
  next.sort_by(|a,b|b.score.total_cmp(&a.score).then(b.qualified.cmp(&a.qualified)));next.truncate(12);actual.extend(next.iter().cloned());beam=next;if beam.is_empty(){break;}
 }
 actual.sort_by(|a,b|b.qualified.cmp(&a.qualified).then(b.score.total_cmp(&a.score)));let mut seen=BTreeSet::new();actual.into_iter().filter(|r|seen.insert(r.events.clone())).take(5).collect()
}
fn common_antecedents(chain:&Chain,edges:&[Edge],events:&[Event])->Vec<Value>{
 let Some(&first)=chain.events.first()else{return vec![];};let Some(&last)=chain.events.last()else{return vec![];};
 let mut out=Vec::new();for e in edges.iter().filter(|r|r.b==first){if let Some(other)=edges.iter().find(|r|r.a==e.a&&r.b==last){if out.len()>=4{break;}out.push(json!({"actualEarlierCommonSourcePredecessorCandidate":witness(&events[e.a]),"actualTemporalEdgeToLeadingPredecessor":e.receipt,"actualTemporalEdgeToOutcome":other.receipt,"sharedEarlierSourceContextNotEstablishedCommonCause":true}));}}
 out
}
fn text_spans(s:&str)->Vec<(usize,usize,String)>{
 let mut out=Vec::new();let mut start=None;for(i,c)in s.char_indices(){if c.is_alphanumeric(){if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){out.push((a,i,s[a..i].to_lowercase()));}}if let Some(a)=start{out.push((a,s.len(),s[a..].to_lowercase()));}out
}
fn trim(s:&str)->&str{s.trim_matches(|c:char|c.is_whitespace()||matches!(c,','|';'|':'|'.'|'—'))}
struct Claim<'a>{antecedent:&'a str,effect:&'a str,kind:&'static str,modal:bool}
fn claim(s:&str)->Option<Claim<'_>>{
 let w=text_spans(s);if w.len()<4||w.len()>60{return None;}let modal=w.iter().any(|r|matches!(r.2.as_str(),"may"|"might"|"could"|"should"|"would"|"can"|"typically"|"possible"|"if"|"when"|"si"|"lorsque"));let mut pair=None;
 if matches!(w[0].2.as_str(),"if"|"when"|"whenever"|"si"|"lorsque"){let b=w[0].1;if let Some((a,z,_))=w.iter().skip(2).find(|r|matches!(r.2.as_str(),"then"|"alors")){pair=Some((trim(&s[b..*a]),trim(&s[*z..]),"document-conditional-transition"));}else if let Some(i)=s[b..].find(','){pair=Some((trim(&s[b..b+i]),trim(&s[b+i+1..]),"document-conditional-transition"));}}
 for(i,(a,b,v))in w.iter().enumerate().skip(1).take(w.len()-2){
  if matches!(v.as_str(),"because"|"parce"){pair=Some((trim(&s[*b..]),trim(&s[..*a]),"document-attributed-cause-effect"));break;}
  if matches!(v.as_str(),"causes"|"cause"|"caused"|"triggers"|"triggered"|"produces"|"produced"|"provokes"|"provoque"|"entraîne"){pair=Some((trim(&s[..*a]),trim(&s[*b..]),"document-attributed-cause-effect"));break;}
  if matches!(v.as_str(),"leads"|"results"|"lead"|"result")&&w.get(i+1).is_some_and(|r|matches!(r.2.as_str(),"to"|"in")){pair=Some((trim(&s[..*a]),trim(&s[w[i+1].1..]),"document-attributed-cause-effect"));break;}
 }
 let (antecedent,effect,kind)=pair?;if antecedent.len()<3||effect.len()<3||text_spans(antecedent).iter().any(|r|matches!(r.2.as_str(),"not"|"never"|"no"|"without"|"unless"|"ne"|"pas")){return None;}
 Some(Claim{antecedent,effect,kind,modal})
}
pub(super) fn likely_causal_claim(s:&str)->bool{claim(s).is_some()}
fn document_label(l:&Label)->bool{l.kind=="original-document-text-geometry"||l.kind=="original-document-reference-text-context"||l.kind.starts_with("exact-original-selected-pdf-text")}
fn rank_events(text:&str,events:&[Event],grant:&Value,c:&AtomicBool)->Result<Vec<(usize,usize,Option<f64>)>,String>{
 let q=relevant_terms(text);let desc=events.iter().map(|e|e.desc.clone()).collect::<Vec<_>>();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut ranks=BTreeMap::new();if memory>=192<<20&&!desc.is_empty(){match control_perception_core::vision_narrative::source_goal_language_alignment(text,&desc,memory/2,c){Ok(v)=>for r in v["candidateAlignments"].as_array().into_iter().flatten(){if let(Some(i),Some(s))=(r["index"].as_u64(),r["uncalibratedSourceLanguageAlignment"].as_f64()){ranks.insert(i as usize,s);}},Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>{} }}
 let leading=ranks.values().copied().fold(f64::NEG_INFINITY,f64::max);let mut rows=events.iter().enumerate().filter_map(|(i,e)|{let exact=q.intersection(&relevant_terms(&e.desc)).count();let native=ranks.get(&i).copied();(exact>0||native.is_some_and(|s|s>0.08&&s>=leading-0.1)).then_some((i,exact,native))}).collect::<Vec<_>>();
 rows.sort_by(|a,b|b.1.cmp(&a.1).then(b.2.unwrap_or(-2.).total_cmp(&a.2.unwrap_or(-2.))));rows.truncate(8);Ok(rows)
}
fn document_claims(g:&Graph,events:&[Event],edges:&[Edge],objective:&str,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let q=relevant_terms(objective);let mut all=Vec::new();let mut seen=BTreeSet::new();for n in g.nodes.values(){for l in n.labels.iter().filter(|l|document_label(l)){if !seen.insert((n.source.clone(),l.value.clone())){continue;}if let Some(r)=claim(&l.value){all.push((relevant_terms(&l.value).intersection(&q).count(),n,l,r));}}}
 all.sort_by_key(|r|std::cmp::Reverse(r.0));all.truncate(8);let mut out=Vec::new();
 for(_,n,l,r)in all{stop(c)?;let cause=rank_events(r.antecedent,events,grant,c)?;let effect=rank_events(r.effect,events,grant,c)?;let mut pairs=Vec::new();
  for &(a,ax,ascore) in &cause{for &(b,bx,bscore) in &effect{if a==b{continue;}let chronology=order(&events[a],&events[b]);let edge=edges.iter().find(|e|e.a==a&&e.b==b);let score=ax as f64+bx as f64+ascore.unwrap_or(0.)+bscore.unwrap_or(0.)+if chronology=="actual-source-first-before-second"{0.1}else{0.};
   pairs.push((score,json!({"conditionalOriginalDocumentAntecedentSourceEvent":witness(&events[a]),"conditionalOriginalDocumentEffectSourceEvent":witness(&events[b]),"antecedentExactSourceLanguageTermOverlap":ax,"effectExactSourceLanguageTermOverlap":bx,"separateNativeAntecedentAndEffectLanguageAlignments":[ascore,bscore],"actualSourceEventChronology":chronology,"actualMatchingSourceSuccessionEdgeReceipt":edge.map(|e|&e.receipt),"samePhysicalEntityEventOrCauseEstablished":false})));
  }}
  pairs.sort_by(|a,b|b.0.total_cmp(&a.0));let mut actual=pairs.iter().take(6).map(|p|p.1.clone()).collect::<Vec<_>>();for state in ["actual-source-second-before-first","actual-source-interval-overlap-or-timing-uncertainty","different-source-timeline-not-comparable"]{if actual.len()>=8{break;}if !actual.iter().any(|r|r["actualSourceEventChronology"]==state){if let Some(p)=pairs.iter().find(|p|p.1["actualSourceEventChronology"]==state){actual.push(p.1.clone());}}}if actual.is_empty(){continue;}
  // Keep actual reversed or different-clock alternatives alongside the
  // leading plausible chronological source interpretation.
  let status=actual.iter().map(|r|r["actualSourceEventChronology"].as_str().unwrap_or("unresolved")).collect::<BTreeSet<_>>();
  out.push(json!({"actualOriginalDocumentSourceRoot":n.source,"actualOriginalDocumentSourceNode":n.id,"actualOriginalDocumentTextLabel":l.value,"actualOriginalDocumentTextWitnessFactId":l.witness,"originalDocumentAttributedAntecedent":r.antecedent,"originalDocumentAttributedEffect":r.effect,"sourceClaimRelationshipKind":r.kind,"originalSourceTextConditionalOrModal":r.modal,"actualCompetingDocumentAndSourceEventAssignments":actual,"actualSourceChronologyAlternativeStates":status,"documentClaimAndNativeSourceGeometryNotIndependentCausalityProof":true}));
 }Ok(out)
}
pub(super) fn analyze(g:&Graph,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let events=event_rows(g,objective);if events.len()<2{return Ok(Value::Null);}let edges=evidence_edges(&events,g,c)?;
 let ranked=rank_events(objective,&events,grant,c)?;let mut outcomes=ranked.iter().map(|r|r.0).collect::<Vec<_>>();if outcomes.is_empty(){outcomes.extend((0..events.len()).filter(|&i|edges.iter().any(|e|e.b==i)).take(8));}outcomes.truncate(8);
 let mut rows=Vec::new();let mut all_paths=Vec::<(usize,Chain)>::new();
 for outcome in outcomes{stop(c)?;let paths=chains_for(outcome,&edges);if paths.is_empty(){continue;}let mut actual=Vec::new();
  for p in paths.iter().take(4){let row=json!({"actualOrderedSourceEventChain":p.events.iter().map(|&i|witness(&events[i])).collect::<Vec<_>>(),"actualConditionalSourceDependencyEdges":p.edges.iter().map(|&i|&edges[i].receipt).collect::<Vec<_>>(),"actualExactRoleOrSuccessionQualifiedEdgeCount":p.qualified,"actualTemporalChainEdgeCount":p.edges.len(),"conditionalChainEvidenceRankNotCausalProbability":p.score,"actualPotentialCommonEarlierSourcePredecessorAlternatives":common_antecedents(p,&edges,&events),"sourceEventChainNotVerifiedMediationOrCausation":true});actual.push(row);all_paths.push((outcome,p.clone()));}
  let direct=edges.iter().filter(|e|e.b==outcome).take(6).map(|e|e.receipt.clone()).collect::<Vec<_>>();
  rows.push(json!({"actualGoalRelevantOutcomeSourceEventCandidate":witness(&events[outcome]),"actualOriginalObjectiveEvidenceAlignment":ranked.iter().find(|r|r.0==outcome).map(|r|json!({"exactTermOverlap":r.1,"separateNativeSemanticAlignment":r.2})),"actualCompetingSourcePredecessorEdges":direct,"actualCompetingOrderedSourceEventChains":actual,"unknownCommonCauseOrUnobservedInterventionRemainsPossible":true}));
 }
 let mut analogies=Vec::new();for(i,(_,a))in all_paths.iter().enumerate(){for(_,b)in all_paths.iter().skip(i+1){if analogies.len()>=8{break;}if a.events.len()<3||b.events.len()!=a.events.len()||events[a.events[0]].timeline==events[b.events[0]].timeline{continue;}let same=a.events.iter().zip(&b.events).filter(|(x,y)|events[**x].kind==events[**y].kind).count();if same<2{continue;}analogies.push(json!({"firstActualSourceTimelineScope":events[a.events[0]].timeline,"secondActualSourceTimelineScope":events[b.events[0]].timeline,"firstActualSourceEventChain":a.events.iter().map(|&i|witness(&events[i])).collect::<Vec<_>>(),"secondActualSourceEventChain":b.events.iter().map(|&i|witness(&events[i])).collect::<Vec<_>>(),"matchingConditionalNativeEventKindPositionCount":same,"eachSourceTimelineIndependentlyOrdered":true,"samePhysicalCauseOrCommonSourceClockNotEstablished":true}));}}
 let documents=document_claims(g,&events,&edges,objective,grant,c)?;
 fn collect(v:&Value,g:&Graph,roots:&mut BTreeSet<String>){match v{Value::Object(o)=>for(k,v)in o{if (k.ends_with("SourceRoot")||k=="actualSourceRoot")&&v.as_str().is_some_and(|r|g.source_roots.contains(r)){roots.insert(v.as_str().unwrap_or("").to_owned());}else{collect(v,g,roots);}},Value::Array(a)=>for v in a{collect(v,g,roots);},_=>{}}}
 let mut roots=BTreeSet::new();for row in rows.iter().chain(documents.iter()).chain(analogies.iter()){collect(row,g,&mut roots);}
 Ok(json!({"schema":"asterion.control.original-source-temporal-causal-scene-explanations/1","originalNaturalLanguageObjective":objective,"actualSourceRoots":roots,"actualCandidateOutcomeEventExplanationContexts":rows,"actualOriginalDocumentCauseEffectClaimComparisons":documents,"actualCrossTimelineConditionalChainAnalogies":analogies,"actualObservedTransitionsAndCausalHypothesesRemainSeparate":true,"physicalCausationIntentOrWorldTruthEstablished":false,"newCaptureOrExternalExecutionAuthorized":false}))
}

fn chain_signature(v:&Value)->Vec<String>{v["actualOrderedSourceEventChain"].as_array().into_iter().flatten().filter_map(|r|r["actualSourceEventNode"].as_str().map(str::to_owned)).collect()}
fn ordinal_selection(q:&[String],prior:&Value)->Option<usize>{
 if prior["schema"]!="asterion.control.temporal-causal-scene-dialogue-context/1"||!q.iter().any(|w|matches!(w.as_str(),"explanation"|"hypothesis"|"chain"|"cause"|"alternative"|"interpretation")){return None;}
 let count=prior["conditionalCandidateEventChains"].as_array()?.len();let mut selected=BTreeSet::new();for(i,w)in q.iter().enumerate(){let n=match w.as_str(){"first"|"one"|"1"=>Some(0),"second"|"two"|"2"=>Some(1),"third"|"three"|"3"=>Some(2),_=>None};if let Some(n)=n{if !q[..i].iter().rev().take(2).any(|w|w=="not"||w=="no"){selected.insert(n);}}}
 let index=if selected.len()==1{*selected.iter().next()?}else if selected.is_empty()&&count==2&&q.iter().any(|w|w=="other"){1-prior["lastSelectedExplanationIndex"].as_u64().unwrap_or(0).min(1)as usize}else{return None;};(index<count).then_some(index)
}
fn observed_transition_sentence(v:&Value)->String{
 let kind=v["conditionalSourceEventKind"].as_str().unwrap_or("source event candidate").replace('-'," ");let clock=&v["actualSourceClockOrOrdinalMeasurement"];
 let time=if clock["kind"]=="source-presentation-time-interval-us"{format!("source time {:.2}–{:.2} s",clock["sourceStartUs"].as_i64().unwrap_or(0)as f64/1e6,clock["sourceEndUs"].as_i64().unwrap_or(0)as f64/1e6)}else{format!("source samples {}–{}",clock["firstOrdinal"],clock["lastOrdinal"])};
 let m=&v["actualSourceProjectedTransitionReceipt"];let evidence=&m["actualNativeSourceEvent"]["derivedImagePlaneEvidence"];
 let measured=if evidence["initialGuardInterval"].is_array()&&evidence["finalGuardInterval"].is_array(){format!("projected separation measurement guard intervals {} to {}",evidence["initialGuardInterval"],evidence["finalGuardInterval"])}else if evidence["before"].is_string()&&evidence["after"].is_string(){format!("measured projected order candidate changed from {} to {}",evidence["before"],evidence["after"])}else if evidence["distinctSupportedPairCount"].as_u64().is_some(){format!("{} distinct measured projected pair relationships",evidence["distinctSupportedPairCount"])}else if v["actualSourceEventEvidenceClass"]=="actual-relative-source-part-configuration-transition-hypothesis"{format!("actual source candidate relative-part orientation change of {:.1} degrees; possible projected junction, not verified physical articulation",m["actualConfigurationCandidate"]["maximumRelativeSourcePartOrientationChangeRadians"].as_f64().unwrap_or(0.).to_degrees())}else if v["actualSourceEventEvidenceClass"]=="actual-coarse-acoustic-source-transition-hypothesis"{"coarse acoustic signal change, not identified sound source".to_owned()}else{"source-relative interval or semantic hypothesis".to_owned()};
 let mut text=format!("{kind} ({time}; {measured})");if let Some(r)=v["actualSourceRegistrationOrPhotometricAlternativeEvidence"].as_array().and_then(|v|v.first()){if let Some(model)=r["conditionalDistributedImagePlaneRegistrationAlternatives"].as_array().and_then(|a|a.first()){text.push_str(&format!("; a source-wide image-plane registration hypothesis also matched {} reserved original patches, so an apparent viewpoint or shared image motion alternative remains",model["actualReservedPatchInlierCount"].as_u64().unwrap_or(0)));}if r["actualDistributedPhotometricMappingSupported"]==true{text.push_str("; reciprocal source structure also admits a distributed appearance mapping alternative, not verified lighting cause");}}text
}
fn counter_summary(chain:&Value)->(usize,usize,usize,usize){
 let mut repeated=0;let mut negative=0;let mut alternate=0;let mut reverse=0;for edge in chain["actualConditionalSourceDependencyEdges"].as_array().into_iter().flatten(){for r in edge["actualOriginalSourceSuccessionDependencyComparisons"].as_array().into_iter().flatten(){repeated+=r["actualNonoverlappingObservedSuccessionCount"].as_u64().unwrap_or(0)as usize;negative+=r["actualComparableEarlierEventWithoutDetectedLaterKindWindows"].as_array().map_or(0,Vec::len);alternate+=r["actualOtherPrecedingEventBeforeSameLaterKindWindows"].as_array().map_or(0,Vec::len);reverse+=r["actualReverseOrderSourceWindows"].as_array().map_or(0,Vec::len);}}(repeated,negative,alternate,reverse)
}
fn chain_text(chain:&Value)->String{
 let sequence=chain["actualOrderedSourceEventChain"].as_array().into_iter().flatten().take(4).map(observed_transition_sentence).collect::<Vec<_>>().join(" → ");
 let (repeated,negative,alternative,reverse)=counter_summary(chain);
 let qualified=chain["actualExactRoleOrSuccessionQualifiedEdgeCount"].as_u64().unwrap_or(0);
 let common=chain["actualPotentialCommonEarlierSourcePredecessorAlternatives"].as_array().map_or(0,Vec::len);
 format!("{sequence}. {qualified} edges have an exact candidate-role or measured succession witness. Retained comparison windows: {repeated} nonoverlapping successions, {negative} comparable windows without the detected later pattern, {alternative} alternative predecessors, {reverse} reverse-order windows; {common} candidate common earlier source contexts. A missing detected event is not verified physical absence.")
}
fn finish(s:&mut Interaction,value:Value,text:String,kind:&str){
 s.meaning=json!({"act":kind,"utteranceSource":s.source,"operandSources":value["actualSourceRoots"]});s.answers=value;s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"vision.original-temporal-causal-scene",1,Some(true),Value::Null);
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let q=token(&s.text);let prior=s.discourse["sourceTemporalCausalSceneDialogueContext"].clone();
 let selected=ordinal_selection(&q,&prior);let followup=prior["schema"]=="asterion.control.temporal-causal-scene-dialogue-context/1"&&(selected.is_some()||q.iter().any(|w|matches!(w.as_str(),"counterexample"|"counterexamples"|"contradicts"|"disconfirming"|"counterevidence"))&&q.iter().any(|w|matches!(w.as_str(),"cause"|"explanation"|"hypothesis"|"chain"|"that"|"it")));
 let direct=q.iter().any(|w|matches!(w.as_str(),"why"|"cause"|"caused"|"because"|"effect"|"responsible"|"causality"|"causal"))&&q.iter().any(|w|matches!(w.as_str(),"video"|"recording"|"scene"|"event"|"movement"|"happened"|"happening"|"happen"|"clip"|"footage"|"observed"|"transition"|"change"|"changed"));
 if !followup&&!direct{return Ok(false);}
 if !followup&&q.iter().any(|w|w=="and"||w=="also")&&q.iter().any(|w|matches!(w.as_str(),"read"|"transcribe"|"translate"|"count"|"create"|"design"|"compare"|"document"|"plot"|"chart")){return Ok(false);}
 let objective=if followup{prior["originalObjective"].as_str().unwrap_or(&s.text).to_owned()}else{s.text.clone()};let Some(g)=build(s,grant,c)?else{if followup{finish(s,json!({"state":"original-causal-scene-sources-no-longer-available","physicalCausationEstablished":false}),"The original reviewed scene evidence is no longer available, so I cannot re-evaluate that explanation or infer its cause.".into(),"temporal-causal-source-unavailable");return Ok(true);}return Ok(false);};
 if followup&&prior["actualSourceRoots"].as_array().is_none_or(|v|v.iter().any(|r|r.as_str().is_none_or(|root|!g.source_roots.contains(root)))){finish(s,json!({"state":"some-original-causal-scene-sources-no-longer-current","physicalCausationEstablished":false}),"Some of the original source evidence for that explanation is no longer available. I cannot treat the previous candidate explanation as a current observation.".into(),"temporal-causal-source-unavailable");return Ok(true);}
 let result=analyze(&g,&objective,grant,c)?;let Some(rows)=result["actualCandidateOutcomeEventExplanationContexts"].as_array()else{return Ok(false);};if rows.is_empty(){return Ok(false);}
 let row=if followup{let wanted=prior["actualOutcomeSourceEventNode"].as_str().unwrap_or("");let Some(found)=rows.iter().find(|r|r["actualGoalRelevantOutcomeSourceEventCandidate"]["actualSourceEventNode"]==wanted)else{finish(s,json!({"state":"previous-source-outcome-not-retained-in-current-comparison","actualSourceRoots":result["actualSourceRoots"],"physicalCausationEstablished":false}),"The previous source outcome is not retained in the current bounded comparison. I cannot silently substitute a different event or infer its cause.".into(),"temporal-causal-source-outcome-unresolved");return Ok(true);};found}else{&rows[0]};let chains=row["actualCompetingOrderedSourceEventChains"].as_array().cloned().unwrap_or_default();if chains.is_empty(){return Ok(false);}
 let mut text=String::new();let index=if followup{selected.unwrap_or(prior["lastSelectedExplanationIndex"].as_u64().unwrap_or(0)as usize)}else{0};
 if followup{
  let expected=prior["conditionalCandidateEventChains"].as_array().and_then(|v|v.get(index)).and_then(|v|serde_json::from_value::<Vec<String>>(v.clone()).ok());let found=expected.as_ref().and_then(|e|chains.iter().find(|r|chain_signature(r)==*e));
  if let Some(chosen)=found{text.push_str("I rechecked the selected candidate explanation against the current original source evidence. ");text.push_str(&chain_text(chosen));}
  else{text.push_str("That previous candidate explanation no longer appears in the current bounded original-source comparison. I cannot establish or silently reconstruct it.");}
 }else{
  text.push_str("I can describe the actual source-observed changes and competing explanations, but the recording does not independently establish a cause.");
  for(i,p)in chains.iter().take(3).enumerate(){text.push_str(&format!("\nExplanation candidate {}: {}",i+1,chain_text(p)));}
 }
 for claim in result["actualOriginalDocumentCauseEffectClaimComparisons"].as_array().into_iter().flatten().take(2){let a=claim["originalDocumentAttributedAntecedent"].as_str().unwrap_or("source-stated antecedent");let b=claim["originalDocumentAttributedEffect"].as_str().unwrap_or("source-stated effect");text.push_str(&format!("\nThe original selected document attributes ‘{b}’ to ‘{a}’. The candidate source event assignments and actual chronology only conditionally agree or disagree with that statement; its causal truth is not established."));}
 text.push_str("\nPossible unobserved mechanisms, common causes, perspective changes or incorrect source-role correspondence remain distinct from the measured source order.");
 let roots=result["actualSourceRoots"].clone();if s.discourse.is_null(){s.discourse=json!({});}
 if !followup{s.discourse["sourceTemporalCausalSceneDialogueContext"]=json!({"schema":"asterion.control.temporal-causal-scene-dialogue-context/1","originalObjective":objective,"actualSourceRoots":roots,"actualOutcomeSourceEventNode":row["actualGoalRelevantOutcomeSourceEventCandidate"]["actualSourceEventNode"],"conditionalCandidateEventChains":chains.iter().take(3).map(chain_signature).collect::<Vec<_>>(),"lastSelectedExplanationIndex":0,"ownerSelectionNotCausalTruth":true});}
 else{s.discourse["sourceTemporalCausalSceneDialogueContext"]["lastSelectedExplanationIndex"]=json!(index);}
 finish(s,result,text,"original-source-temporal-causal-scene-explanation");Ok(true)
}
