//! Original form/lemma transductions from a locally acquired lexical space.
//! Learn reusable edits from many different original lemmas; do not encode
//! exceptions or declare a previously unseen surface independently verified.
use super::{semantic::SemanticSpace,Result,cancelled};
use std::{collections::{BTreeMap,BTreeSet},sync::{Arc,OnceLock,atomic::AtomicBool}};
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct Edit{suffix:bool,removed:String,added:String,context:String}
#[derive(Clone,Debug)]
struct Support{lemmas:BTreeSet<String>,count:u64}
#[derive(Clone,Debug,Default)]
pub struct Morphology{rules:BTreeMap<(bool,String),Vec<(Edit,u64,u64)>>}
fn prefix(a:&[char],b:&[char])->usize{a.iter().zip(b).take_while(|(a,b)|a==b).count()}
fn chars(v:&[char])->String{v.iter().collect()}
impl Morphology{
    pub fn from_space(space:&SemanticSpace,c:&AtomicBool)->Result<Self>{
        let mut edits=BTreeMap::<Edit,Support>::new();
        for(form,rows)in &space.forms{cancelled(c)?;
            let original=form.chars().collect::<Vec<_>>();if original.len()<2{continue;}
            for(lemma,count)in rows{let target=lemma.chars().collect::<Vec<_>>();if original==target||target.len()<2{continue;}
                for suffix in [true,false]{
                    let(a,b)=if suffix{(original.clone(),target.clone())}else{(original.iter().rev().copied().collect(),target.iter().rev().copied().collect())};
                    let common=prefix(&a,&b);if common<2{continue;}
                    // The shared original stem is preserved. Generality
                    // comes from distinct witnessed stem identities, not
                    // a fixed list of English suffixes.
                    let removed=chars(&a[common..]);let added=chars(&b[common..]);
                    for context_length in 0..=common.min(3){
                        let edit=Edit{suffix,removed:removed.clone(),added:added.clone(),context:chars(&a[common-context_length..common])};
                        let support=edits.entry(edit).or_insert_with(||Support{lemmas:BTreeSet::new(),count:0});
                        support.lemmas.insert(lemma.clone());support.count=support.count.saturating_add(u64::from(*count));
                    }
                }
            }
        }
        let mut rules=BTreeMap::<(bool,String),Vec<(Edit,u64,u64)>>::new();
        for (rule,support)in edits.into_iter().filter(|(_,r)|r.lemmas.len()>=2){
            rules.entry((rule.suffix,rule.removed.clone())).or_default().push((rule,support.lemmas.len()as u64,support.count));
        }Ok(Self{rules})
    }
    /// Candidate must be an existing owner-acquired lemma, with an edit
    /// independently witnessed across multiple source lemmas. Returned
    /// evidence is a hypothesis; no word has been newly accepted.
    pub fn infer(&self,surface:&str,owned:&BTreeSet<String>,c:&AtomicBool)->Result<Vec<(String,u64,u64)>>{
        self.infer_with_membership(surface,|candidate|owned.contains(candidate),c)
    }
    /// Reuse an existing original lexical index directly instead of copying
    /// the entire vocabulary for each candidate surface.
    pub fn infer_with_membership(&self,surface:&str,contains:impl Fn(&str)->bool,c:&AtomicBool)->Result<Vec<(String,u64,u64)>>{
        let form=surface.to_lowercase();let original=form.chars().collect::<Vec<_>>();
        let mut result=BTreeMap::<String,(u64,u64,usize)>::new();
        for suffix in [true,false]{cancelled(c)?;
            let oriented=if suffix{original.clone()}else{original.iter().rev().copied().collect()};
            for common in 2..=oriented.len(){let removed=chars(&oriented[common..]);
                let Some(rules)=self.rules.get(&(suffix,removed))else{continue;};let stem=&oriented[..common];
                for(rule,diversity,count)in rules{let context=rule.context.chars().collect::<Vec<_>>();if !stem.ends_with(&context){continue;}
                    let mut candidate=stem.to_vec();candidate.extend(rule.added.chars());if !suffix{candidate.reverse();}
                    let candidate=chars(&candidate);if !contains(&candidate)||candidate==form{continue;}
                    let proposed=(*diversity,*count,context.len());let current=result.entry(candidate).or_insert(proposed);
                    if proposed>*current{*current=proposed;}
                }
            }
        }
        let mut rows=result.into_iter().map(|(value,(diversity,count,_))|(value,diversity,count)).collect::<Vec<_>>();
        rows.sort_by(|a,b|b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(&b.0)));Ok(rows)
    }
}

// One pinned native predecessor is normally used for every conversation.
// Keep a single immutable reusable component, not an unbounded cache
// keyed by arbitrary candidate model revisions.
static CACHED:OnceLock<(String,Arc<Morphology>)>=OnceLock::new();
pub fn required_bytes(space:&SemanticSpace)->u64{
    if CACHED.get().is_some_and(|(revision,_)|revision==&space.revision){return 65536;}
    // Fit only the reusable edit index from the already owned source pairs.
    // The transient distinct-stem sets are admitted separately.
    (space.forms.len()as u64).saturating_mul(2048).saturating_add(1<<20)
}
pub fn owned(space:&SemanticSpace,c:&AtomicBool)->Result<Arc<Morphology>>{
    if let Some((revision,model))=CACHED.get(){if revision==&space.revision{return Ok(model.clone());}}
    let built=Arc::new(Morphology::from_space(space,c)?);
    let _=CACHED.set((space.revision.clone(),built.clone()));Ok(built)
}
