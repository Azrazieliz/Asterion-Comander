//! Complete, bounded role-conditioned lexical segmentation. A spelling not
//! seen in an independently fitted boundary model may still have exact
//! witnesses for its grammatical slot in another original corpus. Enumerate
//! only positive source evidence for each slot, retaining every complete
//! parse or abstaining when ambiguity/work bounds are exceeded.
use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
use crate::source_segmentation::SegmentedSpan;
pub fn paths<F:Fn(usize,&str)->bool>(text:&str,slots:usize,memory:u64,accept:F,cancel:&AtomicBool)->Result<Option<Vec<Vec<SegmentedSpan>>>,String>{
 let chars=text.char_indices().collect::<Vec<_>>();let n=chars.len();if !(1..=12).contains(&slots)||n>192||memory<2<<20{return Ok(None);}
 let mut offsets=chars.iter().map(|(i,_)|*i).collect::<Vec<_>>();offsets.push(text.len());
 let skip=|mut i:usize|{while i<n&&chars[i].1.is_whitespace(){i+=1;}i};
 // Backward dynamic programming: do not enumerate exponentially many dead
 // prefixes that can never reach the end. Saturation is an abstention.
 let cap=32usize;let mut next=BTreeMap::from([(n,vec![Vec::<(usize,usize)>::new()])]);let mut operations=0usize;
 for slot in (0..slots).rev(){let mut stage=BTreeMap::new();let mut retained=0usize;
  for i in 0..n{if chars[i].1.is_whitespace(){continue;}if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source-constrained segmentation".into());}
   let mut paths=Vec::new();
   for j in i+1..=n{if chars[j-1].1.is_whitespace(){break;}let Some(tails)=next.get(&skip(j))else{continue;};operations+=1;if operations>65536{return Ok(None);}
    if !accept(slot,&text[offsets[i]..offsets[j]]){continue;}
    for tail in tails{if paths.len()>cap{break;}let mut p=Vec::with_capacity(tail.len()+1);p.push((offsets[i],offsets[j]));p.extend_from_slice(tail);paths.push(p);}
   }
   if !paths.is_empty(){retained+=paths.len().saturating_mul(64+slots*32);if retained>memory as usize/4{return Ok(None);}stage.insert(i,paths);}
  }next=stage;if next.is_empty(){return Ok(Some(Vec::new()));}
 }
 let complete=next.remove(&skip(0)).unwrap_or_default();if complete.len()>cap{return Ok(None);}
 Ok(Some(complete.into_iter().map(|p|p.into_iter().map(|(start,end)|SegmentedSpan{start,end,known:true}).collect()).collect()))
}
