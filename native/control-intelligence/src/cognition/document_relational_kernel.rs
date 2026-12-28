//! Learn head-connected relational kernels shared by heterogeneous original
//! conditional explanations. Premise correspondence is graph isomorphism,
//! with repeated predicate and variable identities preserved; it is not a
//! match on words or merely the arity of a conclusion.
//!
//! A kernel is a construction hypothesis, not a weakening of either author's
//! rule. Exact premise membership and all omitted contextual obligations are
//! recorded. Only the separate destination assessment can qualify a kernel
//! as a sufficient conditional in that destination, and contrary observations
//! remain evidence against it.
use super::{Rule,OriginalRule,Graph,Iso,Value,Serialize,Deserialize,BTreeSet,AtomicBool,R,hash,graph,fingerprint,begin_iso,compare,role_topology,vocab,cohort_for,stop};
use serde_json::json;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
pub(super) struct Member {
    pub source_rule:usize,
    pub premise_ordinals:Vec<usize>,
}
/// Resumable maximal-overlap search. Search cardinalities in descending
/// order, retaining distinct maximum kernels for each independent pair.
/// This avoids manufacturing many weaker subsets of already matched cores.
#[derive(Clone,Serialize,Deserialize,Default)]
pub(super) struct Cursor {
    left:usize,
    right:usize,
    cardinality:usize,
    left_ordinals:Vec<usize>,
    right_ordinals:Vec<usize>,
    iso:Option<Iso>,
    matched_cardinality:bool,
    started:bool,
    done:bool,
}
pub(super) enum Progress { Match(Member,Member), Pending, Complete }

fn anchors(values:&[Value])->BTreeSet<String>{
    fn walk(v:&Value,out:&mut BTreeSet<String>){
        if let Some(name)=crate::cognition::semantic::variable(v){
            out.insert(format!("variable:{name}"));return;
        }
        match v{
            Value::Object(o)=>{for x in o.values(){walk(x,out);}},
            Value::Array(a)=>{for x in a{walk(x,out);}},
            _=>{out.insert(format!("constant:{v}"));}
        }
    }
    let mut result=BTreeSet::new();for v in values{walk(v,&mut result);}result
}
fn head_connected(rule:&Rule,ordinals:&[usize])->bool {
    let head=anchors(&rule.conclusion.arguments);
    if head.is_empty(){return false;}
    let mut reached=head.clone();
    let mut open=ordinals.iter().map(|&i|anchors(&rule.premises[i].arguments)).collect::<Vec<_>>();
    // All output roles must be grounded in the selected premises; distinct
    // source constants later require typed current contextual bindings.
    if !head.is_subset(&open.iter().flatten().cloned().collect::<BTreeSet<_>>()){return false;}
    loop {
        let before=open.len();
        open.retain(|vars| {
            if vars.is_disjoint(&reached){true}else{reached.extend(vars.iter().cloned());false}
        });
        if open.is_empty(){return true;}
        if open.len()==before{return false;}
    }
}

/// Projection retains the original conclusion, only selecting original
/// premise occurrences. No argument/predicate, polarity or value is changed.
pub(super) fn project_rule(rule:&Rule,ordinals:&[usize])->Option<Rule>{
    if ordinals.is_empty()||ordinals.windows(2).any(|w|w[0]>=w[1])||
        ordinals.last().is_none_or(|i|*i>=rule.premises.len())||
        !head_connected(rule,ordinals){return None;}
    let mut candidate=rule.clone();
    candidate.premises=ordinals.iter().map(|&i|rule.premises[i].clone()).collect();
    let variables=crate::cognition::semantic::variables(&json!(candidate.conclusion.arguments));
    let premise_variables=candidate.premises.iter().flat_map(|p|crate::cognition::semantic::variables(&json!(p.arguments))).collect::<BTreeSet<_>>();
    if !variables.is_subset(&premise_variables){return None;}
    Some(candidate)
}

