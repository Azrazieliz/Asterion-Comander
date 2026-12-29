//! Ordinary production reuse of a retained cross-family executable's
//! original typed source role cuts. The independently qualified carrier
//! remains the executable; historical role correspondence supplies only a
//! current interpretation proposal, never a new capability or permission.
use super::{Adapter,Mapping,SourceBundle,ProducerBundle,Capability,Evidence,R,accepts,compatible,esc,hex,pins,pin,seal,sealed,current_content};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn path(s:&str)->bool{s.starts_with('/')&&valid_pointer(s)}
fn valid_pointer(s:&str)->bool{for raw in s.split('/').skip(1){let mut chars=raw.chars();while let Some(v)=chars.next(){if v=='~'&&!matches!(chars.next(),Some('0'|'1')){return false;}}}true}
fn segments(s:&str)->Vec<&str>{s.strip_prefix('/').map(|s|s.split('/').collect()).unwrap_or_default()}
fn depth(s:&str)->usize{segments(s).len()}
fn common(a:&str,b:&str)->usize{segments(a).into_iter().zip(segments(b)).take_while(|(a,b)|a==b).count()}
fn prefix(a:&str,b:&str)->bool{a==b||b.strip_prefix(a).is_some_and(|x|x.starts_with('/'))}
fn cut(s:&str,n:usize)->Option<(&str,&str)>{let positions=s.match_indices('/').map(|(i,_)|i).collect::<Vec<_>>();if n==0||positions.len()<n{return None;}let i=positions[positions.len()-n];Some((&s[..i],&s[i..]))}
fn strings(r:&Value)->BTreeSet<String>{r.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn original_manifest(cap:&Value)->Option<(&Value,&Value,bool)>{
 let [stage]=cap["body"]["stages"].as_array()?.as_slice()else{return None;};
 if stage.get("actualQualifiedBehavioralOperatorManifest").is_none()&&stage.get("actualHistoricalQualifiedBehavioralOperatorManifest").is_none(){return None;}
 if super::super::super::native_skill::validate_capsule(cap).is_err(){return None;}
 if let Some(m)=stage.get("actualQualifiedBehavioralOperatorManifest"){if sealed(m){return Some((stage,m,false));}}
 if let Some(h)=stage.get("actualHistoricalQualifiedBehavioralOperatorManifest"){let m=&h["body"]["originalQualifiedOperatorManifest"];if sealed(h)&&sealed(m)&&h["body"]["actualHistoricalQualificationOnly"]==true&&h["body"]["actualFreshDestinationQualificationEstablished"]==false{return Some((stage,m,true));}}
 None
}
pub(super) fn output_labels(cap:&Value)->Vec<String>{let Some((_,m,_))=original_manifest(cap)else{return vec![];};let basis=&m["body"]["actualOriginalSourceFamilyBasis"];["first","second"].iter().filter_map(|k|basis[*k]["originalOutputRole"].as_str().filter(|v|!v.is_empty()).map(str::to_owned)).collect::<BTreeSet<_>>().into_iter().collect()}
fn source_pins(cap:&Value,stage:&Value)->BTreeSet<String>{let mut all=pins(&cap["body"]["originalSourceContentPins"]);for r in stage["originalEvidenceSources"].as_array().into_iter().flatten(){all.extend(r["sourceSha256"].as_str().filter(|p|hex(p)).map(str::to_owned));all.extend(pins(&r["originalIndependentWitnessSha256s"]));}all}
/// Older flat behavioral manifests did not retain the complete source
/// family lineage in the operator record. Reopen its exact live donor
/// capsules using the original program/example and immutable artifact
/// pins before admitting a new role hypothesis. The older carrier itself
/// remains usable even when that extra role evidence is unavailable.
fn family_lineage(family:&Value,q:&Value,projected:bool)->Option<(BTreeSet<String>,BTreeSet<String>)>{
 if projected{let content=pins(&family["actualCompleteOriginalSourceContentPins"]);let roots=strings(&family["actualCompleteOriginalSourceRoots"]);return (!content.is_empty()&&!roots.is_empty()).then_some((content,roots));}
 let digest=family["capsuleDigest"].as_str()?;let lease=q["actualCurrentRetainedProjectCapabilityPins"].as_array().or_else(||q["catalog"]["capsulePins"].as_array()).into_iter().flatten().find(|r|r["artifactDigest"]==digest&&r["recordPin"].as_str().is_some_and(hex)&&r["originResultPin"].as_str().is_some_and(hex));
 let (_,body)=q["skills"].as_object()?.iter().find(|(name,c)|c["digest"]==digest&&(name.starts_with("project:")&&lease.is_some()||name.starts_with("transient-study:"))&&super::super::super::native_skill::validate_capsule(c).is_ok())?;
 let [stage]=body["body"]["stages"].as_array()?.as_slice()else{return None;};if stage["programDigest"]!=family["stageProgramDigest"]||family["originalSourceExampleDigest"]!=pin(&stage["sourceExamples"])||family["actualOriginalSourceFamily"]!=pin(&stage["sourceObjective"]){return None;}
 let content=source_pins(body,stage);let support=pins(&family["actualIndependentOutcomeContentPins"]);let actual=stage["originalEvidenceSources"].as_array().into_iter().flatten().filter(|r|r["supportKind"]=="independent-assessment").flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).map(str::to_owned).collect::<BTreeSet<_>>();
 let mut roots=stage["originalEvidenceSources"].as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(stage["sourceRoot"].as_str().map(str::to_owned));roots.extend(body["body"]["creationSource"].as_str().map(str::to_owned));roots.extend(strings(&body["body"]["derivedSkillSources"]));
 if content.is_empty()||roots.is_empty()||support.is_empty()||support!=actual||!support.is_subset(&content){return None;}Some((content,roots))
}
pub(super) fn projected(proof:&Value)->bool{proof["body"]["schema"]=="asterion.control.current-contextual-behavioral-role-projection/1"}
pub(super) fn adapters(cap:&Capability,q:&Value)->Vec<Adapter>{
 let capsule=&q["skills"][&cap.id];if capsule["digest"]!=cap.digest{return vec![];}let Some((stage,m,historical))=original_manifest(capsule)else{return vec![];};
 let lease=q["actualCurrentRetainedProjectCapabilityPins"].as_array().or_else(||q["catalog"]["capsulePins"].as_array()).into_iter().flatten().find(|r|r["artifactDigest"]==cap.digest&&r["recordPin"].as_str().is_some_and(hex)&&r["originResultPin"].as_str().is_some_and(hex));
 // The native capsule is a pure executable. Historical project transfer
 // still needs its exact live host source lease; it never becomes a new
 // independently qualified destination or an external action mechanism.
 if cap.id.starts_with("project:")&&lease.is_none()||historical&&lease.is_none()||!cap.id.starts_with("project:")&&!cap.id.starts_with("transient-study:"){return vec![];}
 let b=&m["body"];let source=&b["actualOriginalSourceFamilyBasis"];let projected_origin=source["actualStructuralRoleProjectionVersion"]==1;let Some((a,ar))=family_lineage(&source["first"],q,projected_origin)else{return vec![];};let Some((z,zr))=family_lineage(&source["second"],q,projected_origin)else{return vec![];};
 let mut content=source_pins(capsule,stage);if let Some(row)=lease{content.extend(pins(&row["originalSourceContentPins"]));}
 if a.is_empty()||z.is_empty()||ar.is_empty()||zr.is_empty()||!a.is_disjoint(&z)||!ar.is_disjoint(&zr)||!a.union(&z).all(|p|content.contains(p))||!content.is_disjoint(&current_content(q)){return vec![];}
 let Some(id)=stage["id"].as_str()else{return vec![];};let stage_prefix=format!("/{}",esc(id));let Some(slot_map)=b["actualCurrentRoleMap"].as_object()else{return vec![];};let Some(rows)=b["actualCanonicalRoleContract"].as_array()else{return vec![];};let Some(output)=stage["outputShape"]["fields"].as_object().filter(|m|m.len()==1).and_then(|m|m.keys().next())else{return vec![];};
 let Some(output_port)=cap.outputs.iter().find(|p|p.path==format!("{stage_prefix}/{}",esc(output)))else{return vec![];};
 let mut roots=ar.union(&zr).cloned().collect::<BTreeSet<_>>();if let Some(row)=lease{roots.extend(strings(&row["sourceDependencies"]));}roots.extend(stage["originalEvidenceSources"].as_array().into_iter().flatten().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));
 let native_relative=|original:&str|->Option<String>{if projected_origin{path(original).then(||original.to_owned())}else{(!original.is_empty()).then(||format!("/{}",esc(original)))}};
 let mut represented=BTreeSet::<String>::new();for row in rows{let Some(slot)=row["role"].as_str()else{return vec![];};let Some(current)=slot_map.get(slot).and_then(Value::as_str).filter(|p|native_relative(p).is_some())else{return vec![];};if row["actualCurrentRole"]!=current||!represented.insert(current.to_owned()){return vec![];}}
 if represented.len()!=slot_map.len(){return vec![];}
 let mut out=Vec::new();for (family,key) in [("first","firstOriginalRolesByCurrentRole"),("second","secondOriginalRolesByCurrentRole")]{let Some(roles)=source[key].as_object()else{continue;};let Some(foreign_output)=source[family]["originalOutputRole"].as_str().filter(|v|!v.is_empty())else{continue;};if roles.len()!=represented.len(){continue;}
  let mut mapped=Vec::new();for row in rows{let Some(cur)=row["actualCurrentRole"].as_str()else{break;};let Some(foreign)=roles.get(cur).and_then(Value::as_str).and_then(native_relative)else{break;};let Some(current)=native_relative(cur)else{break;};let native=format!("{stage_prefix}{current}");let Some(port)=cap.inputs.iter().chain(&cap.input_records).find(|p|p.path==native)else{break;};if !compatible(&port.shape,&row["shape"],0)&&!compatible(&row["shape"],&port.shape,0){break;}mapped.push(Mapping{native_path:native,foreign,shape:port.shape.clone()});}
  if mapped.len()!=rows.len()||mapped.is_empty()||mapped.iter().enumerate().any(|(i,r)|mapped.iter().skip(i+1).any(|s|prefix(&r.native_path,&s.native_path)||prefix(&s.native_path,&r.native_path)||prefix(&r.foreign,&s.foreign)||prefix(&s.foreign,&r.foreign))){continue;}
  mapped.sort_by_key(|r|r.native_path.clone());let mapping=json!({"schema":"asterion.control.behavior-observed-source-role-projection/1","actualSourceRoleCorrespondences":mapped.iter().map(|r|json!({"nativeInputPath":r.native_path,"originalForeignRelativePath":r.foreign,"requiredShape":r.shape})).collect::<Vec<_>>(),"actualIndependentOutputRole":foreign_output,"actualNativeOutputRole":output,"actualIndependentOutputShape":output_port.shape,"actualHistoricalCarrierSourceContentPins":content,"actualHistoricalOriginBehavioralCarrierQualified":true,"actualStandaloneRoleEquivalenceQualificationEstablished":false,"actualCurrentMeaningRequiresConfirmation":true,"externalEffectsAuthorized":false});
  let support=json!({"witnessDigest":m["digest"],"sourceDependencies":roots,"originalEvidenceContentPins":content,"actualRetainedBehavioralManifestNotStandaloneWorldFact":true});
  out.push(Adapter{roles:mapped,proof:seal(json!({"schema":"asterion.control.current-contextual-behavioral-role-projection/1","actualCurrentCapabilityDigest":cap.digest,"actualCurrentNativeOutputRole":output,"actualOriginalBehavioralManifestDigest":m["digest"],"actualHistoricalOriginalCarrierOnly":historical,"actualLiveProjectArtifactLease":lease,"actualOriginalSourceFamilyRoleBasis":source[family],"actualReopenedLegacyDonorLineage":!projected_origin,"actualBehavioralSourceRoleCorrespondence":seal(mapping),"actualSourceDisjointOriginalSupportWitnesses":[support],"historicalValuesReused":false,"actualCurrentOutcomeEstablished":false,"actualIndependentCurrentDestinationQualificationEstablished":false,"currentRoleInterpretationRequiresReview":true,"externalEffectsAuthorized":false}))});
 }out
}
/// Exact source-root-relative role correspondence first. A previously
/// unseen vocabulary can be proposed only when type and relative structural
/// depth leave one complete matching, with every pair's shared parent
/// relationship preserved. Multiple type-compatible bijections are never
/// collapsed by historical scores or favorable destination output values.
fn unique_assignment(edges:&[Vec<usize>],extent:usize,c:&AtomicBool)->Option<Vec<usize>>{
 fn solve(edges:&[Vec<usize>],extent:usize,skip:Option<(usize,usize)>,c:&AtomicBool)->Option<Vec<usize>>{fn augment(role:usize,edges:&[Vec<usize>],owner:&mut[Option<usize>],visited:&mut[bool],skip:Option<(usize,usize)>,c:&AtomicBool)->bool{for &i in &edges[role]{if c.load(Ordering::Acquire){return false;}if visited[i]||skip==Some((role,i)){continue;}visited[i]=true;if let Some(other)=owner[i]{if !augment(other,edges,owner,visited,skip,c){continue;}}owner[i]=Some(role);return true;}false}let mut owner=vec![None;extent];for role in 0..edges.len(){if !augment(role,edges,&mut owner,&mut vec![false;extent],skip,c){return None;}}let mut result=vec![usize::MAX;edges.len()];for(i,role)in owner.into_iter().enumerate(){if let Some(role)=role{result[role]=i;}}Some(result)}
 let result=solve(edges,extent,None,c)?;if result.iter().enumerate().any(|(role,&i)|solve(edges,extent,Some((role,i)),c).is_some()){None}else{Some(result)}
}
fn match_relative(roles:&[Mapping],relative:&[String],accept:impl Fn(usize,usize)->bool,c:&AtomicBool)->Option<Vec<usize>>{
 let mut options=Vec::new();for(i,role)in roles.iter().enumerate(){let typed=relative.iter().enumerate().filter(|(j,p)|depth(p)==depth(&role.foreign)&&accept(i,*j)).map(|(j,_)|j).collect::<Vec<_>>();let exact=typed.iter().copied().filter(|j|relative[*j]==role.foreign).collect::<Vec<_>>();options.push(if exact.is_empty(){typed}else{exact});}
 if options.iter().any(Vec::is_empty){return None;}let result=unique_assignment(&options,relative.len(),c)?;
 for(i,&j)in result.iter().enumerate(){for(k,&other)in result.iter().enumerate().skip(i+1){if prefix(&relative[j],&relative[other])||prefix(&relative[other],&relative[j])||common(&roles[i].foreign,&roles[k].foreign)!=common(&relative[j],&relative[other]){return None;}}}Some(result)
}
pub(super) fn source_bundles(adapters:&[Adapter],evidence:&[Evidence],c:&AtomicBool)->R<Vec<SourceBundle>>{
 let mut result=Vec::new();for adapter in adapters.iter().filter(|a|projected(&a.proof)){let Some(first)=adapter.roles.first()else{continue;};let mut anchors=BTreeSet::new();for e in evidence{if c.load(Ordering::Acquire){return Err("E_CANCELLED: current behavioral source role cut".into());}if !accepts(&e.value,&first.shape,0){continue;}if let Some((anchor,_))=cut(&e.path,depth(&first.foreign)){anchors.insert((e.source.clone(),e.scope.clone(),anchor.to_owned()));}}
  for(source,scope,anchor)in anchors{if c.load(Ordering::Acquire){return Err("E_CANCELLED: current behavioral source role correspondence".into());}let mut exact=BTreeSet::new();let fields=evidence.iter().filter_map(|e|{if e.source!=source||e.scope!=scope{return None;}let relative=e.path.strip_prefix(&anchor)?;if !path(relative)||!exact.insert((relative.to_owned(),e.sha.clone(),pin(&e.value))){return None;}Some((e,relative.to_owned()))}).collect::<Vec<_>>();let relative=fields.iter().map(|(_,p)|p.clone()).collect::<Vec<_>>();let Some(chosen)=match_relative(&adapter.roles,&relative,|i,j|accepts(&fields[j].0.value,&adapter.roles[i].shape,0),c)else{continue;};
   let mut bound=Vec::new();for(i,&j)in chosen.iter().enumerate(){let mut role=adapter.roles[i].clone();role.foreign=relative[j].clone();bound.push((role,(*fields[j].0).clone()));}
   let current_relative=|native:&str|native.strip_prefix('/').and_then(|p|p.split_once('/')).map(|(_,tail)|format!("/{tail}"));
   if bound.iter().all(|(r,_)|current_relative(&r.native_path).as_deref()==Some(r.foreign.as_str())){continue;}
   // Exact existing native path in this same record remains contrary
   // evidence if the alternate projection would bind a different value.
   if bound.iter().any(|(r,e)|{let native=current_relative(&r.native_path);native.is_some_and(|p|fields.iter().any(|(other,relative)|relative==&p&&accepts(&other.value,&r.shape,0)&&other.value!=e.value))}){continue;}
   result.push(SourceBundle{adapter:adapter.clone(),bindings:bound});
  }
 }if c.load(Ordering::Acquire){return Err("E_CANCELLED: current behavioral source role correspondence".into());}Ok(result)
}
pub(super) fn producer_bundles(adapters:&[Adapter],producer:&Capability,qualification:&Value,producer_content:&BTreeSet<String>,c:&AtomicBool)->R<Vec<ProducerBundle>>{
 let mut result=Vec::new();for adapter in adapters.iter().filter(|a|projected(&a.proof)){let Some(first)=adapter.roles.first()else{continue;};let content=pins(&adapter.proof["body"]["actualBehavioralSourceRoleCorrespondence"]["body"]["actualHistoricalCarrierSourceContentPins"]);if content.is_empty()||!content.is_disjoint(producer_content){continue;}
  let anchors=producer.outputs.iter().filter(|p|compatible(&p.shape,&first.shape,0)).filter_map(|p|cut(&p.path,depth(&first.foreign)).map(|(anchor,_)|anchor.to_owned())).filter(|a|!a.is_empty()).collect::<BTreeSet<_>>();
  for anchor in anchors{if c.load(Ordering::Acquire){return Err("E_CANCELLED: structural native producer role correspondence".into());}let fields=producer.outputs.iter().filter_map(|p|{let relative=p.path.strip_prefix(&anchor)?;path(relative).then_some((p,relative.to_owned()))}).collect::<Vec<_>>();let relative=fields.iter().map(|(_,p)|p.clone()).collect::<Vec<_>>();let Some(chosen)=match_relative(&adapter.roles,&relative,|i,j|compatible(&fields[j].0.shape,&adapter.roles[i].shape,0),c)else{continue;};
   let bound=chosen.iter().enumerate().map(|(i,&j)|{let mut role=adapter.roles[i].clone();role.foreign=relative[j].clone();(role,(*fields[j].0).clone())}).collect::<Vec<_>>();if bound.iter().all(|(r,_)|r.native_path.strip_prefix('/').and_then(|p|p.split_once('/')).map(|(_,tail)|format!("/{tail}")).as_deref()==Some(r.foreign.as_str())){continue;}result.push(ProducerBundle{adapter:adapter.clone(),producer_id:producer.id.clone(),producer_digest:producer.digest.clone(),bindings:bound,source_qualification:qualification.clone(),producer_output_role_proofs:BTreeMap::new()});
  }
 }if c.load(Ordering::Acquire){return Err("E_CANCELLED: structural native producer role correspondence".into());}Ok(result)
}
