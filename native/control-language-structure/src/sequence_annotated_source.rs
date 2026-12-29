//! Original human-authored grammatical annotations as native sequence
//! supervision. No generated parse, teacher response or evaluation label
//! is admitted. Every target role is mapped back to the exact original
//! sentence source, independently of the current structural predictor.
use crate::{Result,cancelled,read_conllu,causal_sequence::{Example,StructuralRoleTarget}};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};

type Ranges=BTreeMap<String,BTreeMap<usize,(usize,String)>>;
fn original_ranges(original:&str,c:&AtomicBool)->Result<Ranges>{
 let mut out=Ranges::new();let mut sentence=None;
 for line in original.lines(){cancelled(c)?;if let Some(id)=line.strip_prefix("# sent_id = "){sentence=Some(id.to_owned());continue;}if line.is_empty(){sentence=None;continue;}if line.starts_with('#'){continue;}
  let mut fields=line.split('\t');let Some(id)=fields.next()else{continue;};let Some((a,b))=id.split_once('-')else{continue;};let (Ok(a),Ok(b))=(a.parse::<usize>(),b.parse::<usize>())else{return Err("E_INTEGRITY: original annotation range identity".into());};let surface=fields.next().ok_or("E_INTEGRITY: original annotation range surface")?;let source=sentence.as_ref().ok_or("E_INTEGRITY: original range without sentence identity")?;
  if a==0||a>=b||surface.is_empty()||out.entry(source.clone()).or_default().insert(a,(b,surface.into())).is_some(){return Err("E_INTEGRITY: original overlapping or empty range".into());}
 }Ok(out)
}
fn push_role(roles:&mut Vec<StructuralRoleTarget>,word:&crate::Word,start:usize,end:usize){let pos=word.tag.split('|').next().unwrap_or("");let rel=word.relation.split(':').next().unwrap_or("");if !pos.is_empty()&&pos!="_"&&!rel.is_empty()&&rel!="_"{let role=format!("ud:{pos}:{rel}");if role.len()<=160{roles.push(StructuralRoleTarget{byte_start:start,byte_end:end,original_text:word.form.clone(),role});}}}
/// Only explicit original multiword surface rows can resume monotone
/// alignment after nonconcatenative contracted component spellings. Do not
/// invent offsets for those components or discard the surrounding roles.
fn exact_roles(sentence:&crate::Sentence,ranges:Option<&BTreeMap<usize,(usize,String)>>)->Vec<StructuralRoleTarget>{
 let mut roles=Vec::new();let mut cursor=0usize;let mut i=0usize;
 while i<sentence.words.len(){
  while let Some(ch)=sentence.text[cursor..].chars().next(){if !ch.is_whitespace(){break;}cursor+=ch.len_utf8();}
  if let Some((last,surface))=ranges.and_then(|m|m.get(&(i+1))){
   if *last>sentence.words.len()||*last<=i||ranges.is_some_and(|m|m.range(i+2..=*last).next().is_some()){return vec![];}
   let end=cursor.saturating_add(surface.len());if sentence.text.get(cursor..end)!=Some(surface.as_str()){return vec![];}
   let words=&sentence.words[i..*last];if words.iter().map(|w|w.form.as_str()).collect::<String>().as_str()==surface.as_str(){
    for word in words{let next=cursor+word.form.len();push_role(&mut roles,word,cursor,next);cursor=next;}
   }else{cursor=end;}
   i=*last;continue;
  }
  let word=&sentence.words[i];let end=cursor.saturating_add(word.form.len());if sentence.text.get(cursor..end)!=Some(word.form.as_str()){return vec![];}
  push_role(&mut roles,word,cursor,end);cursor=end;i+=1;
 }
 if sentence.text.get(cursor..).is_some_and(|tail|tail.chars().all(char::is_whitespace)){roles}else{vec![]}
}
/// Continuation supervision does not depend on complete grammatical-role
/// alignment. Source spelling and role alignment are different evidence:
/// a contraction or unaligned morphology may still supply authentic
/// contextual language. Never split through an independently aligned role.
fn source_context_cut(text:&str,roles:&[StructuralRoleTarget])->Option<usize>{
 let first=text.char_indices().find(|(_,c)|!c.is_whitespace()).map(|(i,c)|i+c.len_utf8())?;
 let last=text.char_indices().rev().find(|(_,c)|!c.is_whitespace()).map(|(i,_)|i)?;
 let safe=|at:usize|at>=first&&at<=last&&text.is_char_boundary(at)&&
  roles.get(roles.partition_point(|r|r.byte_end<=at)).is_none_or(|r|r.byte_start>=at);
 let middle=text.len()/2;
 let mut original=roles.iter().map(|r|r.byte_end).filter(|at|safe(*at)).collect::<Vec<_>>();
 original.extend(text.char_indices().filter_map(|(i,ch)|{
  let at=i+ch.len_utf8();(safe(at)&&(ch.is_whitespace()||matches!(ch,'.'|'?'|'!'|','|';'|':'|'。'|'？'|'！'|'、'))).then_some(at)
 }));
 original.into_iter().min_by_key(|at|at.abs_diff(middle)).or_else(||
   text.char_indices().map(|(i,_)|i).filter(|at|safe(*at)).min_by_key(|at|at.abs_diff(middle)))
}
pub(crate) struct AnnotatedRows{pub rows:Vec<Example>,pub original_words:u64,pub aligned_roles:u64,pub unaligned_words:u64}

