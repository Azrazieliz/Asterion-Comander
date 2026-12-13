//! Development mechanism regressions. None of these linguistic cases is an
//! independent natural-language qualification or an evaluation source for fit.
use control_intelligence::dispatch_host as dispatch;
use serde_json::{json,Value};

fn row(id:&str,s:&str,p:&str,o:&str,partition:&str)->Value{
    let input=format!("{s} {p} {o}");let ps=s.len()+1;let os=ps+p.len()+1;let end=input.len();
    let f=json!({"language":"en"});let meaning=json!({"predicate":p,"arguments":[s,o],"negative":false});
    json!({"id":id,"sourceWork":format!("linguistic-development:{id}"),"sourceRoots":[format!("linguistic-original:{id}")],"partition":partition,"language":"en","text":input,"events":[],
        "tree":{"root":"sentence","nodes":[
            {"id":"s","category":"entity","features":f,"children":[],"lexeme":s,"lemma":s,"language":"en","lexicalFeatures":f,"lexicalSpan":[0,s.len()],"spans":[[0,s.len()]],"meaning":s,"lexicalMeaning":s},
            {"id":"o","category":"entity","features":f,"children":[],"lexeme":o,"lemma":o,"language":"en","lexicalFeatures":f,"lexicalSpan":[os,end],"spans":[[os,end]],"meaning":o,"lexicalMeaning":o},
            {"id":"sentence","category":"utterance","features":f,"children":[{"role":"subject","id":"s"},{"role":"object","id":"o"}],"lexeme":p,"lemma":p,"language":"en","lexicalFeatures":f,"lexicalSpan":[ps,ps+p.len()],"spans":[[0,end]],"meaning":meaning,"lexicalMeaning":p}
        ]}})
}
fn model()->Value{
    let rows=vec![row("one","Iris","observes","Beacon","fit"),row("two","Rowan","measures","Astrolabe","fit"),row("selection","Iris","measures","Astrolabe","selection")];
    let policy=json!({"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.,
        "grammarLimits":{"maximumNodes":100,"maximumStatesPerNode":1000,"maximumCombinations":100000,"maximumSegments":8,"maximumTextBytes":4096}});
    let acquired=dispatch(json!({"operation":"cognition.language.acquire","observations":rows,"policy":policy})).unwrap();
    assert_eq!(acquired["state"],"fitted");
    dispatch(json!({"operation":"cognition.language.extend_lexicon","model":acquired["model"],"observations":[
        {"sourceWork":"pronoun-annotation","sourceRoots":["pronoun-observation"],"text":"it","lexicalSpan":[0,2],"lexeme":"it","lemma":"it","category":"entity","language":"en","features":{"language":"en"},
            "meaning":{"kind":"discourse-reference","id":"it-antecedent","features":{"number":"singular"}}}
    ]})).unwrap()["model"].clone()
}
fn referent(id:&str,value:&str,features:Value,root:&str)->Value{json!({"id":id,"value":value,"features":features,"sourceWork":format!("observation:{root}"),"sourceRoots":[root]})}
fn context(rows:Vec<Value>)->Value{dispatch(json!({"operation":"cognition.language.context.acquire","referents":rows})).unwrap()["context"].clone()}

#[test]
fn new_clause_resolves_against_source_bound_context_and_preserves_every_antecedent(){
    let model=model();
    let single=context(vec![referent("beacon","Beacon",json!({"number":"singular"}),"scene-a")]);
    let result=dispatch(json!({"operation":"cognition.language.interpret","model":model,"text":"Iris observes it","language":"en","context":single,
        "sourceWork":"conversation-new","sourceRoots":["conversation-root"]})).unwrap();
    assert_eq!(result["state"],"understood","{result}");
    assert_eq!(result["interpretations"][0]["meaning"]["arguments"],json!(["Iris","Beacon"]));
    assert!(result["interpretations"][0]["referenceProofs"][0]["sourceRoots"].as_array().unwrap().contains(&json!("scene-a")));
    assert_eq!(result["worldFactsAsserted"],false);
    assert!(result["contextDependencies"].as_array().unwrap().contains(&json!("conversation-root")));
    let both=context(vec![referent("beacon","Beacon",json!({"number":"singular"}),"scene-a"),referent("astrolabe","Astrolabe",json!({"number":"singular"}),"scene-b")]);
    let ambiguous=dispatch(json!({"operation":"cognition.language.interpret","model":model,"text":"Iris observes it","language":"en","context":both})).unwrap();
    assert_eq!(ambiguous["state"],"ambiguous","{ambiguous}");assert_eq!(ambiguous["interpretations"].as_array().unwrap().len(),2);
    assert_eq!(ambiguous["context"],both);assert_eq!(ambiguous["contextCommitted"],false);
}

