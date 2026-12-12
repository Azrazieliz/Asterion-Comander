//! Entirely synthetic syntax, race scores, grid readings and programs. No project
//! corpus, selection bank, host effects, or language-specific production code.
use super::*;

fn syntax(id:&str,lang:&str,negative:bool,a:(&str,i32),b:(&str,i32),partition:&str)->Value {
    // Surface slots stay left/right. The passive recipe has to reverse them.
    let passive=lang=="fr";
    let (left,right,verb,before,after)=if passive {(b,a,"précédé"," est "," par ")}
        else {(a,b,"precedes",if negative{" never "}else{" "}," ")};
    let text=format!("{}{before}{verb}{after}{}.",left.0,right.0);
    let at=left.0.chars().count()+before.chars().count();
    let end=at+verb.chars().count();
    let last=end+after.chars().count();
    let features=json!({"language":lang});
    let frame=if passive{"passive"}else if negative{"negative"}else{"affirmative"};
    let entity=|role:&str,pair:(&str,i32),start:usize|{
        let span=[start,start+pair.0.chars().count()];
        json!({"id":role,"category":"runner","features":features,"children":[],
            "lexeme":format!("{lang}:{}",pair.0),"lemma":pair.0,"language":lang,
            "lexicalFeatures":features,"lexicalSpan":span,"spans":[span],"meaning":pair.1,"lexicalMeaning":pair.1})
    };
    json!({"id":id,"sourceWork":format!("synthetic:work:{id}"),"sourceRoots":[format!("synthetic:root:{id}")],
        "partition":partition,"language":lang,"text":text,"events":[],"tree":{"root":"s","nodes":[
            entity("left",left,0),entity("right",right,last),
            {"id":"s","category":"claim","features":{"language":lang,(frame):"marked"},
                "lexeme":format!("{lang}:order"),"lemma":verb,"language":lang,"lexicalFeatures":features,
                "lexicalSpan":[at,end],"spans":[[0,text.chars().count()]],
                "children":[{"role":"left","id":"left"},{"role":"right","id":"right"}],
                "lexicalMeaning":"synthetic-order","meaning":{"act":"assert","atoms":[
                    {"predicate":"synthetic-order","arguments":[a.1,b.1],"negative":negative}]},
                "semanticAlignment":{"/atoms/0/predicate":"$lexical","/atoms/0/arguments/0":if passive{"right"}else{"left"},
                    "/atoms/0/arguments/1":if passive{"left"}else{"right"}}}
        ]}})
}

fn acquired(cancel:&AtomicBool)->Value { acquired_with(cancel,|_|{}) }
fn syntax_model(cancel:&AtomicBool,transform:impl Fn(&mut Value))->Value {
    let mut rows=Vec::new();
    for (lang,negative) in [("en",false),("fr",false),("en",true)]{
        for (partition,a,b) in [("fit",("Pim",7),("Zoz",2)),("fit",("Lom",11),("Nif",5)),("selection",("Lom",11),("Zoz",2))]{
            let id=format!("example-{}",rows.len());
            rows.push(syntax(&id,lang,negative,a,b,partition));
        }
    }
    for row in &mut rows{transform(row);}
    let learned=super::super::acquire(&json!({"observations":rows,"policy":{"maximumObservations":32,
        "minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":64,"maximumLexemes":64,
        "costScale":1000,"minimumSelectionExactFraction":1.0,
        "grammarLimits":{"maximumNodes":64,"maximumStatesPerNode":256,"maximumCombinations":50000,
            "maximumSegments":8,"maximumTextBytes":4096}}}),cancel).unwrap();
    assert_eq!(learned["state"],"fitted","{:?}",learned["state"]);
    learned["model"].clone()
}

fn acquired_with(cancel:&AtomicBool,annotate:fn(&mut Value))->Value {
    let model=syntax_model(cancel,|row|annotate(&mut row["tree"]["nodes"][2]["meaning"]));
    let candidate=|operator:&str|json!({"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1",
        "body":{"op":"compare","operator":operator,"numeric":"exact-real","args":[{"op":"input","path":"/0"},{"op":"input","path":"/1"}]}}});
    let word=|lang:&str,name:&str|json!({"lexeme":format!("{lang}:pace"),"lemma":name,"text":name,
        "language":lang,"features":{"language":lang},"category":"claim","lexicalSpan":[0,name.chars().count()],
        "sourceWork":format!("synthetic:word:{lang}"),"sourceRoots":[format!("synthetic:form:{lang}")]});
    let evidence=json!({"model":model,"lexicalEvidence":[word("en","outpaces"),word("fr","distancé")],
        "candidates":[candidate("lt"),candidate("gt")],
        "observations":[{"id":"tie","sourceRoot":"synthetic:tie","input":[3,3],"output":false}],
        "evaluation":[{"id":"ascending","sourceRoot":"synthetic:up","partition":"evaluation","input":[1,9],"output":false},
            {"id":"descending","sourceRoot":"synthetic:down","partition":"evaluation","input":[8,4],"output":true}]});
    resolved(evidence,1,cancel)
}

