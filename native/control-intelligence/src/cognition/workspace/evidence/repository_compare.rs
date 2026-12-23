//! Compare complete *selected* native repository indexes from their exact
//! source identities and observed digests. Nothing here resolves compiler
//! behavior, modifies a file, or claims the selected index is the whole
//! upstream repository. Each derived fact retains both original witnesses.
use super::*;

#[derive(Clone,Debug,Serialize,Deserialize)]
struct FilePin { root:String, digest:String }
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Snapshot {
    id:String,repository:String,revision:String,
    header:Option<String>,count:Option<usize>,draft_base:Option<String>,
    files:BTreeMap<String,FilePin>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Pair {left:usize,right:usize,id:String,orientation:String,shared:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Dependency {snapshot:usize,from:String,to:String,import:Option<String>,call:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Cursor {
    snapshots:Vec<Snapshot>,pairs:Vec<Pair>,pair:usize,step:usize,
    #[serde(default)] dependencies:Vec<Dependency>,
    #[serde(default)] dependency:usize,
}
impl Cursor{
    pub(super) fn completed(&self)->usize{self.pair}
    pub(super) fn total(&self)->usize{self.pairs.len()}
    pub(super) fn dependencies_completed(&self)->usize{self.dependency}
    pub(super) fn dependencies_total(&self)->usize{self.dependencies.len()}
    pub(super) fn valid(&self)->bool{
        let mut member=BTreeMap::new();
        for (index,snapshot) in self.snapshots.iter().enumerate(){for file in snapshot.files.values(){
            if member.insert(file.root.as_str(),index).is_some(){return false;}
        }}
        self.pair<=self.pairs.len()&&self.snapshots.iter().all(|snapshot|
            snapshot.id.strip_prefix("repository-snapshot:").is_some_and(pin)&&snapshot.count==Some(snapshot.files.len())&&
            snapshot.header.as_ref().is_some_and(|root|snapshot.files.values().any(|file|&file.root==root))&&
            snapshot.files.values().all(|file|pin(&file.digest)&&file.root.starts_with("reviewed-repository:")))&&
            self.pairs.iter().all(|p|{
                if p.left>=self.snapshots.len()||p.right>=self.snapshots.len()||p.left==p.right||
                    !p.id.strip_prefix("repository-comparison:").is_some_and(pin){return false;}
                let (a,b)=(&self.snapshots[p.left],&self.snapshots[p.right]);
                let orientation=if b.draft_base.as_deref()==Some(a.id.as_str()){"base-and-isolated-draft"}else{"deterministic-pair-not-chronology"};
                a.repository==b.repository&&p.orientation==orientation&&p.shared.iter().eq(a.files.keys().filter(|path|b.files.contains_key(*path)))&&
                    digest("control.repository.selected-comparison",&json!({"repository":a.repository,"left":a.id,"right":b.id,"orientation":orientation}))
                        .is_ok_and(|hash|p.id==format!("repository-comparison:{hash}"))
            })&&self.pairs.get(self.pair).map_or(self.step==0,|p|self.step<=p.shared.len()+1)&&
            self.dependency<=self.dependencies.len()&&self.dependencies.windows(2).all(|pair|
                (&pair[0].from,&pair[0].to)<(&pair[1].from,&pair[1].to))&&self.dependencies.iter().all(|edge|{
                edge.from!=edge.to&&member.get(edge.from.as_str())==Some(&edge.snapshot)&&
                    member.get(edge.to.as_str())==Some(&edge.snapshot)&&
                    (edge.import.as_ref().is_some_and(|id|!id.is_empty())||edge.call.as_ref().is_some_and(|id|!id.is_empty()))
            })
    }
}
fn pin(value:&str)->bool{value.len()==64&&value.bytes().all(|b|b.is_ascii_hexdigit())}
fn binary<'a>(source:&'a Source,predicate:&str)->Result<Option<(&'a str,&'a Value)>,String>{
    let mut found=None;
    for fact in &source.facts{
        if fact.atom.predicate!=predicate||fact.atom.negative||fact.epistemic!=Epistemic::Observed||
            fact.atom.arguments.len()!=2||fact.sources!=vec![source.source_root.clone()]{continue;}
        let Some(left)=fact.atom.arguments[0].as_str()else{continue;};
        let row=(left,&fact.atom.arguments[1]);
        if found.is_some_and(|prior|prior!=row){return Err("E_EVIDENCE: inconsistent reviewed snapshot metadata".into());}
        found=Some(row);
    }Ok(found)
}
fn selected_snapshots(s:&Interaction,cancel:&AtomicBool)->Result<Vec<Snapshot>,String>{
    let mut snapshots=BTreeMap::<String,Snapshot>::new();
    for source in &s.evidence.sources{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: repository source comparison".into());}
        if source.kind!="typed-observation"||!source.source_root.starts_with("reviewed-repository:"){continue;}
        let Some((id,file))=binary(source,"snapshot_file")?else{continue;};
        if !id.strip_prefix("repository-snapshot:").is_some_and(pin)||file.as_str()!=Some(source.source_root.as_str()){
            return Err("E_EVIDENCE: invalid reviewed snapshot identity".into());
        }
        let Some((file_root,path))=binary(source,"file_path")?else{return Err("E_EVIDENCE: missing snapshot path".into());};
        let Some((digest_root,hash))=binary(source,"has_digest")?else{return Err("E_EVIDENCE: missing snapshot file digest".into());};
        let (Some(path),Some(hash))=(path.as_str(),hash.as_str().filter(|v|pin(v)))else{return Err("E_EVIDENCE: invalid snapshot file identity".into());};
        if file_root!=source.source_root||digest_root!=source.source_root||path.is_empty()||path.starts_with('/')||path.contains('\\')||path.chars().any(char::is_control)||path.split('/').any(|p|p.is_empty()||p=="."||p==".."){
            return Err("E_EVIDENCE: inconsistent snapshot file binding".into());
        }
        let descriptor=source.facts.iter().find(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.atom.predicate=="repository_source"&&
            f.atom.arguments.len()==4&&f.atom.arguments[0]==source.source_root&&f.atom.arguments[3]==path&&f.sources==vec![source.source_root.clone()])
            .ok_or("E_EVIDENCE: missing original repository descriptor")?;
        let (Some(repo),Some(revision))=(descriptor.atom.arguments[1].as_str().filter(|v|!v.is_empty()),
            descriptor.atom.arguments[2].as_str().filter(|v|!v.is_empty()))else{return Err("E_EVIDENCE: incomplete repository descriptor".into());};
        let node=snapshots.entry(id.to_owned()).or_insert_with(||Snapshot{id:id.into(),repository:repo.into(),revision:revision.into(),
            header:None,count:None,draft_base:None,files:BTreeMap::new()});
        if node.repository!=repo||node.revision!=revision||node.files.insert(path.into(),FilePin{root:source.source_root.clone(),digest:hash.into()}).is_some(){
            return Err("E_EVIDENCE: inconsistent or duplicate reviewed snapshot source".into());
        }
        if let Some((count_id,count))=binary(source,"snapshot_file_count")?{
            let count=count.as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v>0).ok_or("E_EVIDENCE: invalid reviewed snapshot extent")?;
            if count_id!=id||node.header.is_some()||node.count.is_some(){return Err("E_EVIDENCE: conflicting reviewed snapshot extent".into());}
            let Some((digest_id,index))=binary(source,"snapshot_digest")?else{return Err("E_EVIDENCE: missing exact reviewed snapshot index digest".into());};
            if digest_id!=id||index.as_str()!=id.strip_prefix("repository-snapshot:"){return Err("E_EVIDENCE: snapshot index digest changed".into());}
            node.header=Some(source.source_root.clone());node.count=Some(count);
            if let Some((draft_id,base))=binary(source,"draft_of")?{
                let Some(base)=base.as_str().filter(|v|v.strip_prefix("repository-snapshot:").is_some_and(pin))else{return Err("E_EVIDENCE: invalid assessed draft base".into());};
                if draft_id!=id||base==id{return Err("E_EVIDENCE: inconsistent assessed draft base".into());}
                node.draft_base=Some(base.into());
            }
        }
    }
    // Older indexed sources and deliberately partial selections may still be
    // reasoned about, but never claim absence in a complete selected extent.
    Ok(snapshots.into_values().filter(|snapshot|snapshot.header.is_some()&&snapshot.count==Some(snapshot.files.len())).collect())
}
fn dependency_target<'a>(source:&Source,fact:&'a Fact)->Option<(&'static str,&'a str)>{
    let (kind,index)=match (fact.atom.predicate.as_str(),fact.atom.arguments.len()){
        ("candidate_import_source",3)=>("import",2),
        ("candidate_source_reference",4)=>("call",2),
        ("lexical_source_candidate",5)=>("call",3),
        _=>return None,
    };
    if fact.epistemic!=Epistemic::Hypothesis||fact.atom.negative||fact.sources.len()!=1||fact.sources[0]!=source.source_root||
        fact.atom.arguments.first().and_then(Value::as_str)!=Some(source.source_root.as_str()){return None;}
    fact.atom.arguments[index].as_str().map(|target|(kind,target))
}
fn selected_dependencies(s:&Interaction,snapshots:&[Snapshot],cancel:&AtomicBool)->Result<Vec<Dependency>,String>{
    let roots=snapshots.iter().enumerate().flat_map(|(i,snapshot)|snapshot.files.values().map(move |file|(file.root.as_str(),i))).collect::<BTreeMap<_,_>>();
    let mut edges=BTreeMap::<(String,String),Dependency>::new();
    for source in &s.evidence.sources{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed repository candidate dependencies".into());}
        let Some(snapshot)=roots.get(source.source_root.as_str()).copied()else{continue;};
        for fact in &source.facts{
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed repository candidate dependencies".into());}
            let Some((kind,target))=dependency_target(source,fact)else{continue;};
            if target==source.source_root||roots.get(target)!=Some(&snapshot){continue;}
            let edge=edges.entry((source.source_root.clone(),target.into())).or_insert_with(||Dependency{
                snapshot,from:source.source_root.clone(),to:target.into(),import:None,call:None});
            let witness=if kind=="import"{&mut edge.import}else{&mut edge.call};
            if witness.as_ref().is_none_or(|id|fact.id<*id){*witness=Some(fact.id.clone());}
        }
    }
    Ok(edges.into_values().collect())
}
fn make_plan(s:&Interaction,cancel:&AtomicBool)->Result<Cursor,String>{
    let snapshots=selected_snapshots(s,cancel)?;let mut pairs=Vec::new();
    for i in 0..snapshots.len(){for j in i+1..snapshots.len(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: repository source comparison".into());}
        let a=&snapshots[i];let b=&snapshots[j];if a.repository!=b.repository{continue;}
        if b.draft_base.as_deref()==Some(a.id.as_str())&&a.draft_base.as_deref()==Some(b.id.as_str()){
            return Err("E_EVIDENCE: cyclic reviewed draft lineage".into());
        }
        let (left,right,orientation)=if b.draft_base.as_deref()==Some(a.id.as_str()){(i,j,"base-and-isolated-draft")}
            else if a.draft_base.as_deref()==Some(b.id.as_str()){(j,i,"base-and-isolated-draft")}
            else{(i,j,"deterministic-pair-not-chronology")};
        let (a,b)=(&snapshots[left],&snapshots[right]);
        let id=format!("repository-comparison:{}",digest("control.repository.selected-comparison",&json!({"repository":a.repository,"left":a.id,"right":b.id,"orientation":orientation}))?);
        let shared=a.files.keys().filter(|path|b.files.contains_key(*path)).cloned().collect();
        pairs.push(Pair{left,right,id,orientation:orientation.into(),shared});
    }}
    let dependencies=selected_dependencies(s,&snapshots,cancel)?;
    Ok(Cursor{snapshots,pairs,pair:0,step:0,dependencies,dependency:0})
}
fn fact(predicate:&str,arguments:Vec<Value>,roots:BTreeSet<String>)->Result<Fact,String>{
    let atom=Atom{predicate:predicate.into(),arguments,negative:false};atom.validate(true)?;
    let sources=roots.into_iter().collect::<Vec<_>>();
    if sources.is_empty(){return Err("E_EVIDENCE: source comparison without source witnesses".into());}
    let id=digest("control.repository.comparison-observation",&json!({"atom":atom,"sources":sources}))?;
    Ok(Fact{id,atom,epistemic:Epistemic::Observed,sources,valid:Interval::default()})
}
fn facts_at(cursor:&Cursor,pair_index:usize,step:usize)->Result<Vec<Fact>,String>{
    let pair=&cursor.pairs[pair_index];let a=&cursor.snapshots[pair.left];let b=&cursor.snapshots[pair.right];
    let mut out=Vec::new();
    if step==0{
        let roots=BTreeSet::from([a.header.clone().unwrap(),b.header.clone().unwrap()]);
        for (predicate,value) in [("comparison_left",a.id.as_str()),("comparison_right",b.id.as_str()),("comparison_scope","complete-selected-snapshots-only"),("comparison_orientation",pair.orientation.as_str())]{
            out.push(fact(predicate,vec![json!(pair.id),json!(value)],roots.clone())?);
        }
        out.push(fact("alias_of",vec![json!("comparison"),json!(pair.id)],roots.clone())?);
        out.push(fact("alias_of",vec![json!(format!("comparison-{}",&pair.id["repository-comparison:".len()..][..12])),json!(pair.id)],roots)?);
    }else if step<=pair.shared.len(){
        let path=&pair.shared[step-1];let (left,right)=(&a.files[path],&b.files[path]);
        let roots=BTreeSet::from([left.root.clone(),right.root.clone()]);let equal=left.digest==right.digest;
        out.push(fact(if equal{"comparison_unchanged_path"}else{"comparison_changed_path"},vec![json!(pair.id),json!(path)],roots.clone())?);
        out.push(fact(if equal{"source_digest_matches"}else{"source_digest_differs"},vec![json!(left.root),json!(right.root)],roots)?);
    }else{
        let mut roots=BTreeSet::new();
        roots.extend(a.files.values().chain(b.files.values()).map(|file|file.root.clone()));
        let left_only=a.files.keys().filter(|path|!b.files.contains_key(*path)).collect::<Vec<_>>();
        let right_only=b.files.keys().filter(|path|!a.files.contains_key(*path)).collect::<Vec<_>>();
        let changed=pair.shared.iter().filter(|path|a.files[*path].digest!=b.files[*path].digest).count();
        out.push(fact("comparison_path_counts",vec![json!(pair.id),json!(pair.shared.len()),json!(changed),json!(pair.shared.len()-changed),json!(left_only.len()),json!(right_only.len())],roots.clone())?);
        // An absence is justified only by the complete selected extent on
        // both sides. One compact list per side retains all witness roots
        // without quadratic provenance duplication for each missing path.
        out.push(fact("comparison_left_only_paths",vec![json!(pair.id),json!(left_only)],roots.clone())?);
        out.push(fact("comparison_right_only_paths",vec![json!(pair.id),json!(right_only)],roots)?);
    }Ok(out)
}
fn dependency_facts(s:&Interaction,plan:&Cursor,index:usize)->Result<Vec<Fact>,String>{
    let edge=&plan.dependencies[index];let snapshot=&plan.snapshots[edge.snapshot];
    let invalid=||"E_EVIDENCE: reviewed dependency candidate changed its exact snapshot or original index witness".to_owned();
    let source=s.evidence.sources.iter().find(|source|source.source_root==edge.from).ok_or_else(invalid)?;
    let target=s.evidence.sources.iter().find(|source|source.source_root==edge.to).ok_or_else(invalid)?;
    for item in [source,target]{
        if item.kind!="typed-observation"||!item.source_root.starts_with("reviewed-repository:"){return Err(invalid());}
        let Some((id,file))=binary(item,"snapshot_file")?else{return Err(invalid());};
        if id!=snapshot.id||file.as_str()!=Some(item.source_root.as_str()){return Err(invalid());}
    }
    let mut predicates=Vec::new();
    for (kind,witness) in [("import",&edge.import),("call",&edge.call)]{
        let Some(id)=witness else{continue;};
        let verified=source.facts.iter().any(|fact|fact.id==*id&&dependency_target(source,fact)==Some((kind,edge.to.as_str())));
        if !verified{return Err(invalid());}
        predicates.push(if kind=="import"{"candidate_imports_file"}else{"candidate_calls_file"});
    }
    if predicates.is_empty(){return Err(invalid());}
    predicates.push("candidate_depends_on");
    let sources=BTreeSet::from([edge.from.clone(),edge.to.clone()]).into_iter().collect::<Vec<_>>();
    predicates.into_iter().map(|predicate|{
        let atom=Atom{predicate:predicate.into(),arguments:vec![json!(edge.from),json!(edge.to)],negative:false};atom.validate(true)?;
        let id=digest("control.repository.candidate-dependency",&json!({"atom":atom,"sources":sources}))?;
        Ok(Fact{id,atom,epistemic:Epistemic::Hypothesis,sources:sources.clone(),valid:Interval::default()})
    }).collect()
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: repository snapshot comparison".into());}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let resident=serde_json::to_vec(s).map_err(|e|e.to_string())?.len()as u64*8;
    if s.evidence.comparison.is_none(){
        let plan=make_plan(s,cancel)?;
        if plan.pairs.is_empty()&&plan.dependencies.is_empty(){return Ok(true);}
        let required=resident.saturating_add(crate::cognition::engineering::resident_bytes(&encode(&plan)?)?.saturating_mul(8));
        if required>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(false);}
        s.evidence.comparison=Some(plan);s.total_work=s.total_work.saturating_add(1);s.blocker=Value::Null;return Ok(false);
    }
    let plan=s.evidence.comparison.as_ref().unwrap();
    if !plan.valid(){return Err("E_CHECKPOINT: reviewed snapshot comparison cursor".into());}
    // Emit only binary conditional edges derived from actual specialist
    // link receipts within the same complete selected snapshot. Both source
    // roots witness every edge; current target withdrawal invalidates it.
    if plan.dependency<plan.dependencies.len(){
        let budget=grant["work"].as_u64().unwrap_or(10000);let mut cursor=plan.dependency;
        let mut used=0;let mut extent=0u64;let mut batch=Vec::new();
        while cursor<plan.dependencies.len()&&used<budget{
            if cancel.load(Ordering::Acquire){if used==0{return Err("E_CANCELLED: reviewed repository candidate dependencies".into());}break;}
            let next=dependency_facts(s,plan,cursor)?;
            let bytes=crate::cognition::engineering::resident_bytes(&encode(&next)?)?.saturating_mul(8);
            let required=resident.saturating_add(extent).saturating_add(bytes);
            if required>memory{
                if used==0{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(false);}
                break;
            }
            extent=extent.saturating_add(bytes);batch.extend(next);cursor+=1;used+=1;
        }
        if used==0{return Ok(false);}
        integrate(s,batch,vec![])?;
        let plan=s.evidence.comparison.as_mut().unwrap();plan.dependency=cursor;
        s.total_work=s.total_work.saturating_add(used);s.blocker=Value::Null;
        return Ok(cursor==plan.dependencies.len()&&plan.pair==plan.pairs.len());
    }
    if plan.pair==plan.pairs.len(){return Ok(true);}
    // Batch the actual admitted work rather than revising the entire
    // truth-maintenance graph separately for every compared source path.
    // The persistent logical cursor is identical across grant sizes.
    let budget=grant["work"].as_u64().unwrap_or(10000);
    let (mut pair,mut step)=(plan.pair,plan.step);let mut used=0;let mut extent=0u64;let mut batch=Vec::new();
    while pair<plan.pairs.len()&&used<budget{
        if cancel.load(Ordering::Acquire){if used==0{return Err("E_CANCELLED: repository snapshot comparison".into());}break;}
        let next=facts_at(plan,pair,step)?;
        let bytes=crate::cognition::engineering::resident_bytes(&encode(&next)?)?.saturating_mul(8);
        let required=resident.saturating_add(extent).saturating_add(bytes);
        if required>memory{
            if used==0{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(false);}
            break;
        }
        extent=extent.saturating_add(bytes);batch.extend(next);used+=1;
        if step==plan.pairs[pair].shared.len()+1{pair+=1;step=0;}else{step+=1;}
    }
    if used==0{return Ok(false);}
    integrate(s,batch,vec![])?;
    let plan=s.evidence.comparison.as_mut().unwrap();plan.pair=pair;plan.step=step;
    s.total_work=s.total_work.saturating_add(used);s.blocker=Value::Null;
    Ok(pair==plan.pairs.len())
}
