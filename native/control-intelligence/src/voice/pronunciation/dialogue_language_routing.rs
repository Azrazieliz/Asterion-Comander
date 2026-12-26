//! Exact source-language routing for a spoken canonical dialogue response.
//! Uses the owned calibrated language source model, not an external voice or
//! guessed text rewrite. Unqualified evidence retains explicit base language.
use super::{Language,PronunciationPlan,SourceSpeechLanguageRoute,plan_mixed};
use control_language_structure::{language_id_runtime,multilingual_pack};
use serde_json::{json,Value};
use std::collections::BTreeMap;
const MAX_IDENTIFICATIONS:usize=160;
#[derive(Clone)]struct Span{start:usize,end:usize,language:Language,evidence:Value,basis:&'static str}
struct Router<'a>{text:&'a str,base:Language,memory:u64,evidence:BTreeMap<(usize,usize),Value>,work:usize}
impl<'a> Router<'a>{
 fn identify(&mut self,a:usize,z:usize)->Result<Value,String>{
    if let Some(value)=self.evidence.get(&(a,z)){return Ok(value.clone());}
    let source=&self.text[a..z];if self.work>=MAX_IDENTIFICATIONS||source.chars().filter(|c|c.is_alphabetic()).count()<3{return Ok(Value::Null);}
    self.work+=1;let observed=language_id_runtime::identify(source,self.memory)?;self.evidence.insert((a,z),observed.clone());Ok(observed)
 }
 fn selected(value:&Value)->Option<Language>{if value["sourceEvidenceQualified"]!=true{return None;}Language::parse(value["language"].as_str()?).ok()}
 fn plan(&mut self,a:usize,z:usize,depth:usize,out:&mut Vec<Span>)->Result<(),String>{
    let source=&self.text[a..z];let whole=self.identify(a,z)?;let chosen=Self::selected(&whole);
    // Candidate segmentation is supported by original word boundaries and
    // original finite spellings, not the desired answer or a target language.
    let boundaries=source.char_indices().filter_map(|(i,c)|if i>0&&c.is_whitespace()&&source[..i].chars().next_back().is_some_and(|p|!p.is_whitespace()) {Some(a+i)}else{None}).collect::<Vec<_>>();
    let competing=depth<3&&boundaries.len()>=3&&chosen.is_some()&&multilingual_pack::lexical_language_candidates(source).iter().any(|tag|Some(*tag)!=chosen.map(Language::tag));
    if depth<3&&boundaries.len()>=3&&self.work+6<MAX_IDENTIFICATIONS&&(chosen.is_none()||competing){
        let count=boundaries.len();let mut alternatives=vec![];
        let mut cuts=[boundaries[count/3],boundaries[count/2],boundaries[count*2/3]];cuts.sort_unstable();
        for (i,p) in cuts.iter().copied().enumerate(){if i>0&&cuts[i-1]==p{continue;}
            let left=self.identify(a,p)?;let right=self.identify(p,z)?;
            if let (Some(x),Some(y))=(Self::selected(&left),Self::selected(&right)){if x!=y{alternatives.push((p,x,y));}}
        }
        // If alternative split positions imply conflicting language order,
        // preserve the original coarse/default language rather than guessing.
        if let Some(&(p,x,y))=alternatives.first(){if alternatives.iter().all(|(_,a,b)|*a==x&&*b==y){
            // Among mutually consistent splits, retain the strongest minimum
            // calibrated source margin; both spans already passed membership.
            let mut best=p;let mut score=f64::NEG_INFINITY;
            for (p,_,_) in alternatives{let l=self.identify(a,p)?;let r=self.identify(p,z)?;let m=l["sourceEvidenceMargin"].as_f64().unwrap_or(0.).min(r["sourceEvidenceMargin"].as_f64().unwrap_or(0.));if m>score{score=m;best=p;}}
            self.plan(a,best,depth+1,out)?;self.plan(best,z,depth+1,out)?;return Ok(());
        }}
    }
    let (language,basis)=match chosen{Some(l)=>(l,"calibrated-owned-original-language-source"),None=>(self.base,"explicit-dialogue-language-retained-source-alternative-unresolved")};
    out.push(Span{start:a,end:z,language,evidence:whole,basis});Ok(())
 }
}
fn clause_boundaries(text:&str)->Vec<(usize,usize)>{
 let mut rows=vec![];let mut start=0;let chars=text.char_indices().collect::<Vec<_>>();
 for (i,(at,c)) in chars.iter().copied().enumerate(){
    let numeric=c=='.'&&i>0&&chars[i-1].1.is_ascii_digit()&&chars.get(i+1).is_some_and(|(_,n)|n.is_ascii_digit());
    if !numeric&&matches!(c,'.'|'?'|'!'|'。'|'？'|'！'|';'|'；'|'\n'){
        let end=at+c.len_utf8();if !text[start..end].trim().is_empty(){rows.push((start,end));start=end;}
    }
 }
 if start<text.len(){if !text[start..].trim().is_empty(){rows.push((start,text.len()));}else if let Some(last)=rows.last_mut(){last.1=text.len();}}
 rows
}
pub(crate) fn plan_dialogue_reply(text:&str,base:Language,allow_approximate:bool,memory:u64)->Result<PronunciationPlan,String>{
 let mut router=Router{text,base,memory,evidence:BTreeMap::new(),work:0};let mut spans=vec![];
 if memory<language_id_runtime::minimum_memory()?{return super::plan_with_policy(text,base,allow_approximate);}
 for(a,z) in clause_boundaries(text){router.plan(a,z,0,&mut spans)?;}
 if spans.is_empty(){return super::plan_with_policy(text,base,allow_approximate);}
 let segments=spans.iter().map(|s|(text[s.start..s.end].to_owned(),s.language)).collect::<Vec<_>>();
 let mut plan=plan_mixed(&segments,allow_approximate)?;
 if plan.original_text!=text{return Err("E_INTEGRITY: original canonical dialogue speech bytes changed".into());}
 plan.language_selection="canonical-dialogue-original-source-span-routing".into();
 plan.source_language_routes=spans.into_iter().map(|s|SourceSpeechLanguageRoute{source_start_byte:s.start,source_end_byte:s.end,selected_language:s.language,route_basis:s.basis.into(),native_source_language_evidence:if s.evidence.is_null(){json!({"sourceEvidenceQualified":false,"unresolved":true})}else{s.evidence}}).collect();
 Ok(plan)
}
