//! Control adapter for the shared WP09 explicit-frame execution engine.
//! Checkpoint schemas and trusted-host authority remain unchanged. The actual
//! core now also serves function programs entering the WP09 reference API.
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;
pub use asterion_store::native_program::continuation::{start, start_observed, resume, run};

pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or("") {
        "cognition.program.start"=>Ok(json!({"checkpoint":start(&q["program"],&q["input"])?,"state":"suspended","objectiveComplete":false})),
        "cognition.program.resume"=>resume(&q["checkpoint"],&q["grant"],cancel),
        "cognition.program.run"=>run(&q["program"],&q["input"],&q["grant"],cancel),
        _=>Err("E_UNSUPPORTED: computational continuation operation".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn literal(v:Value)->Value{json!({"op":"const","value":v})}
    fn atomic(e:&Value,i:&Value,w:u64,m:u64,c:&AtomicBool)->Result<(Value,u64),String>{
        use asterion_store::{native_program, operative::{Budget,Limits}};
        let p=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":e});
        let mut b=Budget::new(Limits{work:w,memory_bytes:m,output_bytes:m,read_bytes:m,..Default::default()},c);
        let mut deny=|_:u32,_:&Value,_:u64,_:u64|->asterion_store::Result<(Value,u64)>{Err("E_PERMISSION: isolated test".into())};
        let r=native_program::execute(&p,i,&mut b,&mut deny).map_err(|e|e.to_string())?;Ok((r,b.work))
    }
    fn program(body:Value)->Value{json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body})}
    fn finish_all(p:&Value,input:&Value,steps:u64)->Value{
        let cancel=AtomicBool::new(false);let mut state=start(p,input).unwrap();let mut last=0;
        loop{let result=resume(&state,&json!({"steps":steps}),&cancel).unwrap();
            assert_ne!(result["state"],"blocked","{result}");
            assert!(result["receipt"]["totalSteps"].as_u64().unwrap()>=last);last=result["receipt"]["totalSteps"].as_u64().unwrap();
            if result["state"]=="completed"{return result;}
            state=serde_json::from_str(&result["checkpoint"].to_string()).unwrap();
        }
    }
    #[test]fn nested_collections_resume_without_repeating_completed_bodies(){
        let p=program(json!({"op":"fold","value":{"op":"input"},"initial":literal(0.into()),
            "body":{"op":"integer","operator":"add","args":[{"op":"var","name":"acc"},{"op":"var","name":"item"}]}}));
        let input=json!([7,-4,13,28,5]);let resumed=finish_all(&p,&input,1);let single=finish_all(&p,&input,10000);
        assert_eq!(resumed["result"],49);assert_eq!(resumed["result"],single["result"]);
        assert_eq!(resumed["receipt"]["totalSteps"],single["receipt"]["totalSteps"]);
        assert_eq!(atomic(&p["body"],&input,1_000_000,64<<20,&AtomicBool::new(false)).unwrap().0,resumed["result"]);
    }
    #[test]fn recursion_lexical_scope_and_short_circuit_survive_each_step(){
        let mut p=program(json!({"op":"call","name":"sum","args":[literal(8.into())]}));
        p["functions"]=json!({"sum":{"parameters":["n"],"body":{"op":"if","condition":{"op":"compare","operator":"eq","args":[{"op":"var","name":"n"},literal(0.into())]},
            "then":literal(0.into()),"else":{"op":"integer","operator":"add","args":[{"op":"var","name":"n"},{"op":"call","name":"sum","args":[{"op":"integer","operator":"sub","args":[{"op":"var","name":"n"},literal(1.into())]}]}]}}}});
        assert_eq!(finish_all(&p,&Value::Null,1)["result"],36);
        let short=program(json!({"op":"and","items":[literal(false.into()),{"op":"var","name":"not-bound"}]}));
        assert_eq!(finish_all(&short,&Value::Null,1)["result"],false);
    }
    #[test]fn corruption_cancellation_and_dynamic_grants_preserve_state(){
        let p=program(json!({"op":"range","start":literal(3.into()),"end":literal(14.into())}));
        let mut cp=start(&p,&Value::Null).unwrap();let cancel=AtomicBool::new(true);
        let stopped=resume(&cp,&json!({"steps":1}),&cancel).unwrap();assert_eq!(stopped["state"],"suspended");assert_eq!(stopped["receipt"]["totalSteps"],0);
        cp["state"]["input"]=json!(9);assert!(resume(&cp,&json!({"steps":1}),&AtomicBool::new(false)).is_err());
        let all=finish_all(&p,&Value::Null,2);assert_eq!(all["result"],json!((3..14).collect::<Vec<_>>()));
    }
    #[test]fn iterate_source_maximum_is_not_a_lifetime_reasoning_limit(){
        let p=program(json!({"op":"iterate","initial":literal(0.into()),"maximum":literal(20.into()),
            "condition":{"op":"compare","operator":"lt","args":[{"op":"var","name":"state"},literal(10.into())]},
            "body":{"op":"integer","operator":"add","args":[{"op":"var","name":"state"},literal(1.into())]}}));
        assert_eq!(finish_all(&p,&Value::Null,1)["result"],json!({"state":10,"iterations":10,"complete":true}));
    }
}
