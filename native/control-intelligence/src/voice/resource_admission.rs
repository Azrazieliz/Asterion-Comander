//! Renewable native acoustic memory admission. Dimensions are checked, and
//! actual host memory (and any narrower operator reservation) decides which
//! architecture/artifact fits today. No source/request can acquire authority
//! from a resource observation. Existing binary and learned states are unchanged.
use std::sync::atomic::{AtomicU64,Ordering};
const MIB:usize=1024*1024;
// When no physical observation is available, retain only the previous
// conservative artifact envelope. A new measured host grant permits growth.
const UNOBSERVED_GRANT:usize=8*MIB;
static PLATFORM_AVAILABLE:AtomicU64=AtomicU64::new(u64::MAX);
/// Package-internal Android host observation; not a voice JSON operation.
pub fn observe_platform_memory(bytes:u64){PLATFORM_AVAILABLE.store(bytes,Ordering::Release);}
fn number(path:&std::path::Path)->Option<u64>{std::fs::read_to_string(path).ok()?.trim().parse().ok()}
fn cgroup_remaining(root:&std::path::Path,limit:&str,used:&str)->Option<u64>{
    number(&root.join(limit)).filter(|&n|n<(i64::MAX/2)as u64).zip(number(&root.join(used))).map(|(max,used)|max.saturating_sub(used))
}
fn actual_cgroup_remaining()->Option<u64>{
    let root=std::path::Path::new("/sys/fs/cgroup");
    let v2=cgroup_remaining(root,"memory.max","memory.current");
    let v1=cgroup_remaining(&root.join("memory"),"memory.limit_in_bytes","memory.usage_in_bytes");
    let paths=std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let local=paths.lines().filter_map(|line|{
        let mut fields=line.splitn(3,':');let id=fields.next()?;let controllers=fields.next()?;let path=fields.next()?;
        let relative=std::path::Path::new(path.trim_start_matches('/'));
        if relative.components().any(|c|!matches!(c,std::path::Component::Normal(_))){return None;}
        if id=="0"&&controllers.is_empty(){
            relative.ancestors().filter_map(|ancestor|cgroup_remaining(&root.join(ancestor),"memory.max","memory.current")).min()
        }else if controllers.split(',').any(|controller|controller=="memory"){
            relative.ancestors().filter_map(|ancestor|cgroup_remaining(&root.join("memory").join(ancestor),"memory.limit_in_bytes","memory.usage_in_bytes")).min()
        }else{None}
    }).min();
    [v2,v1,local].into_iter().flatten().min()
}
fn available_memory()->Option<u64>{
    let mem=std::fs::read_to_string("/proc/meminfo").ok().and_then(|s|s.lines().find(|line|line.starts_with("MemAvailable:"))
        .and_then(|line|line.split_ascii_whitespace().nth(1)).and_then(|n|n.parse::<u64>().ok()).and_then(|kb|kb.checked_mul(1024)));
    let platform=PLATFORM_AVAILABLE.load(Ordering::Acquire);
    [mem,actual_cgroup_remaining(),(platform!=u64::MAX).then_some(platform)].into_iter().flatten().min()
}
/// Voice is one concurrent workload, not entitled to all available memory.
/// The existing local acquisition operator may request a *smaller* grant.
/// A missing system observation never becomes an unlimited resource grant.
pub fn current_grant()->usize{
    let observed=available_memory().map(|b|usize::try_from(b/8).unwrap_or(usize::MAX/8)).unwrap_or(UNOBSERVED_GRANT);
    match std::env::var("ASTERION_CONTROL_ACOUSTIC_MEMORY_BYTES"){
        Ok(value)=>value.parse::<usize>().map(|n|n.min(observed)).unwrap_or(0),
        Err(std::env::VarError::NotPresent)=>observed,
        Err(_)=>0,
    }
}
pub fn require(bytes:usize,label:&str)->Result<(),String>{
    let actual=current_grant();
    if bytes>actual{return Err(format!("E_RESOURCE: native acoustic {label} needs {bytes} bytes; current renewable memory admission {actual} bytes"));}
    Ok(())
}
pub fn bytes(count:usize,copies:usize)->Result<usize,String>{
    count.checked_mul(std::mem::size_of::<f64>()).and_then(|n|n.checked_mul(copies)).ok_or_else(||"E_RESOURCE: acoustic numerical extent overflow".into())
}
pub fn zeros(count:usize,label:&str)->Result<Vec<f64>,String>{
    let extent=bytes(count,1)?;require(extent,label)?;
    let mut result=Vec::new();result.try_reserve_exact(count).map_err(|_|format!("E_RESOURCE: native acoustic {label} allocation unavailable"))?;result.resize(count,0.0);Ok(result)
}
/// Serialized bytes coexist with decoded weights, validation, checkpoint
/// serialization and the host's live audio buffers. Optimizer has two
/// tensors; both bounds increase/decrease with the same physical grant.
pub fn model_file_limit()->usize{current_grant()/8}
pub fn optimizer_file_limit()->usize{current_grant()/4}

/// Match the existing binary header allowance before spending any fitting
/// work on an architecture that cannot publish its exact recoverable state.
pub fn require_checkpoint(count:usize)->Result<(),String>{
    let header=12+64*1024usize;
    let model=bytes(count,1)?.checked_add(header).ok_or("E_RESOURCE: acoustic model checkpoint extent")?;
    let optimizer=bytes(count,2)?.checked_add(header).ok_or("E_RESOURCE: acoustic optimizer checkpoint extent")?;
    if model>model_file_limit()||optimizer>optimizer_file_limit(){
        return Err(format!("E_RESOURCE: acoustic model/optimizer checkpoint needs {model}/{optimizer} bytes; current renewable admission {}/{}",model_file_limit(),optimizer_file_limit()));
    }Ok(())
}
