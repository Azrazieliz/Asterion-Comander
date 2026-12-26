//! Cross-observation entity reference and role correspondence. The same
//! candidate assignment is evaluated against independently retained semantic,
//! original coordinate and source-order evidence; no reference mapping merges
//! distinct physical identities, clocks, or source authority.
use super::*;

struct Entity<'a>{node:&'a Node,text:String,terms:BTreeSet<String>,media:&'static str,spatial:Option<&'a Value>,clock:Option<&'a Value>,ordinal:Option<&'a Value>,document:Option<&'a Value>,source_role_relations:Vec<&'a Link>}
fn media(root:&str)->&'static str{
 if root.starts_with("reviewed-document-")||root.starts_with("reviewed-original-document-")||root.starts_with("reviewed-selected-pdf-"){"original-document-source"}
 else if root.starts_with("reviewed-recording:")||root.starts_with("reviewed-highres-projected-video:")||root.starts_with("reviewed-scene-continuity:")||root.starts_with("reviewed-audiovisual-source-context:")||root.starts_with("reviewed-source-articulated-motion:"){"original-recording-source"}
 else if root.starts_with("reviewed-preview:")||root.starts_with("reviewed-screen-tracker:"){"explicitly-reviewed-screen-source"}
 else{"original-raster-source-observation"}
}
fn role_text(n:&Node)->String{
 let mut labels=BTreeSet::<String>::new();for l in &n.labels{
  if l.kind.contains("user")||l.kind.contains("objective")||l.kind.contains("prior-memory")||l.kind.contains("not-owner-instruction")&&l.kind!="native-source-recording-recognition-text-hypothesis-not-owner-instruction"||l.value.len()>180||l.value.len()<2{continue;}
  if l.kind.contains("phrase")||l.kind.contains("semantic")||l.kind.contains("class")||l.kind.contains("recognition")||l.kind.starts_with("exact-original-")||l.kind=="original-document-text-geometry"||l.kind=="observed-candidate-receipt"||l.kind.contains("temporal-event")||l.kind.contains("source-event"){labels.insert(l.value.clone());}
 }labels.into_iter().take(5).collect::<Vec<_>>().join("; ")
}
fn role_terms(text:&str)->BTreeSet<String>{terms(text).into_iter().filter(|w|!matches!(w.as_str(),"actual"|"original"|"source"|"conditional"|"candidate"|"hypothesis"|"projected"|"native"|"measurement"|"observed"|"verified"|"region"|"frame"|"document"|"recording"|"image")).collect()}
fn source_relation(l:&Link,g:&Graph)->bool{
 if l.from==l.to||g.source_roots.contains(&l.from)||g.source_roots.contains(&l.to)||l.witnesses.is_empty(){return false;}
 !l.kind.contains("cross-media")&&!l.kind.contains("cross-image")&&!l.kind.contains("same-authenticated-decoded-source-geometry")&&!l.relation.starts_with("matching_reading:")
}
fn entity_groups<'a>(g:&'a Graph,objective:&str)->BTreeMap<String,Vec<Entity<'a>>>{
 let q=role_terms(objective);let mut out=BTreeMap::<String,Vec<Entity>>::new();
 for n in g.nodes.values(){
  if n.id==n.source||!n.source.starts_with("reviewed-"){continue;}
  let spatial=n.measurements.iter().find(|m|m["kind"]=="source-relative-image-region-box");
  let clock=n.measurements.iter().find(|m|m["kind"]=="source-presentation-time-interval-us"||m["kind"]=="actual-original-recording-visual-text-candidate");
  let ordinal=n.measurements.iter().find(|m|m["kind"]=="source-supported-temporal-interval");
  let document=n.measurements.iter().find(|m|m["kind"]=="actual-original-selected-pdf-text-span"||m["kind"]=="original-document-text-line-geometry");
  if spatial.is_none()&&clock.is_none()&&ordinal.is_none()&&document.is_none(){continue;}
  let text=role_text(n);let terms=role_terms(&text);if terms.is_empty(){continue;}
  let relations=g.links.iter().filter(|l|source_relation(l,g)&&(l.from==n.id||l.to==n.id)).take(12).collect::<Vec<_>>();
  let group=out.entry(n.source.clone()).or_default();if group.len()<96{group.push(Entity{node:n,text,terms,media:media(&n.source),spatial,clock,ordinal,document,source_role_relations:relations});}
 }
 for entities in out.values_mut(){
  entities.sort_by_key(|e|std::cmp::Reverse((e.terms.intersection(&q).count(),e.source_role_relations.len().min(4),e.terms.len().min(8))));
  entities.truncate(10);
 }
 out.retain(|_,r|!r.is_empty());out
}
fn witness(e:&Entity)->Value{json!({"actualSourceRoot":e.node.source,"actualSourceEntityReferenceNode":e.node.id,"sourceObservationMediaFamily":e.media,"actualOrConditionalSourceEntityDescriptors":e.text,"actualSourceSpatialRegionReceipt":e.spatial,"actualSourcePresentationClockReceipt":e.clock,"actualSourceOrdinalIntervalReceipt":e.ordinal,"actualOriginalDocumentReferenceReceipt":e.document,"actualSourceWitnessFactIds":e.node.witnesses,"physicalIdentityOrIndependentObservationEstablished":false})}
fn link_family(s:&str)->&'static str{
 if s.contains("before")||s.contains("after")||s.contains("succession")||s.contains("sequence")||s.contains("temporal"){ "source-order-or-interval" }
 else if s.contains("contains")||s.contains("inside")||s.contains("interior")||s.contains("parent"){ "source-containment" }
 else if s.contains("arrow")||s.contains("connection")||s.contains("stroke_path")||s.contains("dependency"){ "conditional-source-connection" }
 else if s.contains("overlap")||s.contains("adjacent")||s.contains("near")||s.contains("relative"){ "source-locality" }
 else if s.contains("label")||s.contains("text")||s.contains("caption")||s.contains("reading"){ "conditional-source-label-context" }
 else{"other-source-relationship"}
}
fn local_role(e:&Entity,g:&Graph)->(BTreeSet<String>,Vec<Value>){
 let mut family=BTreeSet::new();let mut receipts=Vec::new();for l in &e.source_role_relations{
  let outbound=l.from==e.node.id;let other=if outbound{&l.to}else{&l.from};let Some(n)=g.nodes.get(other)else{continue;};
  let f=link_family(&l.relation);if f=="other-source-relationship"{continue;}
  family.insert(format!("{}:{f}",if outbound{"out"}else{"in"}));
  receipts.push(json!({"actualRelationFamily":f,"actualSourceRelation":l,"actualNeighborSourceRoot":n.source,"actualNeighborSourceNode":n.id,"conditionalNeighborSourceDescriptor":role_text(n),"relationDoesNotEstablishPhysicalIdentityOrCausation":true}));
 }(family,receipts)
}
fn bounds(m:&Value)->Option<[f64;4]>{let b:[f64;4]=serde_json::from_value(m["normalizedBounds"].clone()).ok()?;if b.iter().any(|v|!v.is_finite()||*v<0.||*v>1.)||b[0]>=b[2]||b[1]>=b[3]{None}else{Some(b)}}
fn common_raster(a:&Value,b:&Value)->bool{
 a["actualOriginalRasterSha256"]==b["actualOriginalRasterSha256"]&&a["sourceCoordinateSpace"]==b["sourceCoordinateSpace"]||a["exactHostDecodedRasterCoordinateIdentity"].as_str().is_some_and(|v|!v.is_empty())&&a["exactHostDecodedRasterCoordinateIdentity"]==b["exactHostDecodedRasterCoordinateIdentity"]&&a["actualCommonDecodedRasterRawSha256"]==b["actualCommonDecodedRasterRawSha256"]
}
fn contained(a:[f64;4],b:[f64;4])->bool{a[0]>=b[0]&&a[1]>=b[1]&&a[2]<=b[2]&&a[3]<=b[3]&&a!=b}
#[derive(Clone)]struct Relation{family:&'static str,state:&'static str,receipt:Value}
fn relation(family:&'static str,state:&'static str,a:&Value,b:&Value)->Relation{Relation{family,state,receipt:json!({"actualRelationFamily":family,"conditionalSourceRelativeRelation":state,"firstActualSourceMeasurement":a,"secondActualSourceMeasurement":b,"physicalRelationOrCausationNotEstablished":true})}}
fn presentation<'a>(e:&'a Entity,v:&'a Value)->Option<(&'a str,i64,i64)>{
 if v["kind"]=="source-presentation-time-interval-us"{return Some((v["sourceTimelineReceiptSha256"].as_str()?,v["sourceStartUs"].as_i64()?,v["sourceEndUs"].as_i64()?));}
 if v["kind"]=="actual-original-recording-visual-text-candidate"{let exact_clock=e.node.source.strip_prefix("reviewed-recording:")?;let pts=v["actualOriginalPresentationTimeUs"].as_i64()?;return Some((exact_clock,pts,pts));}
 None
}
fn ordinal(v:&Value)->Option<(&str,u64,u64)>{Some((v["sourceTemporalCoordinateSpace"].as_str()?,v["firstOrdinal"].as_u64()?,v["lastOrdinal"].as_u64()?))}
fn ordering<T:Ord+Copy>(a:(T,T),b:(T,T))->&'static str{if a.1<b.0{"before"}else if b.1<a.0{"after"}else{"overlap-or-equal"}}
fn pair_relations(a:&Entity,b:&Entity,g:&Graph)->Vec<Relation>{
 let mut out=Vec::new();
 if let(Some(x),Some(y))=(a.spatial,b.spatial){if common_raster(x,y){if let(Some(p),Some(q))=(bounds(x),bounds(y)){
  out.push(relation("source-horizontal-order",if p[2]<q[0]{"before"}else if q[2]<p[0]{"after"}else{"overlap-or-equal"},x,y));
  out.push(relation("source-vertical-order",if p[3]<q[1]{"before"}else if q[3]<p[1]{"after"}else{"overlap-or-equal"},x,y));
  if contained(p,q)||contained(q,p){out.push(relation("source-region-containment",if contained(p,q){"inside"}else{"contains"},x,y));}
 }}}
 if let(Some(x),Some(y))=(a.clock,b.clock){if let(Some((cx,sx,ex)),Some((cy,sy,ey)))=(presentation(a,x),presentation(b,y)){if cx==cy{out.push(relation("source-relative-temporal-order",ordering((sx,ex),(sy,ey)),x,y));}}}
 if !out.iter().any(|r|r.family=="source-relative-temporal-order"){if let(Some(x),Some(y))=(a.ordinal,b.ordinal){if let(Some((cx,sx,ex)),Some((cy,sy,ey)))=(ordinal(x),ordinal(y)){if cx==cy{out.push(relation("source-relative-temporal-order",ordering((sx,ex),(sy,ey)),x,y));}}}}
 if let(Some(x),Some(y))=(a.document,b.document){if let(Some(px),Some(py))=(x["actualOriginalPage"].as_u64(),y["actualOriginalPage"].as_u64()){if x["actualExactSelectedPdfTextSourceSha256"].as_str().is_some_and(|p|!p.is_empty())&&x["actualExactSelectedPdfTextSourceSha256"]==y["actualExactSelectedPdfTextSourceSha256"]{if let(Ok(ax),Ok(by))=(serde_json::from_value::<[u64;2]>(x["actualSourceTextUtf8ByteRange"].clone()),serde_json::from_value::<[u64;2]>(y["actualSourceTextUtf8ByteRange"].clone())){out.push(relation("source-document-text-presentation-order",ordering(((px,ax[0]),(px,ax[1])),((py,by[0]),(py,by[1]))),x,y));}}}}
 for l in a.source_role_relations.iter().filter(|l|(l.from==a.node.id&&l.to==b.node.id)||(l.from==b.node.id&&l.to==a.node.id)){
  if !source_relation(l,g){continue;}let family=link_family(&l.relation);if family=="other-source-relationship"{continue;}
  let state=if l.from==a.node.id{"first-to-second"}else{"second-to-first"};
  out.push(Relation{family,state,receipt:json!({"actualRelationFamily":family,"conditionalSourceLinkOrientation":state,"actualSourceGraphLink":l,"actualSourceLinkNotVerifiedCausation":true})});
 }out
}
fn comparable(a:&Relation,b:&Relation)->Option<(&'static str,bool)>{
 if a.family==b.family{return Some(("same-source-relative-relation-family",a.state==b.state));}
 if matches!((a.family,b.family),("source-document-text-presentation-order","source-relative-temporal-order")|("source-relative-temporal-order","source-document-text-presentation-order")){return Some(("conditional-document-text-order-and-recording-event-order-analogy-not-shared-clock",a.state==b.state));}
 None
}
fn relation_compare(a:&[Relation],b:&[Relation],details:bool)->(usize,usize,Vec<Value>){
 let mut agree=0;let mut disagree=0;let mut rows=Vec::new();
 for x in a{for y in b{if let Some((kind,same))=comparable(x,y){if same{agree+=1}else{disagree+=1;}if details&&rows.len()<8{rows.push(json!({"firstSourceActualRelationReceipt":x.receipt,"secondSourceActualRelationReceipt":y.receipt,"sourceRelationComparisonKind":kind,"conditionalRelativeOrderOrTopologyAgreement":same,"commonPhysicalRelationOrClockEstablished":false}));}}}}
 (agree,disagree,rows)
}
fn reserved(a:usize,b:usize)->bool{(a.min(b)*3+a.max(b)*5)%4==2}
#[derive(Clone)]struct Choice{a:usize,b:usize,lex:usize,language:Option<f64>,role_overlap:usize,score:f64}
#[derive(Clone)]struct Mapping{pairs:Vec<Choice>,used:BTreeSet<usize>,score:f64,agree:usize,disagree:usize}
fn actual_distinct_observations(a:&Entity,b:&Entity)->bool{
 if let(Some(x),Some(y))=(a.spatial,b.spatial){if x["actualOriginalRasterSha256"]==y["actualOriginalRasterSha256"]||common_raster(x,y){return false;}}
 if let(Some(x),Some(y))=(a.document,b.document){if x["actualOriginalDocumentEncodedSha256"].as_str().is_some_and(|p|!p.is_empty())&&x["actualOriginalDocumentEncodedSha256"]==y["actualOriginalDocumentEncodedSha256"]{return false;}}
 true
}
fn group_pair(a:&[Entity],b:&[Entity],objective:&str,g:&Graph,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let q=role_terms(objective);
 let ar=a.iter().map(|e|local_role(e,g)).collect::<Vec<_>>();let br=b.iter().map(|e|local_role(e,g)).collect::<Vec<_>>();
 let mut ra=vec![vec![vec![];a.len()];a.len()];let mut rb=vec![vec![vec![];b.len()];b.len()];
 for i in 0..a.len(){for j in 0..a.len(){if i!=j{ra[i][j]=pair_relations(&a[i],&a[j],g);}}}
 for i in 0..b.len(){for j in 0..b.len(){if i!=j{rb[i][j]=pair_relations(&b[i],&b[j],g);}}}
 let descriptions=b.iter().map(|e|e.text.clone()).collect::<Vec<_>>();let mut choices=vec![vec![];a.len()];
 for(i,x)in a.iter().enumerate(){stop(c)?;let mut align=BTreeMap::<usize,f64>::new();if memory>=192<<20{match control_perception_core::vision_narrative::source_goal_language_alignment(&x.text,&descriptions,memory/2,c){Ok(v)=>for r in v["candidateAlignments"].as_array().into_iter().flatten(){if let(Some(j),Some(s))=(r["index"].as_u64(),r["uncalibratedSourceLanguageAlignment"].as_f64()){align.insert(j as usize,s);}},Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>{} }}
  for(j,y)in b.iter().enumerate(){if !actual_distinct_observations(x,y){continue;}let lex=x.terms.intersection(&y.terms).count();let semantic=align.get(&j).copied();let role_overlap=ar[i].0.intersection(&br[j].0).count();if lex==0&&semantic.is_none_or(|s|s<0.14)&&role_overlap==0{continue;}let objective_relevance=x.terms.intersection(&q).count()+y.terms.intersection(&q).count();let score=lex as f64*1.1+semantic.unwrap_or(0.).max(0.)*2.+role_overlap as f64*0.35+objective_relevance as f64*0.15;choices[i].push(Choice{a:i,b:j,lex,language:semantic,role_overlap,score});}
  choices[i].sort_by(|x,y|y.score.total_cmp(&x.score));choices[i].truncate(5);
 }
 let mut beam=vec![Mapping{pairs:vec![],used:BTreeSet::new(),score:0.,agree:0,disagree:0}];
 for opts in &choices{stop(c)?;let mut next=Vec::new();for m in &beam{next.push(m.clone());for x in opts{if m.used.contains(&x.b){continue;}let mut n=m.clone();let mut score=x.score;for p in &n.pairs{if reserved(p.a,x.a){continue;}let (agree,disagree,_)=relation_compare(&ra[p.a][x.a],&rb[p.b][x.b],false);n.agree+=agree;n.disagree+=disagree;score+=agree as f64*0.7-disagree as f64*0.9;}n.score+=score;n.pairs.push(x.clone());n.used.insert(x.b);next.push(n);}}next.sort_by(|x,y|y.score.total_cmp(&x.score).then(y.pairs.len().cmp(&x.pairs.len())));next.truncate(72);beam=next;}
 let mut alternatives=Vec::new();let mut signatures=BTreeSet::new();
 for m in beam.into_iter().filter(|r|!r.pairs.is_empty()).take(6){stop(c)?;let signature=m.pairs.iter().map(|r|(r.a,r.b)).collect::<Vec<_>>();if !signatures.insert(signature){continue;}
  let mut held=Vec::new();let mut observed=Vec::new();let mut ha=0;let mut hd=0;
  for(i,x)in m.pairs.iter().enumerate(){for y in m.pairs.iter().skip(i+1){let (agree,disagree,rows)=relation_compare(&ra[x.a][y.a],&rb[x.b][y.b],true);if rows.is_empty(){continue;}if reserved(x.a,y.a){ha+=agree;hd+=disagree;held.extend(rows);}else{observed.extend(rows);}}}
  let pairs=m.pairs.iter().map(|p|json!({"firstActualSourceEntityReference":witness(&a[p.a]),"secondActualSourceEntityReference":witness(&b[p.b]),"actualOriginalOrConditionalDescriptorTokenOverlap":p.lex,"separateNativeSemanticRoleLanguageAlignment":p.language,"actualSourceNeighborhoodRoleFamilyOverlapCount":p.role_overlap,"firstActualSourceNeighborhoodRoleReceipts":ar[p.a].1,"secondActualSourceNeighborhoodRoleReceipts":br[p.b].1,"entityMappingRemainsConditional":true})).collect::<Vec<_>>();
  alternatives.push(json!({"conditionalOneToOneCrossObservationRoleAssignments":pairs,"conditionalSourceRoleMappingFitScore":m.score,"actualCompatibleFitRelationCount":m.agree,"actualIncompatibleFitRelationCount":m.disagree,"actualFitRelationComparisonReceipts":observed.into_iter().take(16).collect::<Vec<_>>(),"actualReservedRelationComparisonReceipts":held.into_iter().take(16).collect::<Vec<_>>(),"actualReservedRelationAgreementCount":ha,"actualReservedRelationDisagreementCount":hd,"reservedRelationEvidenceNotUsedInMappingFit":true,"unmatchedFirstSourceEntityReferences":a.iter().enumerate().filter(|(i,_)|!m.pairs.iter().any(|p|p.a==*i)).map(|(_,e)|witness(e)).take(4).collect::<Vec<_>>(),"unmatchedSecondSourceEntityReferences":b.iter().enumerate().filter(|(i,_)|!m.used.contains(i)).map(|(_,e)|witness(e)).take(4).collect::<Vec<_>>(),"samePhysicalEntityEventOrCauseEstablished":false}));
 }
 if alternatives.is_empty(){return Ok(None);}
 let state=if alternatives.len()>1{"multiple-competing-source-role-explanations-retained"}else{"single-conditional-source-role-mapping-without-identity-proof"};
 Ok(Some(json!({"firstActualSourceRoot":a[0].node.source,"secondActualSourceRoot":b[0].node.source,"firstOriginalSourceMediaFamily":a[0].media,"secondOriginalSourceMediaFamily":b[0].media,"conditionalCrossObservationEntityRoleAlternatives":alternatives,"conditionalSourceEntityRoleInterpretationState":state,"distinctActualSourceCoordinateOrTimelineEvidenceNotMerged":true,"samePhysicalEntityIdentityEstablished":false})))
}
pub(super) fn analyze(g:&Graph,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut groups=entity_groups(g,objective).into_iter().collect::<Vec<_>>();let q=role_terms(objective);
 groups.sort_by_key(|(_,rows)|std::cmp::Reverse((rows.iter().map(|r|r.terms.intersection(&q).count()).sum::<usize>(),rows.len())));
 groups.truncate(7);
 let mut pairs=Vec::new();for i in 0..groups.len(){for j in i+1..groups.len(){let a=&groups[i].1;let b=&groups[j].1;if a[0].media==b[0].media{continue;}let score=a.iter().map(|e|e.terms.intersection(&q).count()).sum::<usize>()+b.iter().map(|e|e.terms.intersection(&q).count()).sum::<usize>();pairs.push((score,i,j));}}
 pairs.sort_by_key(|x|std::cmp::Reverse(x.0));let mut out=Vec::new();for(_,i,j)in pairs.into_iter().take(4){stop(c)?;if let Some(v)=group_pair(&groups[i].1,&groups[j].1,objective,g,grant,c)?{out.push(v);}}
 Ok(json!({"schema":"asterion.control.cross-media-source-entity-role-correspondence/1","originalObjective":objective,"actualCrossModalSourceEntityRoleComparisons":out,"sourceTimelineOrDocumentOrderNeverTreatedAsCommonPhysicalClock":true,"sourceRoleCorrespondenceNotEntityIdentityOrSourceExecutionAuthority":true,"newCaptureAuthorized":false}))
}