#[test]
fn absent_features_remain_uncertain_and_conflicting_features_have_an_exact_exclusion(){
    let model=model();let context=context(vec![referent("unknown","Beacon",json!({}),"scene-a"),referent("plural","Astrolabe",json!({"number":"plural"}),"scene-b")]);
    let result=dispatch(json!({"operation":"cognition.language.interpret","model":model,"text":"Iris observes it","language":"en","context":context})).unwrap();
    assert_eq!(result["state"],"context-required","{result}");assert_eq!(result["interpretations"].as_array().unwrap().len(),1);
    assert_eq!(result["interpretations"][0]["contextObligations"][0]["kind"],"antecedent-feature-evidence-required");assert_eq!(result["context"],context);
}

#[test]
fn contextual_continuation_is_exact_and_rejects_retracted_context(){
    let model=model();let context=context(vec![referent("a","Beacon",json!({"number":"singular"}),"scene-a"),referent("b","Astrolabe",json!({"number":"singular"}),"scene-b")]);
    let mut request=json!({"operation":"cognition.language.interpret","model":model,"text":"Rowan measures it","language":"en","context":context,"grant":{"work":7,"memoryBytes":67108864}});
    let baseline=dispatch(json!({"operation":"cognition.language.interpret","model":model,"text":"Rowan measures it","language":"en","context":context})).unwrap();
    let mut calls=0;
    loop{
        let result=dispatch(request.clone()).unwrap();assert!(result["progress"]["grantWork"].as_u64().unwrap()<=7);calls+=1;
        if result["state"]!="suspended"{assert_eq!(result["state"],baseline["state"]);assert_eq!(result["interpretations"],baseline["interpretations"]);break;}
        request["checkpoint"]=result["checkpoint"].clone();
        if calls==1{
            let changed=dispatch(json!({"operation":"cognition.language.context.retract","context":context,"removeSources":["scene-a"]})).unwrap();
            let mut invalid=request.clone();invalid["context"]=changed["context"].clone();assert!(dispatch(invalid).is_err());
            assert_eq!(changed["context"]["referents"].as_array().unwrap().len(),1);
        }
        assert!(calls<1000,"test watchdog only");
    }
    assert!(calls>1);
}

#[test]
fn deleting_one_origin_keeps_independently_justified_context(){
    let first=referent("beacon","Beacon",json!({"number":"singular"}),"scene-a");
    let independent=referent("beacon","Beacon",json!({"number":"singular"}),"scene-b");
    let context=context(vec![first,independent]);
    let revised=dispatch(json!({"operation":"cognition.language.context.retract","context":context,"removeSources":["scene-a"]})).unwrap();
    assert_eq!(revised["context"]["referents"].as_array().unwrap().len(),1);
    assert_eq!(revised["context"]["referents"][0]["value"],"Beacon");
    assert!(!revised["contextDependencies"].as_array().unwrap().contains(&json!("scene-a")));
    let deleted=dispatch(json!({"operation":"cognition.language.context.retract","context":revised["context"],"removeSources":["scene-b"]})).unwrap();
    assert!(deleted["context"]["referents"].as_array().unwrap().is_empty());
}

#[test]
fn completion_join_index_preserves_ambiguity_and_resumes_original_linear_cursors(){
    let model=model();
    let model=dispatch(json!({"operation":"cognition.language.extend_lexicon","model":model,"observations":[
        {"sourceWork":"alternative-sense","sourceRoots":["alternative-original"],"text":"Beacon","lexicalSpan":[0,6],"lexeme":"Beacon","lemma":"Beacon","category":"entity","language":"en","features":{"language":"en"},"meaning":"alternative-beacon"}
    ]})).unwrap()["model"].clone();
    let request=json!({"operation":"cognition.language.parse","model":model,"text":"Rowan observes Beacon","language":"en"});
    let indexed=dispatch(request.clone()).unwrap();let mut linear_request=request.clone();linear_request["referenceLinearScans"]=json!(true);
    let linear=dispatch(linear_request.clone()).unwrap();
    let meanings=|r:&Value|{let mut rows=r["interpretations"].as_array().unwrap().iter().map(|r|r["meaning"].to_string()).collect::<Vec<_>>();rows.sort();rows};
    assert_eq!(indexed["state"],"ambiguous");assert_eq!(meanings(&indexed),meanings(&linear));
    assert!(indexed["progress"]["totalWork"].as_u64().unwrap()<linear["progress"]["totalWork"].as_u64().unwrap());
    linear_request["grant"]=json!({"work":9,"memoryBytes":67108864});
    let initial=dispatch(linear_request.clone()).unwrap();assert_eq!(initial["state"],"suspended");
    linear_request["checkpoint"]=initial["checkpoint"].clone();linear_request["referenceLinearScans"]=json!(false);
    for _ in 0..1000{
        let result=dispatch(linear_request.clone()).unwrap();
        if result["state"]!="suspended"{assert_eq!(meanings(&result),meanings(&linear));return;}
        linear_request["checkpoint"]=result["checkpoint"].clone();
    }
    panic!("test watchdog only");
}