fn resolved(mut evidence:Value,index:usize,cancel:&AtomicBool)->Value {
    let mut fit=ground(&evidence,cancel).unwrap();
    while fit["state"]=="suspended" {
        let progress=fit["progress"]["nativeSteps"].as_u64().unwrap();
        evidence["checkpoint"]=fit["checkpoint"].take();
        fit=ground(&evidence,cancel).unwrap();
        assert!(fit["progress"]["nativeSteps"].as_u64().unwrap()>progress);
    }
    assert_eq!(fit["supportedCandidateIndices"],json!([index]));
    assert_eq!(fit["externalEffectsAuthorized"],false);
    fit["model"].clone()
}

fn projected(model:&Value,lang:&str,text:&str,cancel:&AtomicBool)->Value {
    let parsed=super::super::parse(&json!({"model":model,"language":lang,"text":text,
        "grant":{"work":200000,"memoryBytes":67108864}}),cancel).unwrap();
    assert_eq!(parsed["state"],"understood","{text}: {}",parsed["state"]);
    let tree=&parsed["interpretations"][0]["tree"];
    json!({"model":model,"language":lang,"text":text,"lexeme":format!("{lang}:pace"),"tree":tree})
}

#[test]
fn same_concept_opposite_roles_and_polarity_use_replayed_arguments(){
    let c=AtomicBool::new(false);
    let model=acquired(&c);
    for (lang,text,args,truth) in [("en","Pim outpaces Zoz.",[7,2],true),
        ("fr","Zoz est distancé par Pim.",[7,2],true),
        ("en","Zoz outpaces Pim.",[2,7],false),
        ("fr","Pim est distancé par Zoz.",[2,7],false),
        ("en","Pim never outpaces Zoz.",[7,2],false)] {
        let q=projected(&model,lang,text,&c);
        let semantics=verify_tree(&read_model(&q).unwrap(),&q["tree"]).unwrap();
        assert_eq!(semantics["atoms"][0]["arguments"],json!(args));
        let result=apply(&q,&c).unwrap();
        assert_eq!(result["state"],"completed","{text}: {}",result["blocker"]);
        assert_eq!(result["result"],args[0]>args[1]);
        assert_eq!(result["composition"]["truth"],truth);
        assert_eq!(result["composition"]["worldFactVerified"],false);
        assert_eq!(result["externalEffectsAuthorized"],false);
    }
}

#[test]
fn lexical_pin_does_not_override_an_ambiguous_source_or_a_different_derivation(){
    let c=AtomicBool::new(false);
    let model=acquired(&c);
    let mut q=projected(&model,"en","Pim outpaces Zoz.",&c);
    let direct=apply(&json!({"model":model,"lexeme":"en:pace","input":[7,2]}),&c).unwrap();
    assert_eq!(direct["state"],"completed");
    assert_eq!(direct["result"],true);
    q["programDigest"]=direct["programDigest"].clone();
    let mut changed=q.clone(); changed["input"]=json!([2,7]);
    assert!(apply(&changed,&c).is_err(),"caller replaced the semantic input");
    changed=q.clone(); changed["tree"]=projected(&model,"en","Zoz outpaces Pim.",&c)["tree"].clone();
    assert!(apply(&changed,&c).is_err(),"different tree supplied for source");
    changed=q.clone(); changed["programDigest"]=json!("not-that-revision");
    assert!(apply(&changed,&c).is_err(),"changed program pin");
    changed=q.clone();changed.as_object_mut().unwrap().remove("text");
    assert!(apply(&changed,&c).is_err(),"unreplayed tree");
    let alternative=acquisition::extend_lexicon(&json!({"model":model,"observations":[{
        "lexeme":"en:pace","lemma":"outpaces","text":"outpaces","language":"en","features":{"language":"en"},
        "category":"claim","lexicalSpan":[0,8],"sourceWork":"synthetic:alternate",
        "sourceRoots":["synthetic:alternate:sense"],"meaning":"another-sense"}]}),&c).unwrap();
    q["model"]=alternative["model"].clone();
    q["grant"]=json!({"work":1});
    let pending=apply(&q,&c).unwrap();
    assert_eq!(pending["state"],"suspended");
    q["checkpoint"]=pending["checkpoint"].clone();
    q["grant"]["work"]=json!(200000);
    let uncertain=apply(&q,&c).unwrap();
    assert!(uncertain["state"].as_str().unwrap().contains("ambiguous"));
    assert_eq!(uncertain["executionPerformed"],false);
    assert_eq!(uncertain["externalEffectsAuthorized"],false);
    assert!(uncertain["result"].is_null());
}

