//! Construct training rows from actual caller-admitted original documents and
//! conversations. No synthesized assistant answers, translation, external
//! retrieval or seeded task examples. All partitioning is source-group based.
use crate::{Result,hash,cancelled,causal_sequence::Example};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
fn required<'a>(v:&'a Value,k:&str)->Result<&'a str>{v[k].as_str().filter(|x|!x.is_empty()).ok_or_else(||format!("E_INPUT: original source {k}"))}
fn split_text(text:&str,limit:usize)->Vec<&str>{let mut out=vec![];let mut pos=0;while pos<text.len(){let mut end=(pos+limit).min(text.len());while !text.is_char_boundary(end){end-=1;}if end==pos{break;}if end<text.len(){if let Some(n)=text[pos..end].rfind('\n'){if n>limit/2{end=pos+n+1;}}}out.push(&text[pos..end]);pos=end;}out}
/// Preserve contiguous original-text boundaries. The previous prefix is from
/// the same document, not another source or any future target. Boundaries are
/// storage segmentation, not inferred discourse labels or translations.
fn contextual_text(text:&str,target:usize,prefix_limit:usize)->Vec<(&str,&str)>{
 let mut rows=Vec::new();let mut pos=0;while pos<text.len(){
  let mut end=pos.saturating_add(target).min(text.len());while !text.is_char_boundary(end){end-=1;}
  if end==pos{break;}if end<text.len(){let lower=pos+(end-pos)/3;let mut boundary=None;
   for(i,ch)in text[pos..end].char_indices(){let at=pos+i+ch.len_utf8();if at>=lower&&matches!(ch,'\n'|'.'|'?'|'!'|'。'|'？'|'！'){boundary=Some(at);}}
   if let Some(at)=boundary{end=at;}else if let Some((i,ch))=text[pos..end].char_indices().rev().find(|(i,ch)|pos+*i>=lower&&ch.is_whitespace()){end=pos+i+ch.len_utf8();}
  }
  let mut start=pos.saturating_sub(prefix_limit);while !text.is_char_boundary(start){start+=1;}
  rows.push((&text[start..pos],&text[pos..end]));pos=end;
 }rows
}
/// Profile 3 exposes same-segment continuation without inventing a previous
/// conversation or another document. Split at an observed whitespace or
/// punctuation boundary near the midpoint when present; otherwise an exact
/// UTF-8 character boundary. Each original target byte occurs once.
fn contextual_text_v3(text:&str,target:usize,prefix_limit:usize)->Vec<(&str,&str,&'static str)>{let mut out=vec![];let mut pos=0usize;for(prefix,part)in contextual_text(text,target,prefix_limit){let end=pos+part.len();let lower=part.len()/3;let upper=part.len().saturating_mul(2)/3;let split=part.char_indices().filter_map(|(i,ch)|{let at=i+ch.len_utf8();(at>=lower&&at<=upper&&at>0&&at<part.len()&&(ch.is_whitespace()||matches!(ch,'.'|'?'|'!'|'。'|'？'|'！'))).then_some(at)}).min_by_key(|i|i.abs_diff(part.len()/2)).or_else(||part.char_indices().map(|(i,_)|i).filter(|i|*i>0&&*i<part.len()).min_by_key(|i|i.abs_diff(part.len()/2)));let kind=if prefix.is_empty(){"original-source-initial-target"}else{"original-document-continuation"};if let Some(cut)=split{let mid=pos+cut;out.push((prefix,&text[pos..mid],kind));let mut start=mid.saturating_sub(prefix_limit);while !text.is_char_boundary(start){start+=1;}out.push((&text[start..mid],&text[mid..end],"within-original-source-segment-continuation"));}else{out.push((prefix,part,kind));}pos=end;}out}
/// Interleave original language/source queues without replacement. This
/// changes observation order, never their frequency, identity or partition.
/// Longest queues naturally remain after rarer original sources are exhausted.
fn multilingual_order(rows:Vec<Example>)->Vec<Example>{
 use std::collections::VecDeque;let n=rows.len();let mut languages=BTreeMap::<String,BTreeMap<String,VecDeque<Example>>>::new();
 for row in rows{languages.entry(row.language.clone()).or_default().entry(row.source.clone()).or_default().push_back(row);}
 let mut queues:VecDeque<VecDeque<VecDeque<Example>>>=languages.into_values().map(|groups|groups.into_values().collect()).collect();let mut out=Vec::with_capacity(n);
 while let Some(mut sources)=queues.pop_front(){if let Some(mut group)=sources.pop_front(){if let Some(row)=group.pop_front(){out.push(row);}if !group.is_empty(){sources.push_back(group);}}if !sources.is_empty(){queues.push_back(sources);}}
 out
}
/// Many local sentence targets are not a substitute for one original
/// conversation or a genuine cross-sentence context. Rotate provenance
/// cohorts and actual source groups inside each language without changing
/// the source partition, generating examples, replaying duplicates, or
/// borrowing contextual coverage from a different language.
fn contextual_multilingual_order(rows:Vec<Example>)->Vec<Example>{
 use std::collections::VecDeque;let n=rows.len();let mut languages=BTreeMap::<String,BTreeMap<String,BTreeMap<String,VecDeque<Example>>>>::new();
 for row in rows{let kind=crate::causal_sequence::source_curriculum::context_kind(&row);languages.entry(row.language.clone()).or_default().entry(kind).or_default().entry(row.source.clone()).or_default().push_back(row);}
 type SourceQueue=VecDeque<Example>;type ContextQueue=VecDeque<SourceQueue>;type LanguageQueue=VecDeque<ContextQueue>;
 let mut queues:VecDeque<LanguageQueue>=languages.into_values().map(|contexts|contexts.into_values().map(|sources|sources.into_values().collect()).collect()).collect();let mut out=Vec::with_capacity(n);
 while let Some(mut contexts)=queues.pop_front(){if let Some(mut sources)=contexts.pop_front(){if let Some(mut source)=sources.pop_front(){if let Some(row)=source.pop_front(){out.push(row);}if !source.is_empty(){sources.push_back(source);}}if !sources.is_empty(){contexts.push_back(sources);}}if !contexts.is_empty(){queues.push_back(contexts);}}out
}
fn section(role:&str,content:&str)->String{format!("\n[{role}]\n{content}\n")}
/// A completed turn is not a correct target. Require a later, exact owner
/// review linked to that assistant turn. A negative review vetoes imitation
/// even when a positive receipt also exists; a replacement is a distinct turn.
fn reviewed_targets(source:&Value,turns:&[Value],work:&mut u64,c:&AtomicBool)->Result<BTreeMap<String,bool>>{
 let mut index=BTreeMap::new();for(i,t)in turns.iter().enumerate(){let id=required(t,"id")?;let role=required(t,"role")?;let text=required(t,"text")?;if index.insert(id,(i,role,text)).is_some(){return Err("E_INPUT: duplicate original conversation turn".into());}}
 let mut decisions=BTreeMap::new();let Some(reviews)=source.get("turnOutcomes")else{return Ok(decisions)};let reviews=reviews.as_array().ok_or("E_INPUT: conversation review receipts")?;
 for r in reviews{cancelled(c)?;let target=required(r,"targetTurnId")?;let reviewer=required(r,"reviewTurnId")?;let Some((ti,tr,tt))=index.get(target)else{return Err("E_INPUT: review target not in source".into())};let Some((ri,rr,rt))=index.get(reviewer)else{return Err("E_INPUT: review evidence not in source".into())};let cost=tt.len()as u64+rt.len()as u64+256;if *work<cost{return Err("E_RESOURCE: conversation review verification".into());}*work-=cost;
 if ti>=ri||*tr!="assistant"||*rr!="user"||r["targetTextSha256"].as_str()!=Some(hash(tt.as_bytes()).as_str())||r["reviewTextSha256"].as_str()!=Some(hash(rt.as_bytes()).as_str()){return Err("E_INTEGRITY: conversation review identity, role, order or original text changed".into());}
 let positive=match required(r,"disposition")?{"corroborated"=>true,"corrected"|"rejected"=>false,_=>return Err("E_INPUT: unsupported conversation review disposition".into())};decisions.entry(target.to_owned()).and_modify(|prior|*prior&=positive).or_insert(positive);
 }Ok(decisions)
}
/// Native source correction observations do not certify assistant answers.
/// They identify actual original owner-language targets and, when retained
/// within the same conversation, exact prior original owner references.
fn owner_correction_language(turn:&Value,turns:&[Value],ordinal:usize,text:&str,work:&mut u64,c:&AtomicBool)->Result<Option<(Option<String>,Vec<usize>)>>{
 let Some(receipt)=turn.get("actualOriginalOwnerCorrectionLanguageObservation")else{return Ok(None);};let current=hash(text.as_bytes());let source=receipt["actualCurrentOriginalOwnerSource"].as_str().unwrap_or("");let valid_hash=|v:&str|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit());if receipt["schema"]!="asterion.control.native-original-owner-correction-language-observation/1"||receipt["actualCurrentOriginalOwnerTextSha256"]!=current||!source.strip_prefix("utterance:").is_some_and(valid_hash)||receipt["actualExplicitOwnerCorrectionMeaningRetained"]!=true||receipt["assistantResponseCorrectnessEstablished"]!=false||receipt["independentCommunicationCompetencyEstablished"]!=false||receipt["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact native original owner correction language observation".into());}
 let observed=receipt["actualOriginalOwnerCorrectionObservations"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original owner correction observations")?;let mut whole_languages=BTreeSet::new();for row in observed{cancelled(c)?;let cost=text.len()as u64+256;if *work<cost{return Err("E_RESOURCE: original owner correction source replay".into());}*work-=cost;let a=row["actualOriginalCorrectionLocalByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INPUT: original correction span")?;let b=row["actualOriginalCorrectionLocalByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INPUT: original correction span")?;let part=text.get(a..b).filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: original correction source span changed")?;let language=row["actualOriginalCorrectionLanguage"].as_str().filter(|v|(2..=3).contains(&v.len())&&v.bytes().all(|b|b.is_ascii_lowercase())&&*v!="und").ok_or("E_INTEGRITY: original acquired correction language")?;if row["actualCorrectionSourceSha256"]!=hash(part.as_bytes())||!row["actualRetainedCorrectionRevisionDigest"].as_str().is_some_and(valid_hash){return Err("E_INTEGRITY: original correction language source receipt changed".into());}if a==0&&b==text.len(){whole_languages.insert(language.to_owned());}}
 let mut exact_prior=BTreeSet::new();for reference in receipt["actualSameConversationOriginalOwnerTurnPins"].as_array().into_iter().flatten(){cancelled(c)?;let id=reference["priorOriginalOwnerTurnId"].as_str().ok_or("E_INTEGRITY: prior original owner turn identity")?;let Some((prior_index,prior))=turns[..ordinal].iter().enumerate().find(|(_,r)|r["id"]==id&&r["role"]=="user")else{continue;};let Some(previous)=prior["text"].as_str()else{continue;};if *work<previous.len()as u64{return Err("E_RESOURCE: prior owner correction source replay".into());}*work-=previous.len()as u64;let identity=&prior["actualOriginalOwnerSourceIdentity"];let sha=hash(previous.as_bytes());if reference["priorOriginalOwnerTextSha256"]==sha&&identity["schema"]=="asterion.control.native-original-owner-source-identity/1"&&identity["actualOriginalOwnerTextSha256"]==sha&&identity["actualOriginalOwnerSource"]==reference["originalNativeOwnerSource"]&&identity["originalIdentityOnly"]==true&&identity["meaningOrAnswerCorrectnessEstablished"]==false&&identity["externalEffectsAuthorized"]==false{exact_prior.insert(prior_index);}}
 Ok(Some((whole_languages.first().filter(|_|whole_languages.len()==1).cloned(),exact_prior.into_iter().collect())))
}
/// Preserve explicitly retained earlier owner context even across a long
/// conversation. All content is exact selected original turns; any omitted
/// middle material is marked, never fabricated. Already retained history is
/// not duplicated. Admission remains bounded by the current prefix grant.
fn correction_prefix(turns:&[Value],history:&[String],history_ordinals:&[usize],earlier:&[usize],prefix_limit:usize)->(String,usize,usize){
 let mut earlier_sections=Vec::<String>::new();let mut represented=earlier.iter().filter(|i|history_ordinals.contains(i)).count();let mut deferred=0usize;let mut earlier_bytes=0usize;let boundary="\n[earlier-original-conversation-context]\n";let gap="\n[omitted-intervening-conversation-context]\n";let marker="\n[owner-language]\n";
 for &index in earlier{if history_ordinals.contains(&index){continue;}let Some(turn)=turns.get(index)else{deferred+=1;continue;};let Some(text)=turn["text"].as_str()else{deferred+=1;continue;};let line=section("user",text);let following=turns.get(index+1).filter(|r|r["role"]=="assistant"&&!history_ordinals.contains(&(index+1))).and_then(|r|r["text"].as_str()).map(|t|section("assistant",t));let available=prefix_limit.saturating_sub(boundary.len()+gap.len()+marker.len()).saturating_sub(earlier_bytes);
  if line.len()>available/2{deferred+=1;continue;}earlier_bytes+=line.len();earlier_sections.push(line);represented+=1;if let Some(answer)=following{if answer.len()<=available/2-line_len_safe(&earlier_sections){earlier_bytes+=answer.len();earlier_sections.push(answer);}}
 }
 if earlier_sections.is_empty(){return (history.concat()+marker,represented,deferred);}
 let remaining=prefix_limit.saturating_sub(boundary.len()+gap.len()+marker.len()+earlier_bytes);let mut recent_bytes=0usize;let mut start=history.len();for i in(0..history.len()).rev(){if recent_bytes.saturating_add(history[i].len())>remaining{break;}recent_bytes+=history[i].len();start=i;}let prefix=format!("{boundary}{}{gap}{}{marker}",earlier_sections.concat(),history[start..].concat());let lost_recent=earlier.iter().filter(|i|history_ordinals[..start].contains(i)).count();(prefix,represented.saturating_sub(lost_recent),deferred+lost_recent)
}
fn line_len_safe(rows:&[String])->usize{rows.last().map(String::len).unwrap_or(0)}
fn source_partition(source:&str,seed:&str,selected:&BTreeMap<String,String>)->Result<usize>{
 if let Some(p)=selected.get(source){return Ok(match p.as_str(){"train"=>0,"selection"=>1,_=>2});}
 if !selected.is_empty(){return Err("E_INPUT: explicit source partitions require every source group".into());}
 let h=hash(format!("{seed}:{source}").as_bytes());let bucket=u64::from_str_radix(&h[..8],16).map_err(|_|"E_INTEGRITY: source partition digest")?%100;
 Ok(if bucket<80{0}else if bucket<90{1}else{2})
}
/// Exact original context is useful across source groups in the same
/// partition. Reserve repeated target/context content for its highest
/// independent partition rather than deleting every observation, while
/// never allowing reserved target or context content into fit.
fn disjoint_context_rows(rows:Vec<Example>,seed:&str,selected:&BTreeMap<String,String>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Example>,usize,usize)>{
 let mut partitions=BTreeMap::<String,usize>::new();let mut reserved=BTreeMap::<String,usize>::new();
 let mut extent=0u64;for row in &rows{cancelled(c)?;
  if !partitions.contains_key(&row.source){partitions.insert(row.source.clone(),source_partition(&row.source,seed,selected)?);extent=extent.saturating_add(row.source.len()as u64+128);}
  let partition=partitions[&row.source];
  for text in std::iter::once(row.text.as_str()).chain(row.has_original_context().then_some(row.prefix.as_str())){
   let charge=text.len()as u64+128;if charge>*work{return Err("E_RESOURCE: original source overlap index work".into());}*work-=charge;
   let key=hash(text.as_bytes());if !reserved.contains_key(&key){extent=extent.saturating_add(160);}
   if extent>memory/4{return Err("E_RESOURCE: original source overlap index memory".into());}
   reserved.entry(key).and_modify(|p|*p=(*p).max(partition)).or_insert(partition);
  }
 }
 let mut retained=Vec::new();let mut overlap=0usize;let mut duplicates=0usize;let mut seen=BTreeSet::new();
 for row in rows{cancelled(c)?;let part=partitions[&row.source];let target=hash(row.text.as_bytes());let prefix=hash(row.prefix.as_bytes());
  let charge=(row.text.len()+row.prefix.len())as u64+128;if charge>*work{return Err("E_RESOURCE: exact original overlap retention work".into());}*work-=charge;
  if reserved.get(&target).is_some_and(|p|*p>part)||row.has_original_context()&&reserved.get(&prefix).is_some_and(|p|*p>part){overlap+=1;continue;}
  // Exact repeated content is not independent contextual evidence.
  // Distinct authentic contexts for the same target remain useful.
  let annotation=if row.structural_roles.is_empty(){String::new()}else{let bytes=serde_json::to_vec(&row.structural_roles).map_err(|e|e.to_string())?;let cost=bytes.len()as u64;if cost>*work{return Err("E_RESOURCE: original annotation identity work".into());}*work-=cost;hash(&bytes)};
  let key=(part,row.language.clone(),prefix,target,annotation);
  if !seen.insert(key){duplicates+=1;continue;}
  extent=extent.saturating_add(352+row.language.len()as u64);if extent>memory/3{return Err("E_RESOURCE: original context identity index memory".into());}
  retained.push(row);
 }
 Ok((retained,overlap,duplicates))
}
#[derive(Clone,Default)]
struct OriginalTurnLanguage{language:String,qualified:bool,mixed:bool,deferred:bool,segments:Vec<(usize,usize,String)>}
/// Versioned original per-turn language acquisition. A conversation's
/// declared language is not evidence that each subsequent owner correction,
/// new request or reviewed response uses it. No synthetic translation,
/// candidate-generated answer, or neighboring turn substitutes for the
/// actual bytes. Native language evidence remains a routing hypothesis.
fn original_turn_language(text:&str,memory:u64,work:&mut u64,cache:&mut BTreeMap<String,OriginalTurnLanguage>,cache_resident:&mut u64,collect_segments:bool,c:&AtomicBool)->Result<OriginalTurnLanguage>{
 let pin=hash(text.as_bytes());if let Some(row)=cache.get(&pin){return Ok(row.clone());}
 let mut out=OriginalTurnLanguage{language:"und".into(),..OriginalTurnLanguage::default()};
 if text.trim().is_empty(){return Ok(out);}
 let minimum=crate::language_id_runtime::minimum_memory()?;
 if memory<minimum{out.deferred=true;return Ok(out);}
 let mut at=0usize;let mut candidates=BTreeSet::<String>::new();let mut unresolved=false;
 // A long original turn uses renewable UTF-8 bounded source spans under
 // the identifier's physical invocation contract; neither text nor future
 // contextual source is removed from the actual training row.
 while at<text.len(){
   cancelled(c)?;
   let mut end=at.saturating_add(65_536).min(text.len());while !text.is_char_boundary(end){end-=1;}
   if end<=at{out.deferred=true;return Ok(out);}
   if end<text.len(){if let Some(last)=text[at..end].rfind(['\n',' ']){if last>=((end-at)/2){end=at+last+1;}}}
   let span=&text[at..end];if !span.trim().is_empty(){
     let cost=(span.len()as u64).saturating_mul(32).saturating_add(1024);
     if cost>*work{out.deferred=true;return Ok(out);}*work-=cost;
     match crate::language_id_runtime::identify(span,memory){
       Ok(receipt)=>{
        let language=receipt["language"].as_str().or_else(||receipt["bestCandidate"].as_str());
        if receipt["sourceEvidenceQualified"]==true&&receipt["relativeSourceEvidenceQualified"]==true{
            if let Some(language)=language.filter(|v|!v.is_empty()&&*v!="und"){candidates.insert(language.to_owned());}else{unresolved=true;}
        }else{unresolved=true;}
       },
       Err(e) if e.starts_with("E_RESOURCE")=>{out.deferred=true;return Ok(out);},
       Err(e)=>return Err(e),
     }
   }at=end;
 }
 // The dominant language of a complete turn need not be the language
 // of every independently identifiable sentence. Reuse the native
 // learned original boundary component to check real code switching.
 // Exact source bytes and preceding context remain one intact training
 // target, even when its language exposure is intrinsically mixed.
 if text.len()<=65_536&&text.chars().filter(|ch|matches!(ch,'.'|'?'|'!'|'。'|'？'|'！'|'\n')).take(2).count()>=2{
   let boundary_memory=memory.saturating_sub(minimum);
   if let Ok(boundary)=crate::embedded_boundary::model(boundary_memory){
    let cost=(text.len()as u64).saturating_mul(8).saturating_add(512);
    if *work<cost{out.deferred=true;}else{
     *work-=cost;
     let segments=crate::boundary::segments(boundary,text,c)?;
     let sentences=segments.iter().filter(|v|v["kind"]=="sentence-hypothesis"&&v["originalText"].as_str().is_some_and(|s|s.chars().any(char::is_alphanumeric))).collect::<Vec<_>>();
     if sentences.len()>1{
      let mut local=BTreeSet::<String>::new();let mut language_spans=Vec::new();
      for row in sentences{
        cancelled(c)?;
        let Some(span)=row["byteSpan"].as_array().filter(|v|v.len()==2)else{unresolved=true;continue;};
        let Some((a,b))=span[0].as_u64().zip(span[1].as_u64()).and_then(|(a,b)|usize::try_from(a).ok().zip(usize::try_from(b).ok()))else{unresolved=true;continue;};
        let Some(literal)=text.get(a..b).filter(|v|row["originalText"]==*v)else{unresolved=true;continue;};
        let cost=(literal.len() as u64).saturating_mul(32).saturating_add(1024);
        if cost>*work{out.deferred=true;break;}*work-=cost;
        let mut observed="und".to_owned();
        match crate::language_id_runtime::identify(literal,memory){
          Ok(evidence)if evidence["sourceEvidenceQualified"]==true&&evidence["relativeSourceEvidenceQualified"]==true=>{
           if let Some(language)=evidence["language"].as_str().filter(|v|!v.is_empty()&&*v!="und"){local.insert(language.to_owned());observed=language.to_owned();}
          },
          Ok(_)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{out.deferred=true;break;},Err(e)=>return Err(e),
        }
        if collect_segments{language_spans.push((a,b,observed));}
      }
      if local.len()>1{
       candidates.extend(local);
       // Multiple independently identified original source languages,
       // with exact byte coverage. Never split a source sentence at a
       // guessed foreign word or discard punctuation/whitespace.
       if collect_segments&&!out.deferred{language_spans.sort_by_key(|r|(r.0,r.1));let mut end=0usize;let mut parts:Vec<(usize,usize,String)>=Vec::new();let mut valid=true;let n=language_spans.len();
        for(i,(a,b,lang))in language_spans.into_iter().enumerate(){if a<end||b<=a||text.get(end..a).is_none_or(|v|!v.chars().all(char::is_whitespace)){valid=false;break;}let next=if i+1==n{if text.get(b..).is_none_or(|v|!v.chars().all(char::is_whitespace)){valid=false;break;}text.len()}else{b};
         if let Some(last)=parts.last_mut().filter(|r|r.2==lang){last.1=next;}else{parts.push((end,next,lang));}end=next;
        }if valid&&end==text.len()&&parts.len()>1{out.segments=parts;}
       }
      }
      else if let Some(language)=local.first(){if !candidates.is_empty()&&!candidates.contains(language){unresolved=true;}}
     }
    }
   }else{out.deferred=true;}
 }
 if candidates.len()>1{out.language="mul".into();out.mixed=true;}
 else if !unresolved&&candidates.len()==1{out.language=candidates.into_iter().next().unwrap();out.qualified=true;}
 // Cache immutable content evidence only, not a resourcerefusal; unknown
 // but complete language measurements are genuine acquisition outcomes.
 let record_extent=256u64.saturating_add(out.segments.iter().map(|(_,_,l)|96u64.saturating_add(l.len()as u64)).fold(0u64,u64::saturating_add));
 if !out.deferred&&(if collect_segments{cache_resident.saturating_add(record_extent)<memory/16}else{(cache.len()as u64).saturating_mul(256)<memory/16}){cache.insert(pin,out.clone());*cache_resident=cache_resident.saturating_add(record_extent);}
 Ok(out)
}
/// Keep profile-7 rows intact. New profile-8 mixed turns use real
/// contiguous language-qualified source spans in the same source group and
/// partition. The original role marker and *already uttered* within-turn
/// prefix are preserved in both conditional and context-ablated views.
/// No artificial EOS or future source text enters an earlier span.
fn emit_mixed_turn(rows:&mut Vec<Example>,base:Example,language:&OriginalTurnLanguage,profile:u64,memory:u64,receipt_bytes:&mut u64,work:&mut u64,counts:&mut BTreeMap<String,u64>,deferred:&mut u64)->Result<()>{
 if profile<8||!language.mixed||language.segments.len()<2{rows.push(base);return Ok(());}
 let marker=if base.prefix.ends_with("\n[owner-language]\n"){"\n[owner-language]\n"}else if base.prefix.ends_with("\n[assistant]\n"){"\n[assistant]\n"}else{rows.push(base);return Ok(());};
 let role_start=base.prefix.len()-marker.len();let base_bytes=base.prefix.len()as u64+base.text.len()as u64+256;
 let mut required=0u64;for(a,b,_)in &language.segments{if base.text.get(*a..*b).is_none()||*a>=*b{return Err("E_INTEGRITY: exact mixed original turn span".into());}required=required.saturating_add(base.prefix.len()as u64+*b as u64+384);}
 let extra=required.saturating_sub(base_bytes);
 if receipt_bytes.saturating_add(extra)>memory/4||required>*work{*deferred=deferred.saturating_add(1);rows.push(base);return Ok(());}
 *receipt_bytes=receipt_bytes.saturating_add(extra);*work-=required;
 let kind=base.context_kind.strip_suffix("|matched-current-role-baseline/1").unwrap_or(&base.context_kind);
 for (a,b,lang)in &language.segments{
  let mut prefix=base.prefix.clone();prefix.push_str(&base.text[..*a]);let text=base.text[*a..*b].to_owned();let mut context_kind=format!("{kind}|mixed-original-turn-span/1|matched-current-role-baseline/1");if *b!=base.text.len(){context_kind.push_str(crate::causal_sequence::NONTERMINAL_SOURCE_CUT);}
  // The byte extent and exact current role boundary are source record
  // metadata, never token labels supplied by the solving model.
  let record=format!("{}#mixed-turn-span:{}-{}:{}",base.record,a,b,role_start);
  *counts.entry(lang.clone()).or_default()+=1;
  rows.push(Example{source:base.source.clone(),record,language:lang.clone(),prefix,text,structural_roles:vec![],context_kind});
 }Ok(())
}
pub fn construct(q:&Value,c:&AtomicBool)->Result<Value>{
 let sources=q["sources"].as_array().ok_or("E_INPUT: admitted original sources")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(0);let mut work=q["grant"]["work"].as_u64().unwrap_or(0);let chunk=q["documentChunkBytes"].as_u64().unwrap_or(8192).clamp(128,65536)as usize;let prefix_limit=q["conversationPrefixBytes"].as_u64().unwrap_or(16384).clamp(128,262144)as usize;let seed=q["partitionSeed"].as_str().unwrap_or("asterion-sequence-source-groups-v1");if sources.is_empty()||sources.len()>memory as usize/256{return Err("E_RESOURCE: source corpus has no records or exceeds grant".into());}
 let contextual_profile=q["contextualDocumentSourceProfile"].as_u64().unwrap_or(1);if !matches!(contextual_profile,1|2|3|4|5|6|7|8|9){return Err("E_INPUT: unsupported original contextual source construction profile".into());}let contextual_target=q["contextualTargetBytes"].as_u64().unwrap_or(1024).clamp(128,chunk as u64)as usize;let contextual_prefix=q["contextualPrefixBytes"].as_u64().unwrap_or(contextual_target as u64).clamp(128,prefix_limit as u64)as usize;
 let mut selected_partitions=BTreeMap::<String,String>::new();let mut rows=Vec::<Example>::new();let mut actual_groups=BTreeMap::<String,BTreeSet<String>>::new();let mut used=BTreeSet::<String>::new();let mut receipt_bytes=0u64;let mut skipped_nonassistant=0u64;let mut reviewed_assistant=0u64;let mut unreviewed_assistant=0u64;let mut rejected_assistant=0u64;let mut owner_language_targets=0u64;let mut actual_owner_correction_targets=0u64;let mut actual_same_conversation_correction_links=0u64;let mut actual_correction_reference_context_targets=0u64;let mut actual_correction_reference_context_deferred=0u64;let mut original_correction_languages=BTreeMap::<String,u64>::new();let mut contextual_document_targets=0u64;let mut original_annotated_words=0u64;let mut unaligned_annotated_words=0u64;
 let mut turn_language_cache=BTreeMap::<String,OriginalTurnLanguage>::new();let mut turn_language_cache_bytes=0u64;let mut language_qualified=0u64;let mut language_unknown=0u64;let mut language_mixed=0u64;let mut language_deferred=0u64;let mut correction_language_conflicts=0u64;let mut distinct_turn_target_languages=BTreeMap::<String,u64>::new();let mut mixed_language_context_targets=0u64;let mut exact_mixed_span_languages=BTreeMap::<String,u64>::new();let mut mixed_span_deferred=0u64;
 for source in sources{cancelled(c)?;let id=required(source,"sourceId")?;let group=required(source,"sourceGroup")?;let language=required(source,"language")?;if !used.insert(id.to_owned()){return Err("E_INPUT: duplicate original source identity".into());}actual_groups.entry(group.into()).or_default().insert(id.into());let kind=required(source,"kind")?;if let Some(partition)=source["partition"].as_str(){if !matches!(partition,"train"|"selection"|"heldout")||selected_partitions.get(group).is_some_and(|p|p!=partition){return Err("E_INPUT: conflicting explicit source group partitions".into());}selected_partitions.insert(group.into(),partition.into());}
  if kind=="document"{let text=required(source,"text")?;if work<text.len()as u64{return Err("E_RESOURCE: source corpus construction work".into());}work-=text.len()as u64;let segments=if contextual_profile>=3{contextual_text_v3(text,contextual_target,contextual_prefix)}else if contextual_profile==2{contextual_text(text,contextual_target,contextual_prefix).into_iter().map(|(p,t)|(p,t,"")).collect()}else{split_text(text,chunk).into_iter().map(|part|("",part,"")).collect()};let total_segments=segments.len();for(i,(prefix,part,kind))in segments.into_iter().enumerate(){cancelled(c)?;if work<prefix.len()as u64{return Err("E_RESOURCE: original document contextual source work".into());}work-=prefix.len()as u64;receipt_bytes=receipt_bytes.saturating_add(prefix.len()as u64+part.len()as u64+256);if receipt_bytes>memory/4{return Err("E_RESOURCE: constructed corpus storage".into());}if !prefix.is_empty(){contextual_document_targets+=1;}rows.push(Example{source:group.into(),record:format!("{id}#{i}"),language:language.into(),prefix:prefix.into(),text:part.into(),structural_roles:vec![],context_kind:if contextual_profile>=4&&i+1<total_segments{format!("{kind}{}",crate::causal_sequence::NONTERMINAL_SOURCE_CUT)}else{kind.into()}});}}
  else if kind=="annotated-conllu"{
   if contextual_profile<2||source["originalAnnotationAuthorized"]!=true{return Err("E_SCOPE: explicit original grammatical annotation admission required".into());}let text=required(source,"text")?;if source["originalAnnotationSha256"].as_str()!=Some(hash(text.as_bytes()).as_str()){return Err("E_INTEGRITY: original grammatical annotation bytes changed".into());}
   let annotated=crate::sequence_annotated_source::rows(id,group,language,text,contextual_prefix,contextual_profile>=3,contextual_profile>=4,contextual_profile>=5,&mut work,(memory/4).saturating_sub(receipt_bytes),c)?;original_annotated_words=original_annotated_words.saturating_add(annotated.original_words);unaligned_annotated_words=unaligned_annotated_words.saturating_add(annotated.unaligned_words);
   for row in annotated.rows{let role_bytes=row.structural_roles.iter().map(|r|r.original_text.len()as u64+r.role.len()as u64+64).fold(0u64,u64::saturating_add);receipt_bytes=receipt_bytes.saturating_add(row.text.len()as u64+row.prefix.len()as u64+role_bytes+256);if receipt_bytes>memory/4{return Err("E_RESOURCE: constructed original annotated corpus storage".into());}if !row.prefix.is_empty(){contextual_document_targets+=1;}rows.push(row);}
  }
  else if kind=="conversation"{let turns=source["turns"].as_array().ok_or("E_INPUT: actual conversation turns")?;let reviews=reviewed_targets(source,turns,&mut work,c)?;let mut history=Vec::<String>::new();let mut history_ordinals=Vec::<usize>::new();let mut history_languages=Vec::<String>::new();let mut history_bytes=0usize;let mut turn_ids=BTreeSet::new();for (ordinal,turn) in turns.iter().enumerate(){cancelled(c)?;let turn_id=required(turn,"id")?;let role=required(turn,"role")?;let text=required(turn,"text")?;if !matches!(role,"user"|"assistant"|"system"|"tool")||!turn_ids.insert(turn_id){return Err("E_INPUT: original conversation identity or role".into());}let cost=text.len()as u64+history_bytes as u64;if work<cost{return Err("E_RESOURCE: conversation corpus work".into());}work-=cost;
    let original_correction=if contextual_profile>=3&&role=="user"&&source["ownerLanguageStructureAuthorized"]==true{owner_correction_language(turn,turns,ordinal,text,&mut work,c)?}else{None};
    let mut current_language=if contextual_profile>=7&&matches!(role,"user"|"assistant"){original_turn_language(text,memory/2,&mut work,&mut turn_language_cache,&mut turn_language_cache_bytes,contextual_profile>=8,c)?}else{OriginalTurnLanguage{language:language.into(),..OriginalTurnLanguage::default()}};
    if contextual_profile>=7{
      if let Some((Some(explicit),_))=&original_correction{
        if current_language.qualified&&current_language.language!=*explicit{current_language.language="und".into();current_language.qualified=false;correction_language_conflicts+=1;}
        else if !current_language.mixed{current_language.language=explicit.clone();current_language.qualified=true;}
      }
      if matches!(role,"user"|"assistant"){
       if current_language.qualified{language_qualified+=1;}else if current_language.mixed{language_mixed+=1;}else{language_unknown+=1;}
       if current_language.deferred{language_deferred+=1;}
      }
    }
    let source_language=&current_language.language;
    let mixed_context=|lang:&str|contextual_profile>=7&&lang!="und"&&lang!="mul"&&history_languages.iter().any(|previous|previous!="und"&&previous!="mul"&&previous!=lang);
    if role=="assistant"&&!history.is_empty()&&reviews.get(turn_id)==Some(&true){reviewed_assistant+=1;let prefix=history.concat()+"\n[assistant]\n";receipt_bytes=receipt_bytes.saturating_add(prefix.len()as u64+text.len()as u64+256);if receipt_bytes>memory/4{return Err("E_RESOURCE: conversation corpus storage".into());}if contextual_profile>=7{*distinct_turn_target_languages.entry(source_language.clone()).or_default()+=1;if mixed_context(source_language){mixed_language_context_targets+=1;}}
    // Profile 9 derives the actual preceding history/current owner boundary
    // from the authenticated original turn array and retained turn ordinals.
    // Older corpus profiles are unchanged, so previously fitted source
    // ledgers remain exactly reconstructible after upgrading Control.
    let mut record=format!("{id}#{turn_id}");let mut context_kind=if contextual_profile>=5{"reviewed-conversation-continuation|matched-current-role-baseline/1".to_owned()}else if contextual_profile>=3{"reviewed-conversation-continuation".into()}else{String::new()};
    if contextual_profile>=9&&history.len()>1&&history_ordinals.last().and_then(|i|turns.get(*i)).is_some_and(|t|t["role"]=="user"){
     let current=history.last().expect("retained original owner turn");let at=history_bytes.saturating_sub(current.len());if at>0&&prefix.get(at..).is_some_and(|v|v.starts_with(current.as_str())&&v.ends_with("\n[assistant]\n")){record.push_str(&format!("#original-history-boundary:{at}"));context_kind=context_kind.replace("|matched-current-role-baseline/1","|original-history-current-boundary/1|matched-current-role-baseline/1");}
    }
    emit_mixed_turn(&mut rows,Example{source:group.into(),record,language:source_language.clone(),prefix,text:text.into(),structural_roles:vec![],context_kind},&current_language,contextual_profile,memory,&mut receipt_bytes,&mut work,&mut exact_mixed_span_languages,&mut mixed_span_deferred)?;}else if role=="user"&&source["ownerLanguageStructureAuthorized"]==true{
    // An owner-selected original utterance is language evidence, not proof
    // of an assistant response or a new world fact. A separate role marker
    // preserves that distinction in the actual causal training sequence.
    let target_language=if contextual_profile>=7{source_language.as_str()}else{original_correction.as_ref().and_then(|(language,_)|language.as_deref()).unwrap_or(if original_correction.is_some(){"und"}else{language})};if let Some((_,links))=&original_correction{actual_owner_correction_targets+=1;actual_same_conversation_correction_links=actual_same_conversation_correction_links.saturating_add(links.len()as u64);*original_correction_languages.entry(target_language.into()).or_default()+=1;}
    let (prefix,represented,deferred)=if let Some((_,links))=&original_correction{correction_prefix(turns,&history,&history_ordinals,links,prefix_limit)}else{(history.concat()+"\n[owner-language]\n",0,0)};actual_correction_reference_context_targets=actual_correction_reference_context_targets.saturating_add(represented as u64);actual_correction_reference_context_deferred=actual_correction_reference_context_deferred.saturating_add(deferred as u64);receipt_bytes=receipt_bytes.saturating_add(prefix.len()as u64+text.len()as u64+256);if receipt_bytes>memory/4{return Err("E_RESOURCE: conversation language source storage".into());}
    if contextual_profile>=7{*distinct_turn_target_languages.entry(target_language.into()).or_default()+=1;if mixed_context(target_language){mixed_language_context_targets+=1;}}
    emit_mixed_turn(&mut rows,Example{source:group.into(),record:format!("{id}#owner-language:{turn_id}"),language:target_language.into(),prefix,text:text.into(),structural_roles:vec![],context_kind:if contextual_profile>=3{let kind=if original_correction.is_some(){if represented>0{"owner-explicit-correction-with-exact-prior-owner-context"}else{"owner-explicit-correction-in-context"}}else{"owner-utterance-in-context"};if contextual_profile>=5{format!("{kind}|matched-current-role-baseline/1")}else{kind.into()}}else{String::new()}},&current_language,contextual_profile,memory,&mut receipt_bytes,&mut work,&mut exact_mixed_span_languages,&mut mixed_span_deferred)?;owner_language_targets+=1;
   }else if role=="assistant"{if reviews.get(turn_id)==Some(&false){rejected_assistant+=1;}else{unreviewed_assistant+=1;}}else{skipped_nonassistant+=1;}let current=section(role,text);if current.len()>prefix_limit{history.clear();history_ordinals.clear();history_languages.clear();history_bytes=0;}else{while history_bytes+current.len()>prefix_limit&&!history.is_empty(){history_bytes-=history.remove(0).len();history_ordinals.remove(0);history_languages.remove(0);}history_bytes+=current.len();history.push(current);history_ordinals.push(ordinal);history_languages.push(if contextual_profile>=7&&!current_language.qualified{"und".into()}else{current_language.language});}}}
  else{return Err("E_INPUT: source kind must be document, explicitly annotated-conllu or conversation".into());}
 }
 // Omit exact repeated target text crossing source-group boundaries; nothing
 // can move between fit/selection/held by duplication of another record.
 let (rows,dropped,duplicates)=if contextual_profile>=5{disjoint_context_rows(rows,seed,&selected_partitions,&mut work,memory.saturating_sub(receipt_bytes),c)?}else{let mut owners=BTreeMap::<String,BTreeSet<String>>::new();for r in &rows{owners.entry(hash(r.text.as_bytes())).or_default().insert(r.source.clone());}let before=rows.len();rows.retain(|r|owners.get(&hash(r.text.as_bytes())).is_some_and(|x|x.len()==1));let dropped=before-rows.len();let mut seen=BTreeSet::new();rows.retain(|r|seen.insert((r.source.clone(),hash(r.prefix.as_bytes()),hash(r.text.as_bytes()))));let duplicates=before-dropped-rows.len();(rows,dropped,duplicates)};
 let mut train=vec![];let mut selection=vec![];let mut heldout=vec![];let mut groups=[BTreeSet::new(),BTreeSet::new(),BTreeSet::new()];let mut languages=[BTreeMap::<String,usize>::new(),BTreeMap::new(),BTreeMap::new()];for r in rows{cancelled(c)?;let i=source_partition(&r.source,seed,&selected_partitions)?;groups[i].insert(r.source.clone());*languages[i].entry(r.language.clone()).or_default()+=1;match i{0=>train.push(r),1=>selection.push(r),_=>heldout.push(r)}}
 let original_history_boundaries=[&train,&selection,&heldout].map(|rows|rows.iter().filter(|r|r.context_kind.contains("|original-history-current-boundary/1|")).count());
 if contextual_profile>=6{let order_work=(train.len()as u64).saturating_mul(256);if order_work>work{return Err("E_RESOURCE: original source-context curriculum order".into());}work-=order_work;train=contextual_multilingual_order(train);}else if contextual_profile>=2{train=multilingual_order(train);}let contextual_counts=[&train,&selection,&heldout].map(|partition|{let mut counts=BTreeMap::<String,[u64;4]>::new();for row in partition{let entry=counts.entry(row.language.clone()).or_default();entry[0]+=1;entry[3]=entry[3].saturating_add(row.structural_roles.len()as u64);if row.has_original_context(){entry[1]+=1;entry[2]=entry[2].saturating_add(row.text.len()as u64);}}counts});let context_kinds=[&train,&selection,&heldout].map(|partition|{let mut counts=BTreeMap::<String,BTreeMap<String,u64>>::new();for row in partition{if !row.context_kind.is_empty(){*counts.entry(row.language.clone()).or_default().entry(row.context_kind.clone()).or_default()+=1;}}counts});let context_groups=[&train,&selection,&heldout].map(|partition|{let mut counts=BTreeMap::<String,BTreeMap<String,BTreeSet<&str>>>::new();for row in partition{counts.entry(row.language.clone()).or_default().entry(crate::causal_sequence::source_curriculum::context_kind(row)).or_default().insert(row.source.as_str());}counts.into_iter().map(|(language,kinds)|(language,kinds.into_iter().map(|(kind,sources)|(kind,sources.len())).collect::<BTreeMap<_,_>>())).collect::<BTreeMap<_,_>>()});let fit_role_labels=train.iter().flat_map(|r|r.structural_roles.iter().map(|role|role.role.clone())).collect::<BTreeSet<_>>();let coverage=!train.is_empty()&&!selection.is_empty()&&!heldout.is_empty();let mut result=json!({"schema":"asterion.control.owned-sequence-corpus/1","train":train,"selection":selection,"heldout":heldout,"sourceGroupCounts":groups.iter().map(BTreeSet::len).collect::<Vec<_>>(),"languageRowCounts":languages,"contextualDocumentSourceProfile":contextual_profile,"actualOriginalContextualDocumentTargets":contextual_document_targets,"actualOriginalAnnotatedWordOccurrencesBeforeDedup":original_annotated_words,"actualOriginalAnnotatedUnalignableWordOccurrences":unaligned_annotated_words,"actualLanguagePartitionExposure":contextual_counts,"actualOriginalNonterminalStorageCutRowsByPartition":([&train,&selection,&heldout].map(|p|p.iter().filter(|r|!r.original_terminal_target()).count())),"actualOriginalContextKindCountsByLanguageAndPartition":context_kinds,"actualIndependentOriginalContextSourceGroupsByLanguageAndPartition":context_groups,"withinOriginalSourceContextIsNotConversationCompetence":true,"actualOriginalFitStructuralRoleLabels":fit_role_labels,"languageExposureFields":["originalTargetRows","originalContextualTargetRows","originalContextualTargetUtf8Bytes","exactOriginalStructuralRoleTargets"],"trainingObservationOrder":if contextual_profile>=6{"deterministic language, original context provenance and source group interleaving without replacement"}else if contextual_profile>=2{"deterministic language and source queue interleaving without replacement"}else{"original source order"},"sourceIdentityGroups":actual_groups,"partitionSeed":seed,"partitionRule":if contextual_profile>=5{"source-group partition preserved; exact overlapping content reserved in strongest independent partition, duplicate complete contexts counted once"}else if selected_partitions.is_empty(){"80/10/10 by stable source-group hash; exact repeated targets crossing groups omitted"}else{"owner-selected source-group partitions; exact repeated targets crossing groups omitted"},"duplicateTargetsAcrossGroupsOmitted":dropped,"sameGroupRepeatedRowsOmitted":if contextual_profile>=5{0}else{duplicates},"actualDuplicateExactContextAndAnnotationRowsOmitted":if contextual_profile>=5{duplicates}else{0},"actualMatchedCurrentRoleBaseline":contextual_profile>=5,"actualAnnotationIndependentOriginalContextSegmentation":contextual_profile>=5,"nonAssistantOrContextOnlyTurns":skipped_nonassistant,"independentPartitionsPresent":coverage,"sourceGroupDisjoint":true,"originalTextOnly":true,"conversationAssistantTargetsOnly":owner_language_targets==0,"conversationRequiresExactOwnerReview":true,"actualOwnerLanguageTargets":owner_language_targets,"actualOwnerSourceCorrectionLanguageTargetsBeforeDedup":actual_owner_correction_targets,"actualSameConversationOriginalOwnerCorrectionReferenceLinks":actual_same_conversation_correction_links,"actualOriginalOwnerCorrectionReferencesRetainedInContext":actual_correction_reference_context_targets,"actualOriginalOwnerCorrectionReferencesDeferredByContextExtent":actual_correction_reference_context_deferred,"actualOriginalOwnerCorrectionTargetLanguageCounts":original_correction_languages,"ownerCorrectionTargetsNotAssistantCorrectnessOrIndependentCompetence":true,"ownerLanguageTargetsAreNotAssistantResponseQualification":true,"corroboratedAssistantTargets":reviewed_assistant,"unreviewedAssistantContextOnly":unreviewed_assistant,"correctedOrRejectedAssistantContextOnly":rejected_assistant,"externalModel":false,"candidateActivated":false,"remainingWork":work});
 if contextual_profile>=7{result["actualOriginalPerTurnMultilingualContextAcquisition"]=json!({"actualQualifiedOriginalConversationTurns":language_qualified,"actualUnresolvedOriginalConversationTurnLanguages":language_unknown,"actualObservedMixedLanguageTurns":language_mixed,"actualDeferredOriginalLanguageEvidence":language_deferred,"actualOriginalCorrectionLanguageEvidenceConflicts":correction_language_conflicts,"actualOriginalTargetLanguageCountsBeforeDedup":distinct_turn_target_languages, "actualMixedPriorLanguageContextTargetsBeforeDedup":mixed_language_context_targets,"actualOriginalConversationSourceGroupsAndPartitionsPreserved":true,"actualUnresolvedLanguagesNotCreditedToDeclaredConversationLanguage":true,"nativeSourceLanguageEvidenceNotConversationCompetence":true,"externalEffectsAuthorized":false});}
 if contextual_profile>=8{result["actualOriginalPerTurnMultilingualContextAcquisition"]["actualOriginalMixedTurnSpanTargetLanguageCountsBeforeDedup"]=json!(exact_mixed_span_languages);result["actualOriginalPerTurnMultilingualContextAcquisition"]["actualMixedTurnSpanSourceConstructionDeferred"]=json!(mixed_span_deferred);result["actualOriginalPerTurnMultilingualContextAcquisition"]["actualOriginalMixedTurnSpanProfile"]=json!(true);}
 if contextual_profile>=9{result["actualOriginalReviewedHistoryBoundaryAcquisition"]=json!({"actualBoundariesFromOriginalTurnOrdinals":true,"actualOriginalTrainingRows":original_history_boundaries[0],"actualOriginalSelectionRows":original_history_boundaries[1],"actualOriginalReservedRows":original_history_boundaries[2],"actualExistingProfilesPreserved":true,"actualUnreviewedAssistantAnswersAdmitted":false});}
 Ok(result)
}
#[cfg(test)]mod tests{
 use super::*;
 fn turn(id:&str,role:&str,text:&str)->Value{json!({"id":id,"role":role,"text":text})}
 fn review(disposition:&str)->Value{json!({"targetTurnId":"a","reviewTurnId":"r","targetTextSha256":hash(b"Answer."),"reviewTextSha256":hash(b"My review."),"disposition":disposition})}
 fn request(reviews:Vec<Value>)->Value{json!({"grant":{"memoryBytes":1048576,"work":1048576},"sources":[{"sourceId":"one","sourceGroup":"chat-one","partition":"train","kind":"conversation","language":"en","turns":[turn("q","user","Question?"),turn("a","assistant","Answer."),turn("r","user","My review.")],"turnOutcomes":reviews}]})}
 #[test]fn reviewed_original_conversation_history_boundary_preserves_old_corpus_profile(){
  let c=AtomicBool::new(false);let mut r=request(vec![review("corroborated")]);r["grant"]=json!({"memoryBytes":128<<20,"work":50_000_000});r["sources"][0]["turns"]=json!([turn("q0","user","The original instrument is stored in the cabinet."),turn("a0","assistant","I understand the storage location."),turn("q","user","What was the location?"),turn("a","assistant","Answer."),turn("r","user","My review.")]);r["contextualDocumentSourceProfile"]=json!(8);let previous=construct(&r,&c).unwrap();r["contextualDocumentSourceProfile"]=json!(9);let current=construct(&r,&c).unwrap();let a=&previous["train"][0];let b=&current["train"][0];assert_eq!(a["text"],b["text"]);assert_eq!(a["prefix"],b["prefix"]);assert!(a["record"].as_str().is_some_and(|x|!x.contains("#original-history-boundary:")));let prefix=b["prefix"].as_str().unwrap();let record=b["record"].as_str().unwrap();let pos=record.rsplit_once("#original-history-boundary:").unwrap().1.split('#').next().unwrap().parse::<usize>().unwrap();assert_eq!(&prefix[pos..],"\n[user]\nWhat was the location?\n\n[assistant]\n");assert_eq!(current["actualOriginalReviewedHistoryBoundaryAcquisition"]["actualOriginalTrainingRows"],1);assert_eq!(current["unreviewedAssistantContextOnly"],1);
 }
 #[test]fn target_requires_exact_review_and_negative_veto(){let c=AtomicBool::new(false);let raw=construct(&request(vec![]),&c).unwrap();assert_eq!(raw["train"],json!([]));assert_eq!(raw["unreviewedAssistantContextOnly"],1);let ok=construct(&request(vec![review("corroborated")]),&c).unwrap();assert_eq!(ok["train"][0]["text"],"Answer.");let no=construct(&request(vec![review("corroborated"),review("corrected")]),&c).unwrap();assert_eq!(no["train"],json!([]));assert_eq!(no["correctedOrRejectedAssistantContextOnly"],1);}
 #[test]fn review_digest_and_owner_order_are_pinned(){let c=AtomicBool::new(false);let mut r=request(vec![review("corroborated")]);r["sources"][0]["turns"][2]["text"]=json!("Different");assert!(construct(&r,&c).is_err());let mut r=request(vec![review("corroborated")]);r["sources"][0]["turns"].as_array_mut().unwrap().swap(1,2);assert!(construct(&r,&c).is_err());}
}
