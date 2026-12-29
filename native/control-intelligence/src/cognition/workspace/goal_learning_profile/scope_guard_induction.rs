//! Fit-only invention of a structural decision representation for a
//! contested acquired principle. This is a real executable guard tree,
//! not a fixed inventory of one- and two-literal restrictions. Branches
//! retain observed role features only; outcome labels are used by fitting,
//! never as feature values. Independent source outcomes are not in this
//! module's interface. A resumable search may learn interactions that
//! require several conditions before a complete context is distinguished.
use super::*;
use serde::{Deserialize,Serialize};
use std::sync::atomic::{AtomicBool,Ordering};
#[derive(Clone)]pub(super) struct Observation<'a>{pub row:&'a Value,pub component:String}
fn supported(r:&Observation<'_>)->bool{r.row["state"]=="supported-on-current-observations"}
#[derive(Clone,Serialize,Deserialize)]struct Literal{feature:String,value:Value}
#[derive(Clone,Serialize,Deserialize)]struct Ranked{literal:usize,impurity:u64,balance:usize}
#[derive(Clone,Default,Serialize,Deserialize)]struct Probe{at:usize,yes:usize,no:usize,yes_positive:usize,no_positive:usize,yes_groups:BTreeSet<String>,no_groups:BTreeSet<String>}
#[derive(Clone,Serialize,Deserialize)]struct Frame{rows:Vec<usize>,phase:String,rank_at:usize,ranked:Vec<Ranked>,choice_at:usize,selected:Option<usize>,left:Value,#[serde(default)]probe:Probe}
impl Frame{fn new(rows:Vec<usize>)->Self{Self{rows,phase:"rank".into(),rank_at:0,ranked:vec![],choice_at:0,selected:None,left:Value::Null,probe:Probe::default()}}}
#[derive(Serialize,Deserialize)]struct Cursor{basis:String,stack:Vec<Frame>,failed:BTreeSet<Vec<usize>>,solved:BTreeMap<String,Value>,done:bool,tree:Value,expanded:u64}
pub(super) struct Fit{pub candidate:Value,pub checkpoint:Value,pub complete:bool,pub used:u64,pub blocker:Value}
fn vocabulary(rows:&[Observation<'_>])->Vec<Literal>{let mut sets=BTreeMap::<String,BTreeSet<String>>::new();for row in rows{for(k,v)in row.row["scopeConsolidationInputFeatures"].as_object().into_iter().flatten(){if !v.is_null(){sets.entry(k.clone()).or_default().insert(v.to_string());}}}sets.into_iter().flat_map(|(feature,values)|values.into_iter().filter_map(move|raw|Some(Literal{feature:feature.clone(),value:serde_json::from_str(&raw).ok()?}))).collect()}
fn split(rows:&[Observation<'_>],ids:&[usize],literal:&Literal)->Option<(Vec<usize>,Vec<usize>)>{let(mut positive,mut negative)=(Vec::new(),Vec::new());for &i in ids{let f=rows.get(i)?.row["scopeConsolidationInputFeatures"].get(&literal.feature)?;if f.is_null(){return None;}if f==&literal.value{positive.push(i);}else{negative.push(i);}}if positive.is_empty()||negative.is_empty(){None}else{Some((positive,negative))}}
fn groups(rows:&[Observation<'_>],ids:&[usize])->usize{ids.iter().map(|&i|rows[i].component.as_str()).collect::<BTreeSet<_>>().len()}
fn impurity(count:usize,positive:usize)->u64{let positive=positive as u64;let negative=count as u64-positive;positive.saturating_mul(negative).saturating_mul(1_000_000)/count.max(1)as u64}
fn tree_key(ids:&[usize])->String{sha(&json!(ids).to_string())}
// All branches below a source component's observed context remain in the
// same partition. A pure leaf requires independently sourced supporting
// cases, rather than memorizing the only row with that observation.
fn leaf(rows:&[Observation<'_>],ids:&[usize])->Option<Option<bool>>{let first=supported(&rows[*ids.first()?]);if ids.iter().all(|&i|supported(&rows[i])==first){Some((groups(rows,ids)>=2).then_some(first))}else{None}}
fn deliver(s:&mut Cursor,rows:&[Observation<'_>],vocab:&[Literal],mut result:Option<Value>)->R<()>{loop{
 let frame=s.stack.pop().ok_or("E_INVARIANT: structural scope fitting stack")?;let key=tree_key(&frame.rows);if let Some(value)=result.as_ref(){s.solved.insert(key,value.clone());}else{s.failed.insert(frame.rows);}
 let Some(parent)=s.stack.last_mut()else{s.tree=result.take().unwrap_or(Value::Null);s.done=true;return Ok(());};
 match parent.phase.as_str(){"left"=>{let Some(value)=result.take()else{parent.phase="choose".into();parent.selected=None;return Ok(());};parent.left=value;let literal=parent.selected.and_then(|i|vocab.get(i)).ok_or("E_INTEGRITY: original structural scope split identity")?;let(_,right)=split(rows,&parent.rows,literal).ok_or("E_INTEGRITY: original structural scope split changed")?;parent.phase="right".into();s.stack.push(Frame::new(right));return Ok(());},
 "right"=>{let Some(value)=result.take()else{parent.phase="choose".into();parent.selected=None;parent.left=Value::Null;return Ok(());};let literal=parent.selected.and_then(|i|vocab.get(i)).ok_or("E_INTEGRITY: original structural scope split identity")?;result=Some(json!({"feature":literal.feature,"equals":literal.value,"onMatch":parent.left,"onDifferent":value}));},_=>return Err("E_INVARIANT: structural scope fitting returned to inactive split".into())}
}}
pub(super) fn fit(rows:&[Observation<'_>],prior:&Value,grant:u64,memory:u64,c:&AtomicBool)->R<Fit>{
 let vocab=vocabulary(rows);let basis=sha(&json!(rows.iter().map(|r|json!([r.component,r.row["currentSourceSha256"],r.row["currentIndependentWitnessPins"],r.row["scopeConsolidationInputFeatures"],r.row["state"]])).collect::<Vec<_>>()).to_string());
 let mut s=if prior.is_null(){Cursor{basis:basis.clone(),stack:vec![Frame::new((0..rows.len()).collect())],failed:BTreeSet::new(),solved:BTreeMap::new(),done:false,tree:Value::Null,expanded:0}}else{serde_json::from_value::<Cursor>(prior.clone()).map_err(|_|"E_INTEGRITY: resumable structural scope induction".to_owned())?};
 if s.basis!=basis{return Err("E_SCOPE: frozen independent original structural fitting cohort changed".into());}
 if s.stack.iter().any(|f|f.rows.is_empty()||f.rows.iter().any(|&i|i>=rows.len())||f.rank_at>vocab.len()||f.probe.at>f.rows.len()||f.probe.yes+f.probe.no!=f.probe.at||f.probe.yes_positive>f.probe.yes||f.probe.no_positive>f.probe.no||f.choice_at>f.ranked.len()||f.selected.is_some_and(|i|i>=vocab.len())||f.ranked.iter().any(|r|r.literal>=vocab.len())){return Err("E_INTEGRITY: structural scope induction frontier".into());}
 let mut used=0u64;let mut blocker=Value::Null;let vocab_bytes=(json!(vocab).to_string().len()as u64).saturating_mul(4);
 let tree_bytes=|v:&Value|crate::cognition::engineering::resident_bytes(v).unwrap_or(u64::MAX).saturating_mul(2);
 while !s.done&&used<grant{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native structural context evolution".into());}let extent=s.stack.iter().map(|f|(f.rows.len()as u64).saturating_mul(24).saturating_add((f.ranked.len()as u64).saturating_mul(96)).saturating_add(((f.probe.yes_groups.len()+f.probe.no_groups.len())as u64).saturating_mul(128)).saturating_add(tree_bytes(&f.left)).saturating_add(256)).chain(s.failed.iter().map(|r|(r.len()as u64).saturating_mul(24).saturating_add(128))).chain(s.solved.iter().map(|(k,v)|(k.len()as u64).saturating_mul(3).saturating_add(tree_bytes(v)))).fold(vocab_bytes,u64::saturating_add);if extent>memory{blocker=json!({"kind":"memory","minimumMemoryBytes":extent});break;}used+=1;s.expanded=s.expanded.saturating_add(1);
  let frame=s.stack.last_mut().ok_or("E_INVARIANT: empty active structural scope frontier")?;
  if frame.phase=="rank"&&frame.rank_at==0&&frame.probe.at==0{let key=tree_key(&frame.rows);if let Some(value)=s.solved.get(&key).cloned(){deliver(&mut s,rows,&vocab,Some(value))?;continue;}if s.failed.contains(&frame.rows){deliver(&mut s,rows,&vocab,None)?;continue;}if let Some(pure)=leaf(rows,&frame.rows){deliver(&mut s,rows,&vocab,pure.map(Value::Bool))?;continue;}}
  match frame.phase.as_str(){"rank"=>{if frame.rank_at==vocab.len(){frame.ranked.sort_by_key(|r|(r.impurity,std::cmp::Reverse(r.balance),r.literal));frame.phase="choose".into();continue;}let at=frame.rank_at;let literal=&vocab[at];if frame.probe.at<frame.rows.len(){let row=&rows[frame.rows[frame.probe.at]];let Some(value)=row.row["scopeConsolidationInputFeatures"].get(&literal.feature).filter(|v|!v.is_null())else{frame.rank_at+=1;frame.probe=Probe::default();continue;};frame.probe.at+=1;
   if value==&literal.value{frame.probe.yes+=1;frame.probe.yes_positive+=usize::from(supported(row));frame.probe.yes_groups.insert(row.component.clone());}else{frame.probe.no+=1;frame.probe.no_positive+=usize::from(supported(row));frame.probe.no_groups.insert(row.component.clone());}continue;}
  let probe=std::mem::take(&mut frame.probe);frame.rank_at+=1;let ga=probe.yes_groups.len();let gb=probe.no_groups.len();if ga<2||gb<2{continue;}frame.ranked.push(Ranked{literal:at,impurity:impurity(probe.yes,probe.yes_positive).saturating_add(impurity(probe.no,probe.no_positive)),balance:ga.min(gb)});},
  "choose"=>{let Some(choice)=frame.ranked.get(frame.choice_at)else{deliver(&mut s,rows,&vocab,None)?;continue;};frame.choice_at+=1;let at=choice.literal;let(a,_)=split(rows,&frame.rows,&vocab[at]).ok_or("E_INTEGRITY: structural scope split disappeared")?;frame.selected=Some(at);frame.phase="left".into();s.stack.push(Frame::new(a));},_=>return Err("E_INVARIANT: structural scope induction active wait did not return".into())}
 }
 if !s.done&&blocker.is_null(){blocker=json!({"kind":"work-grant"});}
 let candidate=if s.done&&!s.tree.is_null(){json!({"logic":"decision-tree","tree":s.tree})}else{Value::Null};Ok(Fit{candidate,checkpoint:if s.done{Value::Null}else{json!(s)},complete:s.done,used,blocker})
}
/// Native exact interpretation of a learned tree. Missing a required role
/// is unresolved, never converted into a negative source observation.
pub(super) fn predict(guard:&Value,features:&Value)->Option<bool>{let mut tree=guard.get("tree")?;loop{if let Some(value)=tree.as_bool(){return Some(value);}let feature=tree["feature"].as_str()?;let current=features.get(feature)?;if current.is_null(){return None;}tree=if current==tree.get("equals")?{tree.get("onMatch")?}else{tree.get("onDifferent")?};}}