#[test]
fn both_stages_suspend_and_resume_without_changing_or_reparsing_the_claim(){
    let c=AtomicBool::new(false);
    let model=acquired(&c);
    let mut q=projected(&model,"fr","Zoz est distancé par Pim.",&c);
    q.as_object_mut().unwrap().remove("tree");
    q["grant"]=json!({"work":1,"steps":1,"memoryBytes":512});
    let memory=apply(&q,&c).unwrap();
    assert_eq!(memory["state"],"suspended");
    assert_eq!(memory["blocker"]["kind"],"memory");
    q["checkpoint"]=memory["checkpoint"].clone();
    q["grant"]["memoryBytes"]=json!(64<<20);
    let parsing=apply(&q,&c).unwrap();
    assert_eq!(parsing["state"],"suspended");
    assert_eq!(parsing["stage"],"parse");
    assert_eq!(parsing["executionPerformed"],false);
    q["checkpoint"]=parsing["checkpoint"].clone();
    q["grant"]["work"]=json!(200000);
    let applying=apply(&q,&c).unwrap();
    assert_eq!(applying["state"],"suspended");
    assert_eq!(applying["stage"],"apply");
    assert!(applying["composition"]["truth"].is_null());
    q["checkpoint"]=applying["checkpoint"].clone();
    for (field,val) in [("text",json!("Pim est distancé par Zoz.")),("language",json!("en")),
        ("lexeme",json!("en:pace")),("programDigest",json!("stale"))]{
        let mut changed=q.clone();changed[field]=val;
        assert!(apply(&changed,&c).is_err(),"changed {field} accepted");
    }
    let expanded=acquisition::extend_lexicon(&json!({"model":model,"observations":[{
        "lexeme":"en:Pex","lemma":"Pex","text":"Pex","language":"en","features":{"language":"en"},
        "category":"runner","lexicalSpan":[0,3],"sourceWork":"synthetic:extra",
        "sourceRoots":["synthetic:extra:speed"],"meaning":6}]}),&c).unwrap();
    let mut changed=q.clone();changed["model"]=expanded["model"].clone();
    assert!(apply(&changed,&c).is_err(),"reused a checkpoint after learning changed the revision");
    let mut broken=q.clone();broken["checkpoint"]["digest"]=json!("broken");
    assert!(apply(&broken,&c).is_err());
    q["grant"]["steps"]=json!(4096);
    let completed=apply(&q,&c).unwrap();
    assert_eq!(completed["state"],"completed");
    assert_eq!(completed["sourceParseReused"],true);
    assert_eq!(completed["sourceWorkThisGrant"],0);
    assert_eq!(completed["sourceWork"],applying["sourceWork"]);
    assert_eq!(completed["composition"]["modelRevision"],model["revision"]);
    assert!(completed["composition"]["evidence"].as_array().unwrap().contains(&json!("synthetic:root:example-3")));
    assert_eq!(completed["composition"]["truth"],true);
    assert!(completed["sourceEvidence"].as_array().unwrap().contains(&json!("synthetic:form:fr")));
    assert_eq!(completed["externalEffectsAuthorized"],false);
}

#[test]
fn unresolved_referents_are_not_passed_to_an_executable_as_literals(){
    let c=AtomicBool::new(false);
    let model=acquired(&c);
    for value in [json!({"var":"runner"}),json!({"kind":"unresolved-lexical-reference","actualMeaningKnown":false})]{
        let extended=acquisition::extend_lexicon(&json!({"model":model,"observations":[{
            "lexeme":"en:Pex","lemma":"Pex","text":"Pex","language":"en","features":{"language":"en"},
            "category":"runner","lexicalSpan":[0,3],"sourceWork":"synthetic:unresolved",
            "sourceRoots":["synthetic:unresolved:runner"],"meaning":value}]}),&c).unwrap();
        let q=projected(&extended["model"],"en","Pex outpaces Pim.",&c);
        let result=apply(&q,&c).unwrap();
        assert_eq!(result["state"],"unresolved");
        assert_eq!(result["executionPerformed"],false);
        assert!(result["result"].is_null());
        assert_eq!(result["externalEffectsAuthorized"],false);
    }
}


