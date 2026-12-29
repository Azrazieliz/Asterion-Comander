//! Learn an abstract conditional representation from actual frozen native
//! recurrent/attention states of original fitting sources. Unlike an exact
//! token suffix, a fitted latent partition can apply to new lexical history.
//! Only aggregated continuations with independent source-group support are
//! retained; raw original text, individual hidden vectors and held outcomes
//! never enter the resulting mechanism.
use super::*;
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
struct Axis{coordinate:usize,threshold_bits:u32}
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
struct Channel{axes:Vec<Axis>,depths:Vec<usize>}
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
struct Row{channel:usize,depth:usize,signature:u64,targets:Vec<(usize,u64)>,total:u64,groups:u64,information_gain_bits:u32}
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
pub(super) struct Latent{schema:String,source_digest:String,original_sample_manifest:String,width:usize,observed_targets:u64,observed_groups:u64,channels:Vec<Channel>,rows:Vec<Row>}
#[derive(Clone)]struct Sample{row:usize,end:usize}
struct Observation{group:usize,target:usize,state:Vec<f32>}
#[derive(Default)]struct Count{targets:BTreeMap<usize,u64>,total:u64,last:Option<usize>,groups:u64}
impl Count{fn add(&mut self,group:usize,target:usize){if self.last!=Some(group){self.last=Some(group);self.groups+=1;}*self.targets.entry(target).or_default()+=1;self.total+=1;}}
fn key(row:&Row)->(usize,usize,u64){(row.channel,row.depth,row.signature)}
fn signature(channel:&Channel,h:&[f32],depth:usize)->u64{channel.axes.iter().take(depth).enumerate().fold(0u64,|out,(i,a)|if h[a.coordinate]>=f32::from_bits(a.threshold_bits){out|(1u64<<i)}else{out})}
fn prefix_signature(signature:u64,depth:usize)->u64{if depth>=64{signature}else{signature&((1u64<<depth)-1)}}
fn hidden_cost(m:&Checkpoint)->u64{let d=m.config.width as u64;let n=m.config.context as u64;if m.config.attention_heads==0{d}else{2*d*d+n*d*4+n*m.config.attention_heads as u64*4}}
fn hash_ok(v:&str)->bool{v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())}
impl Latent{
 pub(super) fn resident_bytes(&self)->u64{self.channels.iter().map(|c|128+c.axes.capacity()as u64*16+c.depths.capacity()as u64*8).chain(self.rows.iter().map(|r|128+r.targets.capacity()as u64*16)).fold(1024,u64::saturating_add)}
 pub(super) fn valid(&self,m:&Checkpoint)->bool{
  self.schema=="asterion.control.source-learned-latent-context/1"&&self.source_digest==m.source_digest&&hash_ok(&self.original_sample_manifest)&&self.width==m.config.width&&self.observed_groups>=2&&self.observed_targets>=self.observed_groups&&!self.channels.is_empty()&&!self.rows.is_empty()&&
  self.channels.iter().all(|c|!c.axes.is_empty()&&c.axes.len()<=u64::BITS as usize&&c.axes.iter().all(|a|a.coordinate<self.width&&f32::from_bits(a.threshold_bits).is_finite())&&c.axes.iter().map(|a|a.coordinate).collect::<BTreeSet<_>>().len()==c.axes.len()&&!c.depths.is_empty()&&c.depths.windows(2).all(|p|p[0]<p[1])&&c.depths.iter().all(|&d|d>0&&d<=c.axes.len()))&&
  self.rows.windows(2).all(|p|key(&p[0])<key(&p[1]))&&self.rows.iter().all(|r|{
   let gain=f32::from_bits(r.information_gain_bits);
   self.channels.get(r.channel).is_some_and(|c|c.depths.contains(&r.depth))&&(r.depth==64||r.signature<(1u64<<r.depth))&&r.groups>=2&&r.groups<=r.total&&r.total<=self.observed_targets&&r.groups<=self.observed_groups&&gain.is_finite()&&gain>0.&&!r.targets.is_empty()&&r.targets.windows(2).all(|p|p[0].0<p[1].0)&&r.targets.iter().all(|&(i,n)|i<m.pieces.len()&&i!=BOS&&n>0)&&r.targets.iter().try_fold(0u64,|n,(_,c)|n.checked_add(*c))==Some(r.total)
  })
 }
 pub(super) fn work_extent(&self,v:usize)->u64{let levels=self.channels.iter().map(|c|c.depths.len()as u64).sum::<u64>();let axes=self.channels.iter().map(|c|c.axes.len()as u64).sum::<u64>();let deepest=self.channels.iter().map(|c|c.depths.len()as u64).max().unwrap_or(0);axes.saturating_mul(3).saturating_add(levels.saturating_mul(self.rows.len().max(1).ilog2()as u64+1)).saturating_add(deepest.saturating_mul(v as u64+8))}
 pub(super) fn summary(&self)->Value{json!({"actualLatentObservedFitTargets":self.observed_targets,"actualLatentIndependentSourceGroups":self.observed_groups,"actualLatentAdaptiveChannels":self.channels.len(),"actualLatentFeatureCoordinates":self.channels.iter().map(|c|c.axes.len()).sum::<usize>(),"actualRetainedLatentConditionalBuckets":self.rows.len(),"actualOriginalFrozenObservationManifestDigest":self.original_sample_manifest,"actualNumericalStateRepresentationUsed":true,"originalSourceTextAndIndividualStateVectorsRetained":false,"actualLatentGeneralizationIndependentlyQualified":false})}
 /// Evaluate only the strongest matching learned subspace. Reusing an
 /// observation across feature channels is not extra independent evidence.
 pub(super) fn distribution(&self,h:&[f32],v:usize)->Option<(Vec<f64>,f64)>{
  if h.len()!=self.width||h.iter().any(|x|!x.is_finite()){return None;}
  let mut best:Option<(usize,f64)>=None;
  for(i,c)in self.channels.iter().enumerate(){let mut strength=0.0f64;let full=signature(c,h,c.axes.len());
   for &d in &c.depths{let sig=prefix_signature(full,d);if let Ok(j)=self.rows.binary_search_by_key(&(i,d,sig),key){let row=&self.rows[j];let n=row.total as f64;let distinct=row.targets.len()as f64;let gain=f64::from(f32::from_bits(row.information_gain_bits));let evidence=n/(n+distinct)*(1.-1./row.groups as f64)*gain/(1.+gain);strength=strength.max(evidence);}}
   if strength>0.&&best.is_none_or(|(_,old)|strength>old){best=Some((i,strength));}
  }
  let(i,strength)=best?;let c=&self.channels[i];let mut distribution=vec![1./v as f64;v];let full=signature(c,h,c.axes.len());
  for &d in &c.depths{let sig=prefix_signature(full,d);if let Ok(j)=self.rows.binary_search_by_key(&(i,d,sig),key){let r=&self.rows[j];let distinct=r.targets.len()as f64;let n=r.total as f64;let escape=distinct/(distinct+n);for x in &mut distribution{*x*=escape;}for &(token,count)in &r.targets{distribution[token]+=count as f64/(distinct+n);}}}
  Some((distribution,strength))
 }
}
fn observe(m:&Checkpoint,encoded:&[(usize,usize,Vec<usize>,&str)],memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<(Vec<Observation>,String)>>{
 let d=m.config.width as u64;let observation_bytes=d.checked_mul(4).and_then(|v|v.checked_add(128)).ok_or("E_RESOURCE: native latent observation extent")?;
 let cache_bytes=d.saturating_mul(m.config.context as u64).saturating_mul(12).saturating_add(d.saturating_mul(m.config.depth as u64)*8).saturating_add(d*64);
 let Some(observation_budget)=memory.checked_sub(cache_bytes).map(|v|v/3)else{return Ok(None);};
 let recover_cost=attention_cache::Cache::consume_cost(m);let target_cost=hidden_cost(m).saturating_add(d*16);let per_token=recover_cost.saturating_add(target_cost).max(1);
 // Reserve the majority of the grant for actual replay; a separate
 // portion remains for source-derived feature statistics and buckets.
 let budget=*work/2;let mut remaining_steps=budget/per_token;let mut remaining_observations=observation_budget/observation_bytes;
 if remaining_observations<2||remaining_steps<2{return Ok(None);}
 let mut languages=BTreeMap::<&str,BTreeMap<usize,Vec<usize>>>::new();
 for(i,(group,start,ids,language))in encoded.iter().enumerate(){cancelled(c)?;if ids.len()>start.saturating_add(1){languages.entry(*language).or_default().entry(*group).or_default().push(i);}}
 for groups in languages.values_mut(){for ids in groups.values_mut(){ids.sort_by_key(|&i|(encoded[i].1==0,encoded[i].1,encoded[i].2.len(),i));}}
 let mut cohorts=languages.into_values().map(|groups|groups.into_values().collect::<Vec<_>>().into_iter()).collect::<Vec<_>>();
 let mut plan=Vec::<Sample>::new();let mut represented=BTreeSet::<usize>::new();
 // Seed independent source contexts across actual languages before
 // expanding any one component. A multilingual component is admitted only
 // once here; lexical or language frequency cannot masquerade as source
 // independence. No target continuation value selects its observation.
 loop{let mut progressed=false;for cohort in &mut cohorts{cancelled(c)?;if remaining_observations==0{break;}
   let Some(rows)=cohort.next()else{continue;};progressed=true;let chosen=rows.iter().copied().find(|&i|!represented.contains(&encoded[i].0)&&(encoded[i].1 as u64+1)<=remaining_steps);
   if let Some(i)=chosen{let end=encoded[i].1+1;remaining_steps-=end as u64;remaining_observations-=1;represented.insert(encoded[i].0);plan.push(Sample{row:i,end});}
  }if !progressed||remaining_observations==0||remaining_steps==0{break;}}

 if plan.len()<2{return Ok(None);}
 let mut open=plan.len()as u64;for sample in &mut plan{let full=encoded[sample.row].2.len()-1;let share=(remaining_steps/open.max(1)).min(remaining_observations/open.max(1));let extra=share.min((full-sample.end)as u64);sample.end+=extra as usize;remaining_steps-=extra;remaining_observations-=extra;open=open.saturating_sub(1);}
 plan.sort_by_key(|s|(encoded[s.row].0,s.row));
 let manifest=hash(&serde_json::to_vec(&json!([m.source_digest,plan.iter().map(|s|[s.row,s.end]).collect::<Vec<_>>()])).map_err(|e|e.to_string())?);
 let mut rows=Vec::new();for sample in plan{cancelled(c)?;let(group,start,ids,_)=&encoded[sample.row];let mut state=m.initial();let mut cache=attention_cache::Cache::new();
  for t in 0..sample.end{cancelled(c)?;take_work(work,recover_cost)?;state=m.step(ids[t],&state);cache.append(m,state.last().unwrap());if t<*start{continue;}
   take_work(work,target_cost)?;let h=cache.output(m,state.last().unwrap());if h.len()!=m.config.width||h.iter().any(|x|!x.is_finite()){return Err("E_NUMERIC: original latent frozen causal representation".into());}
   rows.push(Observation{group:*group,target:ids[t+1],state:h});
  }
 }
 Ok(Some((rows,manifest)))
}
pub(super) fn construct(m:&Checkpoint,encoded:&[(usize,usize,Vec<usize>,&str)],memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<Latent>>{
 let Some((observations,manifest))=observe(m,encoded,memory,work,c)?else{return Ok(None);};let n=observations.len();
 let independent=observations.iter().map(|r|r.group).collect::<BTreeSet<_>>().len();if n<2||independent<2{return Ok(None);}
 let observed_bytes=observations.iter().map(|r|r.state.capacity()as u64*4+128).fold(0u64,u64::saturating_add);
 let workspace=memory.saturating_sub(observed_bytes);let d=m.config.width;
 let mut mean=vec![0.0f64;d];let mut m2=vec![0.0f64;d];let mut global=BTreeMap::<usize,u64>::new();
 for(i,r)in observations.iter().enumerate(){cancelled(c)?;take_work(work,d as u64*4+1)?;let count=(i+1)as f64;for j in 0..d{let value=f64::from(r.state[j]);let delta=value-mean[j];mean[j]+=delta/count;m2[j]+=delta*(value-mean[j]);}*global.entry(r.target).or_default()+=1;}
 let mut features=(0..d).filter(|&j|m2[j].is_finite()&&m2[j]>f64::EPSILON).collect::<Vec<_>>();features.sort_by(|&a,&b|m2[b].total_cmp(&m2[a]).then(a.cmp(&b)));
 // Maximum signature precision is determined by the actual source sample
 // occupancy, not a feature vocabulary or a token-context ceiling.
 let bits=(n.max(2).ilog2()as usize).min(u64::BITS as usize).max(1);let mut channels=vec![];let mut rows=vec![];let mut retained=0u64;
 for chunk in features.chunks(bits){cancelled(c)?;let axes=chunk.iter().map(|&j|Axis{coordinate:j,threshold_bits:(mean[j]as f32).to_bits()}).collect::<Vec<_>>();
  let mut channel=Channel{axes,depths:vec![]};let mut depth=1usize;let index=channels.len();
  while depth<=channel.axes.len(){cancelled(c)?;let charge=(n as u64).saturating_mul(depth as u64+16);if charge>*work{break;}
   let mut counts=BTreeMap::<u64,Count>::new();let mut used=0u64;let mut complete=true;
   // Observations are traversed in original independent-component order;
   // repeated samples from one component increase counts, not independence.
   for r in &observations{take_work(work,depth as u64+16)?;let sig=signature(&channel,&r.state,depth);let extra=match counts.get(&sig){None=>160,Some(v)if !v.targets.contains_key(&r.target)=>48,_=>0};if retained.saturating_add(used).saturating_add(extra)>workspace.saturating_mul(3)/4{complete=false;break;}used+=extra;counts.entry(sig).or_default().add(r.group,r.target);}
   if !complete{break;}
   let mut proposed=vec![];let mut bytes=0u64;for(sig,count)in counts{if count.groups<2{continue;}
    // Fit-only conditional information gain over the same observed
    // target marginal. Mere recurrence is not a discriminating feature.
    let total=count.total as f64;let gain=count.targets.iter().map(|(target,nc)|{let p=*nc as f64/total;let marginal=global[target]as f64/n as f64;p*(p/marginal).ln()}).sum::<f64>();
    if !gain.is_finite()||gain<=0.||!(gain as f32).is_finite()||(gain as f32)<=0.{continue;}
    let r=Row{channel:index,depth,signature:sig,targets:count.targets.into_iter().collect(),total:count.total,groups:count.groups,information_gain_bits:(gain as f32).to_bits()};
    bytes=bytes.saturating_add(128+r.targets.capacity()as u64*16);proposed.push(r);
   }
   if retained.saturating_add(bytes)>workspace/3{break;}
   if !proposed.is_empty(){channel.depths.push(depth);retained+=bytes;rows.extend(proposed);}
   if depth==channel.axes.len(){break;}depth=depth.saturating_mul(2).min(channel.axes.len());
  }
  if !channel.depths.is_empty(){let charge=128+channel.axes.capacity()as u64*16+channel.depths.capacity()as u64*8;if retained.saturating_add(charge)>workspace/3{rows.retain(|r|r.channel!=index);break;}retained+=charge;channels.push(channel);}
  if *work<(n as u64).saturating_mul(17){break;}
 }
 if rows.is_empty(){return Ok(None);}rows.sort_by_key(key);
 let candidate=Latent{schema:"asterion.control.source-learned-latent-context/1".into(),source_digest:m.source_digest.clone(),original_sample_manifest:manifest,width:d,observed_targets:n as u64,observed_groups:independent as u64,channels,rows};
 if !candidate.valid(m){return Err("E_INTEGRITY: original native latent context expert".into());}Ok(Some(candidate))
}
