//! Operational concepts constructed from observed behavior and acquired source.
//! Bottom-up induction composes ordinary WP09 programs, not a catalog of
//! equations. Observationally equivalent terms share expansion; every tried
//! alternative survives so new counterexamples can split those classes.
//! Candidate code receives an input, never its expected output or evaluator.
use super::{continuation, engineering};
use engineering::{Grammar, Observation, Production};
use num_bigint::BigInt;
use num_rational::BigRational;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, str::FromStr, sync::atomic::{AtomicBool, Ordering}};
use std::ops::Bound::{Excluded,Unbounded};

const SCHEMA: &str = "asterion.control.behavioral-induction/1";
const DOMAIN: &str = "control.behavioral-induction.checkpoint";
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Term {
    body: Value, result_type: String, cost: u64, derivation: Vec<String>,
    // Domain errors remain available to a later conditional guard. Missing
    // execution competence is handled separately, never as observed falsity.
    outcomes: Vec<Value>, syntax: String,
    #[serde(default)] composition:Option<Composition>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Composition { production:usize, operands:BTreeMap<String,usize> }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct CostGroup { cost:u64, positions:Vec<usize> }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct ExactProduct {
    target:u64,groups:Vec<Vec<CostGroup>>,suffix:Vec<BTreeSet<u64>>,
    build_depth:usize,build_group:usize,build_after:Option<u64>,
    depth:usize,seek_group:usize,best:Option<usize>,ready:bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Product { holes: Vec<String>, choices: Vec<Vec<usize>>, positions: Vec<usize>, finished: bool,
    #[serde(default)] exact:Option<ExactProduct> }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Trial { term: Term, vm: Option<Value>, replacing: Option<usize> }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct State {
    schema: String, objective: String, grammar: Grammar, observations: Vec<Observation>,
    source_roots: BTreeSet<String>, archive: Vec<Term>, representatives: BTreeMap<String, usize>,
    #[serde(default)] absolute_tolerances: BTreeMap<String,f64>,
    seen: BTreeSet<String>, eligible: Vec<usize>, excluded: Vec<Value>,
    complexity: u64, production: usize, product: Option<Product>, pending: Option<Trial>,
    phase: String, refine_index: usize, generation: u64, transitions: u64,
    native_steps: u64, observation_runs: u64, equivalent_alternatives: u64,
    invalid_terms: u64, revision: u64,
    #[serde(default)] cost_index_steps:u64,
    #[serde(default)] productive_combinations:u64,
    #[serde(default)] legacy_wrong_cost:u64,
    #[serde(default)] cached_operand_evaluations:u64,
}
fn digest(domain: &str, value: &Value) -> Result<String, String> { engineering::digest(domain, value) }
fn encode<T: Serialize>(v: &T) -> Result<Value, String> { engineering::encode(v) }
fn seal(s: &State) -> Result<Value, String> {
    let value = encode(s)?; Ok(json!({"state":value,"digest":digest(DOMAIN,&value)?}))
}
fn open(cp: &Value) -> Result<State, String> {
    if cp["digest"] != digest(DOMAIN, &cp["state"])? { return Err("E_INTEGRITY: behavioral induction continuation".into()); }
    let s: State = serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_TYPE: induction checkpoint: {e}"))?;
    s.grammar.validate()?;
    if s.schema != SCHEMA || s.complexity == 0 || s.production > s.eligible.len()
        || s.refine_index > s.archive.len() || !matches!(s.phase.as_str(),"construct"|"refine"|"saturated")
        || s.eligible.iter().any(|i|*i>=s.grammar.productions.len())
        || s.representatives.values().any(|i|*i>=s.archive.len())
        || s.archive.iter().enumerate().any(|(slot,t)|t.cost==0||t.outcomes.len()>s.observations.len()
            ||t.composition.as_ref().is_some_and(|c|c.production>=s.grammar.productions.len()||c.operands.values().any(|&i|i>=slot)))
        || s.pending.as_ref().is_some_and(|t|t.term.outcomes.len()>s.observations.len()||t.replacing.is_some_and(|i|i>=s.archive.len())) {
        return Err("E_REVISION: behavioral induction schema or cursors".into());
    }
    if let Some(p)=&s.product {
        if p.choices.len()!=p.holes.len()||p.positions.len()!=p.holes.len()
            || p.choices.iter().flatten().any(|i|*i>=s.archive.len())
            || (p.exact.is_none()&&!p.finished && p.choices.iter().zip(&p.positions).any(|(c,i)|*i>=c.len())) {
            return Err("E_REVISION: induction Cartesian cursor".into());
        }
        if let Some(exact)=&p.exact{
            if exact.target!=s.complexity-1||exact.groups.len()!=p.holes.len()||exact.suffix.len()!=p.holes.len()+1
                ||exact.build_depth>p.holes.len()||exact.depth>p.holes.len()
                ||exact.suffix.last()!=Some(&BTreeSet::from([0]))
                ||p.positions.iter().enumerate().any(|(hole,&pos)|pos>p.choices[hole].len()||((hole<exact.depth||exact.ready)&&pos>=p.choices[hole].len()))
                ||exact.build_depth.checked_sub(1).is_some_and(|depth|exact.build_group>exact.groups[depth].len())
                ||(exact.depth<p.holes.len()&&exact.seek_group>exact.groups[exact.depth].len())
                ||exact.groups.iter().enumerate().any(|(hole,groups)|groups.iter().any(|group|group.positions.is_empty()
                    ||group.positions.windows(2).any(|p|p[0]>=p[1])
                    ||group.positions.iter().any(|&i|p.choices[hole].get(i).is_none_or(|&term|s.archive[term].cost!=group.cost)))){
                return Err("E_REVISION: induction exact-cost index".into());
            }
        }
    }
    Ok(s)
}
fn compatible(wanted: &str, actual: &str) -> bool {
    wanted=="any" || actual=="any" || wanted==actual || (wanted=="number"&&actual=="integer")
}
fn holes(v: &Value, out: &mut BTreeMap<String,String>, depth: usize) -> Result<(),String> {
    if depth>256 { return Err("E_RESOURCE: induction syntax stack admission".into()); }
    if let Some(id)=v.get("$hole").and_then(Value::as_str) {
        let kind=v["type"].as_str().filter(|s|!s.is_empty()).ok_or("E_TYPE: induction hole type")?;
        if v.get("bind").is_some_and(|b|b.as_object().is_none_or(|o|!o.is_empty())) {
            return Err("E_PROFILE: open lexical binder requires scope-directed construction".into());
        }
        if id.is_empty() || out.insert(id.into(),kind.into()).is_some_and(|old|old!=kind) { return Err("E_TYPE: incompatible shared induction hole".into()); }
        return Ok(());
    }
    if v["op"]=="const" { return Ok(()); }
    match v {
        Value::Array(a)=>for x in a { holes(x,out,depth+1)?; },
        Value::Object(o)=>for (k,x) in o { if v["op"]!="match"||k!="pattern" { holes(x,out,depth+1)?; } },
        _=>{}
    } Ok(())
}
fn instantiate(v: &Value, replacements: &BTreeMap<String,Value>) -> Result<Value,String> {
    if let Some(id)=v.get("$hole").and_then(Value::as_str) { return replacements.get(id).cloned().ok_or_else(||format!("E_INVARIANT: unbound induction hole {id}")); }
    if v["op"]=="const" { return Ok(v.clone()); }
    Ok(match v {
        Value::Array(a)=>Value::Array(a.iter().map(|x|instantiate(x,replacements)).collect::<Result<_,_>>()?),
        Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),if v["op"]=="match"&&k=="pattern" {x.clone()}else{instantiate(x,replacements)?}))).collect::<Result<_,String>>()?),
        _=>v.clone()
    })
}
fn reaches_added_function(body:&Value,functions:&BTreeMap<String,Value>,added:&BTreeSet<String>)->bool {
    let mut pending=vec![body];let mut visited=BTreeSet::new();
    while let Some(node)=pending.pop(){
        if node["op"]=="const"{continue;}
        if node["op"]=="call"{if let Some(name)=node["name"].as_str(){
            if added.contains(name){return true;}
            if visited.insert(name){if let Some(function)=functions.get(name){pending.push(&function["body"]);}}
        }}
        match node{Value::Array(a)=>pending.extend(a),Value::Object(o)=>pending.extend(o.iter().filter(|(k,_)|node["op"]!="match"||*k!="pattern").map(|(_,v)|v)),_=>{}}
    }false
}
fn decimal_ratio(text:&str)->Option<BigRational>{
    let (mantissa,exponent)=text.split_once(['e','E']).map(|(m,e)|Some((m,e.parse::<i32>().ok()?))).unwrap_or(Some((text,0)))?;
    let (whole,fraction)=mantissa.split_once('.').unwrap_or((mantissa,""));
    let numerator=BigInt::from_str(&format!("{whole}{fraction}")).ok()?;
    let power=exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?;
    let scale=BigInt::from(10u8).pow(power.unsigned_abs());
    Some(if power>=0{BigRational::from_integer(numerator*scale)}else{BigRational::new(numerator,scale)})
}
fn exact_number(value:&Value)->Option<BigRational>{value.as_number().and_then(|n|decimal_ratio(&n.to_string()))}
fn consistent(rows: &[Observation],tolerances:&BTreeMap<String,f64>) -> Result<(),String> {
    let mut inputs:BTreeMap<String,(Value,Option<(BigRational,BigRational)>,Option<Value>)>=BTreeMap::new();
    for row in rows {
        if row.execution_input.is_some() || row.execution_scope.is_some() { return Err("E_PROFILE: behavioral induction expects direct outputs; use engineering constructor search for staged programs".into()); }
        let pin=digest("control.induction.observed-input",&row.input)?;
        let tolerance=decimal_ratio(&tolerances.get(&row.id).copied().unwrap_or(0.0).to_string()).ok_or("E_NUMERIC: exact uncertainty representation")?;
        let interval=exact_number(&row.output).map(|n|(&n-&tolerance,n+&tolerance));
        let strict=if tolerances.contains_key(&row.id){None}else{Some(row.output.clone())};
        if let Some((prior,prior_interval,required_exact))=inputs.get_mut(&pin) {
            if let (Some(a),Some(b))=(&*required_exact,&strict){if a!=b{return Err("E_EVIDENCE: contradictory outputs for an identical input under exact JSON equality".into());}}
            if required_exact.is_none(){*required_exact=strict;}
            if let (Some((a,b)),Some((c,d)))=(prior_interval.clone(),interval){
                let common=(a.max(c),b.min(d));
                if common.0>common.1{return Err("E_EVIDENCE: contradictory outputs for an identical input; investigate missing state, variables, uncertainty or source conflict before deterministic induction".into());}
                *prior_interval=Some(common);
            }else if prior!=&row.output{return Err("E_EVIDENCE: contradictory outputs for an identical input".into());}
        }else{inputs.insert(pin,(row.output.clone(),interval,strict));}
    } Ok(())
}
pub(crate) fn tolerances(q:&Value,rows:&[Observation])->Result<BTreeMap<String,f64>,String>{
    let values:BTreeMap<String,f64>=serde_json::from_value(q.get("absoluteTolerances").cloned().unwrap_or(json!({}))).map_err(|e|format!("E_TYPE: observation tolerances: {e}"))?;
    for(id,tolerance)in &values{
        if !tolerance.is_finite()||*tolerance<0.0||rows.iter().find(|r|&r.id==id).is_none_or(|r|r.output.as_f64().is_none()){
            return Err("E_EVIDENCE: finite nonnegative tolerances must identify actual numeric observations".into());
        }
    }Ok(values)
}
pub fn start(q: &Value) -> Result<Value,String> {
    let grammar=Grammar::read(&q["grammar"])?;
    let observations=engineering::observations(&q["observations"],true)?;
    let absolute_tolerances=tolerances(q,&observations)?;consistent(&observations,&absolute_tolerances)?;
    let mut eligible=Vec::new(); let mut excluded=Vec::new();
    for (i,p) in grammar.productions.iter().enumerate() {
        let result=if p.requires.is_empty(){holes(&p.template,&mut BTreeMap::new(),0)}else{Err("E_PROFILE: free lexical variables require scope-directed construction".into())};
        match result { Ok(())=>eligible.push(i), Err(reason)=>excluded.push(json!({"production":p.id,"reason":reason})) }
    }
    if eligible.is_empty() { return Err("E_GAP: no closed compositional source productions; source-directed engineering search remains available".into()); }
    let source_roots=observations.iter().map(|r|r.source_root.clone()).chain(grammar.productions.iter().flat_map(|p|p.source_roots.clone())).chain(grammar.source_digests.keys().cloned()).collect();
    let objective=q["objectiveId"].as_str().filter(|s|!s.is_empty()).map(str::to_owned)
        .unwrap_or(digest("control.induction.objective",&json!({"grammar":grammar,"observations":observations}))?);
    seal(&State{schema:SCHEMA.into(),objective,grammar,observations,source_roots,absolute_tolerances,
        archive:vec![],representatives:BTreeMap::new(),seen:BTreeSet::new(),eligible,excluded,
        complexity:1,production:0,product:None,pending:None,phase:"construct".into(),refine_index:0,
        generation:0,transitions:0,native_steps:0,observation_runs:0,equivalent_alternatives:0,invalid_terms:0,revision:0,
        cost_index_steps:0,productive_combinations:0,legacy_wrong_cost:0,cached_operand_evaluations:0})
}
fn product(s: &State, p: &Production) -> Result<Product,String> {
    let mut h=BTreeMap::new(); holes(&p.template,&mut h,0)?;
    let choices:Vec<Vec<usize>>=h.values().map(|kind|s.representatives.values().copied()
        .filter(|&i|s.archive[i].cost<s.complexity && compatible(kind,&s.archive[i].result_type)).collect()).collect();
    let finished=choices.iter().any(Vec::is_empty)||(choices.is_empty()&&s.complexity!=1);
    let groups=choices.iter().map(|options|{
        let mut by_cost:BTreeMap<u64,Vec<usize>>=BTreeMap::new();
        for(position,&index)in options.iter().enumerate(){by_cost.entry(s.archive[index].cost).or_default().push(position);}
        by_cost.into_iter().map(|(cost,positions)|CostGroup{cost,positions}).collect()
    }).collect();
    let mut suffix=vec![BTreeSet::new();choices.len()+1];suffix[choices.len()].insert(0);
    let exact=ExactProduct{target:s.complexity-1,groups,suffix,build_depth:choices.len(),build_group:0,build_after:None,depth:0,seek_group:0,best:None,ready:choices.is_empty()};
    Ok(Product{holes:h.keys().cloned().collect(),positions:vec![0;choices.len()],choices,finished,exact:Some(exact)})
}
fn advance(p: &mut Product) {
    if let Some(exact)=&mut p.exact{
        exact.ready=false;exact.seek_group=0;exact.best=None;
        if p.positions.is_empty(){p.finished=true;}else{exact.depth=p.positions.len()-1;p.positions[exact.depth]+=1;}
        return;
    }
    for i in (0..p.positions.len()).rev() {
        p.positions[i]+=1; if p.positions[i]<p.choices[i].len() { return; } p.positions[i]=0;
    } p.finished=true;
}
/// A scheduling transition builds one reachable cost or examines one distinct
/// operand cost, never an entire Cartesian block. All operands remain present
/// in their original deterministic order. The suffix index is an exact sum
/// constraint; it cannot reject a tuple of the requested structural complexity.
fn product_step(p:&mut Product,archive:&[Term])->Result<(bool,u64),String>{
    let Some(exact)=&mut p.exact else{return Ok((true,0));};
    if p.finished{return Ok((false,0));}
    if exact.ready{return Ok((true,0));}
    if exact.build_depth>0{
        let depth=exact.build_depth-1;
        if exact.build_group==exact.groups[depth].len(){
            exact.build_depth-=1;exact.build_group=0;exact.build_after=None;
            if exact.build_depth==0&&!exact.suffix[0].contains(&exact.target){p.finished=true;}
            return Ok((false,0));
        }
        let tail=match exact.build_after{
            Some(after)=>exact.suffix[depth+1].range((Excluded(after),Unbounded)).next().copied(),
            None=>exact.suffix[depth+1].first().copied(),
        };
        let Some(tail)=tail else{exact.build_group+=1;exact.build_after=None;return Ok((false,0));};
        exact.build_after=Some(tail);
        let cost=exact.groups[depth][exact.build_group].cost;
        let added=cost.checked_add(tail).filter(|&sum|sum<=exact.target).is_some_and(|sum|exact.suffix[depth].insert(sum));
        return Ok((false,if added{96}else{0}));
    }
    let depth=exact.depth;
    if depth==p.holes.len(){exact.ready=true;return Ok((true,0));}
    let spent=p.choices.iter().zip(&p.positions).take(depth).try_fold(0u64,|sum,(rows,&pos)|{
        sum.checked_add(archive[rows[pos]].cost).ok_or("E_RESOURCE: induction prefix cost")
    })?;
    let remaining=exact.target.checked_sub(spent).ok_or("E_INVARIANT: induction exact-cost prefix")?;
    if depth+1==p.holes.len(){
        // The last operand has one exact required cost. Binary lookup avoids
        // rescanning every cost group for each member of a large equivalence
        // class. Posting positions still impose the original alternative order.
        let next=exact.groups[depth].binary_search_by_key(&remaining,|group|group.cost).ok().and_then(|i|{
            let positions=&exact.groups[depth][i].positions;
            positions.get(positions.partition_point(|&pos|pos<p.positions[depth])).copied()
        });
        if let Some(next)=next{p.positions[depth]=next;exact.depth+=1;exact.ready=true;return Ok((true,0));}
        if depth==0{p.finished=true;}else{p.positions[depth]=0;exact.depth-=1;p.positions[exact.depth]+=1;}
        return Ok((false,0));
    }
    if let Some(group)=exact.groups[depth].get(exact.seek_group){
        exact.seek_group+=1;
        if remaining.checked_sub(group.cost).is_some_and(|rest|exact.suffix[depth+1].contains(&rest)){
            if let Some(&next)=group.positions.get(group.positions.partition_point(|&pos|pos<p.positions[depth])){
                exact.best=Some(exact.best.map_or(next,|prior|prior.min(next)));
            }
        }
        return Ok((false,0));
    }
    exact.seek_group=0;
    if let Some(next)=exact.best.take(){
        p.positions[depth]=next;exact.depth+=1;
        if exact.depth<p.holes.len(){p.positions[exact.depth]=0;}
    }else if depth==0{p.finished=true;}
    else{p.positions[depth]=0;exact.depth-=1;p.positions[exact.depth]+=1;}
    Ok((false,0))
}
fn fitted(t: &Term, rows: &[Observation],tolerances:&BTreeMap<String,f64>) -> bool {
    t.outcomes.len()==rows.len() && t.outcomes.iter().zip(rows).all(|(o,r)|o["state"]=="observed-execution"&&
        o.get("value").is_some_and(|value|observed_matches(value,&r.output,tolerances.get(&r.id).copied())))
}
/// Both construction strategies retain the same exact observation criterion.
/// Explicit numeric uncertainty does not convert integer inputs to binary64.
pub(crate) fn observed_matches(actual:&Value,expected:&Value,tolerance:Option<f64>)->bool {
    actual==expected||tolerance.filter(|t|t.is_finite()&&*t>=0.0).is_some_and(|t|exact_number(actual).zip(exact_number(expected))
        .zip(decimal_ratio(&t.to_string())).is_some_and(|((a,b),t)|if a>=b{a-b<=t}else{b-a<=t}))
}
fn as_program(s: &State, t: &Term) -> Value { engineering::program(t.body.clone(),&s.grammar.functions) }
fn observation_program(s:&State,t:&Term,observation:usize)->Result<(Value,u64),String>{
    let Some(composition)=&t.composition else{return Ok((as_program(s,t),0));};
    let production=s.grammar.productions.get(composition.production).ok_or("E_REVISION: composed source production")?;
    let mut operands=BTreeMap::new();let mut cached=0;
    for(name,&index)in &composition.operands{
        let term=s.archive.get(index).ok_or("E_REVISION: composed operand dependency")?;
        let value=term.outcomes.get(observation).filter(|v|v["state"]=="observed-execution").and_then(|v|v.get("value"));
        // Only actual successful native values are substitutable. In particular
        // an error in an unused conditional branch must retain its lazy source
        // expression. Expected outputs, tolerance intervals and errors are
        // never inserted as values or used as execution input.
        let operand=if let Some(value)=value{cached+=1;json!({"op":"const","value":value})}else{term.body.clone()};
        operands.insert(name.clone(),operand);
    }
    Ok((engineering::program(instantiate(&production.template,&operands)?,&s.grammar.functions),cached))
}
fn candidate(s: &State, t: &Term) -> Result<Value,String> {
    let program=as_program(s,t); let analysis=engineering::analyze_program(&program,None)?;
    Ok(json!({"schema":"asterion.control.constructed-procedure/1","program":program,
        "programDigest":digest("control.engineering.source",&program)?,
        "constructedBy":"native-behavioral-compositional-induction","productionDerivation":t.derivation,
        "trainingRoots":s.source_roots,"fit":{"allObservedCasesMatched":true,"observations":s.observations.iter().map(|r|r.id.clone()).collect::<Vec<_>>(),"outputs":t.outcomes,
            "criterion":"exact values unless explicit original measurement tolerances supplied","absoluteTolerances":s.absolute_tolerances,
            "execution":"pure closed source composition with same-input native operand memoization; independent assessment executes the complete original candidate"},
        "concept":{"operationalRepresentation":"asterion.program/1","sourceSemantics":analysis,"complexity":t.cost},
        "attribution":{"external":"generic induction/search/runtime mechanisms, source availability and actual observations","native":"typed composition, behavior discrimination and resulting procedure",
            "suppliedTargetProgram":null,"programNoveltyQualified":false,"noveltyRequiresOriginalArtifactComparison":true},
        "independentQualification":false,"activationAuthorized":false,"generalEngineeringQualified":false,
        "equivalenceScope":"identical outcomes only on acquired observations; aliases retained for counterexample refinement"}))
}
fn admit_representative(s: &mut State, index: usize) -> Result<(),String> {
    let t=&s.archive[index];
    let pin=digest("control.induction.observational-equivalence",&json!({"type":t.result_type,"outcomes":t.outcomes}))?;
    if let Some(&old)=s.representatives.get(&pin) {
        if (t.cost,&t.syntax)<(s.archive[old].cost,&s.archive[old].syntax) { s.representatives.insert(pin,index); }
        s.equivalent_alternatives=s.equivalent_alternatives.checked_add(1).ok_or("E_RESOURCE: equivalence counter")?;
    } else { s.representatives.insert(pin,index); } Ok(())
}
fn number(q: &Value,key: &str,default:u64) -> Result<u64,String> {
    q.get(key).map(|v|v.as_u64().filter(|n|*n>0).ok_or_else(||format!("E_TYPE: positive exact induction grant {key}"))).unwrap_or(Ok(default))
}
pub fn resume(cp: &Value, grant: &Value, cancel: &AtomicBool) -> Result<Value,String> {
    if !grant.is_null() && !grant.is_object() { return Err("E_TYPE: induction grant object".into()); }
    let mut s=open(cp)?;
    let turns=number(grant,"steps",4096)?; let vm_steps=number(grant,"executionSteps",1024)?;
    let primitive=number(grant,"primitiveWork",1_000_000)?; let memory=number(grant,"memoryBytes",64<<20)?;
    let before=s.transitions; let before_runs=s.observation_runs; let before_native=s.native_steps;
    let mut state="suspended"; let mut blocker=json!({"kind":"renewable-work-grant"}); let mut found=None;
    let mut resident=engineering::resident_bytes(&encode(&s)?)?.saturating_mul(2);
    while s.transitions-before<turns {
        if cancel.load(Ordering::Acquire) { blocker=json!({"kind":"interrupted"});break; }
        if resident>=memory { blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break; }
        if s.phase=="saturated" { state="awaiting-evidence";blocker=json!({"kind":"observational-closure","requires":"additional observations or original source productions","objectiveSolved":false});break; }
        s.transitions=s.transitions.checked_add(1).ok_or("E_RESOURCE: induction progress counter")?;
        if let Some(mut trial)=s.pending.take() {
            if trial.term.outcomes.len()==s.observations.len() {
                let index=if let Some(i)=trial.replacing {s.archive[i]=trial.term;i}else{s.archive.push(trial.term);s.archive.len()-1};
                admit_representative(&mut s,index)?;
                let matched=fitted(&s.archive[index],&s.observations,&s.absolute_tolerances)&&compatible(&s.grammar.start,&s.archive[index].result_type);
                if s.phase=="refine" {s.refine_index+=1;}
                resident=engineering::resident_bytes(&encode(&s)?)?.saturating_mul(2);
                if matched { found=Some(candidate(&s,&s.archive[index])?);state="candidate";blocker=Value::Null;break; }
                continue;
            }
            let observation=&s.observations[trial.term.outcomes.len()];
            if trial.vm.is_none() {
                let p=as_program(&s,&trial.term);let a=engineering::analyze_program(&p,None)?;
                if a["pure"]!=true || a["freeVariables"].as_array().is_none_or(|v|!v.is_empty()) {
                    if trial.replacing.is_some(){return Err("E_REVISION: source refinement changed retained term closure or purity".into());}
                    s.invalid_terms+=1;continue;
                }
                let (execution,cached)=observation_program(&s,&trial.term,trial.term.outcomes.len())?;
                trial.vm=Some(continuation::start(&execution,&observation.input)?);
                s.cached_operand_evaluations=s.cached_operand_evaluations.checked_add(cached).ok_or("E_RESOURCE: induction memoization counter")?;
            }
            let pending_size=engineering::resident_bytes(&encode(&trial)?)?.saturating_mul(2);
            if resident.saturating_add(pending_size)>=memory {
                blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(pending_size).saturating_add(1)});s.pending=Some(trial);break;
            }
            let actual=continuation::resume(trial.vm.as_ref().unwrap(),&json!({"steps":vm_steps,"primitiveWork":primitive,"memoryBytes":memory-resident-pending_size}),cancel)?;
            s.native_steps=s.native_steps.checked_add(actual["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: induction execution counter")?;
            trial.vm=Some(actual["checkpoint"].clone());
            match actual["state"].as_str().unwrap_or("") {
                "suspended"=>{blocker=actual["blocker"].clone();for field in ["minimumMemoryBytes","requestedMemoryBytes"]{if let Some(n)=blocker[field].as_u64(){blocker[field]=json!(n.saturating_add(resident).saturating_add(pending_size));}}s.pending=Some(trial);break;},
                "blocked"=>{
                    let error=actual["blocker"]["detail"].as_str().unwrap_or("");
                    if error.starts_with("E_UNSUPPORTED")||error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED") {
                        blocker=json!({"kind":"missing-execution-competence","detail":actual["blocker"],"scientificCounterevidence":false});state="blocked";s.pending=Some(trial);break;
                    }
                    trial.term.outcomes.push(json!({"state":if error.contains("owned function unavailable"){"execution-gap"}else{"domain-error"},"error":actual["blocker"]}));
                },
                "completed"=>trial.term.outcomes.push(json!({"state":"observed-execution","value":actual["result"]})),
                _=>return Err("E_INVARIANT: induction native execution state".into())
            }
            trial.vm=None;s.observation_runs=s.observation_runs.checked_add(1).ok_or("E_RESOURCE: induction observation counter")?;
            s.pending=Some(trial);continue;
        }
        if s.phase=="refine" {
            if s.refine_index<s.archive.len() {
                s.pending=Some(Trial{term:s.archive[s.refine_index].clone(),vm:None,replacing:Some(s.refine_index)});continue;
            }
            s.phase="construct".into();s.complexity=1;s.production=0;s.product=None;continue;
        }
        if s.production==s.eligible.len() {
            let max_cost=s.representatives.values().map(|&i|s.archive[i].cost).max().unwrap_or(0);
            let max_arity=s.eligible.iter().map(|&i|{let mut h=BTreeMap::new();holes(&s.grammar.productions[i].template,&mut h,0).map(|_|h.len()as u64)}).collect::<Result<Vec<_>,_>>()?.into_iter().max().unwrap_or(0);
            if s.complexity>=max_cost.saturating_mul(max_arity).saturating_add(1) { s.phase="saturated".into();continue; }
            s.complexity=s.complexity.checked_add(1).ok_or("E_RESOURCE: induction structural complexity")?;
            s.production=0;s.product=None;continue;
        }
        let p=&s.grammar.productions[s.eligible[s.production]];
        if s.product.is_none() {
            let index=product(&s,p)?;
            resident=resident.saturating_add(engineering::resident_bytes(&encode(&index)?)?.saturating_mul(2));
            s.product=Some(index);
            if resident>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break;}
        }
        let mut combinations=s.product.take().unwrap();
        if combinations.finished {s.production+=1;continue;}
        let (ready,added_bytes)=product_step(&mut combinations,&s.archive)?;
        resident=resident.saturating_add(added_bytes);
        if !ready{s.cost_index_steps=s.cost_index_steps.saturating_add(1);s.product=Some(combinations);continue;}
        let indices:Vec<_>=combinations.choices.iter().zip(&combinations.positions).map(|(c,i)|c[*i]).collect();
        let cost=indices.iter().try_fold(1u64,|n,&i|n.checked_add(s.archive[i].cost).ok_or("E_RESOURCE: induction term cost"))?;
        if cost!=s.complexity {s.legacy_wrong_cost=s.legacy_wrong_cost.saturating_add(1);advance(&mut combinations);s.product=Some(combinations);continue;}
        let replacements:BTreeMap<_,_>=combinations.holes.iter().zip(&indices).map(|(h,&i)|(h.clone(),s.archive[i].body.clone())).collect();
        let body=instantiate(&p.template,&replacements)?;let syntax=digest("control.induction.syntax",&body)?;
        if s.seen.contains(&syntax) {advance(&mut combinations);s.product=Some(combinations);continue;}
        let composition=Composition{production:s.eligible[s.production],operands:combinations.holes.iter().cloned().zip(indices.iter().copied()).collect()};
        let mut derivation=vec![p.id.clone()];for i in indices {derivation.extend(s.archive[i].derivation.iter().cloned());}
        let term=Term{body,result_type:p.result_type.clone(),cost,derivation,outcomes:vec![],syntax:syntax.clone(),composition:Some(composition)};
        let projected=engineering::resident_bytes(&encode(&term)?)?.saturating_mul(4).saturating_add(512);
        if resident.saturating_add(projected)>=memory {
            s.product=Some(combinations);
            blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(projected).saturating_add(1)});break;
        }
        advance(&mut combinations);s.product=Some(combinations);s.seen.insert(syntax);resident=resident.saturating_add(projected);
        s.productive_combinations=s.productive_combinations.saturating_add(1);
        s.pending=Some(Trial{term,vm:None,replacing:None});
    }
    s.revision=s.revision.checked_add(1).ok_or("E_RESOURCE: induction revision")?;
    let mut response=json!({"state":state,"objectiveComplete":false,"checkpoint":seal(&s)?,"blocker":blocker,
        "progress":{"transitionsThisGrant":s.transitions-before,"transitionsTotal":s.transitions,"observationRunsThisGrant":s.observation_runs-before_runs,
            "observationRunsTotal":s.observation_runs,"nativeStepsThisGrant":s.native_steps-before_native,"nativeStepsTotal":s.native_steps,
            "structuresEvaluated":s.archive.len(),"behaviorClasses":s.representatives.len(),"equivalentAlternativesRetained":s.equivalent_alternatives,
            "exactCostIndexTransitions":s.cost_index_steps,"productiveCombinations":s.productive_combinations,"legacyWrongCostTuples":s.legacy_wrong_cost,
            "cachedOperandEvaluations":s.cached_operand_evaluations,
            "complexity":s.complexity,"evidenceGeneration":s.generation,"refinementCursor":s.refine_index,"phase":s.phase,"revision":s.revision},
        "sourceRoots":s.source_roots,"excludedProductions":s.excluded,"independentQualification":false,"activationAuthorized":false,
        "searchScope":"closed source-acquired compositions; observational equivalence, not universal equivalence; scope-binding productions use existing engineering search",
        "searchMechanism":{"composition":"resumable exact-cost suffix index with original alternative order","intermediateReuse":"actual successful pure operand values on identical observation input",
            "preservation":"all observed-equivalence aliases retained; legacy Cartesian cursors resume unchanged; no beam or plausibility pruning"},"lifetimeAllowance":null});
    if let Some(c)=found {response["candidate"]=c;} Ok(response)
}
pub fn refine(q: &Value) -> Result<Value,String> {
    let mut s=open(&q["checkpoint"])?;
    if s.pending.is_some() || s.phase=="refine" {return Err("E_CONFLICT: finish the active term before changing its evidence".into());}
    let incoming=if q.get("observations").is_some(){engineering::observations(&q["observations"],true)?}else{vec![]};
    if incoming.is_empty()&&q.get("grammar").is_none(){return Err("E_EVIDENCE: new observations or source productions required".into());}
    let mut invalidated=0usize;
    if let Some(value)=q.get("grammar"){
        let next=Grammar::read(value)?;
        if next.start!=s.grammar.start||next.productions.len()<s.grammar.productions.len()
            ||s.grammar.productions.iter().zip(&next.productions).any(|(a,b)|a.id!=b.id||a.template!=b.template||a.result_type!=b.result_type||a.requires!=b.requires||a.source_roots.iter().any(|r|!b.source_roots.contains(r)))
            ||s.grammar.functions.iter().any(|(name,body)|next.functions.get(name)!=Some(body))
            ||s.grammar.source_digests.iter().any(|(id,pin)|next.source_digests.get(id)!=Some(pin)){
            return Err("E_REVISION: acquired source refinement must preserve existing production and function semantics".into());
        }
        let added:BTreeSet<_>=next.functions.keys().filter(|name|!s.grammar.functions.contains_key(*name)).cloned().collect();
        for term in &mut s.archive{
            // A formerly missing function may turn a domain error into a value.
            // Preserve independent cached results; invalidate only the actual
            // direct/transitive dependency closure affected by added source.
            if reaches_added_function(&term.body,&next.functions,&added){invalidated+=term.outcomes.len();term.outcomes.clear();}
        }
        for i in s.grammar.productions.len()..next.productions.len(){
            let p=&next.productions[i];let result=if p.requires.is_empty(){holes(&p.template,&mut BTreeMap::new(),0)}else{Err("E_PROFILE: free lexical variables".into())};
            match result{Ok(())=>s.eligible.push(i),Err(reason)=>s.excluded.push(json!({"production":p.id,"reason":reason}))}
        }
        s.source_roots.extend(next.productions.iter().flat_map(|p|p.source_roots.iter().cloned()));
        s.source_roots.extend(next.source_digests.keys().cloned());s.grammar=next;
    }
    s.absolute_tolerances.extend(tolerances(q,&incoming)?);
    let mut ids:BTreeSet<_>=s.observations.iter().map(|r|r.id.clone()).collect();
    for row in &incoming {if !ids.insert(row.id.clone()){return Err("E_EVIDENCE: refinement observation identity already exists".into());}}
    let previous=s.observations.len();s.source_roots.extend(incoming.iter().map(|r|r.source_root.clone()));s.observations.extend(incoming);consistent(&s.observations,&s.absolute_tolerances)?;
    s.representatives.clear();s.phase="refine".into();s.refine_index=0;s.product=None;
    s.generation=s.generation.checked_add(1).ok_or("E_RESOURCE: evidence generation")?;
    Ok(json!({"state":"suspended","checkpoint":seal(&s)?,"objectiveComplete":false,
        "previousObservationExecutionsReplayed":0,"previousObservations":previous,
        "previousObservationExecutionsInvalidated":invalidated,
        "refinement":"execute new observations and source-affected cached observations only, then reopen composition with newly distinguished behaviors"}))
}
/// Recover a fitted operational alternative from the original authenticated
/// discovery state. A later reuse request cannot replace its body or shorten
/// its transitive acquisition lineage with a detached candidate description.
pub(crate) fn recover_candidate(cp:&Value,program_digest:&str)->Result<Value,String>{
    let s=open(cp)?;
    for term in &s.archive{
        if fitted(term,&s.observations,&s.absolute_tolerances)&&compatible(&s.grammar.start,&term.result_type){
            let result=candidate(&s,term)?;
            if result["programDigest"]==program_digest{return Ok(result);}
        }
    }
    Err("E_REVISION: requested fitted candidate is absent from the retained induction state".into())
}
pub fn execute_cancelable(q: &Value, cancel: &AtomicBool) -> Result<Value,String> {
    match q["operation"].as_str().unwrap_or("") {
        "cognition.induction.start"=>resume(&start(q)?,q.get("grant").unwrap_or(&Value::Null),cancel),
        "cognition.induction.resume"=>resume(&q["checkpoint"],q.get("grant").unwrap_or(&Value::Null),cancel),
        "cognition.induction.refine"=>refine(q),
        "cognition.induction.hypotheses"=>{
            let s=open(&q["checkpoint"])?;
            let candidates=s.archive.iter().filter(|t|fitted(t,&s.observations,&s.absolute_tolerances)&&compatible(&s.grammar.start,&t.result_type)).map(|t|candidate(&s,t)).collect::<Result<Vec<_>,_>>()?;
            Ok(json!({"candidates":candidates,"sourceRoots":s.source_roots,"independentQualification":false}))
        },
        "cognition.induction.retract"=>{
            let s=open(&q["checkpoint"])?;
            let removed:BTreeSet<String>=serde_json::from_value(q["removeSources"].clone()).map_err(|e|e.to_string())?;
            if !s.source_roots.is_disjoint(&removed) {Ok(json!({"state":"needs-reacquisition","invalidated":true,"checkpoint":null,"derivedProceduresRetained":false}))}
            else{Ok(json!({"state":"unchanged","invalidated":false,"checkpoint":q["checkpoint"]}))}
        },
        _=>Err("E_OPERATION: unknown behavioral induction operation".into())
    }
}

