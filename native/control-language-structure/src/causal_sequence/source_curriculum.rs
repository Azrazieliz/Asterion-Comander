//! Fit-only allocation of numerical learning across the actual original
//! source families and kinds of context. A large unrelated source must not
//! exhaust all useful numerical work before a rare contextual observation.
//! Nothing here creates a target, a source family or a held observation.
use super::*;

pub(crate) fn context_kind(r:&Example)->String{
 if !r.has_original_context(){return "source-without-original-preceding-context".into();}
 let kind=r.context_kind.strip_suffix(NONTERMINAL_SOURCE_CUT).unwrap_or(&r.context_kind);
 let kind=kind.strip_suffix("|matched-current-role-baseline/1").unwrap_or(kind);
 if kind.is_empty(){"unspecified-original-preceding-context".into()}else{kind.into()}
}
#[derive(Clone,Serialize,Deserialize)]struct Source{targets:u64,rows:u64}
#[derive(Clone,Serialize,Deserialize)]pub(super) struct Plan{
 source_digest:String,profile:String,groups:BTreeMap<String,BTreeMap<String,BTreeMap<String,Source>>>,
 weights:BTreeMap<String,BTreeMap<String,BTreeMap<String,f64>>>,
}
impl Plan{
 pub(super) fn resident_bytes(&self)->u64{self.groups.iter().map(|(language,kinds)|language.len()as u64+256+kinds.iter().map(|(kind,sources)|kind.len()as u64+256+(sources.len()as u64).saturating_mul(512)).fold(0u64,u64::saturating_add)).fold(0u64,u64::saturating_add)}
 pub(super) fn acquire(rows:&[Example],source_digest:&str,encoder:&indexed_tokenizer::Encoder<'_>,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Self>{
  let mut extent=0u64;
  let mut groups=BTreeMap::<String,BTreeMap<String,BTreeMap<String,Source>>>::new();
  for r in rows{cancelled(c)?;take_work(work,encoder.work_extent(r.text.len()).saturating_add(r.source.len()as u64+r.context_kind.len()as u64+256))?;let n=encoder.encode(&r.text).len()as u64+u64::from(r.original_terminal_target());if n==0{return Err("E_INTEGRITY: empty original numerical target extent".into());}
   let source=hash(r.source.as_bytes());let kind=context_kind(r);if groups.get(&r.language).and_then(|k|k.get(&kind)).is_none_or(|g|!g.contains_key(&source)){extent=extent.saturating_add(1024+r.language.len()as u64+kind.len()as u64);if extent>memory{return Err("E_RESOURCE: native fit-only source/context curriculum inventory".into());}}
   let v=groups.entry(r.language.clone()).or_default().entry(kind).or_default().entry(source).or_insert(Source{targets:0,rows:0});v.targets=v.targets.checked_add(n).ok_or("E_RESOURCE: source curriculum target count")?;v.rows=v.rows.checked_add(1).ok_or("E_RESOURCE: source curriculum row count")?;
  }
  let weights=Self::derive(&groups)?;Ok(Self{source_digest:source_digest.into(),profile:"source-context-effective-exposure/1".into(),groups,weights})
 }
 fn derive(groups:&BTreeMap<String,BTreeMap<String,BTreeMap<String,Source>>>)->Result<BTreeMap<String,BTreeMap<String,BTreeMap<String,f64>>>>{
  let mut all=BTreeMap::new();for(language,kinds)in groups{let raw_total=kinds.values().flat_map(|s|s.values()).map(|r|r.targets as f64).sum::<f64>();
   // Square-root weighting shares the language's existing total update
   // budget among source groups and context types without treating one
   // rare observation as strong as a large independent original corpus.
   // The mixture retains half of empirical source frequency, so ordinary
   // local language and rare discourse *both* continue receiving gradient.
   let kind_mass=|s:&BTreeMap<String,Source>|s.values().map(|r|r.targets as f64).sum::<f64>().sqrt();let total_mass=kinds.values().map(kind_mass).sum::<f64>();
   if !raw_total.is_finite()||raw_total<=0.||!total_mass.is_finite()||total_mass<=0.{return Err("E_NUMERIC: original curriculum exposure mass".into());}
   let mut scoped=BTreeMap::new();for(kind,sources)in kinds{let source_mass=sources.values().map(|r|(r.targets as f64).sqrt()).sum::<f64>();if !source_mass.is_finite()||source_mass<=0.{return Err("E_NUMERIC: original source-group exposure mass".into());}
    let mut group_weights=BTreeMap::new();for(source,v)in sources{if v.targets==0||v.rows==0{return Err("E_INTEGRITY: empty curriculum source group".into());}let weight=0.5+0.5*raw_total*(kind_mass(sources)/total_mass)*((v.targets as f64).sqrt()/source_mass)/v.targets as f64;if !weight.is_finite()||weight<0.5{return Err("E_NUMERIC: original source curriculum contribution".into());}group_weights.insert(source.clone(),weight);}
    scoped.insert(kind.clone(),group_weights);
   }all.insert(language.clone(),scoped);
  }Ok(all)
 }
 pub(super) fn valid(&self,digest:&str)->bool{
  if self.source_digest!=digest||self.profile!="source-context-effective-exposure/1"||self.groups.is_empty(){return false;}
  let Ok(expected)=Self::derive(&self.groups)else{return false;};if expected.len()!=self.weights.len(){return false;}
  for(language,kinds)in expected{let Some(other)=self.weights.get(&language)else{return false;};if kinds.len()!=other.len(){return false;}
   for(kind,sources)in kinds{let Some(actual)=other.get(&kind)else{return false;};if sources.len()!=actual.len(){return false;}
    for(source,w)in sources{if actual.get(&source).is_none_or(|v|!v.is_finite()||(*v-w).abs()>1e-12*w.max(1.)){return false;}}
   }
  }true
 }
 pub(super) fn language_counts(&self)->BTreeMap<String,u64>{self.groups.iter().map(|(language,kinds)|(language.clone(),kinds.values().flat_map(|sources|sources.values()).map(|v|v.targets).fold(0u64,u64::saturating_add))).collect()}
 pub(super) fn reconcile(&mut self)->Result<()>{self.weights=Self::derive(&self.groups)?;Ok(())}
 pub(super) fn matches_counts(&self,counts:&BTreeMap<String,u64>)->bool{counts.len()==self.groups.len()&&self.groups.iter().all(|(language,kinds)|counts.get(language)==Some(&kinds.values().flat_map(|sources|sources.values()).map(|v|v.targets).fold(0u64,u64::saturating_add)))}
 pub(super) fn weight(&self,r:&Example)->Result<f64>{self.weights.get(&r.language).and_then(|k|k.get(&context_kind(r))).and_then(|g|g.get(&hash(r.source.as_bytes()))).copied().ok_or_else(||"E_INTEGRITY: exact original context curriculum row group unavailable".into())}
 /// The same globally scaled reference keeps all language and context
 /// proportions exact while ensuring even the rarest target fits within
 /// the existing physical/numerical span admission policy.
 pub(super) fn stable_reference(&self,reference:f64,counts:&BTreeMap<String,u64>,lr:f32)->f64{
  self.weights.iter().fold(reference,|v,(language,kinds)|{let peak=kinds.values().flat_map(|w|w.values().copied()).fold(1f64,f64::max);v.min(counts[language]as f64*0.1/(f64::from(lr)*peak))})
 }
 pub(super) fn report(&self)->Value{let rows=self.groups.iter().map(|(language,kinds)|json!({"language":language,"actualOriginalContextCohorts":kinds.iter().map(|(kind,sources)|json!({"contextKind":kind,"actualOriginalSourceGroups":sources.len(),"actualOriginalTargetRows":sources.values().map(|v|v.rows).sum::<u64>(),"actualOriginalEncodedTargets":sources.values().map(|v|v.targets).sum::<u64>(),"actualRelativeTargetContribution":sources.iter().map(|(source,v)|v.targets as f64*self.weights[language][kind][source]).sum::<f64>()})).collect::<Vec<_>>()})).collect::<Vec<_>>();json!({"schema":"asterion.control.source-context-effective-exposure/1","exactOriginalFitDigest":self.source_digest,"actualOriginalLanguageContextCohorts":rows,"originalTargetsRepeatedOrSynthesized":false,"independentSelectionOrHeldSourcesConsulted":false,"noContextCoverageInferredFromOtherLanguage":true})}
}