/// The exact source surface, not a reconstruction from annotated word rows,
/// is the numeric target. Contractions/range spellings without a literal
/// monotone alignment preserve language text but contribute no fabricated
/// token-level annotation. An explicit source document boundary resets context.
pub(crate) fn rows(id:&str,group:&str,language:&str,original:&str,prefix_limit:usize,within_sentence:bool,exact_storage_boundaries:bool,independent_source_context:bool,work:&mut u64,memory:u64,c:&AtomicBool)->Result<AnnotatedRows>{
 let initial_charge=(original.len()as u64).saturating_mul(if exact_storage_boundaries{12}else{8});if initial_charge>*work||initial_charge>memory{return Err("E_RESOURCE: original annotated source admission".into());}*work-=initial_charge;
 let mut result=AnnotatedRows{rows:vec![],original_words:0,aligned_roles:0,unaligned_words:0};let mut used=BTreeSet::new();let mut extent=0u64;let mut boundaries=vec![0usize];let mut offset=0usize;
 for line in original.split_inclusive('\n'){cancelled(c)?;if offset>0&&(line.starts_with("# newdoc id = ")||line.trim_end()=="# newdoc"){boundaries.push(offset);}offset+=line.len();}boundaries.push(original.len());
 for scope in boundaries.windows(2){cancelled(c)?;let corpus=read_conllu(&original[scope[0]..scope[1]],c)?;let ranges=if exact_storage_boundaries{original_ranges(&original[scope[0]..scope[1]],c)?}else{Ranges::new()};if corpus.malformed>0{return Err("E_INTEGRITY: malformed original grammatical annotation".into());}let mut context=String::new();let exact_doc=original[scope[0]..scope[1]].lines().next().is_some_and(|line|line.starts_with("# newdoc id = ")||line=="# newdoc");
  for sentence in corpus.sentences{cancelled(c)?;if sentence.text.is_empty()||!used.insert(sentence.source.clone()){return Err("E_INTEGRITY: missing or repeated original annotated sentence identity/surface".into());}
   let n=sentence.words.len()as u64;result.original_words=result.original_words.saturating_add(n);
   let roles=if exact_storage_boundaries{exact_roles(&sentence,ranges.get(&sentence.source))}else{let mut cursor=0usize;let mut roles=Vec::new();
   for word in &sentence.words{while let Some(ch)=sentence.text[cursor..].chars().next(){if !ch.is_whitespace(){break;}cursor+=ch.len_utf8();}let end=cursor.saturating_add(word.form.len());if sentence.text.get(cursor..end)!=Some(word.form.as_str()){roles.clear();break;}
    let pos=word.tag.split('|').next().unwrap_or("");let rel=word.relation.split(':').next().unwrap_or("");if !pos.is_empty()&&pos!="_"&&!rel.is_empty()&&rel!="_"{let role=format!("ud:{pos}:{rel}");if role.len()<=160{roles.push(StructuralRoleTarget{byte_start:cursor,byte_end:end,original_text:word.form.clone(),role});}}cursor=end;
   }
   if !sentence.text.get(cursor..).is_some_and(|tail|tail.chars().all(char::is_whitespace)){roles.clear();}roles};
   result.aligned_roles=result.aligned_roles.saturating_add(roles.len()as u64);result.unaligned_words=result.unaligned_words.saturating_add(n.saturating_sub(roles.len()as u64));
   let split=if within_sentence&&independent_source_context{source_context_cut(&sentence.text,&roles)}else if within_sentence{roles.iter().map(|r|r.byte_end).filter(|end|*end>0&&*end<sentence.text.len()&&sentence.text[*end..].chars().any(|ch|!ch.is_whitespace())).min_by_key(|end|end.abs_diff(sentence.text.len()/2))}else{None};
   let mut pending=Vec::new();let kind=if !within_sentence{""}else if context.is_empty(){"original-annotated-sentence-initial-target"}else{"original-annotated-document-continuation"};
   if let Some(cut)=split{let mut left=Vec::new();let mut right=Vec::new();for mut role in roles{if role.byte_end<=cut{left.push(role);}else if role.byte_start>=cut{role.byte_start-=cut;role.byte_end-=cut;right.push(role);}else{return Err("E_INTEGRITY: original annotation role crossed exact selected continuation boundary".into());}}
    let mut prefix=context.clone();prefix.push_str(&sentence.text[..cut]);if prefix.len()>prefix_limit{let mut start=prefix.len()-prefix_limit;while !prefix.is_char_boundary(start){start+=1;}prefix.drain(..start);}
    pending.push(Example{source:group.into(),record:format!("{id}#{}:part-0",sentence.source),language:language.into(),prefix:context.clone(),text:sentence.text[..cut].into(),structural_roles:left,context_kind:if exact_storage_boundaries{format!("{kind}{}",crate::causal_sequence::NONTERMINAL_SOURCE_CUT)}else{kind.into()}});
    pending.push(Example{source:group.into(),record:format!("{id}#{}:part-1",sentence.source),language:language.into(),prefix,text:sentence.text[cut..].into(),structural_roles:right,context_kind:"within-original-annotated-sentence-continuation".into()});
   }else{pending.push(Example{source:group.into(),record:format!("{id}#{}",sentence.source),language:language.into(),prefix:context.clone(),text:sentence.text.clone(),structural_roles:roles,context_kind:kind.into()});}
   for row in pending{let role_extent=row.structural_roles.iter().map(|r|r.original_text.len()as u64+r.role.len()as u64+64).fold(0u64,u64::saturating_add);let cost=(row.text.len()as u64).saturating_add(row.prefix.len()as u64).saturating_add(role_extent).saturating_add(256);if cost>*work||extent.saturating_add(cost)>memory{return Err("E_RESOURCE: original annotated contextual corpus rows".into());}*work-=cost;extent=extent.saturating_add(cost);result.rows.push(row);}
   if exact_doc{context.push_str(&sentence.text);context.push('\n');}if context.len()>prefix_limit{let mut start=context.len()-prefix_limit;while !context.is_char_boundary(start){start+=1;}context.drain(..start);}
  }
 }
 if result.rows.is_empty(){return Err("E_INPUT: no original annotated source sentences".into());}Ok(result)
}