#[test]
fn unsupported_scope_or_goal_never_becomes_a_bare_assertion(){
    let c=AtomicBool::new(false);
    let annotations:[fn(&mut Value);3]=[
        |claim|claim["act"]=json!("goal"),
        |claim|claim["condition"]=json!({"event":"wind"}),
        |claim|{let second=claim["atoms"][0].clone();claim["atoms"].as_array_mut().unwrap().push(second);},
    ];
    for annotate in annotations {
        let model=acquired_with(&c,annotate);
        let q=projected(&model,"en","Pim outpaces Zoz.",&c);
        let result=apply(&q,&c).unwrap();
        assert_eq!(result["state"],"unresolved");
        assert_eq!(result["executionPerformed"],false);
        assert!(result["composition"]["truth"].is_null());
        assert_eq!(result["externalEffectsAuthorized"],false);
    }
}

// From ordering syntax and isolated number pairs to a synthetic power grid.
// Install names (capacity and draw) separately. Neither training source ever
// contains the target propositions. Only behavior distinguishes the two grids.
#[test]
fn integer_scale_transfers_to_a_new_assertion_and_passive_question(){
    let c=AtomicBool::new(false);
    let syntax=syntax_model(&c,|row|{
        for i in [0,1]{row["tree"]["nodes"][i]["category"]=json!("measure");}
        if row["language"]=="fr"{
            row["text"]=json!(row["text"].as_str().unwrap().replace('.',"?"));
            row["tree"]["nodes"][2]["meaning"]["act"]=json!("query");
        }
    });
    let form=|lang:&str,id:&str,name:&str,kind:&str|json!({"lexeme":format!("{lang}:{id}"),"lemma":name,
        "text":name,"language":lang,"features":{"language":lang},"category":kind,"lexicalSpan":[0,name.chars().count()],
        "sourceWork":format!("grid:word:{lang}:{id}"),"sourceRoots":[format!("grid:form:{lang}:{id}")]});
    let mut entities=Vec::new();
    for lang in ["en","fr"]{
        for (name,value) in [("Vela",39),("Orri",18),("Lumi",22),("Nelo",61)]{
            let mut item=form(lang,name,name,"measure");item["meaning"]=json!(value);entities.push(item);
        }
    }
    let base=acquisition::extend_lexicon(&json!({"model":syntax,"observations":entities}),&c).unwrap();
    let words=[form("en","power","powers","claim"),form("fr","power","alimenté","claim")];
    let utterances=|name:&str|[("en",format!("{name} powers Orri."),"assert"),
        ("fr",format!("Orri est alimenté par {name}?"),"query")];
    let request=|model:&Value,lang:&str,text:&str|json!({"model":model,"language":lang,"text":text,"lexeme":format!("{lang}:power")});
    // A word-only predecessor can parse both sentences but cannot execute them.
    let mut labels=words.clone();
    for word in &mut labels{word["meaning"]=json!("synthetic-power");}
    let prior=acquisition::extend_lexicon(&json!({"model":base["model"],"observations":labels}),&c).unwrap();
    for (lang,text,_) in utterances("Vela"){
        let q=request(&prior["model"],lang,&text);
        assert_eq!(super::super::parse(&q,&c).unwrap()["state"],"understood");
        let before=apply(&q,&c).unwrap();
        assert_eq!(before["state"],"unresolved");
        assert_eq!(before["executionPerformed"],false);
        assert!(before["result"].is_null());
    }
    let rule=|cycles:i32|json!({"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1",
        "body":{"op":"compare","operator":"ge","numeric":"exact-real","args":[{"op":"input","path":"/0"},
            {"op":"integer","operator":"mul","args":[{"op":"input","path":"/1"},{"op":"const","value":cycles}]}]}}});
    for (index,cycles) in [2,3].into_iter().enumerate(){
        let root=format!("grid:boundary:{cycles}");
        let evidence=json!({"model":base["model"],"lexicalEvidence":words,"candidates":[rule(2),rule(3)],
            "observations":[{"id":"small","sourceRoot":"grid:fit","input":[4,3],"output":false}],
            "evaluation":[{"id":"boundary","partition":"evaluation","sourceRoot":root,"input":[10,5],"output":cycles==2}]});
        let model=resolved(evidence,index,&c);
        // Same word forms on both grids. The middle capacity changes truth;
        // the others reject simply repeating the boundary observation.
        for (name,capacity) in [("Lumi",22),("Vela",39),("Nelo",61)]{
            for (lang,text,act) in utterances(name){
                let result=apply(&request(&model,lang,&text),&c).unwrap();
                assert_eq!(result["state"],"completed","{text}: {}",result["blocker"]);
                assert_eq!(result["executionPerformed"],true);
                assert_eq!(result["composition"]["act"],act);
                assert_eq!(result["composition"]["truth"],capacity>=18*cycles);
                assert!(result["sourceEvidence"].as_array().unwrap().contains(&json!(root)));
                assert_eq!(result["worldFactVerified"],false);
                assert_eq!(result["externalEffectsAuthorized"],false);
            }
        }
    }
}