#[cfg(test)]
mod productive_tests {
    use super::*;

    fn state(costs:&[u64],arity:usize,target:u64)->State {
        let template=json!({"op":"array","items":(0..arity).map(|i|json!({"$hole":format!("h{i}"),"type":"integer"})).collect::<Vec<_>>()});
        let checkpoint=start(&json!({"grammar":{"schema":"asterion.control.program-productions/1","start":"array","productions":[{
            "id":"composition","resultType":"array","template":template,"sourceRoots":["original/source"]}]},
            "observations":[{"id":"fit","sourceRoot":"fit/source","input":{},"output":[],"partition":"fit"}]})).unwrap();
        let mut s=open(&checkpoint).unwrap();s.complexity=target+1;
        for(i,&cost)in costs.iter().enumerate(){
            s.archive.push(Term{body:json!({"op":"const","value":i}),result_type:"integer".into(),cost,derivation:vec![format!("leaf-{i}")],
                outcomes:vec![json!({"state":"observed-execution","value":i})],syntax:format!("syntax-{i}"),composition:None});
            s.representatives.insert(format!("{:06}",i),i);
        }
        s
    }
    fn collect(mut p:Product,s:&State)->(Vec<Vec<usize>>,usize){
        let mut out=vec![];
        for steps in 0..1_000_000 {
            if p.finished{return(out,steps);}
            let(ready,_)=product_step(&mut p,&s.archive).unwrap();
            if ready{
                let selected=p.choices.iter().zip(&p.positions).map(|(rows,&pos)|rows[pos]).collect::<Vec<_>>();
                if selected.iter().map(|&i|s.archive[i].cost).sum::<u64>()==s.complexity-1{out.push(selected);}
                advance(&mut p);
            }
            // Exercise every intermediate DP, prefix and posting cursor.
            p=serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        }
        panic!("finite product regression watchdog");
    }
    #[test]
    fn indexed_product_matches_exhaustive_cartesian_order_and_restarts(){
        for arity in 0..=4{for target in 1..=12{
            let s=state(&[1,2,2,4,7],arity,target);let exact=product(&s,&s.grammar.productions[0]).unwrap();
            let mut legacy=exact.clone();legacy.exact=None;
            let(expected,_)=collect(legacy,&s);let(actual,_)=collect(exact,&s);
            assert_eq!(actual,expected,"arity {arity}, target {target}");
        }}
    }
    #[test]
    fn suffix_cost_index_avoids_complete_wrong_cost_cartesian_regions(){
        let costs=(2..=11).flat_map(|cost|std::iter::repeat_n(cost,8)).collect::<Vec<_>>();
        let s=state(&costs,2,22);let exact=product(&s,&s.grammar.productions[0]).unwrap();let mut legacy=exact.clone();legacy.exact=None;
        let(expected,old_steps)=collect(legacy,&s);let(actual,new_steps)=collect(exact,&s);
        assert_eq!(actual,expected);assert_eq!(actual.len(),64);
        assert!(new_steps*5<old_steps,"exact index {new_steps} versus Cartesian {old_steps}");
    }
    #[test]
    fn memoization_uses_actual_values_and_preserves_lazy_error_operands(){
        let mut s=state(&[1,1],2,2);
        s.grammar.productions[0].template=json!({"op":"if","condition":{"op":"const","value":true},"then":{"$hole":"h0","type":"integer"},"else":{"$hole":"h1","type":"integer"}});
        s.archive[0].outcomes[0]=json!({"state":"observed-execution","value":17});
        s.archive[1].body=json!({"op":"get","value":{"op":"const","value":{}},"path":"/missing"});
        s.archive[1].outcomes[0]=json!({"state":"domain-error","error":{"detail":"unavailable property"}});
        let composition=Composition{production:0,operands:BTreeMap::from([("h0".into(),0),("h1".into(),1)])};
        let replacements=composition.operands.iter().map(|(name,&i)|(name.clone(),s.archive[i].body.clone())).collect();
        let body=instantiate(&s.grammar.productions[0].template,&replacements).unwrap();
        let term=Term{body,result_type:"integer".into(),cost:3,derivation:vec![],outcomes:vec![],syntax:"new".into(),composition:Some(composition)};
        let(program,cached)=observation_program(&s,&term,0).unwrap();
        assert_eq!(cached,1);assert_eq!(program["body"]["then"],json!({"op":"const","value":17}));
        assert_eq!(program["body"]["else"],s.archive[1].body);
        assert_ne!(program["body"]["then"]["value"],s.observations[0].output,"expected values must not enter candidate execution");
    }
}