fn receipt(original:&Rule,projected:&Rule,ordinals:&[usize])->Value{
    let retained=ordinals.iter().copied().collect::<BTreeSet<_>>();
    let omitted=(0..original.premises.len()).filter(|i|!retained.contains(i)).collect::<Vec<_>>();
    json!({
        "schema":"asterion.control.heterogeneous-relational-kernel-projection/1",
        "originalFullAuthorRuleDigest":hash(&json!(original)),
        "originalFullAuthorPremisesDigest":hash(&json!(original.premises)),
        "originalFullAuthorPremiseCount":original.premises.len(),
        "actualRetainedOriginalPremiseOrdinals":ordinals,
        "actualOmittedOriginalContextPremiseOrdinals":omitted,
        "actualOmittedOriginalContextPremisesDigest":hash(&json!(omitted.iter().map(|&i|&original.premises[i]).collect::<Vec<_>>())),
        "actualProjectedKernelRuleDigest":hash(&json!(projected)),
        "actualOriginalFullGraphDigest":fingerprint(&graph(original)),
        "actualOriginalFullAuthorImplicationRemainsUnchanged":true,
        "actualOmittedConditionsProvenDispensable":false,
        "actualIndependentDestinationSufficiencyRequired":true,
    })
}

pub(super) fn member_row(original:&OriginalRule,member:&Member)->Option<OriginalRule>{
    let rule=project_rule(&original.rule,&member.premise_ordinals)?;
    let graph=role_topology::graph(&rule)?;
    let mut proof=original.proof.clone();
    proof["actualHeterogeneousKernelProjection"]=receipt(&original.rule,&rule,&member.premise_ordinals);
    Some(OriginalRule{
        shape:fingerprint(&graph),
        graph,
        original_shape:original.original_shape.clone(),
        root:original.root.clone(),
        proof,
        rule,
    })
}

/// Reconstruct the exact subset from the authenticated full authored
/// source rule. A persisted kernel can never claim a forged source leaf.
pub(super) fn replay_projection(original:Rule,witness:&Value)->R<(Rule,String)>{
    let original_shape=fingerprint(&graph(&original));
    let projection=&witness["actualHeterogeneousKernelProjection"];
    if projection.is_null(){return Ok((original,original_shape));}
    if original.epistemic!=crate::cognition::semantic::Epistemic::Hypothesis||
        original.conclusion.validate(false).is_err()||original.premises.iter().any(|a|a.validate(false).is_err()){
        return Err("E_INTEGRITY: original attributed author hypothesis changed".into());
    }
    let ordinals=serde_json::from_value::<Vec<usize>>(projection["actualRetainedOriginalPremiseOrdinals"].clone()).map_err(|e|format!("E_INTEGRITY: original kernel premise identities: {e}"))?;
    let rule=project_rule(&original,&ordinals).ok_or("E_INTEGRITY: original head-connected kernel membership changed")?;
    if receipt(&original,&rule,&ordinals)!=*projection{
        return Err("E_INTEGRITY: original full author context of projected kernel changed".into());
    }
    Ok((rule,original_shape))
}

