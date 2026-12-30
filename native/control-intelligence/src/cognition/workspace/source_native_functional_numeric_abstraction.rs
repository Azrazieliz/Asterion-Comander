//! Acquired functional concepts may depend on numerical relationships,
//! not just identical literals from the demonstrations. Use the existing
//! guarded original-source measurement semantics to derive candidate
//! intervals, thresholds and relative order on independently observed
//! role properties. A channel carries exact property/scale/observer
//! semantics; no physical unit, cause or measurement is invented.
use super::*;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub(super) struct Channel{pub key:String,observer:String,unit:Value}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
pub(super) struct Sample{pub channel:Channel,pub role:String,pub range:[f64;2]}
fn valid_range(v:[f64;2])->bool{v[0].is_finite()&&v[1].is_finite()&&v[0]<=v[1]}
fn range(v:&Value)->Option<[f64;2]>{let v=serde_json::from_value::<[f64;2]>(v.clone()).ok()?;valid_range(v).then_some(v)}
fn identity(key:&str,w:&Value)->Option<Channel>{
 if key.is_empty(){return None;}
 let (key,observer,unit)=if w["actualOriginalTypedObservedQuantityEvidence"].is_object()&&!w["actualExactSourceCoordinateQuantityUnit"].is_null(){
  (key.to_owned(),"native-typed-original-coordinate-quantity".into(),w["actualExactSourceCoordinateQuantityUnit"].clone())
 }else if w["actualOriginalDynamicTableFieldQuantityWitness"]["actualSourceCellAndHeaderLiteralUnitCompatible"]==true&&w["actualOriginalLiteralCoordinateOrReportedUnit"].is_string(){
  // Table-specific identities are kept in the source witness. The same
  // literal header property and unit may transfer across different tables.
  let parts=key.split(':').collect::<Vec<_>>();let base=*parts.first()?;if parts.len()!=3||!base.starts_with("source_original_table_field_")||!valid_pin(parts[1])||parts[2]!=fingerprint(&w["actualOriginalLiteralCoordinateOrReportedUnit"].as_str()?){return None;}
  (base.into(),"original-reported-table-field".into(),w["actualOriginalLiteralCoordinateOrReportedUnit"].clone())
 }else if w["actualProjectedMeasureNotPhysicalDimension"]==true&&w["actualOriginalSourceBounds"].is_array()&&matches!(key,"projected_source_width_fraction"|"projected_source_height_fraction"|"projected_source_area_fraction"|"projected_source_bounding_aspect_ratio"){
  (key.into(),"original-normalized-source-projection".into(),json!({"dimension":"dimensionless-original-projection","coordinateProperty":key}))
 }else if w["actualOriginalMembershipMeasurementNotPhysicalObjectOutline"]==true&&w["actualOriginalSourceMembershipMeasurement"]==key&&w["actualOriginalSourceMembershipMaskSha256"].as_str().is_some_and(valid_pin){
  (key.into(),"native-original-pixel-membership-field".into(),json!({"dimension":"exact-native-membership-field-scale","field":key}))
 }else if w["actualSourceReportedIntervalNotPhysicalEventDuration"]==true&&w["actualExactSourceDurationQuantity"].is_object(){
  // A converted duration's semantic observer kind is included in its
  // canonical key. Unconverted clocks retain their literal source units.
  let unit=if key.ends_with("_seconds"){json!("second")}else{w["actualOriginalSourceClockScope"]["units"].clone()};if unit.is_null(){return None;}
  (key.into(),"native-original-source-duration-coordinate".into(),unit)
 }else if w["actualOriginalAcousticStructureReceiptSha256"].as_str().is_some_and(valid_pin)&&w["actualOriginalAcousticStructureSpan"].is_object()&&key.starts_with("source_acoustic_"){
  let unit=if key.ends_with("_hz"){json!("hertz")}else{json!({"dimension":"native-normalized-acoustic-descriptor-scale","field":key})};
  (key.into(),"native-original-acoustic-descriptor".into(),unit)
 }else if w["actualSourceMeasurementNotPhysicalIdentityOrCausation"]==true&&w["actualOriginalScopeLocalGraphMeasurementDigest"].as_str().is_some_and(valid_pin)&&w["actualOriginalGraphMeasurementFieldPath"].is_array()&&!w["actualOriginalScopeLocalGraphMeasurementKind"].is_null(){
  // The exact observer schema and field are an opaque source coordinate
  // scale, not a physical dimension inferred from their name.
  (key.into(),"native-original-graph-observer-field".into(),json!({"observerSchema":w["actualOriginalScopeLocalGraphMeasurementKind"],"exactFieldPath":w["actualOriginalGraphMeasurementFieldPath"]}))
 }else{return None;};Some(Channel{key,observer,unit})
}
pub(super) fn sample(o:&Observation)->Option<Sample>{
 if !o.measured{return None;}
 if o.authority["actualInvariantDirectObservationInEveryAdmittedOriginalSourceWorld"]==true{
  let s=serde_json::from_value::<Sample>(o.authority["actualInvariantOriginalGuardedNumericSample"].clone()).ok()?;
  return (valid_range(s.range)&&o.atom.arguments.first().and_then(Value::as_str)==Some(s.role.as_str())).then_some(s);
 }
 let p=&o.authority["actualOriginalSourceAuthority"];if p["actualOriginalSourceMeasuredPropertyPremise"]!=true||p["actualOriginalSourceFactReferences"]!=json!(o.refs){return None;}
 let m=&p["actualOriginalProjectedSourceMeasurementWitness"];let role=m["actualOriginalSourceOccurrence"].as_str()?;if o.atom.arguments.first().and_then(Value::as_str)!=Some(role){return None;}
 let key=m["actualOriginalSourceMeasurementKey"].as_str()?;let channel=identity(key,&m["actualOriginalSourceMeasurementEvidence"])?;let range=range(&m["actualOriginalSourceMeasurementRange"])?;
 Some(Sample{channel,role:role.into(),range})
}
/// Exact same channel and canonical role, conservative union of all
/// actual independently received measurement guards.
pub(super) fn invariant_sample(rows:&BTreeMap<String,Vec<&Observation>>)->Option<Sample>{
 let mut all=rows.values().flatten();let mut first=sample(all.next()?)?;for o in all{let v=sample(o)?;if v.channel!=first.channel||v.role!=first.role{return None;}first.range[0]=first.range[0].min(v.range[0]);first.range[1]=first.range[1].max(v.range[1]);}Some(first)
}
fn threshold_predicate(p:&str)->bool{matches!(p,"source_projected_measurement_at_least"|"source_projected_measurement_at_most"|"source_projected_measurement_greater_than_threshold"|"source_projected_measurement_less_than_threshold"|"source_projected_measurement_between")}
fn pair_predicate(p:&str)->bool{matches!(p,"source_projected_measurement_exceeds"|"source_projected_measurement_below"|"source_projected_measurement_equal")}
pub(super) fn supported_feature(f:&Feature)->bool{
 let Some(ch)=f.measurement_channel.as_ref()else{return true;};let a=&f.atom.arguments;
 f.measured&&if pair_predicate(&f.atom.predicate){a.len()==3&&a[2]==ch.key}else if threshold_predicate(&f.atom.predicate){let n=if f.atom.predicate=="source_projected_measurement_between"{4}else{3};a.len()==n&&a[1]==ch.key&&a[2..].iter().all(|v|v.as_f64().is_some_and(f64::is_finite))}else{false}
}
fn threshold_state(a:&Atom,r:[f64;2])->Option<bool>{
 if a.predicate=="source_projected_measurement_between"{let lo=a.arguments.get(2)?.as_f64()?;let hi=a.arguments.get(3)?.as_f64()?;if lo>hi{return None;}return if r[0]>=lo&&r[1]<=hi{Some(true)}else if r[1]<lo||r[0]>hi{Some(false)}else{None};}
 super::super::source_native_measured_property_meaning::compare(&a.predicate,r,a.arguments.get(2)?.as_f64()?)
}
fn pair_state(p:&str,a:[f64;2],b:[f64;2])->Option<bool>{
 super::super::source_native_measured_property_meaning::compare_pair_ranges(p,a,b)
}
fn derived(atom:Atom,ch:&Channel,source:Vec<(&Observation,Sample)>)->Observation{
 let refs=proof(source.iter().flat_map(|(o,_)|o.refs.iter().cloned()).collect());let inputs=source.iter().map(|(o,v)|json!({"actualOriginalMeasuredObservationId":o.id,"actualDirectCanonicalWitnessDigest":fingerprint(&o.authority),"actualOriginalGuardedSample":v,"actualOriginalSourceFactReferences":o.refs})).collect::<Vec<_>>();
 let authority=json!({"actualSourceFunctionalHistoricalCriterionDerivation":true,"actualOriginalGuardedNumericalChannel":ch,"actualOriginalNumericalInputWitnesses":inputs,"actualExactGuardedMeasuredSourceAtom":atom,"actualOriginalSourceFactReferences":refs,"actualNotIndependentPredictedOutcomeOrPhysicalProperties":true});
 Observation{id:format!("source-functional-measured-condition:{}",fingerprint(&(&atom,&refs,&authority))),atom,refs,measured:true,authority}
}
/// Current ordinary proof uses an actual measurement-solver premise.
pub(super) fn qualified(f:&Feature,o:&Observation)->bool{
 let Some(ch)=f.measurement_channel.as_ref()else{return true;};if !o.measured||o.atom.predicate!=f.atom.predicate||o.atom.arguments.len()!=f.atom.arguments.len(){return false;}
 if o.authority["actualSourceFunctionalHistoricalCriterionDerivation"]==true{
  let a=&o.authority;let Some(rows)=a["actualOriginalNumericalInputWitnesses"].as_array()else{return false;};let inputs=rows.iter().filter_map(|r|serde_json::from_value::<Sample>(r["actualOriginalGuardedSample"].clone()).ok()).collect::<Vec<_>>();
  if a["actualOriginalGuardedNumericalChannel"]!=json!(ch)||a["actualExactGuardedMeasuredSourceAtom"]!=json!(o.atom)||a["actualOriginalSourceFactReferences"]!=json!(o.refs)||o.id!=format!("source-functional-measured-condition:{}",fingerprint(&(&o.atom,&o.refs,a)))||inputs.len()!=rows.len()||inputs.iter().any(|s|&s.channel!=ch||!valid_range(s.range)){return false;}
  return match inputs.as_slice(){[s]=>o.atom.arguments.first().and_then(Value::as_str)==Some(s.role.as_str())&&threshold_state(&o.atom,s.range)==Some(!o.atom.negative),[a,b]=>o.atom.arguments.get(0).and_then(Value::as_str)==Some(a.role.as_str())&&o.atom.arguments.get(1).and_then(Value::as_str)==Some(b.role.as_str())&&pair_state(&o.atom.predicate,a.range,b.range)==Some(!o.atom.negative),_=>false};
 }
 if threshold_predicate(&o.atom.predicate){return sample(o).is_some_and(|s|&s.channel==ch&&o.atom.arguments.get(1).and_then(Value::as_str)==Some(ch.key.as_str())&&threshold_state(&o.atom,s.range)==Some(!o.atom.negative));}
 if pair_predicate(&o.atom.predicate){let p=&o.authority["actualOriginalSourceAuthority"];let m=&p["actualOriginalProjectedSourceMeasurementWitness"];let Some(k)=m["actualSharedOriginalMeasurementKey"].as_str()else{return false;};let (Some(a),Some(b))=(identity(k,&m["actualOriginalSourceMeasurementWitnesses"][0]),identity(k,&m["actualOriginalSourceMeasurementWitnesses"][1]))else{return false;};let(Some(ar),Some(br))=(range(&m["actualFirstAndSecondOriginalMeasurementRanges"][0]),range(&m["actualFirstAndSecondOriginalMeasurementRanges"][1]))else{return false;};
  return a==*ch&&b==*ch&&p["actualOriginalSourceMeasuredPropertyPremise"]==true&&p["actualOriginalSourceFactReferences"]==json!(o.refs)&&o.atom.arguments.get(2).and_then(Value::as_str)==Some(ch.key.as_str())&&m["actualOriginalFirstAndSecondSourceOccurrences"]==json!([o.atom.arguments[0],o.atom.arguments[1]])&&pair_state(&o.atom.predicate,ar,br)==Some(!o.atom.negative);
 }false
}
pub(super) fn pair_channel(o:&Observation)->Option<Channel>{
 if !pair_predicate(&o.atom.predicate)||!o.measured||o.atom.arguments.len()!=3{return None;}if o.authority["actualSourceFunctionalHistoricalCriterionDerivation"]==true{return serde_json::from_value(o.authority["actualOriginalGuardedNumericalChannel"].clone()).ok();}let p=&o.authority["actualOriginalSourceAuthority"];let m=&p["actualOriginalProjectedSourceMeasurementWitness"];let k=m["actualSharedOriginalMeasurementKey"].as_str()?;let a=identity(k,&m["actualOriginalSourceMeasurementWitnesses"][0])?;let b=identity(k,&m["actualOriginalSourceMeasurementWitnesses"][1])?;(a==b&&o.atom.arguments[2]==a.key).then_some(a)
}
/// Threshold boundaries are derived from fit observations only. Positive
/// support determines a valid interval; actual independently fitted rival
/// measurements may determine a strict separating gap.
pub(super) fn thresholds(a:&Sample,b:&Sample,role:Value,negative:&[Sample])->Vec<Feature>{
 if a.channel!=b.channel{return vec![];}let ch=a.channel.clone();let lo=a.range[0].min(b.range[0]);let hi=a.range[1].max(b.range[1]);let mut rows=Vec::new();let mut seen=BTreeSet::new();
 let mut make=|p:&str,values:Vec<Value>|{let mut arguments=vec![role.clone(),json!(ch.key)];arguments.extend(values);let atom=Atom{predicate:p.into(),arguments,negative:false};if threshold_state(&atom,a.range)==Some(true)&&threshold_state(&atom,b.range)==Some(true)&&seen.insert(atom.key()){rows.push(Feature{atom,measured:true,measurement_channel:Some(ch.clone())});}};
 let below=negative.iter().filter(|n|n.channel==ch&&n.range[1]<lo).map(|n|n.range[1]).max_by(f64::total_cmp);let above=negative.iter().filter(|n|n.channel==ch&&n.range[0]>hi).map(|n|n.range[0]).min_by(f64::total_cmp);
 let midpoint=|a:f64,b:f64|a/2.+b/2.;
 let lower=below.map_or(lo,|v|midpoint(v,lo));let upper=above.map_or(hi,|v|midpoint(hi,v));
 make("source_projected_measurement_at_least",vec![json!(lower)]);make("source_projected_measurement_at_most",vec![json!(upper)]);if lower<=upper{make("source_projected_measurement_between",vec![json!(lower),json!(upper)]);}
 rows
}
fn candidates(e:&Case)->Vec<(&Observation,Sample)>{
 let mut seen=BTreeSet::new();e.context.iter().filter_map(|o|sample(o).map(|m|(o,m))).filter(|(_,m)|e.roles.contains_key(&m.role)&&seen.insert(fingerprint(&m))).collect()
}
pub(super) fn observation_demand(o:&Observation)->Option<Atom>{let s=sample(o)?;Some(Atom{predicate:"source_projected_measurement_interval".into(),arguments:vec![json!({"var":"functional-source-observed-role"}),json!(s.channel.key),json!({"var":"functional-source-observed-interval"})],negative:false})}
pub(super) fn fit_samples(e:&Case)->Vec<Sample>{candidates(e).into_iter().map(|(_,m)|m).collect()}
fn same_scope(e:&Case,a:&Sample,b:&Sample)->bool{a.role!=b.role&&e.roles.get(&a.role).zip(e.roles.get(&b.role)).is_some_and(|(x,y)|x.scope==y.scope)}
/// Candidate relative relationships only from actual same-source-scope
/// measurement pairs. The ordinary solver later produces the same predicate
/// from the original role observations and canonical channel, independently.
pub(super) fn add_pair_candidates(e:&Case,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Vec<Observation>,String>{
 let samples=candidates(e);let mut out=Vec::new();let mut seen=BTreeSet::new();let mut bytes=0u64;for(a,x)in &samples{for(b,y)in &samples{stop(c)?;if !charge(work){return Ok(out);}if x.channel!=y.channel||!same_scope(e,x,y){continue;}
  for p in ["source_projected_measurement_exceeds","source_projected_measurement_below","source_projected_measurement_equal"]{if pair_state(p,x.range,y.range)!=Some(true){continue;}let atom=Atom{predicate:p.into(),arguments:vec![json!(x.role),json!(y.role),json!(x.channel.key)],negative:false};if !seen.insert(fingerprint(&(&atom,&x.channel))){continue;}let o=derived(atom,&x.channel,vec![(*a,x.clone()),(*b,y.clone())]);let cost=crate::cognition::engineering::resident_bytes(&json!(o))?.saturating_mul(2);if bytes.saturating_add(cost)>memory{return Ok(out);}bytes+=cost;out.push(o);}
 }}Ok(out)
}
/// Reopen one actually selected positive proof directly, without replaying
/// an entire combinatorial historical matching search during every turn.
pub(super) fn historical_witness(f:&Feature,e:&Case,binding:&Bindings,id:&str)->bool{
 let Ok(expected)=substitute_atom(&f.atom,binding)else{return false;};let Some(ch)=f.measurement_channel.as_ref()else{return false;};if e.context.iter().any(|o|o.atom==expected.opposite()){return false;}let mut found=e.context.iter().any(|o|o.id==id&&o.atom==expected&&qualified(f,o));let samples=candidates(e);let Some(role)=expected.arguments.first().and_then(Value::as_str)else{return false;};
 for(a,x)in samples.iter().filter(|(_,m)|&m.channel==ch&&m.role==role){if pair_predicate(&expected.predicate){let Some(other)=expected.arguments.get(1).and_then(Value::as_str)else{return false;};for(b,y)in samples.iter().filter(|(_,m)|&m.channel==ch&&m.role==other&&same_scope(e,x,m)){let Some(s)=pair_state(&expected.predicate,x.range,y.range)else{continue;};if s==expected.negative{return false;}let o=derived(expected.clone(),ch,vec![(*a,x.clone()),(*b,y.clone())]);found|=o.id==id;}}else{let Some(s)=threshold_state(&expected,x.range)else{continue;};if s==expected.negative{return false;}let o=derived(expected.clone(),ch,vec![(*a,x.clone())]);found|=o.id==id;}}found
}
pub(super) fn augment(p:&Pattern,e:&Case,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Observation>,bool),String>{
 let mut out=e.context.clone();let mut complete=true;let samples=candidates(e);let mut bytes=0u64;let mut generated=BTreeSet::new();
 let mut head=p.head.clone();head.negative=e.target.atom.negative;let mut anchor=Bindings::new();if !unify_atom(&head,&e.target.atom,&mut anchor)?{return Ok((out,false));}
 let domain=|v:&Value|->Vec<String>{if let Some(var)=variable(v){if let Some(id)=anchor.get(var).and_then(Value::as_str){return vec![id.to_owned()];}return e.roles.keys().cloned().collect();}v.as_str().map(|s|vec![s.to_owned()]).unwrap_or_default()};
 for f in &p.features{let Some(ch)=f.measurement_channel.as_ref()else{continue;};let pair=pair_predicate(&f.atom.predicate);let mut unresolved=BTreeSet::<(String,String)>::new();let mut examined=BTreeMap::<(String,String),BTreeSet<bool>>::new();for o in &e.context{if qualified(f,o){let Some(a)=o.atom.arguments.first().and_then(Value::as_str)else{continue;};let b=if pair{o.atom.arguments.get(1).and_then(Value::as_str).unwrap_or("")}else{""};examined.entry((a.into(),b.into())).or_default().insert(!o.atom.negative);}}
  for(a,x)in samples.iter().filter(|(_,m)|&m.channel==ch){stop(c)?;if !charge(work){return Ok((out,false));}if pair{
   for(b,y)in samples.iter().filter(|(_,m)|&m.channel==ch&&same_scope(e,x,m)){stop(c)?;if !charge(work){return Ok((out,false));}let Some(s)=pair_state(&f.atom.predicate,x.range,y.range)else{unresolved.insert((x.role.clone(),y.role.clone()));continue;};let atom=Atom{predicate:f.atom.predicate.clone(),arguments:vec![json!(x.role),json!(y.role),json!(ch.key)],negative:!s};examined.entry((x.role.clone(),y.role.clone())).or_default().insert(s);let o=derived(atom,ch,vec![(*a,x.clone()),(*b,y.clone())]);if !generated.insert(o.id.clone()){continue;}let cost=crate::cognition::engineering::resident_bytes(&json!(o))?.saturating_mul(2);if bytes.saturating_add(cost)>memory{return Ok((out,false));}bytes+=cost;out.push(o);
   }
  }else{let mut atom=f.atom.clone();atom.arguments[0]=json!(x.role);let Some(s)=threshold_state(&atom,x.range)else{unresolved.insert((x.role.clone(),String::new()));continue;};atom.negative=!s;examined.entry((x.role.clone(),String::new())).or_default().insert(s);let o=derived(atom,ch,vec![(*a,x.clone())]);if !generated.insert(o.id.clone()){continue;}let cost=crate::cognition::engineering::resident_bytes(&json!(o))?.saturating_mul(2);if bytes.saturating_add(cost)>memory{return Ok((out,false));}bytes+=cost;out.push(o);}
  }
  let first=domain(&f.atom.arguments[0]);let second=if pair{domain(&f.atom.arguments[1])}else{vec![String::new()]};let mut any=false;for a in &first{for b in &second{if pair&&(a==b||e.roles.get(a).zip(e.roles.get(b)).is_none_or(|(a,b)|a.scope!=b.scope)){continue;}stop(c)?;if !charge(work){return Ok((out,false));}any=true;if unresolved.contains(&(a.clone(),b.clone()))||examined.get(&(a.clone(),b.clone())).is_none_or(|v|v.len()!=1){complete=false;}}}complete&=any;
 }
 Ok((out,complete))
}
