use super::*;
fn obs(x:f64, key:Option<&str>) -> Value {
    let mut o=json!({"bbox":[x,0.15,x+0.1,0.25],"kind":"button","label":"target"});
    if let Some(k)=key { o["sourceKey"]=json!(k); }
    o
}
fn frame(cp:Option<&Value>, rev:u64, id:u64, time:u64, rows:Value) -> Value {
    let mut q=json!({"streamId":"session","expectedRevision":rev,"frameId":id,"timeMs":time,"observations":rows});
    if let Some(c)=cp { q["checkpoint"]=c.clone(); }
    observe(&q,&AtomicBool::new(false)).unwrap()
}
fn check(cp:&Value, rev:u64, now:u64) -> Value {
    revalidate(&json!({"checkpoint":cp,"expectedRevision":rev,"trackId":1,"nowMs":now,"maxAgeMs":500}),&AtomicBool::new(false)).unwrap()
}
#[test]
fn associates_motion_but_never_authorizes_action() {
    let first=frame(None,0,1,100,json!([obs(0.1,None)]));
    assert_eq!(first["events"][0]["kind"],"started");
    assert_eq!(check(&first["checkpoint"],1,100)["reason"],"unconfirmed");
    let next=frame(Some(&first["checkpoint"]),1,2,200,json!([obs(0.11,None)]));
    assert_eq!(next["events"][0]["kind"],"associated");
    let current=check(&next["checkpoint"],2,201);
    assert_eq!(current["reason"],"current");
    assert_eq!(current["actionAuthorized"],false);
    assert_eq!(check(&next["checkpoint"],2,701)["reason"],"stale");
    assert_eq!(check(&next["checkpoint"],1,201)["reason"],"revisionChanged");
}
#[test]
fn ambiguous_candidates_and_reused_keys_do_not_establish_identity() {
    let a=frame(None,0,1,100,json!([obs(0.1,None)]));
    let b=frame(Some(&a["checkpoint"]),1,2,200,json!([obs(0.1,None),obs(0.1,None)]));
    assert_eq!(b["events"][0]["kind"],"uncertain");
    assert_eq!(check(&b["checkpoint"],2,200)["reason"],"ambiguous");
    let a=frame(None,0,1,100,json!([obs(0.1,Some("recycled"))]));
    let b=frame(Some(&a["checkpoint"]),1,2,200,json!([obs(0.8,Some("recycled"))]));
    assert_eq!(b["events"][0]["kind"],"uncertain");
    assert_eq!(check(&b["checkpoint"],2,200)["reason"],"ambiguous");
}
#[test]
fn missing_tracks_age_out_and_checkpoints_are_validated() {
    let mut r=frame(None,0,1,100,json!([obs(0.1,None)]));
    let mut bad=r["checkpoint"].clone(); bad["value"]["frameId"]=json!(99);
    let q=json!({"streamId":"session","expectedRevision":1,"frameId":2,"timeMs":200,"observations":[],"checkpoint":bad});
    assert!(observe(&q,&AtomicBool::new(false)).unwrap_err().starts_with("E_INTEGRITY"));
    let q=json!({"streamId":"session","expectedRevision":0,"frameId":1,"timeMs":100,"observations":[]});
    assert!(observe(&q,&AtomicBool::new(true)).unwrap_err().starts_with("E_CANCELLED"));
    for id in 2..=5 { r=frame(Some(&r["checkpoint"]),id-1,id,id*100,json!([])); }
    assert!(r["events"].as_array().unwrap().iter().any(|e| e["kind"]=="lost"));
    assert_eq!(check(&r["checkpoint"],5,500)["reason"],"lost");
}