fn first(k:usize)->Vec<usize>{(0..k).collect()}
fn next_combination(v:&mut[usize],n:usize)->bool{
    if v.is_empty()||v.len()>n{return false;}
    for i in (0..v.len()).rev(){
        if v[i]<n-(v.len()-i){
            v[i]+=1;
            for j in i+1..v.len(){v[j]=v[j-1]+1;}
            return true;
        }
    }
    false
}
impl Cursor{
    fn next_pair(&mut self,extent:usize){
        self.right+=1;
        if self.right>=extent{self.left+=1;self.right=self.left+1;}
        self.started=false;
        self.iso=None;
        self.cardinality=0;
        self.left_ordinals.clear();
        self.right_ordinals.clear();
        self.matched_cardinality=false;
        if self.left>=extent||self.right>=extent{self.done=true;}
    }
    fn advance(&mut self,n:usize,m:usize,extent:usize){
        self.iso=None;
        if next_combination(&mut self.right_ordinals,m){return;}
        self.right_ordinals=first(self.cardinality);
        if next_combination(&mut self.left_ordinals,n){return;}
        if self.matched_cardinality||self.cardinality<=1{self.next_pair(extent);return;}
        self.cardinality-=1;
        self.left_ordinals=first(self.cardinality);
        self.right_ordinals=first(self.cardinality);
    }
}
/// One cancellable search frontier step. Existing graph matcher does the
/// actual global injective correspondence, preserving role-slot identity
/// across repeated premises and nested record/collection representations.
pub(super) fn step(cursor:&mut Cursor,fit:&[OriginalRule],partition:&Value,work:&mut u64,c:&AtomicBool)->R<Progress>{
    stop(c)?;
    if cursor.done||fit.len()<2{cursor.done=true;return Ok(Progress::Complete);}
    if cursor.left==0&&cursor.right==0{cursor.right=1;}
    if cursor.right>=fit.len()||cursor.left>=fit.len(){cursor.done=true;return Ok(Progress::Complete);}
    if *work==0{return Ok(Progress::Pending);}
    *work-=1;
    let a=&fit[cursor.left];
    let b=&fit[cursor.right];
    let n=a.rule.premises.len();
    let m=b.rule.premises.len();
    if !cursor.started{
        // Already-identical source structures were handled by the ordinary
        // exact concept learner; their weaker subsets are not new concepts.
        if a.original_shape==b.original_shape||a.rule.conclusion.negative!=b.rule.conclusion.negative||
            cohort_for(partition,&a.root)==cohort_for(partition,&b.root)||vocab(&a.rule)==vocab(&b.rule)||
            n.min(m)==0{
            cursor.next_pair(fit.len());
            return Ok(Progress::Pending);
        }
        if n==m&&role_topology::graph(&a.rule).zip(role_topology::graph(&b.rule)).is_some_and(|(x,y)|fingerprint(&x)==fingerprint(&y)){
            cursor.next_pair(fit.len());
            return Ok(Progress::Pending);
        }
        let max=n.min(m);
        // Equal complete premise counts still have heterogeneous cores,
        // but the complete neutral-isomorphic variant was considered above.
        cursor.cardinality=if n==m{max.saturating_sub(1)}else{max};
        if cursor.cardinality==0{cursor.next_pair(fit.len());return Ok(Progress::Pending);}
        cursor.left_ordinals=first(cursor.cardinality);
        cursor.right_ordinals=first(cursor.cardinality);
        cursor.started=true;
    }
    let left=Member{source_rule:cursor.left,premise_ordinals:cursor.left_ordinals.clone()};
    let right=Member{source_rule:cursor.right,premise_ordinals:cursor.right_ordinals.clone()};
    let (Some(ra),Some(rb))=(project_rule(&a.rule,&left.premise_ordinals),project_rule(&b.rule,&right.premise_ordinals))else{cursor.advance(n,m,fit.len());return Ok(Progress::Pending);};
    if vocab(&ra)==vocab(&rb){cursor.advance(n,m,fit.len());return Ok(Progress::Pending);}
    let ga:Option<Graph>=role_topology::graph(&ra);
    let gb:Option<Graph>=role_topology::graph(&rb);
    let (Some(ga),Some(gb))=(ga,gb)else{cursor.advance(n,m,fit.len());return Ok(Progress::Pending);};
    if cursor.iso.is_none(){
        cursor.iso=begin_iso(&ga,&gb);
        if cursor.iso.is_none(){cursor.advance(n,m,fit.len());return Ok(Progress::Pending);}
    }
    let Some(equal)=compare(&ga,&gb,cursor.iso.as_mut().unwrap(),work,c)?else{return Ok(Progress::Pending);};
    if equal{cursor.matched_cardinality=true;}
    cursor.advance(n,m,fit.len());
    if equal{Ok(Progress::Match(left,right))}else{Ok(Progress::Pending)}
}
