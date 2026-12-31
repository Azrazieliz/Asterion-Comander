//! Source-derived variable-order conditional language expert. The sparse
//! statistics are accumulated only from the original fitted corpus, retaining
//! a context only where distinct original source components support it.
//! It complements (not replaces) the numerical causal model, and every
//! integrated prediction can be compared with the same unmodified numerical
//! distribution before a candidate is qualified.
use super::*;
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
struct Row{context:Vec<usize>,targets:Vec<(usize,u64)>,total:u64,independent_sources:u64}
#[path="latent_context_expert.rs"] mod latent_context_expert;
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq)]
pub struct Expert{schema:String,source_digest:String,vocabulary_digest:String,base_checkpoint:String,rows:Vec<Row>,orders:Vec<usize>,fit_targets:u64,#[serde(default,skip_serializing_if="Option::is_none")]latent:Option<latent_context_expert::Latent>}
#[derive(Serialize)]pub(super) struct ExpertRef<'a>{schema:&'a str,source_digest:&'a str,vocabulary_digest:&'a str,base_checkpoint:&'a str,rows:&'a [Row],orders:&'a [usize],fit_targets:u64,#[serde(skip_serializing_if="Option::is_none")]latent:Option<&'a latent_context_expert::Latent>}
#[derive(Default)]
struct Count{targets:BTreeMap<usize,u64>,total:u64,last_source:Option<usize>,independent_sources:u64}
impl Count{
    fn add(&mut self,source:usize,target:usize){if self.last_source!=Some(source){self.last_source=Some(source);self.independent_sources+=1;}*self.targets.entry(target).or_default()+=1;self.total+=1;}
}
fn vocabulary_digest(m:&Checkpoint)->Result<String>{use sha2::{Digest,Sha256};struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,&(&m.pieces,&m.merges)).map_err(|e|e.to_string())?;Ok(format!("{:x}",sink.0.finalize()))}
fn root(parent:&mut[usize],mut i:usize)->usize{while parent[i]!=i{parent[i]=parent[parent[i]];i=parent[i];}i}
fn join(parent:&mut[usize],a:usize,b:usize){let a=root(parent,a);let b=root(parent,b);if a!=b{if a<b{parent[b]=a}else{parent[a]=b}}}
/// Reproduce the exact ordered source acquisition ledger. A cumulative
/// candidate hashes the previous source identity and each genuinely fresh
/// ordered cohort. A caller may present the actual retained cohorts, not
/// merely a set of familiar row IDs or an unrelated current training slice.
pub(super) fn exact_fit_ledger_matches(m:&Checkpoint,rows:&[Example],cohorts:Option<&Value>)->bool{
 if digest_rows(rows)==m.source_digest{return true;}
 let Some(cohorts)=cohorts.and_then(Value::as_array).filter(|r|!r.is_empty())else{return false;};
 let mut at=0usize;let mut combined=None::<String>;
 for cohort in cohorts{let Some(n)=cohort.as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0)else{return false;};let Some(end)=at.checked_add(n).filter(|v|*v<=rows.len())else{return false;};
  let pin=digest_rows(&rows[at..end]);combined=Some(match combined.take(){None=>pin,Some(prior)=>hash(format!("{prior}:{pin}").as_bytes())});at=end;
 }
 at==rows.len()&&combined.as_deref()==Some(m.source_digest.as_str())
}
fn complete_fit_components(m:&Checkpoint,rows:&[Example],cohorts:Option<&Value>)->Result<Vec<usize>>{
    if !m.source_inventory_complete||rows.is_empty(){return Err("E_SCOPE: complete original fitting source inventory required".into());}
    let mut ids=BTreeSet::new();let mut texts=BTreeSet::new();let mut parent=(0..rows.len()).collect::<Vec<_>>();let mut seen=BTreeMap::<(u8,String),usize>::new();
    for(i,row)in rows.iter().enumerate(){if row.source.is_empty()||row.text.is_empty(){return Err("E_INPUT: empty original source row".into());}
        let source=hash(row.source.as_bytes());let content=row.content_digest();let text=hash(row.text.as_bytes());ids.insert(source.clone());texts.insert(content.clone());texts.insert(text.clone());
        // The numerical fitting producer records exact original contextual
        // prefix digests as well as target and complete row identities. The
        // expert must reproduce that same inventory, otherwise all genuine
        // contextual studies are rejected while context-free ones survive.
        let prefix=row.has_original_context().then(||hash(row.prefix.as_bytes()));if let Some(prefix)=prefix.as_ref(){texts.insert(prefix.clone());}
        // Exact copied original rows and contextual histories, even across
        // differently named roots, do not count as independent evidence.
        // Equal responses under distinct actual preceding contexts are not
        // automatically the same occurrence: ordinary independent speakers
        // can genuinely answer "yes" or use another shared expression.
        // A context-free row has no separate source context to distinguish.
        let contextual=prefix.is_some();
        for key in [(0,source),(1,content)].into_iter().chain((!contextual).then_some((2,text))).chain(prefix.into_iter().map(|p|(3,p))){if let Some(&j)=seen.get(&key){join(&mut parent,i,j);}else{seen.insert(key,i);}}
    }
    if ids!=m.source_ids||texts!=m.source_text_digests||!exact_fit_ledger_matches(m,rows,cohorts){return Err("E_SCOPE: supplied fitting inputs do not reproduce the exact ordered complete original fit; cumulative fits need their retained ordered source ledger".into());}
    Ok((0..rows.len()).map(|i|root(&mut parent,i)).collect())
}
impl Expert{
    pub(super) fn resident_bytes(&self)->u64{self.rows.iter().map(|r|128u64.saturating_add(r.context.capacity()as u64*8).saturating_add(r.targets.capacity()as u64*16)).fold(1024,u64::saturating_add).saturating_add(self.latent.as_ref().map(latent_context_expert::Latent::resident_bytes).unwrap_or(0))}
    pub(super) fn view(&self,include_latent:bool)->ExpertRef<'_>{ExpertRef{schema:&self.schema,source_digest:&self.source_digest,vocabulary_digest:&self.vocabulary_digest,base_checkpoint:&self.base_checkpoint,rows:&self.rows,orders:&self.orders,fit_targets:self.fit_targets,latent:if include_latent{self.latent.as_ref()}else{None}}}
    pub(super) fn has_latent(&self)->bool{self.latent.is_some()}
    pub(super) fn discard_latent(&mut self)->bool{self.latent.take().is_some()}
    pub(super) fn max_order(&self)->usize{self.orders.last().copied().unwrap_or(0)}
    pub(super) fn valid(&self,m:&Checkpoint)->bool{
        self.schema=="asterion.control.source-sparse-context-expert/1"&&self.source_digest==m.source_digest&&self.base_checkpoint.len()==64&&self.base_checkpoint.bytes().all(|b|b.is_ascii_hexdigit())&&
        vocabulary_digest(m).is_ok_and(|d|d==self.vocabulary_digest)&&self.latent.as_ref().is_none_or(|v|v.valid(m))&&self.fit_targets>0&&self.orders.first()==Some(&0)&&self.orders.windows(2).all(|p|p[0]<p[1])&&self.max_order()<=m.config.context&&self.orders.len()>=2&&
        self.rows.windows(2).all(|p|p[0].context<p[1].context)&&self.rows.iter().all(|r|self.orders.binary_search(&r.context.len()).is_ok()&&r.context.iter().all(|&id|id<m.pieces.len()&&id!=EOS)&&
            r.total>0&&r.independent_sources>0&&r.independent_sources<=r.total&&(r.context.is_empty()||r.independent_sources>=2)&&!r.targets.is_empty()&&r.targets.windows(2).all(|p|p[0].0<p[1].0)&&
            r.targets.iter().all(|&(i,n)|i<m.pieces.len()&&i!=BOS&&n>0)&&r.targets.iter().try_fold(0u64,|sum,(_,n)|sum.checked_add(*n))==Some(r.total))
    }
    fn row(&self,context:&[usize])->Option<&Row>{self.rows.binary_search_by(|row|row.context.as_slice().cmp(context)).ok().map(|i|&self.rows[i])}
    pub(super) fn work_extent(&self,v:usize)->u64{(v as u64).saturating_mul(self.orders.len()as u64+3+v.max(1).ilog2()as u64).saturating_add((self.orders.len()as u64).saturating_mul((self.rows.len().max(1).ilog2()as u64+1).saturating_mul(self.max_order()as u64+2))).saturating_add(self.latent.as_ref().map(|l|l.work_extent(v)).unwrap_or(0))}
    fn blend_with_weight(&self,history:&[usize],base:&[f32])->(Vec<f32>,f64){
        let mut sparse=vec![1./base.len()as f64;base.len()];let mut strongest=0.0f64;
        for &order in &self.orders{if order>history.len(){break;}let Some(row)=self.row(&history[history.len()-order..])else{continue;};
            // Witten-Bell style interpolation; sparse high-specificity
            // contexts inherit probability from lower-order original contexts.
            let distinct=row.targets.len()as f64;let n=row.total as f64;
            let escaped=distinct/(distinct+n);
            for p in &mut sparse{*p*=escaped;}for &(token,count)in &row.targets{sparse[token]+=count as f64/(distinct+n);}
            if order>0{let independent=row.independent_sources as f64;
                let evidence=(n/(n+distinct))*(1.-1./independent);strongest=strongest.max(evidence);}
        }
        // No independently repeated context: no statistical override of the
        // numerical prediction. The interpolation always preserves a real
        // numerical component; confidence comes from observed recurrence.
        (base.iter().zip(sparse).map(|(&neural,sparse)|((1.-strongest)*f64::from(neural)+strongest*sparse)as f32).collect(),strongest)
    }
    fn integrated(&self,history:&[usize],context:&[f32],base:&[f32],comparison:bool)->(Vec<f32>,f64,Option<Vec<f32>>){
        let(exact,exact_weight)=self.blend_with_weight(history,base);
        let suffix=if comparison&&self.latent.is_some(){Some(exact.clone())}else{None};
        // A latent match can add a conditional distribution only where
        // exact original suffix evidence remains incomplete. The raw
        // frozen numerical output supplies the independently learned
        // state identity even if a separate output adapter evolves.
        let Some((latent,strength))=self.latent.as_ref().and_then(|l|l.distribution(context,base.len()))else{return(exact,exact_weight,suffix);};
        let weight=(1.-exact_weight)*strength;
        let mixed=exact.iter().zip(latent).map(|(&prior,learned)|((1.-weight)*f64::from(prior)+weight*learned)as f32).collect();
        (mixed,1.-(1.-exact_weight)*(1.-weight),suffix)
    }
    pub(super) fn base_pin(&self)->&str{&self.base_checkpoint}
}
pub(super) fn construct(m:&Checkpoint,rows:&[Example],cohorts:Option<&Value>,pin:&str,memory:u64,mut work:u64,latent_grant:u64,c:&AtomicBool)->Result<(Expert,Value)>{
    if m.fit_cursor.is_some()||m.updates==0||m.tokens==0||m.context_expert.is_some(){return Err("E_SCOPE: exact fully fitted numerical predecessor without a sparse context expert required".into());}
    let source_bytes=source_resident_bytes(rows);let model_bytes=(m.parameter_count()as u64).saturating_mul(4).saturating_add(mixed_precision::inventory_bytes(m));let ledger_bytes=(rows.len()as u64).saturating_mul(1024);let reserve=source_bytes.saturating_add(model_bytes).saturating_add(ledger_bytes);let available=memory.checked_sub(reserve).ok_or("E_RESOURCE: native source and numerical predecessor leave no sparse context workspace")?;
    take_work(&mut work,source_bytes.saturating_add(ledger_bytes))?;let components=complete_fit_components(m,rows,cohorts)?;if components.iter().copied().collect::<BTreeSet<_>>().len()<2{return Err("E_SCOPE: independent original fit components required".into());}
    let max=rows.iter().map(|r|r.text.len().max(r.prefix.len())).max().unwrap_or(0);let encoder_extent=indexed_tokenizer::Encoder::estimate(m.merges.len(),max);let indexed=encoder_extent<=available/8;let available=available.saturating_sub(if indexed{encoder_extent}else{(max as u64).saturating_mul(8)});let encoder=indexed_tokenizer::Encoder::new(&m.merges,max,indexed);
    let mut encoded=Vec::new();let mut resident=0u64;let mut target_count=0u64;
    for(r,component)in rows.iter().zip(components){cancelled(c)?;take_work(&mut work,encoder.work_extent(r.text.len()).saturating_add(encoder.work_extent(r.prefix.len())))?;
        let prefix=encoder.encode(&r.prefix);let start=prefix.len();let ids=std::iter::once(BOS).chain(prefix).chain(encoder.encode(&r.text)).chain(r.target_end()).collect::<Vec<_>>();
        let count=ids.len().saturating_sub(start+1);target_count=target_count.saturating_add(count as u64);
        resident=resident.saturating_add(ids.capacity()as u64*8+128);if resident>available/2{return Err("E_RESOURCE: actual original token corpus exceeds native context acquisition workspace".into());}
        encoded.push((component,start,ids,r.language.as_str()));
    }
    encoded.sort_by_key(|r|r.0);let max_context=m.config.context.min(encoded.iter().map(|r|r.2.len().saturating_sub(1)).max().unwrap_or(0));
    // Reserve room for the original model and compact exact expert checkpoint
    // transport at the same time. This is measured space, not a fixed order
    // or vocabulary ceiling. Incomplete higher orders are never retained.
    let workspace=available.saturating_sub(resident);let retained_limit=workspace/5;
    // Dedicated additional fit-only work is optional. Do not steal the
    // previously allocated exact-suffix acquisition budget.
    let latent_work=latent_grant.min(work);work-=latent_work;
    let mut retained=0u64;let mut rows_out=Vec::new();let mut orders=Vec::new();
    'orders:for order in 0..=max_context{
        cancelled(c)?;let cost=target_count.saturating_mul(order as u64+6);if cost>work{break;}
        let mut all=BTreeMap::<Vec<usize>,Count>::new();let mut allocation=0u64;
        for(source,start,ids,_)in &encoded{cancelled(c)?;for t in (*start).max(order.saturating_sub(1))..ids.len()-1{
            work-=order as u64+6;let key=&ids[t+1-order..t+1];let target=ids[t+1];let extra=match all.get(key){None=>160u64.saturating_add(order as u64*8),Some(row) if !row.targets.contains_key(&target)=>48,_=>0};
            if retained.saturating_add(allocation).saturating_add(extra)>workspace.saturating_mul(3)/4{break 'orders;}allocation+=extra;
            if let Some(row)=all.get_mut(key){row.add(*source,target);}else{let mut row=Count::default();row.add(*source,target);all.insert(key.to_vec(),row);}
        }}
        let mut admitted=Vec::new();let mut size=0u64;
        for(context,count)in all{if order>0&&count.independent_sources<2{continue;}
            let row=Row{context,targets:count.targets.into_iter().collect(),total:count.total,independent_sources:count.independent_sources};
            size=size.saturating_add(128+row.context.capacity()as u64*8+row.targets.capacity()as u64*16);if retained.saturating_add(size)>retained_limit{break 'orders;}admitted.push(row);
        }
        if admitted.is_empty(){break;}retained+=size;orders.push(order);rows_out.extend(admitted);
    }
    if orders.len()<2{return Err("E_RESOURCE: no complete independently supported source context order admitted".into());}
    rows_out.sort_by(|a,b|a.context.cmp(&b.context));
    let mut latent_remaining=latent_work.saturating_add(work);let latent_memory=workspace.saturating_sub(retained.saturating_mul(4)).min(workspace/5);
    let(latent,latent_deferred)=match if latent_grant>0{latent_context_expert::construct(m,&encoded,latent_memory,&mut latent_remaining,c)}else{Ok(None)}{
        Ok(value)=>(value,Value::Null),Err(error)if error.starts_with("E_RESOURCE")=>(None,json!(error)),Err(error)=>return Err(error)
    };
    work=latent_remaining;let latent_summary=latent.as_ref().map(latent_context_expert::Latent::summary);
    let expert=Expert{schema:"asterion.control.source-sparse-context-expert/1".into(),source_digest:m.source_digest.clone(),vocabulary_digest:vocabulary_digest(m)?,base_checkpoint:pin.into(),rows:rows_out,orders,fit_targets:target_count,latent};
    let report=json!({"state":"frozen-sparse-context-expert-awaits-independent-competition","exactRecoverableNumericalPredecessorSha256":pin,"actualCompleteOriginalFitLedgerRevalidated":true,"actualOriginalFitTargets":target_count,"actualSourceSupportedContextOrders":expert.orders,"actualRetainedConditionalContextCount":expert.rows.len(),"actualNativeResidentBytes":expert.resident_bytes(),"completeAdmittedOrdersOnly":true,"actualLatentContextCandidateAdmitted":expert.has_latent(),"actualLatentContextConstruction":latent_summary,"actualLatentContextResourceBoundary":latent_deferred,"independentEvaluationSourceConsulted":false,"actualNumericalCoefficientsChanged":false,"candidateActivated":false,"remainingWork":work});
    if !expert.valid(m){return Err("E_INTEGRITY: native learned context expert".into());}Ok((expert,report))
}
impl Checkpoint{
    pub(super) fn context_order(&self)->usize{self.context_expert.as_ref().map(Expert::max_order).unwrap_or(0)}
    pub(super) fn expert_resident(&self)->u64{self.context_expert.as_ref().map(Expert::resident_bytes).unwrap_or(0)}
    pub(super) fn expert_work(&self)->u64{self.context_expert.as_ref().map(|e|e.work_extent(self.pieces.len())).unwrap_or(0)}
    pub(super) fn contextual_probabilities(&self,h:&[f32],history:&[usize])->(Vec<f32>,Option<Vec<f32>>){
        let base=self.output_probabilities(h);if let Some(expert)=&self.context_expert{let(mixed,_,_)=expert.integrated(history,h,&base,false);(mixed,Some(base))}else{(base,None)}
    }
    pub(super) fn contextual_competition_distributions(&self,h:&[f32],history:&[usize])->(Vec<f32>,Option<Vec<f32>>,Option<Vec<f32>>){
        let base=self.output_probabilities(h);if let Some(expert)=&self.context_expert{let(mixed,_,suffix)=expert.integrated(history,h,&base,true);(mixed,Some(base),suffix)}else{(base,None,None)}
    }
    pub(super) fn combined_target_hidden_gradient_raw(&self,h:&[f32],original_context:&[f32],history:&[usize],target:usize)->(f32,Vec<f32>){let(base_confidence,mut gradient)=self.target_hidden_gradient_raw(h,target);let Some(expert)=&self.context_expert else{return(base_confidence,gradient);};let base=self.output_probabilities_raw(h);let(mixed,weight,_)=expert.integrated(history,original_context,&base,false);let confidence=mixed[target];let responsibility=((1.-weight)*f64::from(base_confidence)/f64::from(confidence.max(1e-20)))as f32;for g in &mut gradient{*g*=responsibility;} (confidence,gradient)}
    pub(super) fn contextual_top_k(&self,h:&[f32],history:&[usize],k:usize,exclude_bos:bool)->(Vec<(usize,f32)>,usize){
        if self.context_expert.is_none(){return self.exact_top_k(h,k,exclude_bos);}
        let(mixed,_)=self.contextual_probabilities(h,history);let count=mixed.len();let mut rows=mixed.into_iter().enumerate().filter(|(i,_)|!exclude_bos||*i!=BOS).collect::<Vec<_>>();
        rows.sort_unstable_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));rows.truncate(k.min(rows.len()));(rows,count)
    }
}
