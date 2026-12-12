use super::*;
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;
fn atom(p:&str,args:Value)->Atom{serde_json::from_value(json!({"predicate":p,"arguments":args})).unwrap()}
fn fact(id:&str,p:&str,args:Value,source:&str)->Fact{Fact{id:id.into(),atom:atom(p,args),epistemic:Epistemic::Observed,sources:vec![source.into()],valid:Interval::default()}}
fn rule(id:&str,from:&str,to:&str)->Rule{Rule{id:id.into(),premises:vec![atom(from,json!([{"var":"x"}]))],conclusion:atom(to,json!([{"var":"x"}])),sources:vec![format!("spec/{id}")],epistemic:Epistemic::Trusted}}
fn finish(s:&mut ReasonState){let mut steps=0;while s.step().unwrap(){steps+=1;assert!(steps<100000,"finite test closure failed to converge");}}
#[test]fn independent_boolean_matrix_oracle_checks_unfamiliar_structural_graph(){
    let mut oracle=[[false;5];5];let mut facts=Vec::new();
    for (n,(a,z)) in [(0,1),(0,2),(1,3),(2,3),(3,4)].iter().enumerate(){oracle[*a][*z]=true;facts.push(fact(&format!("edge/{n}"),"depends",json!([{"node":a},{"node":z}]),&format!("source/{n}")));}
    for k in 0..5{for a in 0..5{for z in 0..5{oracle[a][z]|=oracle[a][k]&&oracle[k][z];}}}
    let r=Rule{id:"composition".into(),premises:vec![atom("depends",json!([{"var":"x"},{"var":"y"}])),atom("depends",json!([{"var":"y"},{"var":"z"}]))],conclusion:atom("depends",json!([{"var":"x"},{"var":"z"}])),sources:vec!["graph/definition".into()],epistemic:Epistemic::Trusted};
    let mut s=ReasonState::new(facts.clone(),vec![r.clone()]).unwrap();finish(&mut s);
    for a in 0..5{for z in 0..5{let q=s.query(&atom("depends",json!([{"node":a},{"node":z}])),None).unwrap();assert_eq!(q["status"]=="supported",oracle[a][z],"{a} -> {z}");}}
    assert_eq!(super::reason::verify(&facts,&[r],&s.beliefs,&AtomicBool::new(false)).unwrap()["verified"],true);
}
#[test]fn independent_support_survives_retraction_and_rule_source_removal_is_transitive(){
    let f=vec![fact("a","observed",json!(["specimen"]),"conversation/deleted"),fact("b","observed",json!(["specimen"]),"independent/original")];
    let mut s=ReasonState::new(f,vec![rule("one","observed","recognized"),rule("two","recognized","usable")]).unwrap();finish(&mut s);
    s.revise(&BTreeSet::from(["conversation/deleted".into()]),&BTreeSet::new(),vec![],vec![]).unwrap();
    assert_eq!(s.query(&atom("usable",json!(["specimen"])),None).unwrap()["status"],"supported");
    assert!(!serde_json::to_string(&s).unwrap().contains("conversation/deleted"));
    s.revise(&BTreeSet::from(["spec/one".into()]),&BTreeSet::new(),vec![],vec![]).unwrap();
    assert_eq!(s.query(&atom("usable",json!(["specimen"])),None).unwrap()["status"],"unknown");
    assert_eq!(s.query(&atom("observed",json!(["specimen"])),None).unwrap()["status"],"supported");
}
#[test]fn removal_at_seed_cursor_cannot_skip_a_surviving_rule(){
    let mut s=ReasonState::new(vec![fact("a","p",json!(["new"]),"original")],vec![rule("removed","p","q"),rule("survives","p","r")]).unwrap();
    s.step().unwrap(); // the exact fact has left the delta queue and is being seeded
    s.revise(&BTreeSet::new(),&BTreeSet::from(["removed".into()]),vec![],vec![]).unwrap();finish(&mut s);
    assert_eq!(s.query(&atom("r",json!(["new"])),None).unwrap()["status"],"supported");
}
#[test]fn nonoverlapping_observations_cannot_support_a_simultaneous_conclusion(){
    let mut a=fact("a","p",json!(["device"]),"measure/one");a.valid=Interval{from:Some(0),until:Some(5)};
    let mut b=fact("b","q",json!(["device"]),"measure/two");b.valid=Interval{from:Some(5),until:Some(10)};
    let mut r=rule("both","p","ready");r.premises.push(atom("q",json!([{"var":"x"}])));
    let mut s=ReasonState::new(vec![a,b],vec![r]).unwrap();finish(&mut s);
    assert_eq!(s.query(&atom("ready",json!(["device"])),None).unwrap()["status"],"unknown");
}
#[test]fn work_and_memory_suspension_return_live_state_and_never_false(){
    let q=json!({"operation":"cognition.semantic.reason","facts":[fact("a","p",json!(["entity"]),"original")],"rules":[rule("derive","p","q")],"query":atom("q",json!(["entity"])),"memoryBytes":1,"workGrant":1});
    let stop=AtomicBool::new(false);let suspended=execute_cancelable(&q,&stop).unwrap();assert_eq!(suspended["state"],"suspended");assert_eq!(suspended["progress"]["workTotal"],0);assert_eq!(suspended["query"]["status"],"unknown");
    let done=execute_cancelable(&json!({"operation":"cognition.semantic.reason","checkpoint":suspended["checkpoint"],"query":q["query"],"memoryBytes":67108864}),&stop).unwrap();
    assert_eq!(done["query"]["status"],"supported");assert_eq!(done["objectiveComplete"],false);
}
#[test]fn variable_recursive_abduction_is_alpha_equivalent_and_terminates(){
    let q=json!({"operation":"cognition.semantic.abduce","facts":[],"rules":[rule("cycle","p","p")],"query":atom("p",json!([{"var":"unknown"}]))});
    let r=execute_cancelable(&q,&AtomicBool::new(false)).unwrap();assert_eq!(r["complete"],true);assert_eq!(r["hypothesesAreFacts"],false);
}
