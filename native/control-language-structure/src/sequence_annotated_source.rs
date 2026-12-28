//! Original human-authored grammatical annotations as native sequence
//! supervision. No generated parse, teacher response or evaluation label
//! is admitted. Every target role is mapped back to the exact original
//! sentence source, independently of the current structural predictor.
use crate::{Result,cancelled,read_conllu,causal_sequence::{Example,StructuralRoleTarget}};
use std::{collections::BTreeSet,sync::atomic::AtomicBool};

pub(crate) struct AnnotatedRows{pub rows:Vec<Example>,pub original_words:u64,pub aligned_roles:u64,pub unaligned_words:u64}

/// The exact source surface, not a reconstruction from annotated word rows,
/// is the numeric target. Contractions/range spellings without a literal
/// monotone alignment preserve language text but contribute no fabricated
/// token-level annotation. An explicit source document boundary resets context.
pub(crate) fn rows(id:&str,group:&str,language:&str,original:&str,prefix_limit:usize,work:&mut u64,memory:u64,c:&AtomicBool)->Result<AnnotatedRows>{
 let initial_charge=(original.len()as u64).saturating_mul(8);if initial_charge>*work||initial_charge>memory{return Err("E_RESOURCE: original annotated source admission".into());}*work-=initial_charge;
 let mut result=AnnotatedRows{rows:vec![],original_words:0,aligned_roles:0,unaligned_words:0};let mut used=BTreeSet::new();let mut extent=0u64;let mut boundaries=vec![0usize];let mut offset=0usize;
 for line in original.split_inclusive('\n'){cancelled(c)?;if offset>0&&(line.starts_with("# newdoc id = ")||line.trim_end()=="# newdoc"){boundaries.push(offset);}offset+=line.len();}boundaries.push(original.len());
 for scope in boundaries.windows(2){cancelled(c)?;let corpus=read_conllu(&original[scope[0]..scope[1]],c)?;if corpus.malformed>0{return Err("E_INTEGRITY: malformed original grammatical annotation".into());}let mut context=String::new();let exact_doc=original[scope[0]..scope[1]].lines().next().is_some_and(|line|line.starts_with("# newdoc id = ")||line=="# newdoc");
  for sentence in corpus.sentences{cancelled(c)?;if sentence.text.is_empty()||!used.insert(sentence.source.clone()){return Err("E_INTEGRITY: missing or repeated original annotated sentence identity/surface".into());}
   let mut cursor=0usize;let mut roles=Vec::new();let n=sentence.words.len()as u64;result.original_words=result.original_words.saturating_add(n);
   for word in &sentence.words{while let Some(ch)=sentence.text[cursor..].chars().next(){if !ch.is_whitespace(){break;}cursor+=ch.len_utf8();}let end=cursor.saturating_add(word.form.len());if sentence.text.get(cursor..end)!=Some(word.form.as_str()){roles.clear();break;}
    let pos=word.tag.split('|').next().unwrap_or("");let rel=word.relation.split(':').next().unwrap_or("");if !pos.is_empty()&&pos!="_"&&!rel.is_empty()&&rel!="_"{let role=format!("ud:{pos}:{rel}");if role.len()<=160{roles.push(StructuralRoleTarget{byte_start:cursor,byte_end:end,original_text:word.form.clone(),role});}}cursor=end;
   }
   if !sentence.text.get(cursor..).is_some_and(|tail|tail.chars().all(char::is_whitespace)){roles.clear();}
   result.aligned_roles=result.aligned_roles.saturating_add(roles.len()as u64);result.unaligned_words=result.unaligned_words.saturating_add(n.saturating_sub(roles.len()as u64));
   let role_extent=roles.iter().map(|r|r.original_text.len()as u64+r.role.len()as u64+64).fold(0u64,u64::saturating_add);let cost=(sentence.text.len()as u64).saturating_add(context.len()as u64).saturating_add(role_extent).saturating_add(256);if cost>*work||extent.saturating_add(cost)>memory{return Err("E_RESOURCE: original annotated contextual corpus rows".into());}*work-=cost;extent=extent.saturating_add(cost);
   result.rows.push(Example{source:group.into(),record:format!("{id}#{}",sentence.source),language:language.into(),prefix:context.clone(),text:sentence.text.clone(),structural_roles:roles});
   if exact_doc{context.push_str(&sentence.text);context.push('\n');}if context.len()>prefix_limit{let mut start=context.len()-prefix_limit;while !context.is_char_boundary(start){start+=1;}context.drain(..start);}
  }
 }
 if result.rows.is_empty(){return Err("E_INPUT: no original annotated source sentences".into());}Ok(result)
}
