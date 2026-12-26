//! Learned distributional representations from original dependency contexts.
//! Similarity is a retrieval signal, not a declaration of synonymous meaning.
//! Vocabulary and concept coordinates grow from evidence rather than a fixed
//! list of supported user goals.
use super::{feature,hash,Corpus,Result,cancelled};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,HashMap},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct SemanticSpace{pub schema:String,pub revision:String,pub dimensions:usize,pub lexemes:BTreeMap<String,Vec<i16>>,pub forms:BTreeMap<String,Vec<(String,u32)>>,pub subwords:BTreeMap<u64,Vec<i16>>,pub provenance:Value}
fn normalize(values:&[f64])->Vec<i16>{let norm=values.iter().map(|x|x*x).sum::<f64>().sqrt();if norm<=f64::EPSILON{return vec![0;values.len()];}values.iter().map(|x|(x/norm*30000.).round().clamp(-30000.,30000.)as i16).collect()}
fn grams(word:&str)->Vec<u64>{let text=format!("^{word}$");let chars=text.chars().collect::<Vec<_>>();let mut out=vec![];for n in 2..=chars.len().min(5){for part in chars.windows(n){let s=part.iter().collect::<String>();out.push(feature(&["semantic-subword",&s]));}}out.sort_unstable();out.dedup();out}
fn projection(vector:&mut[f64],context:u64,weight:f64){
    // Sparse signed projection of observed dependency-context identities.
    // Each dimension can represent arbitrarily many evidence-grounded contexts;
    // no word or capability is assigned a predetermined output coordinate.
    let mut x=context;for _ in 0..4{x^=x>>12;x^=x<<25;x^=x>>27;let h=x.wrapping_mul(2685821657736338717);let i=(h as usize)%vector.len();vector[i]+=if h>>63==0{weight}else{-weight};}
}
fn lemma(word:&super::Word)->String{if word.lemma.is_empty()||word.lemma=="_"{word.form.to_lowercase()}else{word.lemma.to_lowercase()}}
pub fn learn_space(fit:&Corpus,dimensions:usize,source:Value,c:&AtomicBool)->Result<SemanticSpace>{
    if fit.sentences.is_empty()||dimensions==0{return Err("E_SEMANTIC: actual original corpus and positive representational capacity required".into());}
    let mut counts=BTreeMap::<String,u64>::new();let mut forms=BTreeMap::<String,BTreeMap<String,u32>>::new();let mut total=0u64;
    for sentence in &fit.sentences{cancelled(c)?;for word in &sentence.words{let key=lemma(word);*counts.entry(key.clone()).or_default()+=1;let count=forms.entry(word.form.to_lowercase()).or_default().entry(key).or_default();*count=count.saturating_add(1);total+=1;}}
    let mut features=HashMap::<String,Vec<f64>>::new();
    let weight=|context:&str|((total as f64+1.)/(counts.get(context).copied().unwrap_or(0)as f64+1.)).ln().max(1.);
    for sentence in &fit.sentences{cancelled(c)?;let keys=sentence.words.iter().map(lemma).collect::<Vec<_>>();
        for (i,word) in sentence.words.iter().enumerate(){let key=&keys[i];let vector=features.entry(key.clone()).or_insert_with(||vec![0.;dimensions]);
            // Lexically learned distribution across actual grammatical roles,
            // not a table equating different concepts or guessing truth.
            if word.head>0{let head=&keys[word.head-1];projection(vector,feature(&["governor",&word.relation,head]),weight(head));projection(vector,feature(&["governor-word",head]),weight(head)*0.5);}
            for d in [-2isize,-1,1,2]{if let Some(other)=i.checked_add_signed(d).and_then(|n|keys.get(n)){projection(vector,feature(&["neighbor",other]),weight(other)/(d.unsigned_abs()as f64));}}
            let coarse=word.tag.split('|').next().unwrap_or("");projection(vector,feature(&["grammatical-profile",coarse]),1.);
        }
        for(i,word)in sentence.words.iter().enumerate(){if word.head>0{let head=&keys[word.head-1];let child=&keys[i];let vector=features.entry(head.clone()).or_insert_with(||vec![0.;dimensions]);projection(vector,feature(&["dependent",&word.relation,child]),weight(child));projection(vector,feature(&["dependent-word",child]),weight(child)*0.5);}}
    }
    let lexemes=features.into_iter().map(|(key,value)|(key,normalize(&value))).collect::<BTreeMap<_,_>>();
    let mut subword_sum=HashMap::<u64,Vec<f64>>::new();for(key,vector)in &lexemes{cancelled(c)?;for id in grams(key){let entry=subword_sum.entry(id).or_insert_with(||vec![0.;dimensions]);for(j,&v)in vector.iter().enumerate(){entry[j]+=f64::from(v);}}}
    let subwords=subword_sum.into_iter().map(|(id,values)|(id,normalize(&values))).collect::<BTreeMap<_,_>>();
    let forms=forms.into_iter().map(|(form,lemmas)|{let mut choices=lemmas.into_iter().collect::<Vec<_>>();choices.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(&b.0)));(form,choices)}).collect();
    let mut model=SemanticSpace{schema:"asterion.control.distributional-concepts/1".into(),revision:String::new(),dimensions,lexemes,forms,subwords,provenance:json!({"originalSource":source,"sourceSentences":fit.sentences.len(),"sourceTokens":total,"semanticTruthQualified":false,"method":"dependency-conditioned context projection and learned subword backoff","heldOutParametersUpdated":false})};
    model.revision=hash(&serde_json::to_vec(&model).map_err(|e|e.to_string())?);Ok(model)
}
impl SemanticSpace{
    pub fn lemmas(&self,surface:&str)->Vec<String>{let word=surface.to_lowercase();self.forms.get(&word).map(|rows|rows.iter().map(|(v,_)|v.clone()).collect()).unwrap_or_else(||self.lexemes.contains_key(&word).then_some(vec![word]).unwrap_or_default())}
    pub fn representation(&self,surface:&str)->Option<Vec<i16>>{
        let word=surface.to_lowercase();let mut values=vec![0.;self.dimensions];let mut available=false;
        if let Some(choices)=self.forms.get(&word){for(key,count)in choices{if let Some(vector)=self.lexemes.get(key){available=true;let w=f64::from(*count).sqrt();for(i,v)in vector.iter().enumerate(){values[i]+=f64::from(*v)*w;}}}}else if let Some(vector)=self.lexemes.get(&word){return Some(vector.clone());}
        if !available{for id in grams(&word){if let Some(vector)=self.subwords.get(&id){available=true;for(i,v)in vector.iter().enumerate(){values[i]+=f64::from(*v);}}}}
        available.then(||normalize(&values))
    }
    /// Recover a local semantic representation for an unseen or ambiguous
    /// surface from its actual parsed dependency context. These are the same
    /// signed context coordinates used during source learning. No new word
    /// equivalence or facts are installed and no persistent weights change.
    pub fn contextual_representation(&self,surface:&str,pos:&str,governor:Option<(&str,&str)>,dependents:&[(&str,&str)],neighbors:&[(&str,usize)])->Option<Vec<i16>>{
        let base=self.representation(surface);
        let lemmas=self.lemmas(surface);
        if lemmas.len()==1{return base;}
        if self.dimensions==0{return base;}
        let mut local=vec![0.;self.dimensions];let mut observations=0usize;
        let representative=|w:&str|self.lemmas(w).into_iter().next().unwrap_or_else(||w.to_lowercase());
        if let Some((word,relation))=governor{let key=representative(word);projection(&mut local,feature(&["governor",relation,&key]),1.);projection(&mut local,feature(&["governor-word",&key]),0.5);observations+=1;}
        for (word,relation) in dependents{let key=representative(word);projection(&mut local,feature(&["dependent",relation,&key]),1.);projection(&mut local,feature(&["dependent-word",&key]),0.5);observations+=1;}
        for (word,distance) in neighbors{let key=representative(word);projection(&mut local,feature(&["neighbor",&key]),1./(*distance).max(1)as f64);observations+=1;}
        if observations<2{return base;}
        if !pos.is_empty(){projection(&mut local,feature(&["grammatical-profile",pos]),0.5);}
        let context=normalize(&local);
        if !context.iter().any(|&v|v!=0){return base;}
        // A known lexical form retains its learned prior. For a completely
        // unseen form, its spelling alone need not determine its semantics.
        if lemmas.is_empty(){if let Some(prior)=base{return Some(normalize(&prior.iter().zip(&context).map(|(&a,&b)|0.5*f64::from(a)+0.5*f64::from(b)).collect::<Vec<_>>()));}return Some(context);}
        let mut mixture=vec![0.;self.dimensions];let mut total=0.;
        let Some(choices)=self.forms.get(&surface.to_lowercase())else{return base;};
        for (key,count) in choices{if let Some(vector)=self.lexemes.get(key){let agreement=vector.iter().zip(&context).map(|(&a,&b)|f64::from(a)*f64::from(b)).sum::<f64>()/900_000_000.;let weight=f64::from(*count).sqrt()*(2.*agreement.clamp(-1.,1.)).exp();for(i,&v)in vector.iter().enumerate(){mixture[i]+=weight*f64::from(v);}total+=weight;}}
        if total<=f64::EPSILON{return base;}Some(normalize(&mixture))
    }
    pub fn similarity(&self,a:&str,b:&str)->Option<f64>{
        if a.eq_ignore_ascii_case(b){return Some(1.);}let la=self.lemmas(a);let lb=self.lemmas(b);if la.iter().any(|a|lb.contains(a)){return Some(1.);}
        let av=self.representation(a)?;let bv=self.representation(b)?;let mut dot=0f64;let mut an=0f64;let mut bn=0f64;
        for(&x,&y)in av.iter().zip(&bv){let x=f64::from(x);let y=f64::from(y);dot+=x*y;an+=x*x;bn+=y*y;}
        if an==0.||bn==0.{None}else{Some((dot/(an*bn).sqrt()).clamp(-1.,1.))}
    }
}
