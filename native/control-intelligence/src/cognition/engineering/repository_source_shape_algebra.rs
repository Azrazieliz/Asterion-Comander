//! Common exact source value domains across independently authored language
//! implementations. Presence is not null, numeric representation ranges
//! are retained, and union branches are computational interfaces, not an
//! assertion that their semantics are equivalent. Every proposed reusable
//! mechanism still needs independent original source behavior on both sides.
use super::*;

pub(super) const REVISION:&str="typed-source-shape-lattice/2";
fn kind(v:&Value)->&str{v["kind"].as_str().unwrap_or("")}
fn numeric(v:&Value)->bool{matches!(kind(v),"integer"|"unsignedInteger"|"number")}
fn bounds(v:&Value)->Option<(i128,i128)>{match kind(v){"integer"=>Some((v["minimum"].as_i64().unwrap_or(i64::MIN)as i128,v["maximum"].as_i64().unwrap_or(i64::MAX)as i128)),"unsignedInteger"=>Some((v["minimum"].as_u64().unwrap_or(0)as i128,v["maximum"].as_u64().unwrap_or(u64::MAX)as i128)),_=>None}}
fn union(mut variants:Vec<Value>)->Option<Value>{
 let mut flat=Vec::new();while let Some(v)=variants.pop(){if kind(&v)=="union"{variants.extend(v["options"].as_array()?.iter().cloned());}else if kind(&v)=="any"{return None;}else if !flat.contains(&v){flat.push(v);}}
 flat.sort_by_key(Value::to_string);let mut keep=Vec::new();for(i,a)in flat.iter().enumerate(){if flat.iter().enumerate().any(|(j,z)|i!=j&&control_source_compiler::value_projection::implies(a,z).unwrap_or(false)&&(!control_source_compiler::value_projection::implies(z,a).unwrap_or(false)||j<i)){continue;}keep.push(a.clone());}
 match keep.len(){0=>None,1=>keep.pop(),_=>Some(json!({"kind":"union","options":keep}))}
}
fn options(v:&Value)->Vec<&Value>{if kind(v)=="union"{v["options"].as_array().into_iter().flatten().collect()}else{vec![v]}}
fn record(fields:BTreeMap<String,Value>,optional:Vec<String>,additional:bool)->Value{let mut shape=json!({"kind":"record","fields":fields,"additional":additional});if !optional.is_empty(){shape["optionalFields"]=json!(optional);}shape}
/// A conservative shared input domain: every value projected by this result
/// belongs to both original source interfaces. If both accept additional
/// unknown keys, only their known named coordinate subdomain is proposed;
/// absent optional keys are never silently replaced by null or defaults.
pub(super) fn intersection(a:&Value,z:&Value,depth:usize)->Option<Value>{
 if depth>256||kind(a)=="any"||kind(z)=="any"{return None;}
 if kind(a)=="union"||kind(z)=="union"{let mut rows=Vec::new();for x in options(a){for y in options(z){if let Some(v)=intersection(x,y,depth+1){rows.push(v);}}}return union(rows);}
 if numeric(a)&&numeric(z){if kind(a)=="number"&&kind(z)=="number"{return Some(json!({"kind":"number"}));}if kind(a)=="number"{return Some(z.clone());}if kind(z)=="number"{return Some(a.clone());}let(al,ah)=bounds(a)?;let(zl,zh)=bounds(z)?;let lo=al.max(zl);let hi=ah.min(zh);if lo>hi{return None;}return if kind(a)=="unsignedInteger"&&kind(z)=="unsignedInteger"{Some(json!({"kind":"unsignedInteger","minimum":u64::try_from(lo).ok()?,"maximum":u64::try_from(hi).ok()?}))}else{Some(json!({"kind":"integer","minimum":i64::try_from(lo).ok()?,"maximum":i64::try_from(hi).ok()?}))};}
 if kind(a)!=kind(z){return None;}match kind(a){
 "string"|"boolean"|"null"=>Some(json!({"kind":kind(a)})),
 "record"=>{let af=a["fields"].as_object()?;let zf=z["fields"].as_object()?;let names=af.keys().chain(zf.keys()).cloned().collect::<BTreeSet<_>>();let mut result=BTreeMap::new();let mut optional=Vec::new();for n in names{let av=af.get(&n);let zv=zf.get(&n);let a_required=av.is_some()&&!source_projection::record_field_optional(a,&n);let z_required=zv.is_some()&&!source_projection::record_field_optional(z,&n);let shared=match(av,zv){(Some(x),Some(y))=>intersection(x,y,depth+1),(Some(x),None)if z["additional"]==true&&kind(x)!="any"=>Some(x.clone()),(None,Some(y))if a["additional"]==true&&kind(y)!="any"=>Some(y.clone()),_=>None};if let Some(t)=shared{result.insert(n.clone(),t);if !a_required&&!z_required{optional.push(n);}}else if a_required||z_required{return None;}}
  let shared=record(result,optional,false);if control_source_compiler::value_projection::implies(&shared,a).ok()?&&control_source_compiler::value_projection::implies(&shared,z).ok()?{Some(shared)}else{None}},
 "array"=>{let length=match(a["length"].as_u64(),z["length"].as_u64()){(Some(x),Some(y))if x!=y=>return None,(Some(n),_)|(_,Some(n))=>Some(n),_=>None};let mut s=json!({"kind":"array","items":intersection(&a["items"],&z["items"],depth+1)?});if let Some(n)=length{s["length"]=json!(n);}Some(s)},_=>None}
}
/// Shared output envelope preserves present/absent fields and original
/// numeric variants. Distinct named required record roles remain structural
/// lens hypotheses; we do not erase them into `any` merely to enable pairing.
pub(super) fn output(a:&Value,z:&Value,depth:usize)->Option<Value>{
 if depth>256||kind(a)=="any"||kind(z)=="any"{return None;}
 if kind(a)=="union"||kind(z)=="union"{
  let left=options(a);let right=options(z);if !left.iter().any(|x|right.iter().any(|y|intersection(x,y,depth+1).is_some())){return None;}return union(left.into_iter().chain(right).cloned().collect());
 }
 if numeric(a)&&numeric(z){return Some(if kind(a)==kind(z){json!({"kind":kind(a)})}else if kind(a)=="number"||kind(z)=="number"{json!({"kind":"number"})}else{union(vec![a.clone(),z.clone()])?});}
 if kind(a)!=kind(z){return None;}match kind(a){
 "string"|"boolean"|"null"=>Some(json!({"kind":kind(a)})),
 "record"=>{let af=a["fields"].as_object()?;let zf=z["fields"].as_object()?;if af.len()!=zf.len()||af.keys().any(|k|!zf.contains_key(k)){return None;}let mut fields=BTreeMap::new();let mut optional=Vec::new();for(k,v)in af{fields.insert(k.clone(),output(v,&zf[k],depth+1)?);if source_projection::record_field_optional(a,k)||source_projection::record_field_optional(z,k){optional.push(k.clone());}}Some(record(fields,optional,a["additional"]==true||z["additional"]==true))},
 "array"=>Some(json!({"kind":"array","items":output(&a["items"],&z["items"],depth+1)?})),_=>None}
}
pub(super) fn variant_contract(v:&Value)->bool{match kind(v){"union"=>true,"record"=>v["optionalFields"].as_array().is_some_and(|p|!p.is_empty())||v["fields"].as_object().is_some_and(|f|f.values().any(variant_contract)),"array"=>variant_contract(&v["items"]),_=>false}}
pub(super) fn root_presence(d:&Donor)->bool{let ty=donor_input_contract(d);ty["optionalFields"].as_array().is_some_and(|v|!v.is_empty())}
pub(super) fn numeric_variant(v:&Value)->bool{match kind(v){"unsignedInteger"|"number"|"union"=>true,"record"=>v["fields"].as_object().is_some_and(|f|f.values().any(numeric_variant)),"array"=>numeric_variant(&v["items"]),_=>false}}
/// The exact source probe partition must cover every admitted union arm and
/// optional field presence/absence recursively, not merely vary a whole
/// container and thereby accidentally observe just its common branch.
fn covers(shape:&Value,values:&[&Value],path:&str,out:&mut Vec<Value>,depth:usize)->Option<()>{
 if depth>256||values.is_empty(){return None;}
 match kind(shape){
 "union"=>{let variants=shape["options"].as_array()?;for(i,ty)in variants.iter().enumerate(){let witnessed=values.iter().copied().filter(|v|source_projection::matches_value_shape(ty,v).unwrap_or(false)).collect::<Vec<_>>();if witnessed.is_empty(){return None;}let exclusive=witnessed.iter().filter(|v|variants.iter().enumerate().all(|(j,t)|i==j||!source_projection::matches_value_shape(t,v).unwrap_or(false))).count();if variants.len()>1&&exclusive==0{return None;}
  out.push(json!({"sourceRepresentationPath":path,"actualOriginalUnionAlternative":i,"actualOriginalUnionShape":ty,"actualAdmittedVariantWitnessCount":witnessed.len(),"actualExclusivelyAdmittedVariantWitnessCount":exclusive}));if variant_contract(ty){covers(ty,&witnessed,&format!("{path}/<variant:{i}>"),out,depth+1)?;}}},
 "record"=>{for(k,ty)in shape["fields"].as_object()?{let present=values.iter().filter_map(|v|v.get(k)).collect::<Vec<_>>();let optional=source_projection::record_field_optional(shape,k);let next=format!("{path}/{}",escape(k));if optional{if present.is_empty()||present.len()==values.len(){return None;}out.push(json!({"sourceRepresentationPath":next,"actualOriginalOptionalFieldPresentWitnessCount":present.len(),"actualOriginalOptionalFieldAbsentWitnessCount":values.len()-present.len(),"actualNullIsPresentNotAbsent":true}));}if variant_contract(ty){covers(ty,&present,&next,out,depth+1)?;}}},
 "array"=>{if variant_contract(&shape["items"]){let items=values.iter().flat_map(|v|v.as_array().into_iter().flatten()).collect::<Vec<_>>();covers(&shape["items"],&items,&format!("{path}/*"),out,depth+1)?;}},_=>{}
 }Some(())
}
pub(super) fn representation_coverage(alignment:&Alignment,inputs:&[Value])->Option<Value>{let mut out=Vec::new();for(role,_,_,shape)in &alignment.fields{if variant_contract(shape){let values=inputs.iter().filter_map(|v|v.get(role)).collect::<Vec<_>>();if values.len()!=inputs.len(){return None;}covers(shape,&values,&format!("/{}",escape(role)),&mut out,0)?;}}Some(json!(out))}

/// Record source-output branch observations separately from declared
/// possibility. An unobserved declared output arm is not automatically a
/// defect and does not become an independently demonstrated competency.
pub(super) fn output_observation(shape:&Value,values:&[&Value])->Value{let mut coverage=Vec::new();let required=variant_contract(shape);let complete=if required{covers(shape,values,"/output",&mut coverage,0).is_some()}else{true};json!({"actualOriginalDeclaredOutputShape":shape,"actualOriginalOutputWitnessCount":values.len(),"actualAllDeclaredOutputVariantsAndPresenceObserved":complete,"actualOriginalObservedOutputRepresentationCoverage":coverage,"actualUniversalSourceOutputBehaviorEstablished":false})}
