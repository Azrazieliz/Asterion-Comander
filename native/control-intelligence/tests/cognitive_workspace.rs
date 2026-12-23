//! Host-facing interaction regressions assert independently specified answers and
//! evidence boundaries. These do not qualify unrestricted language or agency.
use control_intelligence::{dispatch as public_dispatch,dispatch_host};
fn dispatch(q:Value)->Result<Value,String>{if ["checkpoint","rebaseContext","discourse","nativeLearning","reviewedSources"].iter().any(|k|q.get(*k).is_some()){dispatch_host(q)}else{public_dispatch(q)}}
use serde_json::{json,Value};
use std::sync::OnceLock;
fn model()->Value{static MODEL:OnceLock<Value>=OnceLock::new();MODEL.get_or_init(||dispatch(json!({"operation":"cognition.language.bootstrap"})).unwrap()["model"].clone()).clone()}
fn atom(p:&str,args:Value,negative:bool)->Value{json!({"predicate":p,"arguments":args,"negative":negative})}
fn fact(id:&str,p:&str,args:Value,negative:bool,source:&str)->Value{json!({"id":id,"atom":atom(p,args,negative),"epistemic":"observed","sources":[source]})}
fn request(text:&str,source:&str)->Value{json!({"operation":"cognition.interact","model":model(),"text":text,"sourceId":source,"language":"en","objectiveId":format!("objective:{source}")})}
fn brief(r:&Value)->Value{json!({"state":r["state"],"phase":r["phase"],"answers":r["answers"],"blocker":r["blocker"]})}
fn finish(mut q:Value,work:u64)->Value{
    let grant=json!({"work":work,"transitions":32,"memoryBytes":268435456u64});q["grant"]=grant.clone();let mut previous=0;
    for _ in 0..2000{
        let result=dispatch(q).unwrap();let used=result["progress"]["workThisGrant"].as_u64().unwrap();let total=result["progress"]["workTotal"].as_u64().unwrap();
        assert!(used<=work,"one grant is shared by all cognitive phases: {used} > {work}");assert!(total>=previous);previous=total;
        if result["state"]!="suspended"{return result;}
        assert!(!result["progress"]["zeroProgress"].as_bool().unwrap(),"{}",brief(&result));
        q=json!({"operation":"cognition.interact","checkpoint":result["checkpoint"],"grant":grant});
    }
    panic!("finite workspace fixture failed its test watchdog; production has no total-call ceiling")
}
#[test]
fn attributed_statement_supports_a_later_grounded_variable_answer(){
    let statement=finish(request("Control uses Knowledge.","owner/turn-one"),20000);
    assert_eq!(statement["state"],"answered","{}",brief(&statement));assert_eq!(statement["answer"],"Control uses Knowledge.");
    assert_eq!(statement["objectiveComplete"],true);assert_eq!(statement["grounding"]["worldEffectsExecuted"],false);
    let mut q=request("What does Control use?","owner/turn-two");q["knowledge"]=statement["context"]["knowledge"].clone();
    let answer=finish(q,20000);assert_eq!(answer["state"],"answered","{}",brief(&answer));assert_eq!(answer["answer"],"Control uses Knowledge.");
    assert_eq!(answer["answers"]["solutions"][0]["bindings"]["object"],"knowledge");
    assert_eq!(answer["answers"]["solutions"][0]["evidence"][0]["sources"],json!(["owner/turn-one"]));
    assert_eq!(answer["answers"]["solutions"][0]["evidence"][0]["epistemic"],"trusted");
}
#[test]
fn negative_evidence_and_unknown_answers_have_distinct_authority(){
    let mut q=request("Does Nexus preserve source?","question/refutation");q["facts"]=json!([fact("negative","preserve",json!(["nexus","source"]),true,"observation/negative")]);
    let negative=finish(q,20000);assert_eq!(negative["answers"]["status"],"refuted","{}",brief(&negative));
    assert_eq!(negative["answer"],"Nexus does not preserve source.");assert_eq!(negative["objectiveComplete"],true);
    let unknown=finish(request("Does Nexus preserve source?","question/unknown"),20000);
    assert_eq!(unknown["answers"]["status"],"unknown","{}",brief(&unknown));assert_eq!(unknown["objectiveComplete"],false);
    let gap=&unknown["answers"]["evidenceGap"];assert_eq!(gap["schema"],"asterion.control.evidence-gap/1");
    assert_eq!(gap["candidateObservation"]["predicate"],"preserve");assert_eq!(gap["observationEstablished"],false);
    assert_eq!(gap["externalSearchProposal"]["requiresOwnerReview"],true);assert_eq!(gap["externalSearchProposal"]["externalFetchPerformed"],false);
    assert!(gap["externalSearchProposal"]["query"].as_str().unwrap().to_lowercase().contains("nexus"));
    assert_eq!(unknown["answers"]["hypothesesAreFacts"],false);assert_eq!(unknown["context"]["knowledge"]["bases"],json!([]));
}
#[test]
fn a_variable_question_reports_conflicting_grounded_candidates(){
    let mut q=request("What does Control use?","question/conflict");q["facts"]=json!([
        fact("positive","use",json!(["control","knowledge"]),false,"measurement/positive"),
        fact("negative","use",json!(["control","knowledge"]),true,"measurement/negative")]);
    let result=finish(q,20000);assert_eq!(result["answers"]["status"],"inconsistent","{}",brief(&result));
    assert!(!result["answers"]["conflicts"].as_array().unwrap().is_empty());assert_eq!(result["objectiveComplete"],false);
    assert_eq!(result["context"]["knowledge"]["bases"].as_array().unwrap().len(),2);
}
#[test]
fn resumed_input_identity_and_original_time_cannot_drift(){
    let mut q=request("Does Control use Knowledge?","question/time");q["time"]=json!(20);
    let mut bounded=fact("historical","use",json!(["control","knowledge"]),false,"measurement/past");bounded["valid"]=json!({"from":0,"until":10});q["facts"]=json!([bounded]);q["grant"]=json!({"work":1,"memoryBytes":268435456u64});
    let first=dispatch(q.clone()).unwrap();assert_eq!(first["state"],"suspended");
    for(key,value)in [("text",json!("Does Nexus preserve source?")),("sourceId",json!("changed")),("language",json!("fr")),("time",json!(5)),("objectiveId",json!("other")),("facts",json!([])),("operators",json!([{}])),("model",json!({}))]{
        let changed=json!({"operation":"cognition.interact","checkpoint":first["checkpoint"],key:value});assert!(dispatch(changed).is_err(),"changed {key} must not resume a prior objective");
    }
    q["checkpoint"]=first["checkpoint"].clone();assert!(dispatch(q).is_ok(),"identical repeated original fields are allowed");
    let result=finish(json!({"operation":"cognition.interact","checkpoint":first["checkpoint"]}),20000);
    assert_eq!(result["answers"]["status"],"unknown","omitting time on resume must retain time20: {}",brief(&result));assert_eq!(result["objectiveComplete"],false);
}
#[test]
fn one_step_cognitive_grants_preserve_total_search_and_answer_work(){
    let mut q=request("What does Control use?","question/grants");q["facts"]=json!([fact("available","use",json!(["control","knowledge"]),false,"observation/use")]);
    // Indexed lexical realization now completes this request in less than
    // the historical 257-work slice. Force a genuinely interrupted search
    // with an even smaller grant; preserve all exact-work/revision assertions.
    let single=finish(q.clone(),500000);let renewed=finish(q,17);
    assert_eq!(renewed["answer"],single["answer"]);assert_eq!(renewed["answers"],single["answers"]);
    assert_eq!(renewed["progress"]["workTotal"],single["progress"]["workTotal"]);
    assert!(renewed["progress"]["revision"].as_u64().unwrap()>single["progress"]["revision"].as_u64().unwrap());
}
#[test]
fn learned_transition_plan_waits_for_actual_execution_observation(){
    let obs=|id:&str,object:&str|json!({"id":id,"source":format!("observed/{id}"),"before":[atom("available",json!([object]),false)],
        "action":{"activate":object},"after":[atom("available",json!([object]),false),atom("use",json!(["control",object]),false)]});
    let learned=dispatch(json!({"operation":"cognition.plan.learn","observations":[obs("one","source"),obs("two","knowledge")],"validation":[obs("held-out","new-tool")]})).unwrap();
    assert_eq!(learned["validation"][0]["predictedTransitionMatches"],true);
    let mut q=request("Use Nexus.","goal/activation");q["facts"]=json!([fact("available","available",json!(["nexus"]),false,"measurement/available")]);q["operators"]=json!([learned["operator"]]);
    let result=finish(q,20000);assert_eq!(result["state"],"awaiting-action","{}",brief(&result));assert_eq!(result["objectiveComplete"],false);
    assert_eq!(result["plan"]["verification"]["verified"],true);assert_eq!(result["plan"]["parallelism"]["state"],"decomposed");
    assert_eq!(result["plan"]["hostAuthorityGranted"],false);assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(result["answers"]["status"],"plan-proposal");assert_eq!(result["answers"]["conditional"],true);
    let forged=json!({"operation":"cognition.interact","checkpoint":result["checkpoint"],
        "appendReviewedObservation":{"sourceRoot":"unselected","fact":fact("forged","available",json!(["nexus"]),false,"unselected")}});
    assert!(public_dispatch(forged.clone()).is_err(),"an ordinary caller cannot supply a host observation continuation");
    assert!(dispatch_host(forged).is_err(),"a host observation cannot be appended to an already planned unrelated checkpoint");
    let mut conditional=request("Use Nexus.","goal/conditional-plan");
    let mut claim=fact("availability-claim","available",json!(["nexus"]),false,"project/conditional-source");claim["epistemic"]=json!("hypothesis");
    conditional["facts"]=json!([claim]);conditional["operators"]=json!([learned["operator"]]);
    let draft=finish(conditional,20000);
    assert_eq!(draft["state"],"awaiting-action","{}",brief(&draft));assert_eq!(draft["answers"]["planningProjection"],"source-conditional");
    assert_eq!(draft["answers"]["factualSearchUnresolved"],true);assert_eq!(draft["answers"]["initialEvidence"]["premisesConsidered"][0]["sources"],json!(["project/conditional-source"]));
    assert_eq!(draft["context"]["knowledge"]["bases"][0]["epistemic"],"hypothesis");assert_eq!(draft["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(draft["objectiveComplete"],false);
    // Actual acquired transition search must surface a renewable minimum
    // grant before a plan can be claimed or its verification can be emitted.
    let mut tiny=json!({"operation":"cognition.plan.search","initial":[atom("available",json!(["nexus"]),false)],
        "goal":[atom("use",json!(["control","nexus"]),false)],"operators":[learned["operator"]],"workGrant":20000,"memoryBytes":1});
    let suspended=dispatch(tiny.clone()).unwrap();
    assert_eq!(suspended["state"],"suspended");assert_eq!(suspended["blocker"]["kind"],"memory");
    let minimum=suspended["blocker"]["minimumMemoryBytes"].as_u64().unwrap();assert!(minimum>1);
    tiny["checkpoint"]=suspended["checkpoint"].clone();tiny["memoryBytes"]=json!(minimum);
    let mut grant=minimum;
    for _ in 0..32{
        let r=dispatch(tiny.clone()).unwrap();
        if r["state"]=="plan_found"{assert_eq!(r["verification"]["verified"],true);assert_eq!(r["objectiveComplete"],false);return;}
        assert_eq!(r["state"],"suspended");
        if let Some(requested)=r["blocker"]["minimumMemoryBytes"].as_u64(){assert!(requested>grant);grant=requested;}
        tiny["checkpoint"]=r["checkpoint"].clone();tiny["memoryBytes"]=json!(grant);
    }
    panic!("native planner failed to resume within the actual finite test");
}
#[test]
fn source_deletion_purges_pending_values_and_preserves_independent_evidence(){
    let mut q=request("What does Control use?","private-conversation");q["facts"]=json!([
        fact("private-fact","private-predicate",json!(["classified-value-73"]),false,"private-conversation"),
        fact("independent-fact","use",json!(["control","knowledge"]),false,"independent-observation")]);q["grant"]=json!({"work":1,"memoryBytes":268435456u64});
    let pending=dispatch(q).unwrap();assert_eq!(pending["state"],"suspended");
    let deleted=dispatch(json!({"operation":"cognition.interact","checkpoint":pending["checkpoint"],"removeSources":["private-conversation"]})).unwrap();
    assert_eq!(deleted["state"],"deleted");assert_eq!(deleted["objectiveComplete"],false);assert_eq!(deleted["context"]["knowledge"]["bases"].as_array().unwrap().len(),1);
    let serialized=serde_json::to_string(&deleted).unwrap();assert!(!serialized.contains("classified-value-73"));assert!(!serialized.contains("private-predicate"));
    assert!(!deleted["context"]["sourceDependencies"].as_array().unwrap().iter().any(|v|v=="private-conversation"));
    assert_eq!(deleted["checkpoint"]["value"]["text"],"");assert!(deleted["checkpoint"]["value"]["pending"].is_null());
}
#[test]
fn automatic_language_uses_the_witnessed_tree_and_honors_explicit_choice(){
    for(text,language,expected)in[("What does Control use?","en","Control uses Knowledge."),("Quels objets utilise Control ?","fr","Control utilise Knowledge.")]{
        let mut q=request(text,"question/automatic-language");q["language"]=json!("auto");q["facts"]=json!([fact("use","use",json!(["control","knowledge"]),false,"observation/use")]);
        let result=finish(q,20000);assert_eq!(result["state"],"answered","{}",brief(&result));assert_eq!(result["responseLanguage"],language);assert_eq!(result["answer"],expected);
    }
    let mut explicit=request("Quels objets utilise Control ?","question/explicit-language");explicit["language"]=json!("en");
    let result=finish(explicit,20000);assert_eq!(result["state"],"unresolved");assert_eq!(result["objectiveComplete"],false);
}
#[test]
fn original_full_formal_parser_remains_available_without_language_claims(){
    let result=finish(request("1 + 2 * 3","formal/arithmetic"),20000);
    assert_eq!(result["state"],"answered","{}",brief(&result));assert_eq!(result["answer"],"7");assert_eq!(result["answers"]["result"],7);
    assert_eq!(result["meaning"]["act"],"formal-computation");assert_eq!(result["answers"]["naturalLanguageAcquired"],false);assert_eq!(result["objectiveComplete"],true);
    assert_eq!(result["context"]["knowledge"]["bases"],json!([]));
    let rejected=finish(request("1 + 2 * 3 trailing","formal/incomplete-parse"),20000);assert_eq!(rejected["state"],"unresolved");assert_eq!(rejected["objectiveComplete"],false);
}
#[test]
fn an_atomic_formal_resource_block_retains_source_without_retrying_or_completing(){
    let mut q=request("1 + 2 * 3","formal/resource-renewal");q["grant"]=json!({"work":20000,"transitions":1,"memoryBytes":268435456u64});
    // Exact grammar analysis precedes the admitted bootstrap-normalized view.
    let parsed=loop{
        let r=dispatch(q).unwrap();if r["phase"]=="formal"{break r;}
        assert_eq!(r["state"],"suspended","{}",brief(&r));assert_ne!(r["progress"]["zeroProgress"],true);
        q=json!({"operation":"cognition.interact","checkpoint":r["checkpoint"],
            "grant":{"work":20000,"transitions":1,"memoryBytes":268435456u64}});
    };
    let limited=dispatch(json!({"operation":"cognition.interact","checkpoint":parsed["checkpoint"],"grant":{"work":1,"transitions":32,"memoryBytes":268435456u64}})).unwrap();
    assert_eq!(limited["phase"],"formal");assert_eq!(limited["state"],"suspended");assert_eq!(limited["objectiveComplete"],false);
    assert_eq!(limited["progress"]["zeroProgress"],true);assert_eq!(limited["progress"]["workThisGrant"],0);assert_eq!(limited["blocker"]["kind"],"formal-primitive-admission");
    let renewed=finish(json!({"operation":"cognition.interact","checkpoint":limited["checkpoint"]}),20000);assert_eq!(renewed["answer"],"7");assert_eq!(renewed["objectiveComplete"],true);
}
#[test]
fn a_changed_context_reuses_the_parsed_query_but_recomputes_its_answer(){
    let mut q=request("Does Control use Knowledge?","question/rebase");q["facts"]=json!([fact("old-positive","use",json!(["control","knowledge"]),false,"old/measurement")]);q["grant"]=json!({"work":20000,"transitions":1,"memoryBytes":268435456u64});
    let parsed=dispatch(q).unwrap();assert_eq!(parsed["phase"],"interpret");
    let latest=dispatch(json!({"operation":"cognition.semantic.reason","facts":[fact("new-negative","use",json!(["control","knowledge"]),true,"latest/measurement")],"rules":[]})).unwrap();
    let context=json!({"knowledge":latest["checkpoint"],"selfModel":{},"modelRevision":model()["revision"]});
    let rebased=dispatch(json!({"operation":"cognition.interact","checkpoint":parsed["checkpoint"],"rebaseContext":context,"grant":{"work":0,"memoryBytes":268435456u64}})).unwrap();
    assert_eq!(rebased["phase"],"reason");assert_eq!(rebased["interpretations"],parsed["interpretations"]);
    assert_eq!(rebased["progress"]["workTotal"],parsed["progress"]["workTotal"]);
    let repeated=dispatch(json!({"operation":"cognition.interact","checkpoint":rebased["checkpoint"],"rebaseContext":context,"grant":{"work":0,"memoryBytes":268435456u64}})).unwrap();
    assert_eq!(repeated["context"]["selfModel"]["context.rebase"]["invocations"],1);
    let answer=finish(json!({"operation":"cognition.interact","checkpoint":repeated["checkpoint"]}),20000);
    assert_eq!(answer["answers"]["status"],"refuted");assert_eq!(answer["answer"],"Control does not use Knowledge.");
    assert_eq!(answer["interpretations"],parsed["interpretations"]);assert_eq!(answer["context"]["knowledge"]["bases"].as_array().unwrap().len(),1);
    let mut wrong=context;wrong["modelRevision"]=json!("different-language-model");
    assert!(dispatch(json!({"operation":"cognition.interact","checkpoint":parsed["checkpoint"],"rebaseContext":wrong})).is_err());
}
#[test]
fn rebasing_an_attributed_assertion_merges_only_its_current_source_into_latest_roots(){
    let mut q=request("Control uses Knowledge.","owner/rebased-statement");q["facts"]=json!([fact("obsolete","obsolete",json!(["discarded-value"]),false,"obsolete/context")]);q["grant"]=json!({"work":20000,"transitions":1,"memoryBytes":268435456u64});
    let parsed=dispatch(q).unwrap();assert_eq!(parsed["phase"],"interpret");
    let latest=dispatch(json!({"operation":"cognition.semantic.reason","facts":[fact("retained","preserve",json!(["nexus","source"]),false,"latest/context")],"rules":[]})).unwrap();
    let result=finish(json!({"operation":"cognition.interact","checkpoint":parsed["checkpoint"],"rebaseContext":{"knowledge":latest["checkpoint"],"selfModel":{},"modelRevision":model()["revision"]}}),20000);
    assert_eq!(result["answer"],"Control uses Knowledge.");let bases=result["context"]["knowledge"]["bases"].as_array().unwrap();assert_eq!(bases.len(),2);
    assert!(bases.iter().any(|b|b["sources"]==json!(["latest/context"])));assert!(bases.iter().any(|b|b["sources"]==json!(["owner/rebased-statement"])));
    assert!(!bases.iter().any(|b|b["sources"]==json!(["obsolete/context"])));
}
#[test]
fn a_goal_gap_produces_a_structural_acquisition_plan_and_source_scoped_self_observation(){
    let obs=|id:&str,object:&str|json!({"id":id,"source":format!("observed/{id}"),"before":[atom("available",json!([object]),false),atom("calibrated",json!([object]),false)],
        "action":{"activate":object},"after":[atom("available",json!([object]),false),atom("calibrated",json!([object]),false),atom("use",json!(["control",object]),false)]});
    let learned=dispatch(json!({"operation":"cognition.plan.learn","observations":[obs("one","source"),obs("two","knowledge")],"validation":[obs("held","new-tool")]})).unwrap();
    let mut q=request("Use Nexus.","goal/missing-capability");q["facts"]=json!([fact("available","available",json!(["nexus"]),false,"measurement/available")]);q["operators"]=json!([learned["operator"]]);
    let result=finish(q,20000);assert_eq!(result["state"],"unresolved");assert_eq!(result["objectiveComplete"],false);
    let alternatives=result["capabilityPlans"]["alternatives"].as_array().unwrap();
    assert!(alternatives.iter().any(|a|a["requirements"]==json!([{"atom":atom("calibrated",json!(["nexus"]),false),"kind":"observe-precondition"}])&&a["actions"].as_array().unwrap().len()==1));
    assert_eq!(result["context"]["selfModel"]["plan.regress"]["unresolved"],1);
    assert!(result["context"]["selfModel"]["plan.regress"]["dependencies"].as_array().unwrap().iter().any(|v|v=="goal/missing-capability"));
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
}
#[test]
fn current_language_profile_boundaries_survive_without_reusing_historical_gaps(){
    let mut q=request("Control uses Knowledge.","owner/profile-boundary");
    q["model"]["grammar"]["limits"]["maximumTextBytes"]=json!(1);
    let mut identity=q["model"].clone();identity.as_object_mut().unwrap().remove("revision");
    q["model"]["revision"]=json!(asterion_store::operative::digest("control-language-model",&identity).unwrap());
    q["grant"]=json!({"work":100000,"transitions":32,"memoryBytes":268435456u64,"primitiveWork":20000000});
    let pending=dispatch(q).unwrap();assert_eq!(pending["state"],"suspended");assert_eq!(pending["phase"],"parse-native");
    assert_eq!(pending["blocker"]["kind"],"native-verification-resource");
    let boundary=pending["blocker"]["policyBoundary"].clone();assert_eq!(boundary["kind"],"acquired-grammar-profile");
    assert_eq!(boundary["renewableByPrimitiveGrant"],false);assert_eq!(pending["objectiveComplete"],false);
    let cursor=pending["checkpoint"]["value"]["pending"].clone();assert!(!cursor.is_null());
    let again=dispatch(json!({"operation":"cognition.interact","checkpoint":pending["checkpoint"],
        "grant":{"work":200000,"transitions":32,"memoryBytes":268435456u64,"primitiveWork":40000000}})).unwrap();
    assert_eq!(again["blocker"]["policyBoundary"],boundary);assert_eq!(again["checkpoint"]["value"]["pending"],cursor);
    assert_eq!(again["progress"]["workTotal"],pending["progress"]["workTotal"]);
    let mut independent=request("Control uses Knowledge.","owner/current-compatible-profile");
    independent["selfModel"]=json!({"language.parse":{"invocations":1,"work":1,"resolved":0,"unresolved":1,
        "last_gap":{"policyBoundary":boundary},"dependencies":["historical/profile-evidence"]}});
    let answered=finish(independent,20000);assert_eq!(answered["objectiveComplete"],true);assert_eq!(answered["blocker"],Value::Null);
    assert_eq!(answered["context"]["selfModel"]["language.parse"]["last_gap"]["policyBoundary"]["renewableByPrimitiveGrant"],false,
        "historical self-observation remains evidence, separate from the current suspension");
}

#[test]
fn ordinary_queries_bind_visible_names_to_the_exact_evidence_entities(){
    let mut q=request("Does Mira store the atlas and use the compass?","utterance:qualified/names");
    q["facts"]=json!([fact("storage","store",json!(["actor:MIRA","asset:A"]),false,"catalog/store"),
        fact("use","use",json!(["actor:MIRA","asset:B"]),false,"catalog/use")]);
    q["discourse"]=json!({"source":"utterance:catalog/labels","independentFocus":true,
        "labels":{"actor:MIRA":"Mira","asset:A":"the atlas","asset:B":"the compass"}});
    let result=finish(q,20000);
    assert_eq!(result["answers"]["status"],"supported","{}",brief(&result));
    assert_eq!(result["answers"]["solutions"][0]["evidence"][0]["atom"]["arguments"],json!(["actor:MIRA","asset:A"]));
    assert_eq!(result["answers"]["solutions"][0]["evidence"][1]["atom"]["arguments"],json!(["actor:MIRA","asset:B"]));
    let mut follow=request("What does Mira store?","utterance:qualified/followup");
    for key in ["knowledge","discourse","nativeLearning"]{follow[key]=result["context"][key].clone();}
    let recalled=finish(follow,20000);
    assert_eq!(recalled["answers"]["solutions"][0]["bindings"]["object"],"asset:A","{}",brief(&recalled));
    assert_eq!(recalled["grounding"]["worldEffectsExecuted"],false);
}

#[test]
fn ambiguous_visible_name_requires_a_choice_without_changing_knowledge(){
    let mut q=request("Does Lark own Compass?","utterance:qualified/ambiguous");
    q["facts"]=json!([fact("left","own",json!(["org/blue","Compass"]),false,"obs/blue"),
        fact("right","own",json!(["org/red","Compass"]),true,"obs/red")]);
    q["discourse"]=json!({"source":"utterance:catalog/labels","independentFocus":true,
        "labels":{"org/blue":"Lark","org/red":"Lark"}});
    let pending=finish(q,20000);
    assert_eq!(pending["blocker"]["kind"],"reference-resolution","{}",brief(&pending));
    assert_eq!(pending["blocker"]["detail"]["options"],json!(["org/blue","org/red"]));
    let mut follow=request("The second one.","utterance:qualified/selection");
    for key in ["knowledge","discourse","nativeLearning"]{follow[key]=pending["context"][key].clone();}
    let result=finish(follow,20000);
    assert_eq!(result["answers"]["status"],"refuted","{}",brief(&result));
    assert_eq!(result["context"]["knowledge"]["bases"],pending["context"]["knowledge"]["bases"]);
}

#[test]
fn shared_subword_prediction_cannot_erase_an_unevidenced_polarity_change(){
    let taught=finish(request("Archive means store.","utterance:local/teaching"),20000);
    assert_eq!(taught["adaptation"]["state"],"activated","{}",brief(&taught));
    let state=taught["context"]["nativeLearning"].clone();
    for (form,admitted) in [("archive",true),("rearchive",true),("unarchive",false),("disarchive",false)]{
        let mut q=request(&format!("What does Sorin {form}?"),&format!("utterance:local/probe-{form}"));
        q["nativeLearning"]=state.clone();
        q["facts"]=json!([fact("storage","store",json!(["sorin","map"]),false,"fixture/independent-shelf")]);
        let result=finish(q,20000);
        if admitted{assert_eq!(result["answers"]["solutions"][0]["bindings"]["object"],"map","{}",brief(&result));}
        else{assert_eq!(result["objectiveComplete"],false,"{}",brief(&result));
            assert_ne!(result["answers"]["status"],"supported","{}",brief(&result));}
        assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    }
}


#[test]
fn identical_display_names_in_distinct_mentions_require_independent_answers(){
    // Three different people have the same supplied display name. Proof of
    // a reflexive edge must not silently answer a query about two mentions.
    let mut q=request("Does Lark support Lark?","utterance:three/initial");
    q["facts"]=json!([fact("self","support",json!(["actor:a","actor:a"]),false,"roster/self"),
        fact("different","support",json!(["actor:a","actor:c"]),true,"roster/different"),
        fact("third","own",json!(["actor:b","badge"]),false,"roster/third")]);
    q["discourse"]=json!({"source":"utterance:roster","independentFocus":true,
        "labels":{"actor:a":"Lark","actor:b":"Lark","actor:c":"Lark"}});
    let next=|previous:&Value,text:&str,source:&str|{
        let mut request=request(text,source);
        for key in ["knowledge","discourse","nativeLearning"]{request[key]=previous["context"][key].clone();}
        finish(request,20000)
    };
    let subject=finish(q,20000);
    assert_eq!(subject["blocker"]["detail"]["slot"],0,"{}",brief(&subject));
    let object=next(&subject,"The first one.","utterance:three/choose-subject");
    assert_eq!(object["objectiveComplete"],false,"{}",brief(&object));
    assert_eq!(object["blocker"]["detail"]["slot"],1,"{}",brief(&object));
    assert_eq!(object["blocker"]["detail"]["options"],json!(["actor:a","actor:b","actor:c"]));
    assert_eq!(object["context"]["discourse"]["clarification"]["requestSource"],"utterance:three/initial");
    assert_eq!(object["context"]["discourse"]["clarification"]["source"],"utterance:three/choose-subject");
    let result=next(&object,"Option 3.","utterance:three/choose-object");
    assert_eq!(result["answers"]["status"],"refuted","{}",brief(&result));
    let sources=result["context"]["sourceDependencies"].as_array().unwrap();
    for used in ["utterance:three/initial","utterance:three/choose-subject","utterance:three/choose-object"]{
        assert!(sources.contains(&json!(used)),"missing source: {used}");
    }
    for revoked in ["utterance:three/initial","utterance:three/choose-subject"]{
        let after=dispatch(json!({"operation":"cognition.interact","checkpoint":result["checkpoint"],
            "removeSources":[revoked]})).unwrap();
        assert_eq!(after["objectiveComplete"],false,"{}",brief(&after));
        assert_eq!(after["blocker"]["kind"],"reference-source-deleted","{}",brief(&after));
        assert!(after["meaning"].is_null());assert!(after["answer"].is_null()||after["answer"]=="");
        assert!(!after["context"]["sourceDependencies"].as_array().unwrap().contains(&json!(revoked)));
        assert_eq!(after["context"]["knowledge"]["bases"],result["context"]["knowledge"]["bases"]);
    }
    assert_eq!(result["context"]["knowledge"]["bases"],subject["context"]["knowledge"]["bases"]);
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
}

#[test]
fn same_label_in_the_same_role_of_separate_clauses_is_not_one_choice(){
    let next=|prior:&Value,text:&str|{
        let mut req=request(text,&format!("utterance:cross/{text}"));
        for key in ["knowledge","discourse","nativeLearning"]{req[key]=prior["context"][key].clone();}
        finish(req,20000)
    };
    for connective in ["and","or"] {
        let mut q=request(&format!("Does Vale read maps {connective} does Vale use ink?"),"utterance:cross/initial");
        q["facts"]=json!([fact("read","read",json!(["team:one","maps"]),false,"obs/read"),
            fact("use","use",json!(["team:two","ink"]),false,"obs/use")]);
        q["discourse"]=json!({"independentFocus":true,"source":"utterance:cross/roster",
            "labels":{"team:one":"Vale","team:two":"Vale"}});
        let first=finish(q,20000);
        let second=next(&first,"Team:one.");
        assert_eq!(second["blocker"]["kind"],"reference-resolution","{connective}: {}",brief(&second));
        let result=next(&second,"Team:two.");
        assert_eq!(result["answers"]["status"],"supported","{connective}: {}",brief(&result));
        assert_eq!(result["context"]["knowledge"]["bases"],first["context"]["knowledge"]["bases"]);
        assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    }
}


#[test]
fn revoked_earlier_choice_cannot_be_substituted_by_a_remaining_namesake(){
    let mut q=request("Does Lark support Lark?","utterance:revocation/initial");
    let still_live=fact("second","support",json!(["actor:b","actor:b"]),false,"revocation/kept");
    q["facts"]=json!([fact("first","support",json!(["actor:a","actor:b"]),true,"revocation/lost"),still_live]);
    q["discourse"]=json!({"source":"utterance:roster","independentFocus":true,
        "labels":{"actor:a":"Lark","actor:b":"Lark"}});
    let first=finish(q,20000);
    let mut subject=request("The first one.","utterance:revocation/subject");
    for key in ["knowledge","discourse","nativeLearning"]{subject[key]=first["context"][key].clone();}
    let second=finish(subject,20000);
    assert_eq!(second["blocker"]["detail"]["slot"],1,"{}",brief(&second));
    let mut changed=request("The second one.","utterance:revocation/object");
    changed["discourse"]=second["context"]["discourse"].clone();
    changed["facts"]=json!([still_live]);
    let result=finish(changed,20000);
    assert_eq!(result["objectiveComplete"],false,"{}",brief(&result));
    assert_eq!(result["blocker"]["detail"]["slot"],0,"{}",brief(&result));
    assert_eq!(result["blocker"]["detail"]["options"],json!(["actor:b"]));
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
}


#[test]
fn pronoun_and_name_clarification_converge_without_reusing_or_dropping_choices(){
    let mut q=request("Does it support Lark?","utterance:mixed/initial");
    let pair=atom("own",json!(["team:one","team:two"]),false);
    q["facts"]=json!([fact("observe","support",json!(["team:two","team:one"]),false,"scene/observation")]);
    q["discourse"]=json!({"source":"utterance:previous/focus","independentFocus":true,"focus":[pair],
        "labels":{"team:one":"Lark","team:two":"Lark"}});
    let next=|previous:&Value,text:&str,source:&str|{
        let mut req=request(text,source);
        for key in ["knowledge","discourse","nativeLearning"]{req[key]=previous["context"][key].clone();}
        finish(req,20000)
    };
    let subject=finish(q,20000);
    assert_eq!(subject["blocker"]["detail"]["kind"],"reference-resolution","{}",brief(&subject));
    let object=next(&subject,"Option 2.","utterance:mixed/pronoun");
    assert_eq!(object["blocker"]["detail"]["kind"],"named-reference","{}",brief(&object));
    let result=next(&object,"Option 1.","utterance:mixed/name");
    assert_eq!(result["answers"]["status"],"supported","{}",brief(&result));
    assert_eq!(result["answers"]["solutions"][0]["evidence"][0]["atom"]["arguments"],json!(["team:two","team:one"]));
    assert_eq!(result["context"]["knowledge"]["bases"],subject["context"]["knowledge"]["bases"]);
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
}

#[test]
fn a_clarified_assertion_retracts_with_its_original_or_disambiguation_sources(){
    let original="utterance:typed/original";
    let selection="utterance:typed/selection";
    let focus_source="utterance:typed/focus";
    let established=fact("independent","keep",json!(["cedar","the daily log"]),false,"independent/inspection");
    let mut q=request("It keeps the daily log.",original);
    q["facts"]=json!([established]);
    q["discourse"]=json!({"source":focus_source,"independentFocus":true,"focus":[
        atom("own",json!(["oak","cedar"]),false)
    ]});
    let pending=finish(q,20000);
    assert_eq!(pending["blocker"]["kind"],"reference-resolution","{}",brief(&pending));
    assert_eq!(pending["blocker"]["detail"]["options"],json!(["oak","cedar"]));
    let mut clarified=request("Option 2.",selection);
    for key in ["knowledge","discourse","nativeLearning"]{clarified[key]=pending["context"][key].clone();}
    let result=finish(clarified,20000);
    assert_eq!(result["meaning"]["act"],"assert","{}",brief(&result));
    assert_eq!(result["answers"]["status"],"supported","{}",brief(&result));
    let knowledge=result["context"]["knowledge"]["bases"].as_array().unwrap();
    let retained=knowledge.iter().find(|row|row["id"]!="independent").unwrap();
    assert_eq!(retained["atom"],established["atom"]);
    assert_eq!(retained["sources"],json!([selection,focus_source,original]));
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    let mut correction=request("Actually the weekly log, not the daily log.","utterance:typed/correction");
    for key in ["knowledge","discourse","nativeLearning"]{correction[key]=result["context"][key].clone();}
    let revised=finish(correction,20000);
    assert_eq!(revised["revisionReceipt"]["supersededFact"],retained["id"],"{}",brief(&revised));
    let now=revised["context"]["knowledge"]["bases"].as_array().unwrap();
    assert!(now.iter().any(|known|known["id"]=="independent"));
    assert!(!now.iter().any(|known|known["id"]==retained["id"]));
    for revoked in [original,selection,focus_source]{
        let after=dispatch(json!({"operation":"cognition.interact","checkpoint":result["checkpoint"],
            "removeSources":[revoked]})).unwrap();
        let bases=after["context"]["knowledge"]["bases"].as_array().unwrap();
        assert_eq!(bases.len(),1,"source {revoked}: {bases:?}");
        assert_eq!(bases[0]["id"],"independent");
        let mut check=request("Does Cedar keep the daily log?","utterance:typed/independent");
        check["knowledge"]=after["context"]["knowledge"].clone();
        let answer=finish(check,20000);
        assert_eq!(answer["answers"]["status"],"supported","{}",brief(&answer));
        assert_eq!(answer["answers"]["solutions"][0]["evidence"][0]["sources"],json!(["independent/inspection"]));
    }
}

#[test]
fn explicit_self_repair_revises_the_original_instead_of_asserting_a_new_subject(){
    let initial=finish(request("Rowan stores linen.","utterance:repair/initial"),20000);
    let bases=&initial["context"]["knowledge"]["bases"];
    assert_eq!(bases.as_array().unwrap().len(),1,"{}",brief(&initial));
    for (i,text) in ["I mean Rowan stores wool.","I meant Rowan stores wool.",
        "I mean wool instead of linen.","No, I mean Rowan stores wool."].iter().enumerate(){
        let mut q=request(text,&format!("utterance:repair/next-{i}"));
        for k in ["knowledge","discourse","nativeLearning"]{q[k]=initial["context"][k].clone();}
        let result=finish(q,20000);
        assert_eq!(result["revisionReceipt"]["supersededFact"],bases[0]["id"],"{text}: {}",brief(&result));
        let now=result["context"]["knowledge"]["bases"].as_array().unwrap();
        assert_eq!(now.len(),1,"{text}: {now:?}");
        assert_eq!(now[0]["atom"],atom("store",json!(["rowan","wool"]),false));
        assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    }
}

#[test]
fn explicit_present_tense_clarification_binds_to_the_pending_question(){
    let mut q=request("Does it support gravel?","utterance:repair/ambiguous");
    q["facts"]=json!([fact("verified","support",json!(["elm","gravel"]),false,"scene/gravel")]);
    q["discourse"]=json!({"source":"utterance:repair/focus","independentFocus":true,"focus":[
        atom("own",json!(["ash","elm"]),false)
    ]});
    let pending=finish(q,20000);
    assert_eq!(pending["blocker"]["detail"]["options"],json!(["ash","elm"]));
    for (i,text) in ["I mean the second one.","I mean Elm.","I meant option 2."].iter().enumerate(){
        let mut next=request(text,&format!("utterance:repair/selection-{i}"));
        for k in ["knowledge","discourse","nativeLearning"]{next[k]=pending["context"][k].clone();}
        let resolved=finish(next,20000);
        assert_eq!(resolved["answers"]["status"],"supported","{text}: {}",brief(&resolved));
        assert_eq!(resolved["meaning"]["clarifiedBy"]["value"],"elm");
        assert_eq!(resolved["meaning"]["act"],"query");
        assert_eq!(resolved["context"]["knowledge"]["bases"],pending["context"]["knowledge"]["bases"]);
    }
}

#[test]
fn explicit_self_repair_does_not_invent_an_authorized_target(){
    let result=finish(request("I mean River keeps the journal.","utterance:repair/without-target"),20000);
    assert_eq!(result["objectiveComplete"],false,"{}",brief(&result));
    assert_eq!(result["context"]["knowledge"]["bases"],json!([]));
    let initial=finish(request("Rowan stores linen.","utterance:repair/idiom"),20000);
    let mut q=request("I mean well.","utterance:repair/unclear");
    for k in ["knowledge","discourse","nativeLearning"]{q[k]=initial["context"][k].clone();}
    let unclear=finish(q,20000);
    assert_eq!(unclear["objectiveComplete"],false,"{}",brief(&unclear));
    assert_eq!(unclear["context"]["knowledge"]["bases"],initial["context"]["knowledge"]["bases"]);
}

fn follow_up(previous:&Value,text:&str,source:&str)->Value{
    let mut next=request(text,source);
    for k in ["knowledge","discourse","nativeLearning"]{next[k]=previous["context"][k].clone();}
    finish(next,20000)
}

#[test]
fn contrast_in_a_full_correction_is_not_part_of_the_object(){
    let prior=finish(request("Lin keeps blue ink.","utterance:contrast/initial"),20000);
    for (i,text) in ["I meant Lin keeps green ink instead of blue ink.",
        "Actually, Lin keeps green ink rather than blue ink.",
        "I meant Lin keeps green ink, not blue ink."].iter().enumerate(){
        let next=follow_up(&prior,text,&format!("utterance:contrast/{i}"));
        let bases=next["context"]["knowledge"]["bases"].as_array().unwrap();
        assert_eq!(bases.len(),1,"{text}");
        assert_eq!(bases[0]["atom"],atom("keep",json!(["lin","green ink"]),false),"{text}");
        let check=follow_up(&next,"Does Lin keep green ink?",&format!("utterance:contrast/check-{i}"));
        assert_eq!(check["answers"]["status"],"supported","{}",brief(&check));
    }
}

#[test]
fn contrast_must_identify_the_old_value_before_retracting_it(){
    let prior=finish(request("Lin keeps blue ink.","utterance:guard/initial"),20000);
    for (i,text) in ["I meant Lin keeps green ink instead of yellow ink.",
        "I meant Lin keeps green ink rather than blue ink instead of yellow ink.",
        "I meant Lin keeps green ink instead of."].iter().enumerate(){
        let next=follow_up(&prior,text,&format!("utterance:guard/{i}"));
        assert_eq!(next["context"]["knowledge"]["bases"],prior["context"]["knowledge"]["bases"],"{text}");
        assert!(next["revisionReceipt"].is_null());
    }
}

#[test]
fn contrast_selects_the_right_member_of_a_compound_assertion(){
    let prior=finish(request("Lin keeps ink and paper.","utterance:select/initial"),20000);
    let next=follow_up(&prior,"I meant pencils, not ink.","utterance:select/replace");
    let bases=next["context"]["knowledge"]["bases"].as_array().unwrap();
    assert_eq!(bases.len(),2,"{}",brief(&next));
    for name in ["paper","pencils"]{
        assert!(bases.iter().any(|b|b["atom"]==atom("keep",json!(["lin",name]),false)),"{bases:?}");
    }
}

#[test]
fn exact_arithmetic_preserves_fractional_intermediates_across_turns(){
    let first=finish(request("What is 7 divided by 3?","utterance:calc/first"),20000);
    assert_eq!(first["answer"],"7/3","{}",brief(&first));
    assert_eq!(first["answers"]["sourceProfile"],"control-exact-rational/1");
    assert_eq!(first["grounding"]["worldEffectsExecuted"],false);
    let next=follow_up(&first,"Multiply the result by 6.","utterance:calc/next");
    assert_eq!(next["answers"]["result"],14,"{}",brief(&next));
    let last=follow_up(&next,"Now divide it by 4.","utterance:calc/last");
    assert_eq!(last["answer"],"7/2","{}",brief(&last));
    let again=follow_up(&last,"Subtract 0.25 from it.","utterance:calc/again");
    assert_eq!(again["answer"],"13/4","{}",brief(&again));
}

#[test]
fn exact_arithmetic_obeys_precedence_signs_and_decimal_scale(){
    for (i,(text,expected)) in [
        ("Calculate 3 + 5 / 2 * 4.","13"),("What is 0.1 plus 0.2?","3/10"),
        ("Compute -(1.25 + 0.75) ÷ -4.","1/2"),("Divide 23 by 5.","23/5"),
        ("12 / (2 + 4) / 5","2/5"),("Calculate 9007199254740993.5 - 9007199254740993","1/2"),
        ("Calculate 1.50 × (2 - 5)","-9/2")
    ].iter().enumerate(){
        let r=finish(request(text,&format!("utterance:calc/{i}")),20000);
        assert_eq!(r["answer"],*expected,"{text} {}",brief(&r));
        assert_eq!(r["objectiveComplete"],true);
        assert_eq!(r["context"]["knowledge"]["bases"],json!([]));
    }
}

#[test]
fn invalid_numerical_inputs_cannot_publish_an_answer_or_assert_a_fact(){
    for (i,text) in ["What is 6 / 0?","Calculate 1 / (3 - 3)","4.1.3 + 4","2 / 3 trailing","1 / 2 3",
        "5 // 2","7 / (3 + 2","Divide by 3","3.4 × ()"].iter().enumerate(){
        let r=finish(request(text,&format!("utterance:badcalc/{i}")),20000);
        assert_ne!(r["objectiveComplete"],true,"{text} {}",brief(&r));
        assert!(r["context"]["discourse"]["lastValue"].is_null());
        assert_eq!(r["context"]["knowledge"]["bases"],json!([]));
    }
}

#[test]
fn arithmetic_tracks_all_used_turns_and_forgets_their_values_on_deletion(){
    let a=finish(request("What is 5927 / 3?","utterance:chain/root"),20000);
    let b=follow_up(&a,"Double it.","utterance:chain/middle");
    let c=follow_up(&b,"Now add 1.","utterance:chain/end");
    assert_eq!(c["answer"],"11857/3");
    for id in ["utterance:chain/root","utterance:chain/middle"]{
        assert!(c["context"]["sourceDependencies"].as_array().unwrap().contains(&json!(id)));
        let dropped=dispatch(json!({"operation":"cognition.interact","checkpoint":c["checkpoint"],
            "removeSources":[id]})).unwrap();
        assert_ne!(dropped["objectiveComplete"],true);
        assert!(dropped["answer"].is_null()&&dropped["meaning"].is_null());
        assert!(dropped["context"]["discourse"]["lastValue"].is_null());
    }
    let fresh=follow_up(&c,"Divide 16 by 5.","utterance:chain/fresh");
    assert_eq!(fresh["answer"],"16/5");
    assert!(!fresh["context"]["discourse"]["lastValueSources"].as_array().unwrap().contains(&json!("utterance:chain/root")));
    let revised=finish(json!({"operation":"cognition.interact","checkpoint":fresh["checkpoint"],
        "removeSources":["utterance:chain/root"]}),20000);
    assert_eq!(revised["answer"],"16/5","{}",brief(&revised));
}

#[test]
fn arithmetic_does_not_resurrect_stale_values_after_failure_or_partner_status(){
    let a=finish(request("Divide 22 by 7.","utterance:stale/root"),20000);
    let failed=follow_up(&a,"Divide it by 0.","utterance:stale/error");
    assert_eq!(failed["blocker"]["kind"],"undefined-division");
    let again=follow_up(&failed,"Double it.","utterance:stale/again");
    assert_ne!(again["objectiveComplete"],true,"{}",brief(&again));
    let mut q=request("Multiply it by 2.","utterance:stale/status");
    q["discourse"]=json!({"lastInvocation":{"result":37},"lastPartnerObservation":{"requestId":"other"}});
    let status=finish(q,20000);
    assert_ne!(status["objectiveComplete"],true,"{}",brief(&status));
}

#[test]
fn exclusion_is_a_question_constraint_and_survives_count_and_subject_followups(){
    let a=finish(request("Lin keeps blue ink and paper and clay.","utterance:exclude/first"),20000);
    let b=follow_up(&a,"Mira keeps blue ink and glass.","utterance:exclude/second");
    for (i,text) in ["What else does Lin keep besides blue ink?",
        "What does Lin keep other than blue ink?","Tell me what Lin keeps except blue ink."].iter().enumerate(){
        let q=follow_up(&b,text,&format!("utterance:exclude/q{i}"));
        assert_eq!(q["objectiveComplete"],true,"{text} {}",brief(&q));
        let slots=q["answers"]["solutions"].as_array().unwrap().iter()
            .map(|r|r["bindings"]["object"].as_str().unwrap()).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(slots,std::collections::BTreeSet::from(["paper","clay"]));
        assert_eq!(q["context"]["knowledge"]["bases"],b["context"]["knowledge"]["bases"]);
        assert_eq!(q["context"]["discourse"]["focus"].as_array().unwrap().len(),2);
        let count=follow_up(&q,"How many of them?",&format!("utterance:exclude/count{i}"));
        assert_eq!(count["answers"]["aggregate"]["count"],2,"{}",brief(&count));
        let next=follow_up(&q,"And Mira?",&format!("utterance:exclude/next{i}"));
        assert_eq!(next["answers"]["solutions"].as_array().unwrap().len(),1);
        assert_eq!(next["answers"]["solutions"][0]["bindings"]["object"],"glass");
    }
    let who=follow_up(&b,"Who keeps blue ink other than Lin?","utterance:exclude/subj");
    assert_eq!(who["answers"]["solutions"].as_array().unwrap().len(),1,"{}",brief(&who));
    assert_eq!(who["answers"]["solutions"][0]["bindings"]["subject"],"mira");
}

#[test]
fn exclusion_respects_unresolved_identity_and_open_world_evidence(){
    let a=finish(request("Kai uses charcoal.","utterance:except/first"),20000);
    for (i,text) in ["What does Kai use except charcoal?","What does Kai use except?",
        "What does Kai use besides wax?","What else does Kai use besides charcoal except wax?",
        "How many things does Kai use besides charcoal?"].iter().enumerate(){
        let r=follow_up(&a,text,&format!("utterance:except/q{i}"));
        assert_ne!(r["objectiveComplete"],true,"{text} {}",brief(&r));
        assert_ne!(r["answers"]["status"],"refuted");
        assert!(r["answers"]["aggregate"]["count"].is_null());
        assert_eq!(r["context"]["knowledge"]["bases"],a["context"]["knowledge"]["bases"]);
    }
}

#[test]
fn exclusion_is_applied_before_conflict_detection_and_resumable_counting(){
    let mut q=request("How many things does Ina store other than clay?","utterance:except/count");
    q["facts"]=json!([
        fact("a","store",json!(["ina","clay"]),false,"one"),
        fact("b","store",json!(["ina","clay"]),true,"two"),
        fact("c","store",json!(["ina","steel"]),false,"three"),
        fact("d","store",json!(["ina","steel"]),false,"four"),
        fact("e","store",json!(["ina","paper"]),false,"five")]);
    let counted=finish(q.clone(),16);
    assert_eq!(counted["answers"]["aggregate"]["count"],2,"{}",brief(&counted));
    assert_eq!(counted["answers"]["conflicts"],json!([]));
    q["text"]=json!("How many things does Ina store besides steel?");
    let conflict=finish(q,16);
    assert_eq!(conflict["answers"]["status"],"inconsistent","{}",brief(&conflict));
    assert!(conflict["answers"]["aggregate"].is_null());
    assert_eq!(conflict["objectiveComplete"],false);
}

#[test]
fn negative_corrections_never_revoke_an_unrelated_object(){
    let a=finish(request("Lin keeps paper.","utterance:polarity/one"),20000);
    for (i,text) in ["Actually, Lin doesn't keep blue ink.","No, Lin does not keep clay.",
        "I meant Lin keeps green ink instead of blue ink."].iter().enumerate(){
        let r=follow_up(&a,text,&format!("utterance:polarity/no-{i}"));
        assert_eq!(r["context"]["knowledge"]["bases"],a["context"]["knowledge"]["bases"],"{text}");
        assert!(r["revisionReceipt"].is_null());
    }
    let b=follow_up(&a,"Lin keeps blue ink.","utterance:polarity/two");
    let c=follow_up(&b,"Actually, Lin doesn't keep paper.","utterance:polarity/neg");
    let bases=c["context"]["knowledge"]["bases"].as_array().unwrap();
    assert_eq!(bases.len(),2,"{}",brief(&c));
    assert!(bases.iter().any(|f|f["atom"]==atom("keep",json!(["lin","paper"]),true)));
    assert!(bases.iter().any(|f|f["atom"]==atom("keep",json!(["lin","blue ink"]),false)));
    let d=follow_up(&c,"Lin keeps clay.","utterance:polarity/three");
    let e=follow_up(&d,"Actually, Lin keeps paper.","utterance:polarity/pos");
    let facts=e["context"]["knowledge"]["bases"].as_array().unwrap();
    assert_eq!(facts.len(),3);
    for name in ["paper","blue ink","clay"]{
        assert!(facts.iter().any(|f|f["atom"]==atom("keep",json!(["lin",name]),false)),"{facts:?}");
    }
}

#[test]
fn reversed_object_contrasts_preserve_sibling_facts(){
    let a=finish(request("Lin keeps blue ink and paper.","utterance:reverse/initial"),20000);
    for (i,text) in ["I meant not blue ink but green ink.","I mean not blue ink, but green ink.",
        "Actually, Lin keeps not blue ink but green ink."].iter().enumerate(){
        let r=follow_up(&a,text,&format!("utterance:reverse/{i}"));
        let facts=r["context"]["knowledge"]["bases"].as_array().unwrap();
        assert_eq!(facts.len(),2);
        for name in ["green ink","paper"]{
            assert!(facts.iter().any(|f|f["atom"]==atom("keep",json!(["lin",name]),false)),"{text} {}",brief(&r));
        }
    }
    for (i,text) in ["I meant not blue ink but.","I meant not wool but green ink.",
        "I meant not blue ink but paper instead of clay.","I meant not blue ink but not clay.",
        "Lin keeps pencils instead of blue ink."].iter().enumerate(){
        let r=follow_up(&a,text,&format!("utterance:reverse/invalid-{i}"));
        assert_eq!(r["context"]["knowledge"]["bases"],a["context"]["knowledge"]["bases"],"{text}");
    }
}

#[test]
fn exact_integer_magnitude_and_intermediate_overflow_survive_followups(){
    let big=finish(request("What is 9223372036854775807 + 1?","utterance:large/one"),20000);
    assert_eq!(big["answer"],"9223372036854775808","{}",brief(&big));
    assert_eq!(big["answers"]["sourceProfile"],"control-exact-rational/1");
    let again=follow_up(&big,"Multiply it by 3.","utterance:large/two");
    assert_eq!(again["answer"],"27670116110564327424","{}",brief(&again));
    let small=follow_up(&again,"Subtract 27670116110564327420.","utterance:large/three");
    assert_eq!(small["answers"]["result"],4);
    let cancel=finish(request("Calculate 9000000000 * 8000000000 - 72000000000000000000","utterance:large/four"),20000);
    assert_eq!(cancel["answer"],"0","{}",brief(&cancel));
    let normal=finish(request("Calculate 30 * 70","utterance:large/small"),20000);
    assert_eq!(normal["answers"]["sourceProfile"],"asterion-2-source-compatibility");
}

#[test]
fn percentage_questions_and_changes_share_exact_results(){
    for (i,(text,expected)) in [("What is 12.5% of 72?","9"),("Compute 7 percent of 250.","35/2"),
        ("Increase 80 by 12.5%.","90"),("Decrease 80 by 12.5 percent.","70"),
        ("What percentage of 16 is 3?","75/4%"),("What is 0% of 0?","0")].iter().enumerate(){
        let r=finish(request(text,&format!("utterance:rate/{i}")),20000);
        assert_eq!(r["answer"],*expected,"{text} {}",brief(&r));
        assert_eq!(r["grounding"]["worldEffectsExecuted"],false);
    }
    let a=finish(request("3 / 7","utterance:rate/a"),20000);
    let b=follow_up(&a,"Increase it by 40%.","utterance:rate/b");
    assert_eq!(b["answer"],"3/5","{}",brief(&b));
    let c=follow_up(&b,"What is 25% of that?","utterance:rate/c");
    assert_eq!(c["answer"],"3/20","{}",brief(&c));
    for text in ["What is 1,234% of 1?","Increase 5 by 20","What is 12%% of 72?","What percentage of 0 is 3?"]{
        let r=finish(request(text,"utterance:rate/invalid"),20000);
        assert_ne!(r["objectiveComplete"],true,"{text} {}",brief(&r));
    }
}

#[test]
fn french_decimal_commas_require_a_french_reading_and_keep_precision(){
    let mut q=request("Combien font 2,5 × 4 ?","utterance:fr/first");q["language"]=json!("auto");
    let mut r=finish(q,20000);
    assert_eq!(r["answer"],"10","{}",brief(&r));
    assert_eq!(r["responseLanguage"],"fr");
    for (i,(text,expected)) in [("Divise le résultat par 3.","10/3"),("Ajoute 0,25.","43/12"),
        ("Multiplie ça par 12.","43"),("Soustrais 3 du résultat.","40"),
        ("Calcule 12,5 % de ce résultat.","5"),("Combien fait 7 divisé par 2 ?","7/2"),
        ("Calcule (3,75 moins 0,25) fois 2.","7")].iter().enumerate(){
        let mut q=request(text,&format!("utterance:fr/{i}"));q["language"]=json!("fr");
        q["discourse"]=r["context"]["discourse"].clone();
        r=finish(q,20000);
        assert_eq!(r["answer"],*expected,"{text} {}",brief(&r));
    }
    for (lang,text) in [("en","Combien font 2,5 × 4 ?"),("auto","1,234 + 5"),("fr","Calcule 1,2,3 + 4"),("fr","Calculate 4 divided by 3")]{
        let mut q=request(text,"utterance:fr/no");q["language"]=json!(lang);
        assert_ne!(finish(q,20000)["objectiveComplete"],true,"{text}");
    }
}

#[test]
fn explicit_multiple_exclusions_remain_in_the_same_open_role(){
    let a=finish(request("Lin keeps blue ink and paper and clay and glass.","utterance:multi-exclusion/first"),20000);
    let b=follow_up(&a,"What does Lin keep except paper and blue ink?","utterance:multi-exclusion/query");
    assert_eq!(b["objectiveComplete"],true,"{}",brief(&b));
    let slots=b["answers"]["solutions"].as_array().unwrap().iter()
        .map(|r|r["bindings"]["object"].as_str().unwrap()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(slots,std::collections::BTreeSet::from(["clay","glass"]));
    let count=follow_up(&b,"How many of them?","utterance:multi-exclusion/count");
    assert_eq!(count["answers"]["aggregate"]["count"],2,"{}",brief(&count));
    let missing=follow_up(&a,"What does Lin keep except paper and wax?","utterance:multi-exclusion/unknown");
    assert_ne!(missing["objectiveComplete"],true,"{}",brief(&missing));
    assert_eq!(missing["context"]["knowledge"]["bases"],a["context"]["knowledge"]["bases"]);
}

#[test]
fn document_question_replays_conditional_sources_through_native_dispatch(){
    use sha2::{Digest,Sha256};
    let text="Nexus uses memory. Unknown qzx.";
    let mut request=json!({"operation":"cognition.language.document.question",
        "sourceRoot":"source:document-question","sourceRevision":"1","sourceText":text,
        "sourceSha256":format!("{:x}",Sha256::digest(text.as_bytes())),"language":"en",
        "model":model(),"question":"Does Nexus use memory?","questionSource":"source:owner-question",
        "questionLanguage":"en","grant":{"work":100000,"memoryBytes":268435456u64}});
    let mut result=dispatch(request.clone()).unwrap();
    for _ in 0..128{
        if result["state"]!="suspended"{break;}
        request["checkpoint"]=result["checkpoint"].clone();
        result=dispatch(request.clone()).unwrap();
    }
    assert_eq!(result["state"],"completed","{}",result["blocker"]);
    assert_eq!(result["answer"]["status"],"conditional");
    assert_eq!(result["proofReplayCompleted"],true);
    assert_eq!(result["sourceTruthIndependentlyEstablished"],false);
    assert_eq!(result["externalEffectsAuthorized"],false);
    assert_eq!(result["document"]["records"].as_array().unwrap().len(),2);
    // Retaining the authenticated cursor cannot authorize changing source or
    // question inputs, including callers which repeat all original fields.
    request["checkpoint"]=result["checkpoint"].clone();
    request["sourceText"]=json!("Changed source.");
    assert!(dispatch(request).is_err());
}

#[test]
fn document_open_question_returns_conditional_bindings_not_world_facts(){
    use sha2::{Digest,Sha256};
    let text="Nexus uses memory. Nexus uses source.";
    let mut request=json!({"operation":"cognition.language.document.question",
        "sourceRoot":"source:document-open-query","sourceRevision":"1","sourceText":text,
        "sourceSha256":format!("{:x}",Sha256::digest(text.as_bytes())),"language":"en",
        "model":model(),"question":"What does Nexus use?","questionSource":"source:open-question",
        "questionLanguage":"en","grant":{"work":100000,"memoryBytes":268435456u64}});
    let mut result=dispatch(request.clone()).unwrap();
    for _ in 0..128{
        if result["state"]!="suspended"{break;}
        request["checkpoint"]=result["checkpoint"].clone();
        result=dispatch(request.clone()).unwrap();
    }
    assert_eq!(result["state"],"completed","{}",result["blocker"]);
    assert_eq!(result["answer"]["status"],"conditional");
    assert_eq!(result["answer"]["solutions"],json!([]));
    let rows=result["answer"]["conditionalSolutions"].as_array().unwrap();
    let terms=rows.iter().map(|r|r["bindings"]["object"].as_str().unwrap()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(terms,std::collections::BTreeSet::from(["memory","source"]));
    assert!(rows.iter().all(|r|r["sourceTruthIndependentlyEstablished"]==false));
}


#[test]
fn document_acquisition_batches_spans_within_quantum_without_changing_evidence(){
    use sha2::{Digest,Sha256};
    let text="Nexus uses memory. Astra stores Knowledge. Nexus uses source. Control reads source.";
    let original=json!({"operation":"cognition.language.document.acquire",
        "sourceRoot":"source:document-batched","sourceRevision":"1","sourceText":text,
        "sourceSha256":format!("{:x}",Sha256::digest(text.as_bytes())),"language":"en","model":model(),
        "grant":{"work":100000,"memoryBytes":268435456u64}});
    let fast=dispatch(original.clone()).unwrap();
    assert_eq!(fast["state"],"completed");
    assert_eq!(fast["progress"]["segmentsCompleted"],4);
    assert!(fast["progress"]["workThisGrant"].as_u64().unwrap()<=100000);
    let mut request=original;
    request["grant"]["work"]=json!(64);
    let mut slow=dispatch(request.clone()).unwrap();
    let mut quanta=1;
    while slow["state"]=="suspended"&&quanta<2048{
        assert!(slow["progress"]["workThisGrant"].as_u64().unwrap()<=64);
        request["checkpoint"]=slow["checkpoint"].clone();
        slow=dispatch(request.clone()).unwrap();
        quanta+=1;
    }
    assert_eq!(slow["state"],"completed","{}",slow["blocker"]);
    assert!(quanta>1);
    // Physical admission counters differ by grant; source identity,
    // interpreted meaning, proof replay, exact span and every fact must agree.
    let evidence=|value:&Value|{
        let mut rows=value["records"].clone();
        for row in rows.as_array_mut().unwrap(){
            for proof in row["interpretations"].as_array_mut().unwrap(){
                proof.as_object_mut().unwrap().remove("nativeAdmission");
            }
        }
        rows
    };
    assert_eq!(evidence(&slow),evidence(&fast));
    assert_eq!(slow["facts"],fast["facts"]);
    assert_eq!(slow["rules"],fast["rules"]);
}

#[test]
fn capability_questions_request_a_live_catalog_without_inventing_ability(){
    for surface in ["What can you do?","What are your capabilities?","Describe your abilities."]{
        let r=finish(request(surface,"utterance:capability-question"),100000);
        assert_eq!(r["state"],"awaiting-action","{}",brief(&r));
        assert_eq!(r["plan"],json!({"kind":"catalog","resource":"capabilities"}));
        assert_eq!(r["objectiveComplete"],false);
        assert_eq!(r["grounding"]["worldEffectsExecuted"],false);
    }
}

#[test]
fn explicit_chat_translation_preserves_meaning_without_asserting_source(){
    let r=finish(request("Translate \"Nexus uses memory.\" into French.","utterance:translation"),500);
    assert_eq!(r["state"],"answered","{}",brief(&r));
    assert_eq!(r["answer"],"Nexus utilise memory.");
    assert_eq!(r["responseLanguage"],"fr");
    assert_eq!(r["answers"]["generalTranslationQualified"],false);
    assert_eq!(r["answers"]["worldFactsAsserted"],false);
    assert_eq!(r["context"]["knowledge"]["bases"],json!([]));
    assert_eq!(r["interpretations"][0]["surfaceText"],"Nexus uses memory.");
    assert_eq!(r["interpretations"][0]["utteranceSurfaceReplayed"],false);
    let alternative=finish(request("Translate to French: Nexus uses memory.","utterance:translation-colon"),100000);
    assert_eq!(alternative["answer"],r["answer"]);
    assert_eq!(alternative["context"]["knowledge"]["bases"],json!([]));
    let unavailable=finish(request("Translate \"Unknown qzx.\" into French.","utterance:translation-unknown"),100000);
    assert_eq!(unavailable["objectiveComplete"],false);
    assert_eq!(unavailable["context"]["knowledge"]["bases"],json!([]));
}

#[test]
fn dimensional_arithmetic_preserves_exact_units_and_rejects_incompatible_quantities(){
    for (prompt,expected) in [
        ("Calculate 3 m + 20 cm","16/5 m"),
        ("Convert 120 km/h to m/s","100/3 m/s"),
        ("What is the average speed for 120 km in 2 hours?","50/3 m/s"),
        ("Calculate 3 m * 4 m","12 m^2"),
        ("Convert 2 L to mL","2000 mL"),
        ("Calculate 3 kg / 2 s","3/2 kg/s"),
        ("Convert 2 kWh to J","7200000 J"),
        ("Convert 6 kg*m/s^2 to N","6 N"),
        ("How many centimeters are in 2 meters?","200 cm"),
        ("Convertis 2 heures en minutes","120 min"),
        ("Combien de mètres y a-t-il dans 2 kilomètres?","2000 m"),
        ("Vitesse moyenne pour 120 km en 2 heures","50/3 m/s"),
    ]{
        let r=finish(request(prompt,"utterance:dimension"),100000);
        assert_eq!(r["answer"],expected,"{prompt}: {}",brief(&r));
        assert_eq!(r["answers"]["quantity"]["profile"],"native-dimensional/1");
        assert_eq!(r["context"]["discourse"]["lastValue"],Value::Null);
    }
    let r=finish(request("Convert 2 hours to minutes","utterance:duration"),100000);
    let next=finish(json!({"operation":"cognition.interact","model":model(),
        "text":"Convert it to seconds","sourceId":"utterance:duration-conversion","language":"en",
        "knowledge":r["context"]["knowledge"],"discourse":r["context"]["discourse"],"selfModel":r["context"]["selfModel"]}),100000);
    assert_eq!(next["answer"],"7200 s");
    assert!(next["context"]["sourceDependencies"].as_array().unwrap().contains(&json!("utterance:duration")));
    let doubled=finish(json!({"operation":"cognition.interact","model":model(),
        "text":"Double it","sourceId":"utterance:duration-double","language":"en",
        "knowledge":r["context"]["knowledge"],"discourse":r["context"]["discourse"],"selfModel":r["context"]["selfModel"]}),100000);
    assert_eq!(doubled["answer"],"240 min");
    let ratio=finish(request("Calculate 2 m / 1 m","utterance:quantity-ratio"),100000);
    assert_eq!(ratio["answer"],"2");assert_eq!(ratio["context"]["discourse"]["lastValue"],2);
    let invalid=finish(request("Calculate 2 m + 3 s","utterance:incompatible"),100000);
    assert_eq!(invalid["objectiveComplete"],false,"incompatible dimensions became a number");
}

#[test]
fn exact_linear_systems_use_real_native_certificates_in_ordinary_chat(){
    for (text,expected) in [
        ("Solve 2(x+1) = 8",json!(["3"])),
        ("Solve 2x + y = 11; x - y = 1",json!(["4","3"])),
        ("0.5x + 1 = 2.25",json!(["5/2"])),
        ("Solve (x + 2)/3 = 4/5",json!(["2/5"])),
    ]{
        let r=finish(request(text,"utterance:linear-equation"),20000);
        assert_eq!(r["answers"]["status"],"linear-solved","{}",brief(&r));
        assert_eq!(r["answers"]["result"]["particular"],expected);
        assert_eq!(r["answers"]["result"]["verification"]["certificate_recomputed"],true);
        assert_eq!(r["objectiveComplete"],true);
        assert_eq!(r["grounding"]["worldEffectsExecuted"],false);
    }
    let family=finish(request("Solve x+y=3","utterance:linear-family"),20000);
    assert_eq!(family["answers"]["result"]["status"],"underdetermined");
    assert_eq!(family["answers"]["result"]["nullspace"],json!([["-1","1"]]));
    assert!(family["context"]["discourse"]["lastValue"].is_null());
    let cancelled_var=finish(request("Solve x-x=0","utterance:linear-free"),20000);
    assert_eq!(cancelled_var["answers"]["result"]["status"],"underdetermined");
    assert_eq!(cancelled_var["answers"]["result"]["nullspace"],json!([["1"]]));
    let impossible=finish(request("Solve x=1; x=2","utterance:linear-conflict"),20000);
    assert_eq!(impossible["answers"]["result"]["status"],"inconsistent");
    assert_eq!(impossible["answers"]["result"]["certificate"]["zero_left"],json!(["0"]));
    for text in ["Solve x*x=4","Solve 1/x=2","Solve x=1/0","Solve x+2=3 trailing words"]{
        let r=finish(request(text,"utterance:linear-reject"),20000);
        assert_eq!(r["state"],"unresolved","{}",brief(&r));
        assert_eq!(r["blocker"]["kind"],"linear-equation-syntax");
        assert_eq!(r["objectiveComplete"],false);
    }
    let result=finish(request("Solve 2x=3","utterance:linear-scalar"),20000);
    let mut follow=request("Double it","utterance:linear-followup");
    follow["discourse"]=result["context"]["discourse"].clone();
    let r=finish(follow,20000);
    assert_eq!(r["answers"]["result"],3,"{}",brief(&r));
    let mut low=request("Solve 2x+y=11; x-y=1","utterance:linear-budget");
    low["grant"]=json!({"work":2,"transitions":8,"memoryBytes":268435456u64});
    let suspended=dispatch(low).unwrap();
    assert_eq!(suspended["state"],"suspended");assert_eq!(suspended["phase"],"formal");
    assert!(suspended["blocker"]["requestedWorkspaceWork"].as_u64().unwrap()>2);
    let completed=finish(json!({"operation":"cognition.interact","checkpoint":suspended["checkpoint"]}),20000);
    assert_eq!(completed["answers"]["result"]["particular"],json!(["4","3"]));
}

#[test]
fn reviewed_multiple_sources_share_one_native_reasoning_context_without_authority_transfer(){
    use control_intelligence::voice::scorer::sha256;
    let doc="Nexus reads source.";
    let observation="Owner-reviewed device observation.";
    let code="from .policy import factor\ndef compute(value):\n    return factor(value)\n";
    let policy="def factor(value):\n    return value * 7\n";
    let mut q=request("What does Control use?","owner/combined-objective");
    q["reviewedSources"]=json!([
        {"sourceRoot":"reviewed/document","sourceRevision":"doc-1","sourceSha256":sha256(doc.as_bytes()),"kind":"document","text":doc},
        {"sourceRoot":"reviewed/measurement","sourceRevision":"frame-1","sourceSha256":sha256(observation.as_bytes()),"kind":"typed-observation","text":observation,
            "facts":[fact("measured-use","use",json!(["control","knowledge"]),false,"reviewed/measurement")]},
        {"sourceRoot":"reviewed/code","sourceRevision":"code-1","sourceSha256":sha256(code.as_bytes()),"kind":"code-source","text":code,"language":"python","label":"module.py"},
        {"sourceRoot":"reviewed/policy","sourceRevision":"code-2","sourceSha256":sha256(policy.as_bytes()),"kind":"code-source","text":policy,"language":"python","label":"policy.py"}
    ]);
    assert!(public_dispatch(q.clone()).unwrap_err().starts_with("E_PERMISSION"));
    let result=finish(q,20000);
    assert_eq!(result["reviewedEvidence"]["sourcesIntegrated"],4);
    assert!(result["context"]["knowledge"]["bases"].as_array().unwrap().iter().any(|f|
        f["epistemic"]=="hypothesis"&&f["sources"]==json!(["reviewed/code","reviewed/policy"])&&
        f["atom"]["predicate"]=="candidate_source_reference"));
    assert!(result["context"]["knowledge"]["bases"].as_array().unwrap().iter().any(|f|
        f["epistemic"]=="observed"&&f["sources"]==json!(["reviewed/code"])&&f["atom"]["predicate"]=="declares"&&f["atom"]["arguments"]==json!(["reviewed/code","compute","function"])));
    assert!(result["context"]["knowledge"]["bases"].as_array().unwrap().iter().any(|f|
        f["sources"]==json!(["reviewed/code"])&&f["atom"]["predicate"]=="imports"&&f["atom"]["arguments"]==json!(["reviewed/code",".policy.factor"])));
    assert_eq!(result["reviewedEvidence"]["sourceTruthIndependentlyEstablished"],false);
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    assert!(result["context"]["knowledge"]["bases"].as_array().unwrap().iter().any(|f|
        f["epistemic"]=="hypothesis"&&f["sources"].as_array().unwrap().iter().any(|s|s=="reviewed/document")));
    assert!(result["context"]["knowledge"]["bases"].as_array().unwrap().iter().any(|f|
        f["epistemic"]=="observed"&&f["sources"]==json!(["reviewed/measurement"])));
    assert_eq!(result["answer"],"Control uses Knowledge.");
}
#[test]
fn reviewed_browser_capture_retains_exact_origin_across_reasoning_and_rejects_relabeling(){
    let body="Nexus reads source.";
    let body_sha=asterion_store::persistence::hash(body.as_bytes());
    let header=format!("Browser source capture\nURL (query/fragment removed): https://example.test/guide\nTitle: Source guide\nCaptured UTC: 2026-12-22T20:00:00Z\nVisible text SHA-256: {body_sha}\nExtraction: rendered DOM; retained 19 of 19 observed UTF-16 characters; complete observed text. Content is observed, not verified truth.\n\n");
    let revision=asterion_store::persistence::hash(format!("{header}{body}").as_bytes());
    let mut q=request("What does Nexus read?","owner/browser-continuation");
    q["reviewedSources"]=json!([{"sourceRoot":"reviewed/capture","sourceRevision":revision,"sourceSha256":body_sha,
        "kind":"browser-capture","text":body,"browserHeader":header}]);
    let result=finish(q.clone(),19);
    assert_eq!(result["answers"]["status"],"conditional","{}",brief(&result));
    assert_eq!(result["state"],"answered","{}",brief(&result));
    assert_eq!(result["objectiveComplete"],false);
    assert_eq!(result["answers"]["conditionalSolutions"][0]["bindings"]["object"],"source");
    assert!(result["answer"].as_str().unwrap().contains("not independently established"));
    let provenance=&result["reviewedEvidence"]["sourceReceipts"][0]["browserProvenance"];
    assert_eq!(provenance["recordDigest"],revision);
    assert_eq!(provenance["bodySha256"],body_sha);
    assert_eq!(provenance["recordedUrl"],"https://example.test/guide");
    assert_eq!(provenance["capturedUtc"],"2026-12-22T20:00:00Z");
    assert_eq!(provenance["sourceTruthIndependentlyEstablished"],false);
    assert!(result["context"]["knowledge"]["bases"].as_array().unwrap().iter().any(|f|
        f["epistemic"]=="hypothesis"&&f["sources"].as_array().unwrap().contains(&json!("reviewed/capture"))));
    let mut unrelated=q.clone();
    unrelated["facts"]=json!([{"id":"internal-guess","atom":{"predicate":"read","arguments":["nexus","secret"],"negative":false},
        "epistemic":"hypothesis","sources":["internal-guess-root"],"valid":{}}]);
    let grounded=finish(unrelated,20000);
    assert_eq!(grounded["answers"]["conditionalSolutions"].as_array().unwrap().len(),1);
    assert_eq!(grounded["answers"]["conditionalSolutions"][0]["bindings"]["object"],"source");
    let mut changed=q.clone();changed["reviewedSources"][0]["browserHeader"]=json!(header.replace("example.test","other.test"));
    assert!(dispatch(changed).unwrap_err().starts_with("E_EVIDENCE"));
    q["reviewedSources"][0].as_object_mut().unwrap().remove("browserHeader");
    let legacy=finish(q,20000);
    assert!(legacy["reviewedEvidence"]["sourceReceipts"][0].get("browserProvenance").is_none());
}
#[test]
fn reviewed_source_negation_disputes_grounded_conditions_without_refuting_open_questions(){
    let positive="Nexus reads source.";
    let negative="Nexus does not read source.";
    let record=|root:&str,body:&str|json!({"sourceRoot":root,"sourceRevision":"1","sourceSha256":asterion_store::persistence::hash(body.as_bytes()),
        "kind":"document","text":body});
    let mut q=request("Does Nexus read source?","owner/conditional-refutation");
    q["reviewedSources"]=json!([record("reviewed/negative",negative)]);
    let result=finish(q.clone(),19);
    assert_eq!(result["answers"]["status"],"conditional","{}",brief(&result));
    assert_eq!(result["answers"]["conditionalSolutions"],json!([]));
    let contrary=&result["answers"]["conditionalRefutations"][0];
    assert_eq!(contrary["queryIndex"],0);
    assert_eq!(contrary["evidence"]["atom"]["negative"],true);
    let source_roots=contrary["evidence"]["sources"].as_array().unwrap();
    // Original document plus the actual acquired linguistic evidence are
    // retained, rather than deleting the grammar's provenance.
    assert!(source_roots.contains(&json!("reviewed/negative")));
    assert!(!source_roots.contains(&json!("reviewed/positive")));
    assert_eq!(result["objectiveComplete"],false);
    assert!(result["answer"].as_str().unwrap().contains("not independently established"));
    q["reviewedSources"].as_array_mut().unwrap().push(record("reviewed/positive",positive));
    let disputed=finish(q,20000);
    assert_eq!(disputed["answers"]["conditionalSolutions"].as_array().unwrap().len(),1);
    assert_eq!(disputed["answers"]["conditionalRefutations"].as_array().unwrap().len(),1);
    assert_eq!(disputed["objectiveComplete"],false);
    assert!(disputed["answer"].as_str().unwrap().contains("contrary evidence"));
    let mut open=request("What does Nexus read?","owner/conditional-open-question");
    open["reviewedSources"]=json!([record("reviewed/negative",negative)]);
    let unresolved=finish(open,20000);
    assert_eq!(unresolved["answers"]["status"],"unknown");
    assert_eq!(unresolved["objectiveComplete"],false);
}
#[test]
fn reviewed_source_revocation_removes_pending_external_text(){
    use control_intelligence::voice::scorer::sha256;
    let doc="Nexus reads source. Distinct private fixture delta seventeen.";
    let mut q=request("What does Nexus read?","owner/combined-revocation");
    q["reviewedSources"]=json!([{"sourceRoot":"reviewed/revoked","sourceRevision":"1","sourceSha256":sha256(doc.as_bytes()),"kind":"document","text":doc}]);
    q["grant"]=json!({"work":1,"memoryBytes":268435456u64});
    let pending=dispatch(q).unwrap();assert_eq!(pending["state"],"suspended");
    let revoked=dispatch(json!({"operation":"cognition.interact","checkpoint":pending["checkpoint"],"removeSources":["reviewed/revoked"]})).unwrap();
    assert_eq!(revoked["objectiveComplete"],false);assert!(!revoked.to_string().contains("Distinct private fixture delta seventeen"));
}

#[test]
fn acquired_compositional_objective_selects_and_executes_a_grounded_concept(){
    // Two distinct pure operational concepts are grounded on actual
    // disjoint input/output observations; neither is a predefined chat mode.
    let grounded=|label:&str,verb:&str|{
        let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"record","fields":{
            "task":{"op":"const","value":label},"item":{"op":"input"}}}});
        let id=format!("review-fixture:{label}");
        let mut q=json!({"operation":"cognition.language.ground","model":model(),
            "lexicalEvidence":[{"sourceWork":format!("lexical:{label}"),"sourceRoots":[format!("lexical-source:{label}")],"text":verb,
                "lexicalSpan":[0,verb.chars().count()],"lexeme":id,"lemma":verb.to_ascii_lowercase(),"language":"en",
                "category":"utterance","features":{"language":"en"}}],
            "candidates":[{"program":program}],
            "observations":[{"id":format!("fit:{label}"),"sourceRoot":format!("execution-fit:{label}"),"partition":"fit","input":"original","output":{"task":label,"item":"original"}}],
            "evaluation":[{"id":format!("eval:{label}"),"sourceRoot":format!("execution-eval:{label}"),"partition":"evaluation","input":"independent","output":{"task":label,"item":"independent"}}],
            "grant":{"steps":50000,"executionSteps":50000,"memoryBytes":268435456u64}});
        let result=loop{let r=dispatch(q.clone()).unwrap();if r["state"]!="suspended"{break r;}q["checkpoint"]=r["checkpoint"].clone();};
        assert_eq!(result["state"],"grounded-within-observations");
        assert_eq!(result["supportedCandidateIndices"],json!([0]));
        assert_eq!(result["candidateResults"][0]["evaluation"]["passed"],true);
        result["model"]["lexicalMeanings"][&id][0]["value"].clone()
    };
    let review=grounded("review","Review");
    let summarize=grounded("summarize","Summarize");
    let row=|id:&str,verb:&str,label:&str,item:&str,concept:&Value,part:&str|{
        let source=format!("{verb} {item}.");
        let meaning=json!({"act":"apply-concept","concept":concept,"input":item.to_ascii_lowercase()});
        let features=json!({"language":"en","number":"singular"});
        let end=source.chars().count();let ve=verb.chars().count();
        let roots=if part=="fit"{json!([format!("alignment:{id}"),format!("execution-fit:{label}"),format!("execution-eval:{label}")])}
            else{json!([format!("independent-alignment:{id}")])};
        json!({"id":id,"sourceWork":format!("source:{id}"),"sourceRoots":roots,"partition":part,"language":"en","text":source,"events":[],
            "tree":{"root":"objective","nodes":[
                {"id":"object","category":"entity","features":features,"children":[],"lexeme":format!("fixture:entity:{}",item.to_ascii_lowercase()),
                    "lemma":item,"language":"en","lexicalFeatures":features,"lexicalSpan":[ve+1,end-1],"spans":[[ve+1,end-1]],
                    "meaning":item.to_ascii_lowercase(),"lexicalMeaning":item.to_ascii_lowercase()},
                {"id":"objective","category":"utterance","features":features,"children":[{"role":"object","id":"object"}],
                    "lexeme":format!("review-fixture:{label}"),"lemma":verb.to_ascii_lowercase(),"language":"en","lexicalFeatures":features,
                    "lexicalSpan":[0,ve],"spans":[[0,end]],"meaning":meaning,"lexicalMeaning":concept,
                    "semanticAlignment":{"/concept":"$lexical","/input":"object"}}
            ]}})
    };
    let observations=vec![row("fit-review","Review","review","Alpha",&review,"fit"),
        row("fit-summarize","Summarize","summarize","Beta",&summarize,"fit"),
        row("held-composition","Review","review","Beta",&review,"selection")];
    let acquired=dispatch(json!({"operation":"cognition.language.acquire","observations":observations,
        "policy":{"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,
        "costScale":1000,"minimumSelectionExactFraction":1.0,
        "grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}}})).unwrap();
    assert_eq!(acquired["state"],"fitted");
    assert!(acquired["semanticSelection"].as_array().unwrap().iter().all(|row|row["exact"]==true));
    let mut objective=request("Summarize Alpha.","owner/unfamiliar-operational-composition");objective["model"]=acquired["model"].clone();
    let result=finish(objective,20000);
    assert_eq!(result["answers"]["status"],"grounded-concept-computed","{}",brief(&result));
    assert_eq!(result["answers"]["result"],json!({"task":"summarize","item":"alpha"}));
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(result["objectiveComplete"],true);
    let steps=json!([
        {"id":"first","lexeme":"review-fixture:review","programDigest":review["programDigest"],"evidenceDigest":review["evidenceDigest"],"input":"alpha"},
        {"id":"second","lexeme":"review-fixture:summarize","programDigest":summarize["programDigest"],"evidenceDigest":summarize["evidenceDigest"],
            "input":{"kind":"prior-concept-result","step":"first","path":"/item"}}
    ]);
    let mut composed=json!({"operation":"cognition.language.compose_grounded","model":acquired["model"],"steps":steps,"grant":{"steps":1,"memoryBytes":268435456u64}});
    let mut invalid=composed.clone();invalid["steps"][0]["input"]=json!({"kind":"prior-concept-result","step":"second"});
    assert!(dispatch(invalid).is_err());
    let mut renewals=0;
    let combined=loop{let r=dispatch(composed.clone()).unwrap();renewals+=1;
        if r["state"]!="suspended"{break r;}composed["checkpoint"]=r["checkpoint"].clone();assert!(renewals<100);};
    assert!(renewals>1);assert_eq!(combined["state"],"completed");
    assert_eq!(combined["result"],json!({"task":"summarize","item":"alpha"}));
    assert_eq!(combined["stepResults"]["first"],json!({"task":"review","item":"alpha"}));
    assert_eq!(combined["receipts"].as_array().unwrap().len(),2);
    assert_eq!(combined["externalEffectsAuthorized"],false);
    let mut unknown=request("Review UnseenArtifact.","owner/unfamiliar-lexical-object");unknown["model"]=acquired["model"].clone();
    let partial=finish(unknown,20000);
    assert_ne!(partial["answers"]["status"],"grounded-concept-computed");
    assert_eq!(partial["objectiveComplete"],false);
    assert_eq!(partial["capabilityPlans"]["kind"],"linguistic-acquisition","{}",brief(&partial));
}

#[test]
fn unfamiliar_lexical_roles_bind_to_contextual_candidate_facts_without_acquiring_meaning(){
    let mut query=request("Nova repairs Nexus.","context/unknown-roles");
    query["facts"]=json!([fact("candidate","preserve",json!(["control","nexus"]),false,"project/actual-observation")]);
    let result=finish(query,20000);
    assert_eq!(result["state"],"unresolved","{}",brief(&result));
    let plan=&result["capabilityPlans"];assert_eq!(plan["kind"],"linguistic-acquisition");
    assert_eq!(plan["contextualMeaningSearchComplete"],true);assert_eq!(plan["contextualMeaningIsAcquired"],false);
    let candidates=plan["contextualMeaningCandidates"].as_array().unwrap();
    assert!(candidates.iter().any(|row|row["sourceRoots"]==json!(["project/actual-observation"])&&row["structuralCompatibilityOnly"]==true),"{plan}");
    assert!(candidates.iter().all(|row|row["actualMeaningKnown"]==false));
    assert_eq!(result["objectiveComplete"],false);assert_eq!(result["context"]["knowledge"]["bases"].as_array().unwrap().len(),1);
}

#[test]
fn written_unfamiliar_identifier_can_support_read_only_source_reference_reasoning(){
    // The English relational-discourse compatibility path already
    // resolves this name. Exercise the acquired grammar, not that shortcut.
    let mut query=request("Quels objets lit Nova ?","context/exact-source-reference");query["language"]=json!("fr");
    query["facts"]=json!([fact("actual-nova","read",json!(["Nova","source"]),false,"project/original-identifier")]);
    let result=finish(query,20000);
    assert_eq!(result["meaning"]["composition"],"exact-source-reference/1","{}",brief(&result));
    assert_eq!(result["contextInterpretation"]["basis"],"exact-source-reference");
    assert_eq!(result["contextInterpretation"]["symbolicallyVerified"],true);
    assert_eq!(result["answers"]["status"],"supported");
    assert_eq!(result["objectiveComplete"],false,"Conditional interpretation must not masquerade as established understanding");
    assert_eq!(result["capabilityPlans"]["contextualMeaningIsAcquired"],false);
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    let mut wrong=request("Quels objets lit Nova ?","context/no-exact-source-reference");wrong["language"]=json!("fr");
    wrong["facts"]=json!([fact("actual-other","read",json!(["Other","source"]),false,"project/other-reference")]);
    let wrong=finish(wrong,20000);
    assert_ne!(wrong["meaning"]["composition"],"exact-source-reference/1");
    assert_eq!(wrong["objectiveComplete"],false);
}

#[test]
fn exact_source_alias_remains_understood_without_an_answer_fact(){
    let mut q=request("Quels objets lit Nova ?","context/known-alias-unknown-answer");q["language"]=json!("fr");
    q["facts"]=json!([fact("alias","alias_of",json!(["Nova","Other"]),false,"project/alias")]);
    let result=finish(q,20000);
    assert_eq!(result["contextInterpretation"]["basis"],"explicit-source-alias","{}",brief(&result));
    assert_eq!(result["answers"]["status"],"unknown");
    assert_eq!(result["contextInterpretation"]["symbolicallyVerified"],false);
    assert_eq!(result["blocker"]["kind"],"contextual-query-no-provable-answer");
    assert_eq!(result["objectiveComplete"],false);
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
}
#[test]
fn explicit_owner_reference_choice_rechecks_original_query_without_learning_its_unknown_word(){
    let mut q=request("Quels objets lit Nova ?","context/owner-reference-original");q["language"]=json!("fr");
    q["facts"]=json!([fact("other-read","read",json!(["Other","source"]),false,"project/other-reference"),
        fact("spare-read","read",json!(["Spare","knowledge"]),false,"project/spare-reference"),
        fact("other-preserve","preserve",json!(["Other","knowledge"]),false,"project/other-preservation")]);
    let first=finish(q,20000);
    assert_eq!(first["state"],"unresolved","{}",brief(&first));
    let choices=first["capabilityPlans"]["pendingReferenceChoices"].as_array().expect("native structural candidates must offer the original query reference");
    assert!(choices.iter().any(|row|row["label"]=="Other")&&choices.iter().any(|row|row["label"]=="Spare"),"{choices:?}");
    let mut selected=request("Other","context/owner-reference-selected");
    selected["knowledge"]=first["context"]["knowledge"].clone();selected["discourse"]=first["context"]["discourse"].clone();
    let answer=finish(selected.clone(),20000);
    assert_eq!(answer["contextInterpretation"]["basis"],"owner-selected-contextual-reference","{}",brief(&answer));
    assert_eq!(answer["meaning"]["clarifiedBy"]["source"],"context/owner-reference-original");
    assert_eq!(answer["answers"]["status"],"supported");
    let solutions=answer["answers"]["solutions"].as_array().unwrap();assert_eq!(solutions.len(),1);
    assert!(solutions[0]["evidence"].as_array().unwrap().iter().any(|row|row["atom"]["arguments"]==json!(["Other","source"])));
    assert_eq!(answer["context"]["modelRevision"],first["context"]["modelRevision"]);
    assert_eq!(answer["context"]["knowledge"]["bases"].as_array().unwrap().len(),3);
    assert_eq!(answer["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(answer["objectiveComplete"],false,"temporary reference selection does not qualify acquired language");
    let mut another=request("Quels objets préserve Nova ?","context/owner-reference-reused");another["language"]=json!("fr");
    another["knowledge"]=answer["context"]["knowledge"].clone();another["discourse"]=answer["context"]["discourse"].clone();
    let reused=finish(another.clone(),20000);
    assert_eq!(reused["contextInterpretation"]["basis"],"owner-confirmed-contextual-alias","{}",brief(&reused));
    assert_eq!(reused["answers"]["status"],"supported");
    assert!(reused["answers"]["solutions"][0]["evidence"].as_array().unwrap().iter().any(|row|row["atom"]["arguments"]==json!(["Other","knowledge"])));
    assert_eq!(reused["context"]["modelRevision"],first["context"]["modelRevision"]);
    assert_eq!(reused["context"]["knowledge"]["bases"].as_array().unwrap().len(),3);
    another["removeSources"]=json!(["project/other-reference"]);
    let lost=finish(another,20000);
    assert_ne!(lost["contextInterpretation"]["basis"],"owner-confirmed-contextual-alias");
    selected["removeSources"]=json!(["project/other-reference"]);
    let revoked=finish(selected,20000);
    assert_ne!(revoked["contextInterpretation"]["basis"],"owner-selected-contextual-reference");
    assert_eq!(revoked["objectiveComplete"],false);
}

#[test]
fn reviewed_snapshot_comparison_keeps_both_source_roots_and_exact_selected_extent(){
    use control_intelligence::voice::scorer::sha256;
    let left="repository-snapshot:".to_owned()+&"a".repeat(64);let right="repository-snapshot:".to_owned()+&"b".repeat(64);
    let source=|root:&str,snapshot:&str,revision:&str,path:&str,hash:&str,header:bool|{
        let text=format!("Exact owner-reviewed source pin {path} at {revision}");
        let mut facts=vec![
            fact(&format!("{root}:descriptor"),"repository_source",json!([root,"Example",revision,path]),false,root),
            fact(&format!("{root}:member"),"snapshot_file",json!([snapshot,root]),false,root),
            fact(&format!("{root}:path"),"file_path",json!([root,path]),false,root),
            fact(&format!("{root}:digest"),"has_digest",json!([root,hash]),false,root)];
        if header{
            facts.push(fact(&format!("{root}:count"),"snapshot_file_count",json!([snapshot,2]),false,root));
            facts.push(fact(&format!("{root}:snapshot"),"snapshot_digest",json!([snapshot,snapshot.strip_prefix("repository-snapshot:").unwrap()]),false,root));
        }
        json!({"sourceRoot":root,"sourceRevision":revision,"sourceSha256":sha256(text.as_bytes()),"kind":"typed-observation","text":text,"facts":facts})
    };
    let roots=["reviewed-repository:left-common","reviewed-repository:left-only","reviewed-repository:right-common","reviewed-repository:right-only"];
    let mut q=request("Control uses Knowledge.","owner/independent-snapshot-comparison");
    q["reviewedSources"]=json!([source(roots[0],&left,"left","src/app.py",&"c".repeat(64),true),
        source(roots[1],&left,"left","src/old.py",&"d".repeat(64),false),
        source(roots[2],&right,"right","src/app.py",&"e".repeat(64),true),
        source(roots[3],&right,"right","src/new.py",&"f".repeat(64),false)]);
    // The source-owner index supplied actual lexical import/call candidates;
    // a same-name link across different selected snapshots is not a valid edge.
    for (id,predicate,args) in [
        ("import","candidate_import_source",json!([roots[0],"pkg.old",roots[1]])),
        ("call","lexical_source_candidate",json!([roots[0],"run","pkg.Old",roots[1],"run"])),
        ("cross","candidate_import_source",json!([roots[0],"pkg.new",roots[3]]))]{
        let mut candidate=fact(id,predicate,args,false,roots[0]);candidate["epistemic"]=json!("hypothesis");
        q["reviewedSources"][0]["facts"].as_array_mut().unwrap().push(candidate);
    }
    let single=finish(q.clone(),20000);let result=finish(q,2);
    assert_eq!(result["context"]["knowledge"]["revision"],single["context"]["knowledge"]["revision"]);
    let graph=result["context"]["knowledge"]["bases"].as_array().unwrap().iter().filter(|row|
        matches!(row["atom"]["predicate"].as_str(),Some("candidate_depends_on"|"candidate_imports_file"|"candidate_calls_file"))).collect::<Vec<_>>();
    assert_eq!(graph.len(),3,"{}",&result["reviewedEvidence"]);
    assert!(graph.iter().all(|row|row["epistemic"]=="hypothesis"&&row["atom"]["arguments"]==json!([roots[0],roots[1]])&&row["sources"]==json!([roots[0],roots[1]])));
    assert_eq!(result["reviewedEvidence"]["reviewedRepositoryDependencyCandidates"]["completed"],1);
    assert_eq!(result["reviewedEvidence"]["reviewedRepositoryDependencyCandidates"]["runtimeBindingEstablished"],false);
    let proof=dispatch(json!({"operation":"cognition.semantic.query","checkpoint":result["context"]["knowledge"],
        "query":{"predicate":"candidate_depends_on","arguments":[roots[0],roots[1]],"negative":false}})).unwrap();
    assert_eq!(proof["query"]["status"],"conditional","{proof}");
    let mut removed=request("Control uses Knowledge.","owner/withdraw-dependency-target");
    removed["knowledge"]=result["context"]["knowledge"].clone();removed["removeSources"]=json!([roots[1]]);
    let after=finish(removed,20000);
    assert!(!after["context"]["knowledge"]["bases"].as_array().unwrap().iter().any(|row|
        matches!(row["atom"]["predicate"].as_str(),Some("candidate_depends_on"|"candidate_imports_file"|"candidate_calls_file"))));

    assert_eq!(result["context"]["knowledge"]["bases"],single["context"]["knowledge"]["bases"]);
    assert_eq!(result["progress"]["workTotal"],single["progress"]["workTotal"]);
    assert_eq!(result["reviewedEvidence"]["reviewedSnapshotComparisons"]["completed"],1,"{}",brief(&result));
    assert_eq!(result["reviewedEvidence"]["reviewedSnapshotComparisons"]["wholeRepositoryQualification"],false);
    let facts=result["context"]["knowledge"]["bases"].as_array().unwrap();
    let changed=facts.iter().find(|f|f["atom"]["predicate"]=="comparison_changed_path").unwrap();
    assert_eq!(changed["atom"]["arguments"][1],"src/app.py");
    assert_eq!(changed["sources"],json!([roots[0],roots[2]]));
    let comparison=changed["atom"]["arguments"][0].clone();
    let counts=facts.iter().find(|f|f["atom"]["predicate"]=="comparison_path_counts").unwrap();
    assert_eq!(counts["atom"]["arguments"],json!([comparison,1,1,0,1,1]));
    assert_eq!(counts["sources"],json!(roots));
    let only_left=facts.iter().find(|f|f["atom"]["predicate"]=="comparison_left_only_paths").unwrap();
    let only_right=facts.iter().find(|f|f["atom"]["predicate"]=="comparison_right_only_paths").unwrap();
    assert_eq!(only_left["atom"]["arguments"][1],json!(["src/old.py"]));
    assert_eq!(only_right["atom"]["arguments"][1],json!(["src/new.py"]));
    assert_eq!(only_left["sources"],json!(roots));assert_eq!(only_right["sources"],json!(roots));
    let mut ask=request("Quels objets observe Comparison ?","owner/comparison-question");ask["language"]=json!("fr");
    ask["knowledge"]=result["context"]["knowledge"].clone();
    let proposed=finish(ask,20000);
    let options=proposed["capabilityPlans"]["pendingReferenceChoices"].as_array().unwrap();
    let option=options.iter().find(|o|o["references"].as_array().is_some_and(|refs|refs.iter().any(|r|r["semanticRole"]=="predicate"&&r["candidateMeaning"]=="comparison_changed_path"))).unwrap()["option"].as_u64().unwrap();
    let mut selected=request(&format!("Option {option}"),"owner/comparison-relation-selected");
    selected["knowledge"]=proposed["context"]["knowledge"].clone();selected["discourse"]=proposed["context"]["discourse"].clone();
    let answer=finish(selected.clone(),20000);
    assert_eq!(answer["answers"]["status"],"supported","{}",brief(&answer));
    assert!(answer["answers"]["solutions"][0]["evidence"].as_array().unwrap().iter().any(|row|row["atom"]["arguments"]==json!([comparison,"src/app.py"])));
    selected["removeSources"]=json!([roots[2]]);
    let withdrawn=finish(selected,20000);
    assert!(!withdrawn["context"]["knowledge"]["bases"].as_array().unwrap().iter().any(|f|matches!(f["atom"]["predicate"].as_str(),Some("comparison_changed_path"|"comparison_path_counts"|"comparison_left_only_paths"|"comparison_right_only_paths"))));
    assert_eq!(withdrawn["grounding"]["worldEffectsExecuted"],false);
}

#[test]
fn acquired_query_constraints_survive_automatic_source_alias_grounding(){
    let row=|id:&str,verb:&str,entity:&str,part:&str|{
        let text=format!("{verb} {entity}.");let v=verb.len();let end=text.len();let value=entity.to_lowercase();
        let features=json!({"language":"en","number":"singular"});
        json!({"id":id,"sourceWork":format!("source:{id}"),"sourceRoots":[format!("source:{id}")],"partition":part,"language":"en","text":text,"events":[],
            "tree":{"root":"question","nodes":[
                {"id":"subject","category":"entity","features":features,"children":[],"lexeme":format!("query-fixture:{value}"),
                    "lemma":entity,"language":"en","lexicalFeatures":features,"lexicalSpan":[v+1,end-1],"spans":[[v+1,end-1]],"meaning":value,"lexicalMeaning":value},
                {"id":"question","category":"utterance","features":features,"children":[{"role":"subject","id":"subject"}],
                    "lexeme":format!("query-fixture:{}",verb.to_lowercase()),"lemma":verb.to_lowercase(),"language":"en","lexicalFeatures":features,
                    "lexicalSpan":[0,v],"spans":[[0,end]],"meaning":{"act":"query","atoms":[{"predicate":"read","arguments":[value,{"var":"object"}],"negative":false}],"excludedBinding":"source"},
                    "lexicalMeaning":"read","semanticAlignment":{"/atoms/0/predicate":"$lexical","/atoms/0/arguments/0":"subject"}}
            ]}})
    };
    let acquired=dispatch(json!({"operation":"cognition.language.acquire","observations":[row("fit-inspect","Inspect","Alpha","fit"),row("fit-check","Check","Beta","fit"),row("held-query","Inspect","Beta","selection")],
        "policy":{"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,
            "costScale":1000,"minimumSelectionExactFraction":1.0,"grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}}})).unwrap();
    assert_eq!(acquired["state"],"fitted","{acquired}");
    let mut q=request("Inspect Nova.","owner/acquired-constraint-question");q["model"]=acquired["model"].clone();
    q["facts"]=json!([fact("alias","alias_of",json!(["Nova","actual"]),false,"project/alias"),
        fact("excluded","read",json!(["actual","source"]),false,"project/excluded"),fact("included","read",json!(["actual","memory"]),false,"project/included")]);
    let result=finish(q,20000);
    assert_eq!(result["meaning"]["composition"],"exact-source-reference/1","{}",brief(&result));
    assert_eq!(result["meaning"]["excludedBinding"],"source");
    assert_eq!(result["answers"]["status"],"supported","{}",brief(&result));
    let solutions=result["answers"]["solutions"].as_array().unwrap();assert_eq!(solutions.len(),1);
    assert!(solutions[0]["evidence"].as_array().unwrap().iter().any(|row|row["atom"]["arguments"]==json!(["actual","memory"])));
    assert_eq!(result["objectiveComplete"],false);assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
}

#[test]
fn an_explicitly_identified_source_constrains_unknown_relation_choices_and_their_provenance(){
    let mut q=request("Quels objets observe Candidate ?","context/partial-source-alias");q["language"]=json!("fr");
    q["facts"]=json!([fact("candidate-alias","alias_of",json!(["candidate","repository-snapshot:isolated"]),false,"project/exact-candidate-label"),
        fact("candidate-base","draft_of",json!(["repository-snapshot:isolated","repository-snapshot:base"]),false,"project/actual-candidate-lineage"),
        fact("unrelated-relation","draft_of",json!(["repository-snapshot:other","repository-snapshot:unrelated"]),false,"project/unrelated-lineage")]);
    let first=finish(q,20000);
    let options=first["capabilityPlans"]["pendingReferenceChoices"].as_array().expect("actual source relation alternatives");
    let choice=options.iter().find(|row|row["references"].as_array().is_some_and(|refs|
        refs.iter().any(|r|r["semanticRole"]=="predicate"&&r["candidateMeaning"]=="draft_of")&&
        refs.iter().any(|r|r["semanticRole"]=="reference"&&r["candidateMeaning"]=="repository-snapshot:isolated"))).expect("exact candidate relation");
    assert!(options.iter().all(|row|row["references"].as_array().is_some_and(|refs|refs.iter().all(|r|
        r["semanticRole"]!="reference"||r["candidateMeaning"]=="repository-snapshot:isolated"))),"unrelated identities entered an explicitly identified question: {options:?}");
    let mut selected=request(&format!("Option {}",choice["option"].as_u64().unwrap()),"context/source-alias-owner-choice");
    selected["knowledge"]=first["context"]["knowledge"].clone();selected["discourse"]=first["context"]["discourse"].clone();
    let result=finish(selected.clone(),20000);
    assert_eq!(result["answers"]["status"],"supported","{}",brief(&result));
    assert!(result["meaning"]["operandSources"].as_array().unwrap().contains(&json!("project/exact-candidate-label")));
    assert!(result["answers"]["solutions"][0]["evidence"].as_array().unwrap().iter().any(|row|
        row["atom"]["arguments"]==json!(["repository-snapshot:isolated","repository-snapshot:base"])));
    selected["removeSources"]=json!(["project/exact-candidate-label"]);
    let revoked=finish(selected,20000);
    assert_ne!(revoked["contextInterpretation"]["basis"],"owner-selected-contextual-reference");
}
#[test]
fn unknown_relation_is_clarified_from_observed_source_relations_and_reused_for_another_entity(){
    let mut q=request("Quels objets observe Control ?","context/unknown-relation-question");q["language"]=json!("fr");
    q["facts"]=json!([fact("control-preserve","preserve",json!(["control","source"]),false,"project/observed-preserve"),
        fact("control-store","store",json!(["control","memory"]),false,"project/observed-store"),
        fact("nexus-preserve","preserve",json!(["nexus","knowledge"]),false,"project/observed-nexus"),
        fact("nexus-identity","available",json!(["nexus"]),false,"project/observed-nexus-identity")]);
    let first=finish(q,20000);
    assert_eq!(first["state"],"unresolved","{}",brief(&first));
    let choices=first["capabilityPlans"]["pendingReferenceChoices"].as_array().expect("actual source relation alternatives");
    assert!(choices.iter().any(|row|row["label"]=="preserve"&&row["kind"]=="query")&&choices.iter().any(|row|row["label"]=="store"),"{choices:?}");
    // Distinct parse hypotheses may share a human label. Select the exact
    // displayed option rather than silently choose among identical labels.
    let preserve=choices.iter().find(|row|row["label"]=="preserve"&&row["kind"]=="query").unwrap();
    let mut selected=request(&format!("Option {}",preserve["option"].as_u64().unwrap()),"context/unknown-relation-owner-choice");
    selected["knowledge"]=first["context"]["knowledge"].clone();selected["discourse"]=first["context"]["discourse"].clone();
    let answer=finish(selected,20000);
    assert_eq!(answer["contextInterpretation"]["basis"],"owner-selected-contextual-reference","{} choices={choices:?}",brief(&answer));
    assert_eq!(answer["answers"]["status"],"supported");
    let mut next=request("Quels objets observe Nexus ?","context/unknown-relation-reused");next["language"]=json!("fr");
    next["knowledge"]=answer["context"]["knowledge"].clone();next["discourse"]=answer["context"]["discourse"].clone();
    let reused=finish(next.clone(),20000);
    assert_eq!(reused["contextInterpretation"]["basis"],"owner-confirmed-contextual-alias","{}",brief(&reused));
    assert_eq!(reused["answers"]["status"],"supported");
    assert!(reused["answers"]["solutions"][0]["evidence"].as_array().unwrap().iter().any(|row|row["atom"]["arguments"]==json!(["nexus","knowledge"])));
    assert_eq!(reused["context"]["modelRevision"],first["context"]["modelRevision"]);
    assert_eq!(reused["context"]["knowledge"]["bases"].as_array().unwrap().len(),4);
    assert_eq!(reused["grounding"]["worldEffectsExecuted"],false);
    let mut no_answer=next.clone();no_answer["removeSources"]=json!(["project/observed-nexus"]);
    let unanswered=finish(no_answer,20000);
    assert_eq!(unanswered["contextInterpretation"]["basis"],"owner-confirmed-contextual-alias","{}",brief(&unanswered));
    assert_eq!(unanswered["answers"]["status"],"unknown","{}",brief(&unanswered));
    assert_eq!(unanswered["contextInterpretation"]["symbolicallyVerified"],false);
    assert_eq!(unanswered["blocker"]["kind"],"contextual-query-no-provable-answer");
    let gap=&unanswered["answers"]["evidenceGap"];let scope=&gap["candidateObservationScope"]["contextualInterpretation"];
    assert_eq!(gap["candidateObservation"]["predicate"],"preserve");
    assert_eq!(scope["exactQuestionAtoms"],unanswered["meaning"]["atoms"]);
    assert_eq!(scope["interpretationSourceRoots"],unanswered["meaning"]["operandSources"]);
    assert_eq!(scope["conditionalReading"],true);
    assert_eq!(gap["externalSearchProposal"]["observationScope"],gap["candidateObservationScope"]);
    assert_eq!(gap["externalSearchProposal"]["requiresOwnerReview"],true);
    assert_eq!(gap["externalSearchProposal"]["externalFetchPerformed"],false);
    assert_eq!(unanswered["grounding"]["worldEffectsExecuted"],false);
    let doc="Nexus preserves source.";
    let mut returned=request("Quels objets observe Nexus ?","context/returned-research-evidence");returned["language"]=json!("fr");
    returned["knowledge"]=unanswered["context"]["knowledge"].clone();returned["discourse"]=unanswered["context"]["discourse"].clone();
    returned["reviewedSources"]=json!([{"sourceRoot":"reviewed/returned-research","sourceRevision":"1",
        "sourceSha256":control_intelligence::voice::scorer::sha256(doc.as_bytes()),"kind":"document","text":doc}]);
    let resolved=finish(returned,20000);
    assert_eq!(resolved["contextInterpretation"]["basis"],"owner-confirmed-contextual-alias","{}",brief(&resolved));
    assert_eq!(resolved["answers"]["status"],"conditional","{}",brief(&resolved));
    assert_eq!(resolved["answers"]["reviewedSourceQuery"]["sourceTruthIndependentlyEstablished"],false);
    let actual=resolved["answers"]["conditionalSolutions"].as_array().unwrap().iter()
        .flat_map(|row|row["evidence"].as_array().into_iter().flatten()).any(|w|{
        let roots=w["sources"].as_array().unwrap();
        w["atom"]["arguments"]==json!(["nexus","source"])&&w["epistemic"]=="hypothesis"&&
            roots.contains(&json!("reviewed/returned-research"))&&
            roots.iter().filter_map(Value::as_str).all(|root|!root.starts_with("reviewed/")||root=="reviewed/returned-research")
    });
    assert!(actual,"Actual returned document and its original acquired linguistic provenance must be retained: {}",resolved["answers"]["conditionalSolutions"]);
    assert_eq!(resolved["objectiveComplete"],false);assert_eq!(resolved["contextInterpretation"]["symbolicallyVerified"],false);
    assert_eq!(resolved["grounding"]["worldEffectsExecuted"],false);
    next["removeSources"]=json!(["project/observed-preserve"]);
    let revoked=finish(next,20000);
    assert_ne!(revoked["contextInterpretation"]["basis"],"owner-confirmed-contextual-alias");
}

#[test]
fn unfamiliar_goal_reference_is_grounded_from_acquired_transitions_and_actual_prerequisites(){
    let obs=|id:&str,object:&str|json!({"id":id,"source":format!("observed/{id}"),"before":[atom("available",json!([object]),false),atom("calibrated",json!([object]),false)],
        "action":{"activate":object},"after":[atom("available",json!([object]),false),atom("calibrated",json!([object]),false),atom("use",json!(["control",object]),false)]});
    let learned=dispatch(json!({"operation":"cognition.plan.learn","observations":[obs("one","source"),obs("two","knowledge")],"validation":[obs("held","other-tool")]})).unwrap();
    let mut q=request("Utilise Nova.","context/unknown-goal-original");q["language"]=json!("fr");
    q["facts"]=json!([fact("target-available","available",json!(["nexus"]),false,"project/target-available"),
        fact("target-calibrated","calibrated",json!(["nexus"]),false,"project/target-calibrated")]);
    q["operators"]=json!([learned["operator"]]);
    // Actual host continuations may yield between structural and symbolic
    // goal grounding. Use one transition per grant to reopen that checkpoint.
    let grant=json!({"work":20000,"transitions":1,"memoryBytes":268435456u64});
    q["grant"]=grant.clone();let mut yielded=false;
    let first=loop{
        let r=dispatch(q).unwrap();
        if r["state"]!="suspended"{break r;}
        yielded|=r["phase"]=="linguistic-goal-ground";
        assert!(!r["progress"]["zeroProgress"].as_bool().unwrap());
        q=json!({"operation":"cognition.interact","checkpoint":r["checkpoint"],"grant":grant});
    };
    assert!(yielded,"the actual symbolic grounding continuation was not exercised");
    assert_eq!(first["state"],"unresolved","{}",brief(&first));
    assert_eq!(first["capabilityPlans"]["contextualGoalGroundingComplete"],true);
    let choices=first["capabilityPlans"]["pendingReferenceChoices"].as_array().expect("a learned transition must ground a new possible goal");
    assert!(choices.iter().any(|row|row["label"]=="nexus"&&row["kind"]=="goal"),"{choices:?}");
    let candidates=first["capabilityPlans"]["contextualMeaningCandidates"].as_array().unwrap();
    assert!(candidates.iter().any(|row|row["derivedFromAcquiredTransition"]==true&&row["confirmableGoal"]["atoms"]==json!([atom("use",json!(["control","nexus"]),false)])));
    assert_eq!(first["context"]["knowledge"]["bases"].as_array().unwrap().len(),2,"a hypothesized effect is not an observation");
    let mut selected=request("Nexus","context/unknown-goal-confirmed");
    selected["operators"]=json!([learned["operator"]]);selected["knowledge"]=first["context"]["knowledge"].clone();selected["discourse"]=first["context"]["discourse"].clone();
    let plan=finish(selected.clone(),20000);
    assert_eq!(plan["meaning"]["act"],"goal","{}",brief(&plan));
    assert_eq!(plan["meaning"]["clarifiedBy"]["source"],"context/unknown-goal-original");
    assert_eq!(plan["meaning"]["atoms"],json!([atom("use",json!(["control","nexus"]),false)]));
    assert_eq!(plan["plan"]["verification"]["verified"],true,"{}",brief(&plan));
    assert_eq!(plan["objectiveComplete"],false);assert_eq!(plan["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(plan["context"]["knowledge"]["bases"].as_array().unwrap().len(),2);
    selected["removeSources"]=json!(["project/target-calibrated"]);
    let revoked=finish(selected,20000);
    assert_ne!(revoked["meaning"]["composition"],"owner-selected-contextual-goal/1");
    assert_eq!(revoked["objectiveComplete"],false);
}

#[test]
fn native_goal_search_discovers_a_composition_of_independently_grounded_operations(){
    let annotated=|id:&str,verb:&str,item:&str,partition:&str|{
        let source=format!("{verb} {item}.");let entity=item.to_ascii_lowercase();let end=source.chars().count();let ve=verb.chars().count();let features=json!({"language":"en","number":"singular"});
        json!({"id":id,"sourceWork":format!("goal-utterance-{id}"),"sourceRoots":[format!("original-goal-{id}")],"partition":partition,"language":"en","text":source,"events":[],
            "tree":{"root":"objective","nodes":[{"id":"entity","category":"entity","features":features,"children":[],"lexeme":format!("goal-entity:{entity}"),"lemma":item,"language":"en","lexicalFeatures":features,"lexicalSpan":[ve+1,end-1],"spans":[[ve+1,end-1]],"meaning":entity,"lexicalMeaning":entity},
            {"id":"objective","category":"utterance","features":features,"children":[{"role":"object","id":"entity"}],"lexeme":format!("goal-verb:{}",verb.to_lowercase()),"lemma":verb.to_lowercase(),"language":"en","lexicalFeatures":features,"lexicalSpan":[0,ve],"spans":[[0,end]],
            "meaning":{"act":"discover-composition","inputs":[entity],"target":{"kind":"archive","previousTask":"review","payload":entity}},"lexicalMeaning":"archive","semanticAlignment":{"/inputs/0":"object","/target/kind":"$lexical","/target/payload":"object"}}]}})
    };
    let compound=|id:&str,item:&str,partition:&str|{
        let mut sample=annotated(id,"Complete",item,partition);let entity=item.to_ascii_lowercase();let root=&mut sample["tree"]["nodes"][1];
        root["lexicalMeaning"]=json!("complete");root["meaning"]=json!({"act":"discover-composition","objectiveKind":"complete","inputs":[entity],"targets":[{"task":"review","item":entity},{"kind":"archive","previousTask":"review","payload":entity}]});
        root["semanticAlignment"]=json!({"/objectiveKind":"$lexical","/inputs/0":"object","/targets/0/item":"object","/targets/1/payload":"object"});sample
    };
    let language=dispatch(json!({"operation":"cognition.language.acquire","observations":[annotated("a","Archive","Alpha","fit"),annotated("b","Prepare","Beta","fit"),annotated("held","Archive","Beta","selection"),compound("compound-a","Alpha","fit"),compound("compound-b","Beta","fit"),compound("compound-held","Beta","selection")],
        "policy":{"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.0,"grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}}})).unwrap();
    assert!(language["semanticSelection"].as_array().unwrap().iter().all(|row|row["exact"]==true));let mut acquired=language["model"].clone();
    for (name,form,program,first,first_output,held,held_output) in [
        ("review","ReviewMechanism",json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"record","fields":{"task":{"op":"const","value":"review"},"item":{"op":"input"}}}}),
            json!("original"),json!({"task":"review","item":"original"}),json!("independent"),json!({"task":"review","item":"independent"})),
        ("archive","ArchiveMechanism",json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"record","fields":{"kind":{"op":"const","value":"archive"},"previousTask":{"op":"input","path":"/task"},"payload":{"op":"input","path":"/item"}}}}),
            json!({"task":"prepare","item":"one"}),json!({"kind":"archive","previousTask":"prepare","payload":"one"}),json!({"task":"verify","item":"two"}),json!({"kind":"archive","previousTask":"verify","payload":"two"})),
        ("ready","ReadyMechanism",json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"and","items":[{"op":"compare","operator":"eq","args":[{"op":"input","path":"/kind"},{"op":"const","value":"archive"}]},{"op":"compare","operator":"eq","args":[{"op":"input","path":"/previousTask"},{"op":"const","value":"review"}]}]}}),
            json!({"kind":"archive","previousTask":"review","payload":"one"}),json!(true),json!({"kind":"archive","previousTask":"prepare","payload":"two"}),json!(false)),
        ("correct-payload","PayloadMechanism",json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"compare","operator":"eq","args":[{"op":"input","path":"/payload"},{"op":"const","value":"alpha"}]}}),
            json!({"payload":"alpha"}),json!(true),json!({"payload":"beta"}),json!(false))
    ]{
        let fit_root=format!("fit-operation-{name}");let eval_root=format!("held-operation-{name}");
        let mut q=json!({"operation":"cognition.language.ground","model":acquired,"lexicalEvidence":[{"sourceWork":format!("lexical-{name}"),"sourceRoots":[fit_root],"text":form,"lexicalSpan":[0,form.chars().count()],"lexeme":format!("goal-fixture:{name}"),"lemma":form.to_lowercase(),"language":"en","category":"utterance","features":{"language":"en"}}],
            "candidates":[{"program":program}],"observations":[{"id":"fit","sourceRoot":fit_root,"partition":"fit","input":first,"output":first_output}],
            "evaluation":[{"id":"held","sourceRoot":eval_root,"partition":"evaluation","input":held,"output":held_output}],"grant":{"steps":50000,"executionSteps":50000,"memoryBytes":256<<20}});
        let result=loop{let r=dispatch(q.clone()).unwrap();if r["state"]!="suspended"{break r;}q["checkpoint"]=r["checkpoint"].clone();};
        assert_eq!(result["state"],"grounded-within-observations");acquired=result["model"].clone();
    }
    let mut goal_request=json!({"operation":"cognition.language.solve_grounded_goal","model":acquired,"inputs":["alpha"],
        "target":{"kind":"archive","previousTask":"review","payload":"alpha"},"sourceRoot":"owner/grounded-objective","grant":{"steps":3,"executionSteps":128,"memoryBytes":256<<20}});
    let mut renewals=0;let result=loop{let r=dispatch(goal_request.clone()).unwrap();if r["state"]!="suspended"{break r;}
        goal_request["checkpoint"]=r["checkpoint"].clone();renewals+=1;assert!(renewals<2000,"{}",r["progress"]);};
    assert!(renewals>1);assert_eq!(result["state"],"goal-achieved","{result}");
    assert_eq!(result["result"],goal_request["target"]);assert_eq!(result["independentReplayVerified"],true);assert_eq!(result["externalEffectsAuthorized"],false);
    let steps=result["discoveredComposition"].as_array().unwrap();assert_eq!(steps.len(),2,"{steps:?}");
    assert_eq!(steps[0]["lexeme"],"goal-fixture:review");assert_eq!(steps[1]["lexeme"],"goal-fixture:archive");assert_eq!(result["replayEvidence"]["receipts"].as_array().unwrap().len(),2);
    let mut first=request("Archive Alpha.","owner/first-language-goal");first["model"]=acquired.clone();
    let first=finish(first,20000);assert_eq!(first["answers"]["status"],"grounded-concept-computed");
    assert_eq!(first["context"]["discourse"]["lastGoalTemplate"]["schema"],"asterion.control.grounded-goal-template/1");
    assert_eq!(first["answers"]["reusedTemplate"],false);
    let mut compound_request=request("Complete Beta.","owner/compound-language-goal");compound_request["model"]=acquired.clone();
    let compound_first=finish(compound_request,20000);
    assert_eq!(compound_first["answers"]["result"],json!([{"task":"review","item":"beta"},{"kind":"archive","previousTask":"review","payload":"beta"}]),"{}",brief(&compound_first));
    assert_eq!(compound_first["context"]["discourse"]["lastGoalTemplate"]["schema"],"asterion.control.grounded-goal-template/2");
    let mut compound_follow=request("Complete Alpha.","owner/compound-language-followup");compound_follow["model"]=acquired.clone();
    for field in ["knowledge","discourse","selfModel","nativeLearning"]{compound_follow[field]=compound_first["context"][field].clone();}
    let compound_follow=finish(compound_follow,20000);
    assert_eq!(compound_follow["answers"]["result"],json!([{"task":"review","item":"alpha"},{"kind":"archive","previousTask":"review","payload":"alpha"}]),"{}",brief(&compound_follow));
    assert_eq!(compound_follow["answers"]["reusedTemplate"],true);assert_eq!(compound_follow["grounding"]["worldEffectsExecuted"],false);
    let mut alternate=json!({"operation":"cognition.language.solve_grounded_goal","model":acquired,"inputs":["alpha"],
        "target":{"task":"review","item":"alpha"},"sourceRoot":"owner/other-grounded-objective","grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let alternate=loop{let r=dispatch(alternate.clone()).unwrap();if r["state"]!="suspended"{break r;}alternate["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(alternate["state"],"goal-achieved");
    let mut incompatible=json!({"operation":"cognition.language.solve_grounded_goal","model":acquired,"inputs":[{"item":"alpha"}],
        "target":{"task":"review","item":"alpha"},"sourceRoot":"owner/structured-input-goal","grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let incompatible=loop{let r=dispatch(incompatible.clone()).unwrap();if r["state"]!="suspended"{break r;}incompatible["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(incompatible["state"],"goal-achieved");
    assert!(incompatible["reusableTemplate"]["steps"].to_string().contains("/item"));
    let mut ordinary=request("Archive Beta.","owner/unfamiliar-language-goal");ordinary["model"]=acquired.clone();
    for field in ["knowledge","discourse","selfModel","nativeLearning"]{ordinary[field]=first["context"][field].clone();}
    ordinary["discourse"]["earlierGoalTemplates"]=json!([first["context"]["discourse"]["lastGoalTemplate"],alternate["reusableTemplate"]]);
    ordinary["discourse"]["lastGoalTemplate"]=incompatible["reusableTemplate"].clone();
    let ordinary=finish(ordinary,20000);assert_eq!(ordinary["answers"]["status"],"grounded-concept-computed","{}",brief(&ordinary));
    assert_eq!(ordinary["answers"]["result"],json!({"kind":"archive","previousTask":"review","payload":"beta"}));assert_eq!(ordinary["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(ordinary["answers"]["reusedTemplate"],true);
    assert_eq!(ordinary["answers"]["independentReplayVerified"],true);
    assert_eq!(ordinary["meaning"]["attemptedGoalTemplates"],json!([incompatible["reusableTemplate"]["digest"],alternate["reusableTemplate"]["digest"]]));
    assert_eq!(ordinary["context"]["discourse"]["earlierGoalTemplates"].as_array().unwrap().len(),2);
    // Acquire a separate actual mechanism after solving the original goal.
    // The earlier proof remains a hypothesis, not a model-wide frozen ceiling.
    let mut extension=json!({"operation":"cognition.language.ground","model":acquired,
        "lexicalEvidence":[{"sourceWork":"lexical-unrelated","sourceRoots":["fit-operation-unrelated"],"text":"IdentityMechanism","lexicalSpan":[0,17],"lexeme":"goal-fixture:identity","lemma":"identitymechanism","language":"en","category":"utterance","features":{"language":"en"}}],
        "candidates":[{"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"input","path":""}}}],
        "observations":[{"id":"fit","sourceRoot":"fit-operation-unrelated","partition":"fit","input":"one","output":"one"}],
        "evaluation":[{"id":"held","sourceRoot":"held-operation-unrelated","partition":"evaluation","input":"two","output":"two"}],
        "grant":{"steps":50000,"executionSteps":50000,"memoryBytes":256<<20}});
    let extended=loop{let r=dispatch(extension.clone()).unwrap();if r["state"]!="suspended"{break r;}extension["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(extended["state"],"grounded-within-observations");
    assert_ne!(extended["model"]["revision"],acquired["revision"]);
    let mut after_learning=request("Archive Beta.","owner/goal-after-new-acquisition");after_learning["model"]=extended["model"].clone();
    for field in ["knowledge","discourse","selfModel","nativeLearning"]{after_learning[field]=first["context"][field].clone();}
    let after_learning=finish(after_learning,20000);
    assert_eq!(after_learning["answers"]["reusedTemplate"],true,"{}",brief(&after_learning));
    assert_eq!(after_learning["answers"]["result"],json!({"kind":"archive","previousTask":"review","payload":"beta"}));
    assert_eq!(after_learning["answers"]["independentReplayVerified"],true);
    let renewed=&after_learning["context"]["discourse"]["lastGoalTemplate"];
    assert_eq!(renewed["modelRevision"],extended["model"]["revision"]);
    assert_ne!(renewed["digest"],first["context"]["discourse"]["lastGoalTemplate"]["digest"]);
    assert!(renewed["sourceEvidence"].as_array().unwrap().contains(&json!("owner/goal-after-new-acquisition")));
    assert!(!renewed["sourceEvidence"].as_array().unwrap().contains(&json!("owner/first-language-goal")));
    let absent=dispatch(json!({"operation":"cognition.language.reuse_grounded_goal","model":language["model"],"inputs":["beta"],
        "template":first["context"]["discourse"]["lastGoalTemplate"],"target":{"kind":"archive","previousTask":"review","payload":"beta"},
        "sourceRoot":"owner/removed-mechanisms","grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}})).unwrap();
    assert_eq!(absent["state"],"reuse-not-applicable");
    assert_eq!(absent["independentReplayVerified"],false);
    let mut rejected=json!({"operation":"cognition.language.reuse_grounded_goal","model":acquired,"inputs":["beta"],
        "template":first["context"]["discourse"]["lastGoalTemplate"],"target":{"kind":"archive","previousTask":"review","payload":"not-beta"},
        "sourceRoot":"owner/reuse-not-applicable","grant":{"steps":32,"executionSteps":128,"memoryBytes":256<<20}});
    let not_applicable=loop{let r=dispatch(rejected.clone()).unwrap();if r["state"]!="suspended"{break r;}rejected["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(not_applicable["state"],"reuse-not-applicable");assert_eq!(not_applicable["objectiveComplete"],false);
    let ready=&acquired["lexicalMeanings"]["goal-fixture:ready"][0]["value"];
    let mut predicate=json!({"operation":"cognition.language.solve_grounded_goal","model":acquired,"inputs":["alpha"],
        "criterion":{"lexeme":"goal-fixture:ready","programDigest":ready["programDigest"],"evidenceDigest":ready["evidenceDigest"],"expected":true},
        "sourceRoot":"owner/grounded-criterion","grant":{"steps":5,"executionSteps":128,"memoryBytes":256<<20}});
    let mut rounds=0;let assessed=loop{let r=dispatch(predicate.clone()).unwrap();if r["state"]!="suspended"{break r;}
        predicate["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);};
    assert_eq!(assessed["state"],"goal-achieved","{assessed}");assert_eq!(assessed["goalCriterionIndependentlyReplayed"],true);
    assert_eq!(assessed["result"]["kind"],"archive");assert_eq!(assessed["result"]["previousTask"],"review");
    assert_eq!(assessed["replayEvidence"]["criterionIndependentReplay"]["result"],true);
    assert!(assessed["discoveredComposition"].as_array().unwrap().iter().all(|step|step["lexeme"]!="goal-fixture:ready"));
    assert_eq!(assessed["externalEffectsAuthorized"],false);
    let payload=&acquired["lexicalMeanings"]["goal-fixture:correct-payload"][0]["value"];
    let mut conjunction=json!({"operation":"cognition.language.solve_grounded_goal","model":acquired,"inputs":["alpha","beta"],
        "criteria":[predicate["criterion"],{"lexeme":"goal-fixture:correct-payload","programDigest":payload["programDigest"],"evidenceDigest":payload["evidenceDigest"],"expected":true}],
        "sourceRoot":"owner/grounded-multiple-constraints","grant":{"steps":3,"executionSteps":128,"memoryBytes":256<<20}});
    let mut suspended=0;let joined=loop{let r=dispatch(conjunction.clone()).unwrap();if r["state"]!="suspended"{break r;}
        conjunction["checkpoint"]=r["checkpoint"].clone();suspended+=1;assert!(suspended<4000,"{}",r["progress"]);};
    assert!(suspended>1);assert_eq!(joined["state"],"goal-achieved");
    assert_eq!(joined["result"],json!({"kind":"archive","previousTask":"review","payload":"alpha"}));
    assert_eq!(joined["goalCriteriaIndependentlyReplayed"],2);
    assert_eq!(joined["replayEvidence"]["criteriaIndependentReplay"].as_array().unwrap().len(),2);
    assert!(joined["discoveredComposition"].as_array().unwrap().iter().all(|step|!["goal-fixture:ready","goal-fixture:correct-payload"].contains(&step["lexeme"].as_str().unwrap())));
    assert!(joined["sourceEvidence"].as_array().unwrap().contains(&json!("held-operation-correct-payload")));
    assert_eq!(joined["externalEffectsAuthorized"],false);
    let mut reused_criterion=json!({"operation":"cognition.language.reuse_grounded_goal","model":acquired,"inputs":["alpha"],
        "template":first["context"]["discourse"]["lastGoalTemplate"],"criteria":conjunction["criteria"],
        "sourceRoot":"owner/criterion-reuse","grant":{"steps":2,"executionSteps":128,"memoryBytes":256<<20}});
    let mut slices=0;let replayed=loop{let r=dispatch(reused_criterion.clone()).unwrap();if r["state"]!="suspended"{break r;}
        reused_criterion["checkpoint"]=r["checkpoint"].clone();slices+=1;assert!(slices<1000);};
    assert!(slices>1);assert_eq!(replayed["state"],"goal-achieved");
    assert_eq!(replayed["goalCriteriaIndependentlyReplayed"],2);assert_eq!(replayed["reusedTemplate"],true);
    assert_eq!(replayed["externalEffectsAuthorized"],false);


}

#[test]
fn exhausted_grounded_goal_returns_actual_unmet_criterion_as_acquisition_objective(){
    let mut q=json!({"operation":"cognition.language.ground","model":model(),
        "lexicalEvidence":[{"sourceWork":"original-checker-form","sourceRoots":["fit-checker"],"text":"ReadyCheck","lexicalSpan":[0,10],"lexeme":"only-checker","lemma":"readycheck","language":"en","category":"utterance","features":{"language":"en"}}],
        "candidates":[{"program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"input"}}}],
        "observations":[{"id":"fit","sourceRoot":"fit-checker","partition":"fit","input":true,"output":true}],
        "evaluation":[{"id":"held","sourceRoot":"held-checker","partition":"evaluation","input":false,"output":false}],
        "grant":{"steps":50000,"executionSteps":50000,"memoryBytes":256<<20}});
    let grounded=loop{let r=dispatch(q.clone()).unwrap();if r["state"]!="suspended"{break r;}q["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(grounded["state"],"grounded-within-observations");
    let acquired=grounded["model"].clone();let pin=&acquired["lexicalMeanings"]["only-checker"][0]["value"];
    let mut objective=json!({"operation":"cognition.language.solve_grounded_goal","model":acquired,"inputs":[false],
        "criterion":{"lexeme":"only-checker","programDigest":pin["programDigest"],"evidenceDigest":pin["evidenceDigest"],"expected":true},
        "sourceRoot":"owner/unsatisfied-criterion","grant":{"steps":2,"executionSteps":128,"memoryBytes":256<<20}});
    let result=loop{let r=dispatch(objective.clone()).unwrap();if r["state"]!="suspended"{break r;}objective["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(result["state"],"unresolved");assert_eq!(result["objectiveComplete"],false);
    let gap=&result["acquisitionObjective"];assert_eq!(gap["schema"],"asterion.control.grounded-goal-acquisition/1");
    assert_eq!(gap["bestObservedPrefix"]["candidate"],false);assert_eq!(gap["bestObservedPrefix"]["actualCriterionObservation"]["actual"],false);
    assert_eq!(gap["bestObservedPrefix"]["firstUnmetCriterion"]["expected"],true);
    assert_eq!(gap["unrestrictedImpossibilityEstablished"],false);assert_eq!(gap["externalEffectsAuthorized"],false);
    assert!(result["sourceEvidence"].as_array().unwrap().contains(&json!("held-checker")));
}

#[test]
fn acquired_input_topology_supports_general_nested_record_and_array_composition(){
    let base=request("What does Control use?","owner/nested-shape-bootstrap")["model"].clone();
    let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"record","fields":{
        "task":{"op":"input","path":"/request/meta/name"},"first":{"op":"input","path":"/request/values/0"},"second":{"op":"input","path":"/request/values/1"}}}});
    let mut acquisition=json!({"operation":"cognition.language.ground","model":base,
        "lexicalEvidence":[{"sourceWork":"nested-mechanism","sourceRoots":["fit:nested-structure"],"text":"Package","lexicalSpan":[0,7],"lexeme":"goal:package-nested","lemma":"package","language":"en","category":"utterance","features":{"language":"en"}}],
        "candidates":[{"program":program}],
        "observations":[{"id":"fit","sourceRoot":"fit:nested-structure","partition":"fit","input":{"request":{"meta":{"name":"alpha"},"values":[1,2]}},"output":{"task":"alpha","first":1,"second":2}}],
        "evaluation":[{"id":"held","sourceRoot":"held:nested-structure","partition":"evaluation","input":{"request":{"meta":{"name":"gamma"},"values":[5,6,7]}},"output":{"task":"gamma","first":5,"second":6}}],
        "grant":{"steps":50000,"executionSteps":50000,"memoryBytes":256<<20}});
    let acquired=loop{let r=dispatch(acquisition.clone()).unwrap();if r["state"]!="suspended"{break r;}acquisition["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(acquired["state"],"grounded-within-observations");
    let meaning=&acquired["model"]["lexicalMeanings"]["goal:package-nested"][0]["value"];
    let topology=&meaning["observedFitInputShapes"];
    assert_eq!(topology[0]["Object"]["request"]["Object"]["values"]["Array"],json!(["Slot","Slot"]));
    assert!(!topology.to_string().contains("alpha")); // no fitted input contents retained
    let mut prior=request("Lin keeps blue ink.","utterance:retained-discourse-after-grounding");prior["model"]=acquired["model"].clone();
    let prior=finish(prior,20000);
    assert_eq!(prior["answers"]["status"],"supported","{}",brief(&prior));
    let mut correction=request("Actually, Lin keeps green ink rather than blue ink.","utterance:retained-discourse-correction");
    correction["model"]=acquired["model"].clone();for field in ["knowledge","discourse","nativeLearning"]{correction[field]=prior["context"][field].clone();}
    let correction=finish(correction,20000);
    let bases=correction["context"]["knowledge"]["bases"].as_array().unwrap();
    assert_eq!(bases.len(),1,"{}",brief(&correction));
    assert_eq!(bases[0]["atom"],atom("keep",json!(["lin","green ink"]),false),"{}",brief(&correction));
    assert_eq!(correction["context"]["modelRevision"],acquired["model"]["revision"]);

    let mut goal=json!({"operation":"cognition.language.solve_grounded_goal","model":acquired["model"],"inputs":["beta",4,9],
        "target":{"task":"beta","first":4,"second":9},"sourceRoot":"owner/new-nested-objective",
        "grant":{"steps":5,"executionSteps":128,"memoryBytes":256<<20}});
    let mut rounds=0;let result=loop{let r=dispatch(goal.clone()).unwrap();if r["state"]!="suspended"{break r;}goal["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);};
    assert_eq!(result["state"],"goal-achieved");
    assert_eq!(result["result"],goal["target"]);
    assert_eq!(result["discoveredComposition"][0]["input"],json!({"request":{"meta":{"name":"beta"},"values":[4,9]}}));
    assert_eq!(result["independentReplayVerified"],true);
    let mut next=json!({"operation":"cognition.language.reuse_grounded_goal","model":acquired["model"],"inputs":["delta",8,3],
        "template":result["reusableTemplate"],"target":{"task":"delta","first":8,"second":3},"sourceRoot":"owner/new-nested-replay","grant":{"steps":5,"executionSteps":128,"memoryBytes":256<<20}});
    let next=loop{let r=dispatch(next.clone()).unwrap();if r["state"]!="suspended"{break r;}next["checkpoint"]=r["checkpoint"].clone();};
    assert_eq!(next["state"],"goal-achieved");
    assert_eq!(next["result"],json!({"task":"delta","first":8,"second":3}));
    assert_eq!(next["reusedTemplate"],true);
    assert_eq!(next["externalEffectsAuthorized"],false);
}

#[test]
fn repository_sources_become_independently_grounded_reusable_mechanisms_without_substitute_programs(){
    let snapshot=json!({"repositoryId":"owner/project","revision":"exact","files":[
        {"path":"pkg/prepare.py","module":"pkg.prepare","source":"def prepare(name):\n    return {\"name\": name}\n"},
        {"path":"src/archive.rs","source":"use serde_json::{json, Value}; fn archive(record: Value) -> Value { json!({\"summary\": record}) }"}
    ]});
    let settle=|mut q:Value|{let mut rounds=0;loop{let r=dispatch(q.clone()).unwrap();if r["state"]!="suspended"{break r;}q["checkpoint"]=r["checkpoint"].clone();rounds+=1;assert!(rounds<2000,"{}",r["progress"]);}};
    let mut model=request("What does Control use?","owner/ground-repository-bootstrap")["model"].clone();
    let mut last=Value::Null;
    for (symbol,entry,fit,fit_out,held,held_out) in [
        ("prepare",json!({"module":"pkg.prepare","symbol":"prepare"}),json!({"name":"alpha"}),json!({"name":"alpha"}),json!({"name":"gamma"}),json!({"name":"gamma"})),
        ("archive",json!({"language":"rust","path":"src/archive.rs","symbol":"archive"}),json!({"record":{"name":"alpha"}}),json!({"summary":{"name":"alpha"}}),json!({"record":{"name":"gamma"}}),json!({"summary":{"name":"gamma"}}))
    ]{
        let linked=dispatch(json!({"operation":"cognition.engineering.repository.import","snapshot":snapshot,"entry":entry})).unwrap();
        let label=format!("source-label:{symbol}");
        let mut q=json!({"operation":"cognition.language.ground_repository","snapshot":snapshot,"entry":entry,"model":model,
            "expectedSourceIdentity":{"entry":entry,"snapshotDigest":linked["snapshotDigest"],"closureDigest":linked["closureDigest"],"programDigest":linked["programDigest"]},
            "sourceDependencies":["project:prepare","project:archive"],
            "lexicalEvidence":[{"sourceWork":label,"sourceRoots":[label],"text":symbol,"lexicalSpan":[0,symbol.len()],"lexeme":format!("repo:{symbol}"),"lemma":symbol,"language":"en","category":"utterance","features":{"language":"en"}}],
            "observations":[{"id":"fit","sourceRoot":format!("fit:{symbol}"),"partition":"fit","input":fit,"output":fit_out}],
            "evaluation":[{"id":"held","sourceRoot":format!("held:{symbol}"),"partition":"evaluation","input":held,"output":held_out}],
            "grant":{"steps":2,"executionSteps":128,"memoryBytes":256<<20}});
        let mut overlap=q.clone();overlap["evaluation"][0]["sourceRoot"]=json!("project:prepare");assert!(dispatch(overlap).is_err());
        let mut forged=q.clone();forged["candidates"]=json!([{"program":{"op":"const","value":true}}]);assert!(dispatch(forged).is_err());
        let original=q.clone();let result=settle(q.take());
        assert_eq!(result["schema"],"asterion.control.repository-grounded-concept/1");
        assert_eq!(result["state"],"grounded-within-observations");
        assert_eq!(result["candidateDerivedFromOriginalSource"],true);
        assert_eq!(result["sourceIdentity"]["programDigest"],linked["programDigest"]);
        assert_eq!(result["activationAuthorized"],false);
        assert_eq!(result["externalEffectsAuthorized"],false);
        let mut bad=original;bad["expectedSourceIdentity"]["programDigest"]=json!("wrong");
        assert!(dispatch(bad).unwrap_err().starts_with("E_REVISION:"));
        model=result["model"].clone();last=result;
    }
    assert!(last["model"]["lexicalMeanings"]["repo:prepare"].is_array());
    let goal=settle(json!({"operation":"cognition.language.solve_grounded_goal","model":model,"inputs":["beta"],
        "target":{"summary":{"name":"beta"}},"sourceRoot":"owner/new-repository-composition","grant":{"steps":10,"executionSteps":128,"memoryBytes":256<<20}}));
    assert_eq!(goal["state"],"goal-achieved");
    assert_eq!(goal["result"],json!({"summary":{"name":"beta"}}));
    assert_eq!(goal["independentReplayVerified"],true);
    let steps=goal["discoveredComposition"].as_array().unwrap();assert_eq!(steps.len(),2);
    assert_eq!(steps[0]["lexeme"],"repo:prepare");assert_eq!(steps[1]["lexeme"],"repo:archive");
    assert_eq!(goal["externalEffectsAuthorized"],false);
    // Any current independently source-grounded typed procedure may be
    // selected in ordinary Chat without forcing its operands into integers.
    let mut inventory=request("list concepts","owner/native-concept-inventory");inventory["model"]=model.clone();
    let catalog=finish(inventory,20000);
    assert_eq!(catalog["answers"]["resource"],"acquired-native-concepts");assert_eq!(catalog["answers"]["modelRevision"],model["revision"]);
    assert_eq!(catalog["answers"]["concepts"].as_array().unwrap().len(),2);
    assert!(catalog["answer"].as_str().unwrap().contains("prepare")&&catalog["answer"].as_str().unwrap().contains("archive"));
    assert!(catalog["answers"]["concepts"].to_string().contains("repo:prepare")&&catalog["answers"]["concepts"].to_string().contains("repo:archive"));
    assert!(!catalog["answers"]["concepts"].to_string().contains("programDigest")&&catalog["answers"]["externalEffectsAuthorized"]==false);
    let structured=json!({"name":{"title":"unfamiliar","parts":[{"ready":true},42,{"var":"literal-identifier"},{"kind":"unresolved-lexical-reference","label":"literal-data"},{"kind":"prior-grounded-result","path":"/literal-record"}]}});
    let mut supplied=structured.clone();supplied["name"]["parts"][4]=json!({"kind":"literal-json","value":structured["name"]["parts"][4]});
    let mut typed=request(&format!("apply concept repo:prepare with {supplied}"),"owner/typed-operational-input");typed["model"]=model.clone();
    let prepared=finish(typed,20000);
    assert_eq!(prepared["answers"]["status"],"grounded-concept-computed","{}",brief(&prepared));
    assert_eq!(prepared["answers"]["result"],structured);
    let input=json!({"record":{"kind":"prior-grounded-result","path":""}});
    let mut following=request(&format!("apply concept repo:archive with {input}"),"owner/typed-operational-followup");following["model"]=model.clone();
    for field in ["knowledge","discourse","nativeLearning"]{following[field]=prepared["context"][field].clone();}
    let archived=finish(following.clone(),20000);
    assert_eq!(archived["answers"]["status"],"grounded-concept-computed","{}",brief(&archived));
    assert_eq!(archived["answers"]["result"],json!({"summary":structured}));
    assert_eq!(archived["answers"]["priorGroundedInput"]["originalResultSource"],"owner/typed-operational-input");
    assert!(archived["context"]["discourse"]["lastValueSources"].as_array().unwrap().contains(&json!("owner/typed-operational-input")));
    assert_eq!(archived["answers"]["externalEffectsAuthorized"],false);
    assert_eq!(archived["grounding"]["worldEffectsExecuted"],false);
    following["discourse"]["lastValue"]["name"]=json!("changed prior value");
    let changed=finish(following,20000);assert_ne!(changed["answers"]["status"],"grounded-concept-computed");assert_eq!(changed["objectiveComplete"],false);
    let concept=&model["lexicalMeanings"]["repo:prepare"][0]["value"];
    let aligned=|id:&str,verb:&str,item:&str,partition:&str|{
        let text=format!("{verb} {item}.");let value=item.to_lowercase();let end=text.chars().count();let ve=verb.chars().count();
        let features=json!({"language":"en","number":"singular"});
        json!({"id":id,"sourceWork":format!("integration-work-{id}"),"sourceRoots":[format!("integration-root-{id}")],"partition":partition,"language":"en","text":text,"events":[],
            "tree":{"root":"objective","nodes":[{"id":"object","category":"entity","features":features,"children":[],"lexeme":format!("integration-entity:{value}"),"lemma":item,"language":"en","lexicalFeatures":features,
                "lexicalSpan":[ve+1,end-1],"spans":[[ve+1,end-1]],"meaning":value,"lexicalMeaning":value},
                {"id":"objective","category":"utterance","features":features,"children":[{"role":"object","id":"object"}],"lexeme":"repo:prepare","lemma":"prepare","language":"en","lexicalFeatures":features,
                    "lexicalSpan":[0,ve],"spans":[[0,end]],"meaning":{"act":"apply-concept","concept":concept,"input":{"name":value}},"lexicalMeaning":concept,"semanticAlignment":{"/concept":"$lexical","/input/name":"object"}}]}})
    };
    let integrate=json!({"operation":"cognition.language.integrate","model":model,
        "observations":[aligned("a","Prepare","Alpha","fit"),aligned("b","Arrange","Beta","fit"),aligned("held","Prepare","Beta","selection")],
        "retention":[{"id":"retained-old","sourceRoot":"retention:original-general-language","text":"Control uses Knowledge.","language":"en","meaning":{"act":"assert","atoms":[atom("use",json!(["control","knowledge"]),false)]}}],
        "policy":{"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.0,
            "grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}},
        "grant":{"work":20000,"memoryBytes":256<<20}});
    // Unconstrained synonymous forms do not establish which exact original
    // wording is intended. Preserve the observed rejection, even when the
    // semantic reading agreed. Do not weaken the independent surface gate.
    let ambiguous=settle(integrate.clone());
    assert_eq!(ambiguous["state"],"integration-rejected");
    assert_eq!(ambiguous["fragmentSemanticSelectionExact"],true);
    assert_eq!(ambiguous["fragmentSurfaceSelectionState"],"unresolved");
    assert_eq!(ambiguous["model"]["revision"],model["revision"]);
    assert_eq!(ambiguous["activationAuthorized"],false);
    // Two genuinely different source-grounded interfaces carry their actual
    // observed argument roles. The held instruction combines the acquired
    // Prepare lexical form with an entity learned through Archive.
    let framed=|id:&str,verb:&str,item:&str,partition:&str|{
        let text=format!("{verb} {item}.");let value=item.to_lowercase();let end=text.chars().count();let ve=verb.chars().count();
        let prepare=verb=="Prepare";let lexeme=if prepare{"repo:prepare"}else{"repo:archive"};
        let concept=&model["lexicalMeanings"][lexeme][0]["value"];
        let features=json!({"language":"en","number":"singular","operationalInput":if prepare{"name"}else{"record"}});
        let entity_features=json!({"language":"en","number":"singular"});
        let (input,path)=if prepare{(json!({"name":value}),"/input/name")}else{(json!({"record":{"name":value}}),"/input/record/name")};
        let mut alignment=json!({"/concept":"$lexical"});alignment[path]=json!("object");
        let roots=if partition=="fit"{
            let mut roots=model["lexicalMeanings"][lexeme][0]["sources"].as_array().unwrap().clone();
            roots.push(json!(format!("framed-root-{id}")));json!(roots)
        }else{json!([format!("framed-root-{id}")])};
        json!({"id":id,"sourceWork":format!("framed-work-{id}"),"sourceRoots":roots,"partition":partition,"language":"en","text":text,"events":[],
            "tree":{"root":"objective","nodes":[{"id":"object","category":"entity","features":entity_features,"children":[],"lexeme":format!("framed-entity:{value}"),"lemma":item,"language":"en","lexicalFeatures":entity_features,
                "lexicalSpan":[ve+1,end-1],"spans":[[ve+1,end-1]],"meaning":value,"lexicalMeaning":value},
                {"id":"objective","category":"utterance","features":features,"children":[{"role":"object","id":"object"}],"lexeme":lexeme,"lemma":verb.to_lowercase(),"language":"en","lexicalFeatures":features,
                    "lexicalSpan":[0,ve],"spans":[[0,end]],"meaning":{"act":"apply-concept","concept":concept,"input":input},"lexicalMeaning":concept,"semanticAlignment":alignment}]}})
    };
    let mut positive=integrate;positive["observations"]=json!([framed("fit-a","Prepare","Alpha","fit"),framed("fit-b","Archive","Beta","fit"),framed("held","Prepare","Beta","selection")]);
    let mut invalid_retention=positive.clone();invalid_retention["retention"][0]["meaning"]=json!({"act":"assert","atoms":[atom("use",json!(["control","wrong"]),false)]});
    let rejected=settle(invalid_retention);assert_eq!(rejected["state"],"integration-rejected");assert_eq!(rejected["model"]["revision"],model["revision"]);
    let merged=settle(positive);
    assert_eq!(merged["state"],"integrated-within-observations","{}",json!({"state":merged["state"],"reason":merged["reason"],"baseline":merged["baselineRetention"],"retention":merged["mergedRetention"],"selection":merged["mergedSelection"],"fragment":merged["fragmentSelection"],"surface":merged["fragmentSurfaceSelection"],"surfaceState":merged["fragmentSurfaceSelectionState"],"semanticExact":merged["fragmentSemanticSelectionExact"]}));
    assert_eq!(merged["independentRetentionPassed"],true);assert_eq!(merged["independentSelectionPassed"],true);
    assert_eq!(merged["predecessorRevision"],model["revision"]);
    assert!(merged["model"]["lexicalMeanings"]["repo:archive"].is_array());
    assert_eq!(merged["activationAuthorized"],false);
    let mut ordinary=request("Prepare Beta.","owner/ordinary-integrated-repository-objective");ordinary["model"]=merged["model"].clone();
    let result=finish(ordinary,20000);
    assert_eq!(result["answers"]["status"],"grounded-concept-computed","{}",brief(&result));
    assert_eq!(result["answers"]["result"],json!({"name":"beta"}));assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
}

#[test]
fn explicit_project_aliases_resolve_read_only_context_without_guessing_or_losing_provenance(){
    let mut query=request("Quels objets lit Nova ?","context/attested-alias-query");query["language"]=json!("fr");
    let mut facts=vec![fact("reference","read",json!(["AsterionSource","source"]),false,"project/exact-name-observation"),
        fact("alias","alias_of",json!(["Nova","AsterionSource"]),false,"project/owner-alias")];
    for i in 0..400{
        facts.push(fact(&format!("irrelevant-{i}"),"preserve",json!([format!("project-{i}"),"artifact"]),false,&format!("project/unrelated-{i}")));
    }
    query["facts"]=json!(facts);
    let result=finish(query.clone(),20000);
    assert_eq!(result["meaning"]["composition"],"exact-source-reference/1","{}",brief(&result));
    assert_eq!(result["contextInterpretation"]["basis"],"explicit-source-alias");
    assert_eq!(result["answers"]["status"],"supported");
    assert_eq!(result["objectiveComplete"],false);
    assert_eq!(result["capabilityPlans"]["contextualMeaningIsAcquired"],false);
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    let roots=result["meaning"]["operandSources"].as_array().unwrap();
    assert!(roots.contains(&json!("project/owner-alias"))&&roots.contains(&json!("project/exact-name-observation")));
    let work=result["context"]["selfModel"]["language.contextual-role-binding"]["work"].as_u64().unwrap();
    assert!(work<100,"Indexed contextual binding scanned unrelated facts: {work}");
    let mut ambiguous=query.clone();
    ambiguous["facts"].as_array_mut().unwrap().push(fact("other-alias","alias_of",json!(["Nova","OtherSource"]),false,"project/competing-alias"));
    ambiguous["facts"].as_array_mut().unwrap().push(fact("other-reference","read",json!(["OtherSource","different"]),false,"project/other-reference"));
    let ambiguous=finish(ambiguous,20000);
    assert_ne!(ambiguous["meaning"]["composition"],"exact-source-reference/1");
    assert_eq!(ambiguous["objectiveComplete"],false);
    query["facts"].as_array_mut().unwrap().push(fact("denied-alias","alias_of",json!(["Nova","AsterionSource"]),true,"project/correction"));
    let contradicted=finish(query,20000);
    assert_ne!(contradicted["meaning"]["composition"],"exact-source-reference/1");
    assert_eq!(contradicted["objectiveComplete"],false);
}

#[test]
fn acquisition_gap_preserves_temporal_and_entity_scope_without_counting_duplicate_proofs(){
    let mut q=request("What does Nexus read?","utterance:scoped-evidence-gap");
    q["time"]=json!(7);
    let premise=atom("authorized",json!(["nexus","source"]),false);
    let conclusion=atom("read",json!(["nexus","source"]),false);
    q["rules"]=json!([{"id":"rule-a","premises":[premise],"conclusion":conclusion,"sources":["owner/spec-a"],"epistemic":"trusted"},
        {"id":"rule-b","premises":[premise],"conclusion":conclusion,"sources":["owner/spec-b"],"epistemic":"trusted"}]);
    let result=finish(q,20000);
    let gap=&result["answers"]["evidenceGap"];
    assert_eq!(gap["schema"],"asterion.control.evidence-gap/1","{}",brief(&result));
    assert_eq!(gap["candidateObservationScope"]["requestedTime"],7);
    assert!(gap["candidateObservationScope"]["queryBindings"].is_object());
    assert!(gap["proofAlternativesRetained"].as_u64().unwrap()>gap["alternativesEnumerated"].as_u64().unwrap());
    assert_eq!(gap["externalSearchProposal"]["observationScope"],gap["candidateObservationScope"]);
    assert_eq!(gap["externalEffectsAuthorized"],false);
}

#[test]
fn unfamiliar_relation_can_propose_an_independently_replayed_source_pattern_without_asserting_it(){
    let mut q=request("What does Control use?","owner/analogy-question");
    q["facts"]=json!([fact("a","use",json!(["nexus","documents"]),false,"record/a"),
        fact("b","use",json!(["files","documents"]),false,"record/b"),
        fact("c","use",json!(["elysium","documents"]),false,"record/c")]);
    let r=finish(q.clone(),16);assert_eq!(r["answers"]["status"],"unknown","{}",brief(&r));
    let h=&r["answers"]["analogicalHypothesis"];assert_eq!(h["proposal"],atom("use",json!(["control","documents"]),false));
    assert_eq!(h["established"],false);assert_eq!(h["sourceDisjoint"],true);assert_eq!(h["validation"][0]["passed"],true);
    assert_eq!(r["objectiveComplete"],false);assert_eq!(r["context"]["knowledge"]["bases"].as_array().unwrap().len(),3);
    let direct=finish(q.clone(),20000);assert_eq!(direct["answers"]["analogicalHypothesis"],*h);
    let mut conflict=q.clone();conflict["facts"].as_array_mut().unwrap().push(fact("d","use",json!(["games","documents"]),true,"record/d"));
    let rejected=finish(conflict,20000);assert!(rejected["answers"]["analogicalHypothesis"].is_null());
    q["facts"][2]["sources"]=json!(["record/a","record/c"]);
    let overlap=finish(q,20000);assert!(overlap["answers"]["analogicalHypothesis"].is_null());
}
#[test]
fn exact_source_argument_projections_survive_native_grounding_and_successor_models(){
    let snapshot=json!({"repositoryId":"owner/typed-source-concepts","revision":"original","files":[
        {"path":"app/Echo.java","source":"package app; class Echo { static String echo(String text){return text;} }"},
        {"path":"src/echo.rs","source":"fn echo(text: &str) -> serde_json::Value { serde_json::json!(text) }"}
    ]});
    let entries=[("java",json!({"language":"java","path":"app/Echo.java","type":"app.Echo","symbol":"echo","parameterTypes":["String"]})),
        ("rust",json!({"language":"rust","path":"src/echo.rs","symbol":"echo"}))];
    let mut acquired=model();
    for (language,entry) in entries{
        let lexeme=format!("repo:typed-{language}");let source=format!("lexical/source-{language}");
        let mut q=json!({"operation":"cognition.language.ground_repository","snapshot":snapshot,"entry":entry,"model":acquired,
            "lexicalEvidence":[{"sourceWork":source,"sourceRoots":[source],"text":"Echo","lexicalSpan":[0,4],"lexeme":lexeme,"lemma":"echo","language":"en","category":"utterance","features":{"language":"en"}}],
            "observations":[{"id":"fit","sourceRoot":format!("fit/{language}"),"partition":"fit","input":{"text":"alpha"},"output":"alpha"}],
            "evaluation":[{"id":"held","sourceRoot":format!("held/{language}"),"partition":"evaluation","input":{"text":"beta"},"output":"beta"}],"grant":{"steps":8,"executionSteps":128,"memoryBytes":256<<20}});
        let result=loop{let r=dispatch(q.clone()).unwrap();if r["complete"]==true{break r;}q["checkpoint"]=r["checkpoint"].clone();};
        assert_eq!(result["state"],"grounded-within-observations");assert_eq!(result["sourceIdentity"]["inputProjection"]["shape"]["fields"]["text"]["kind"],"string");
        acquired=result["model"].clone();
    }
    for language in ["java","rust"]{
        let lexeme=format!("repo:typed-{language}");let concept=&acquired["lexicalMeanings"][&lexeme][0]["value"];
        assert_eq!(concept["inputProjection"]["sourceLanguage"],language);
        let base=json!({"operation":"cognition.language.apply_grounded","model":acquired,"lexeme":lexeme,"programDigest":concept["programDigest"],"evidenceDigest":concept["evidenceDigest"],"input":{"text":"gamma"},"grant":{"steps":1000,"memoryBytes":256<<20}});
        let valid=dispatch(base.clone()).unwrap();assert_eq!(valid["state"],"completed");assert_eq!(valid["result"],"gamma");
        let mut bad=base;bad["input"]["text"]=json!(42);let invalid=dispatch(bad).unwrap();assert_eq!(invalid["state"],"unresolved");assert_eq!(invalid["blocker"]["kind"],"source-input-projection");assert_eq!(invalid["executionPerformed"],false);
    }
}
#[test]
fn missing_typed_goal_value_continues_exact_original_owner_objective(){
    let annotated=|id:&str,verb:&str,item:&str,partition:&str|{
        let text=format!("{verb} {item}.");let entity=item.to_ascii_lowercase();let end=text.chars().count();let ve=verb.chars().count();
        let features=json!({"language":"en","number":"singular"});
        json!({"id":id,"sourceWork":format!("input-goal-utterance-{id}"),"sourceRoots":[format!("input-goal-original-{id}")],
            "partition":partition,"language":"en","text":text,"events":[],"tree":{"root":"objective","nodes":[
            {"id":"entity","category":"entity","features":features,"children":[],"lexeme":format!("input-entity:{entity}"),"lemma":item,"language":"en",
                "lexicalFeatures":features,"lexicalSpan":[ve+1,end-1],"spans":[[ve+1,end-1]],"meaning":entity,"lexicalMeaning":entity},
            {"id":"objective","category":"utterance","features":features,"children":[{"role":"object","id":"entity"}],
                "lexeme":format!("input-goal:{}",verb.to_lowercase()),"lemma":verb.to_lowercase(),"language":"en","lexicalFeatures":features,
                "lexicalSpan":[0,ve],"spans":[[0,end]],"meaning":{"act":"discover-composition","inputs":[entity],"target":"ready"},
                "lexicalMeaning":"ready","semanticAlignment":{"/inputs/0":"object","/target":"$lexical"}}]}})
    };
    // The value-providing intent and Boolean lexical meanings are learned
    // from independent source combinations, not special reply strings.
    let value_annotation=|id:&str,verb:&str,item:&str,flag:bool,partition:&str|{
        let mut row=annotated(id,verb,item,partition);
        let nodes=row["tree"]["nodes"].as_array_mut().unwrap();
        nodes[0]["lexeme"]=json!(format!("input-boolean:{item}"));
        nodes[0]["meaning"]=json!(flag);nodes[0]["lexicalMeaning"]=json!(flag);
        nodes[1]["lexicalMeaning"]=json!("provide-goal-input");
        nodes[1]["meaning"]=json!({"act":"provide-goal-input","values":[flag]});
        nodes[1]["semanticAlignment"]=json!({"/act":"$lexical","/values/0":"object"});
        row
    };
    let acquired=dispatch(json!({"operation":"cognition.language.acquire","observations":[annotated("a","FinishGoal","Alpha","fit"),
        annotated("b","PrepareGoal","Beta","fit"),annotated("held","FinishGoal","Beta","selection"),
        value_annotation("provide-a","ProvideSignal","Affirmative",true,"fit"),
        value_annotation("provide-b","SupplySignal","Negative",false,"fit"),
        value_annotation("provide-held","ProvideSignal","Negative",false,"selection")],
        "policy":{"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,
            "costScale":1000,"minimumSelectionExactFraction":1.0,"grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,
            "maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}}})).unwrap();
    assert!(acquired["semanticSelection"].as_array().unwrap().iter().all(|row|row["exact"]==true));
    let source=json!({"repositoryId":"owner/source-input-continuation","revision":"exact","files":[
        {"path":"app/Gate.java","source":"package app; class Gate { static String choose(boolean flag){return flag?\"ready\":\"waiting\";} }"}]});
    let entry=json!({"language":"java","path":"app/Gate.java","type":"app.Gate","symbol":"choose","parameterTypes":["boolean"]});
    let mut ground=json!({"operation":"cognition.language.ground_repository","snapshot":source,"entry":entry,"model":acquired["model"],
        "lexicalEvidence":[{"sourceWork":"source/choose","sourceRoots":["source/choose"],"text":"Choose","lexicalSpan":[0,6],
            "lexeme":"repo:typed-choose","lemma":"choose","language":"en","category":"utterance","features":{"language":"en"}}],
        "observations":[{"id":"fit","sourceRoot":"fit/choose","partition":"fit","input":{"flag":true},"output":"ready"}],
        "evaluation":[{"id":"held","sourceRoot":"held/choose","partition":"evaluation","input":{"flag":false},"output":"waiting"}],
        "grant":{"steps":8,"executionSteps":128,"memoryBytes":256<<20}});
    let m=loop{let r=dispatch(ground.clone()).unwrap();if r["complete"]==true{assert_eq!(r["state"],"grounded-within-observations");break r["model"].clone();}ground["checkpoint"]=r["checkpoint"].clone();};
    let mut first=request("FinishGoal Beta.","owner/original-typed-goal");first["model"]=m.clone();
    let first=finish(first,20000);
    assert_eq!(first["answers"]["status"],"operational-goal-evidence-required","{}",brief(&first));
    assert!(!first["answers"]["acquisitionObjective"]["typedArgumentNeeds"].as_array().unwrap().is_empty());
    assert_eq!(first["context"]["discourse"]["pendingGroundedGoalInput"]["body"]["originalSource"],"owner/original-typed-goal");
    let follow=|text:&str,source:&str,prior:&Value|{
        let mut q=request(text,source);q["model"]=m.clone();
        for field in ["knowledge","discourse","selfModel","nativeLearning"]{q[field]=prior["context"][field].clone();}
        finish(q,20000)
    };
    let wrong=follow("12","owner/wrong-input",&first);
    assert_eq!(wrong["answers"]["goalInputMismatch"],true,"{}",brief(&wrong));
    assert_eq!(wrong["context"]["discourse"]["pendingGroundedGoalInput"],first["context"]["discourse"]["pendingGroundedGoalInput"]);
    let answer=follow("true","owner/provided-flag",&wrong);
    assert_eq!(answer["answers"]["status"],"grounded-concept-computed","{}",brief(&answer));
    assert_eq!(answer["answers"]["result"],"ready");assert_eq!(answer["answers"]["independentReplayVerified"],true);
    let roots=answer["answers"]["sourceEvidence"].as_array().unwrap();
    assert!(roots.contains(&json!("owner/original-typed-goal"))&&roots.contains(&json!("owner/provided-flag")));
    assert!(!roots.contains(&json!("owner/wrong-input")));
    assert_eq!(answer["grounding"]["worldEffectsExecuted"],false);
    assert!(answer["context"]["discourse"].get("pendingGroundedGoalInput").is_none());
    let learned_value=follow("SupplySignal Affirmative.","owner/acquired-flag",&first);
    assert_eq!(learned_value["answers"]["status"],"grounded-concept-computed","{}",brief(&learned_value));
    assert_eq!(learned_value["answers"]["result"],"ready");assert_eq!(learned_value["answers"]["independentReplayVerified"],true);
    assert_eq!(learned_value["meaning"]["goalInputContinuation"]["valueAuthority"],"owner-acquired-language-value");
    assert_eq!(learned_value["meaning"]["goalInputContinuation"]["acquiredValueMeaning"],json!({"act":"provide-goal-input","values":[true]}));
    assert!(learned_value["answers"]["sourceEvidence"].as_array().unwrap().contains(&json!("owner/acquired-flag")));
    let replacement=follow("What does Nexus read?","owner/new-request",&first);
    assert!(replacement["context"]["discourse"].get("pendingGroundedGoalInput").is_none());
    let revoked=dispatch(json!({"operation":"cognition.interact","checkpoint":first["checkpoint"],"removeSources":["owner/original-typed-goal"]})).unwrap();
    assert!(revoked["context"]["discourse"].get("pendingGroundedGoalInput").is_none());
}
#[test]
fn acquired_compositional_invocations_describe_host_arguments_without_authority(){
    let annotated=|id:&str,verb:&str,item:&str,partition:&str,bad:bool|{
        let text=format!("{verb} {item}.");let entity=item.to_ascii_lowercase();let end=text.chars().count();let ve=verb.chars().count();
        let features=json!({"language":"en","number":"singular"});
        let mut arguments=json!({"kind":"signed-action","partner":entity,"action":"inspect","payload":{"mode":"read-only"}});
        if bad{arguments["authorizationGranted"]=json!(true);}
        json!({"id":id,"sourceWork":format!("invocation-observation-{id}"),"sourceRoots":[format!("invocation-original-{id}")],
            "partition":partition,"language":"en","text":text,"events":[],"tree":{"root":"objective","nodes":[
            {"id":"entity","category":"entity","features":features,"children":[],"lexeme":format!("invocation-entity:{entity}"),"lemma":item,"language":"en",
                "lexicalFeatures":features,"lexicalSpan":[ve+1,end-1],"spans":[[ve+1,end-1]],"meaning":entity,"lexicalMeaning":entity},
            {"id":"objective","category":"utterance","features":features,"children":[{"role":"object","id":"entity"}],
                "lexeme":format!("invocation-verb:{}",verb.to_lowercase()),"lemma":verb.to_lowercase(),"language":"en","lexicalFeatures":features,
                "lexicalSpan":[0,ve],"spans":[[0,end]],"meaning":{"act":"invoke","arguments":arguments},
                "lexicalMeaning":"signed-action","semanticAlignment":{"/arguments/partner":"object","/arguments/kind":"$lexical"}}]}})
    };
    let acquire=|bad:bool|{
        dispatch(json!({"operation":"cognition.language.acquire","observations":[annotated("a","InspectApp","Alpha","fit",bad),
            annotated("b","ReviewApp","Beta","fit",bad),annotated("held","InspectApp","Beta","selection",bad)],
            "policy":{"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,
                "costScale":1000,"minimumSelectionExactFraction":1.0,"grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}}})).unwrap()
    };
    let model=acquire(false);assert!(model["semanticSelection"].as_array().unwrap().iter().all(|row|row["exact"]==true));
    let mut q=request("ReviewApp Alpha.","owner/new-invocation");q["model"]=model["model"].clone();
    let result=finish(q,20000);
    assert_eq!(result["state"],"awaiting-action","{}",brief(&result));assert_eq!(result["meaning"]["acquiredInvocation"],true);
    assert_eq!(result["plan"],json!({"kind":"signed-action","partner":"alpha","action":"inspect","payload":{"mode":"read-only"}}));
    assert_eq!(result["grounding"]["utteranceSource"],"owner/new-invocation");assert_eq!(result["grounding"]["worldEffectsExecuted"],false);assert_eq!(result["objectiveComplete"],false);
    let mut q=request("ReviewApp Alpha.","owner/authority-not-granted");q["model"]=acquire(true)["model"].clone();
    let rejected=finish(q,20000);assert_eq!(rejected["state"],"unresolved","{}",brief(&rejected));
    assert_eq!(rejected["blocker"]["kind"],"invocation");assert_eq!(rejected["grounding"]["worldEffectsExecuted"],false);
}

#[test]
fn typed_acquired_source_argument_domains_drive_resumable_unfamiliar_goal_search(){
    let source=json!({"repositoryId":"owner/typed-goal","revision":"original","files":[{"path":"app/Label.java","source":"package app; class Label { static String join(boolean flag,String a,String b){return flag?a+b:b+a;} }"}]});
    let entry=json!({"language":"java","path":"app/Label.java","type":"app.Label","symbol":"join","parameterTypes":["boolean","String","String"]});
    let mut q=json!({"operation":"cognition.language.ground_repository","snapshot":source,"entry":entry,"model":model(),
        "lexicalEvidence":[{"sourceWork":"source/join","sourceRoots":["source/join"],"text":"Join","lexicalSpan":[0,4],"lexeme":"repo:typed-join","lemma":"join","language":"en","category":"utterance","features":{"language":"en"}}],
        "observations":[{"id":"fit","sourceRoot":"fit/join","partition":"fit","input":{"flag":true,"a":"alpha","b":"beta"},"output":"alphabeta"}],
        "evaluation":[{"id":"held","sourceRoot":"held/join","partition":"evaluation","input":{"flag":false,"a":"gamma","b":"delta"},"output":"deltagamma"}],"grant":{"steps":8,"executionSteps":128,"memoryBytes":256<<20}});
    let m=loop{let r=dispatch(q.clone()).unwrap();if r["complete"]==true{assert_eq!(r["state"],"grounded-within-observations");break r["model"].clone();}q["checkpoint"]=r["checkpoint"].clone();};
    let mut q=json!({"operation":"cognition.language.solve_grounded_goal","model":m,"inputs":[19,23,37,42,true,"north","star"],"target":"northstar","sourceRoot":"new-goal/typed","grant":{"steps":1,"executionSteps":32,"memoryBytes":256<<20}});
    let mut result=Value::Null;for _ in 0..1500{let r=dispatch(q.clone()).unwrap();if r["state"]!="suspended"{result=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(result["state"],"goal-achieved","{}",result["progress"]);assert_eq!(result["result"],"northstar");assert_eq!(result["independentReplayVerified"],true);
    assert!(result["progress"]["typedDomainReferencesRejected"].as_u64().unwrap()>0);assert_eq!(result["progress"]["inapplicableTrials"],0);assert_eq!(result["externalEffectsAuthorized"],false);
    let mut q=json!({"operation":"cognition.language.solve_grounded_goal","model":m,"inputs":[19,true,false,"north","star"],"targets":["northstar","starnorth","north"],"sourceRoot":"new-goal/compound","grant":{"steps":1,"executionSteps":32,"memoryBytes":256<<20}});
    let mut multi=Value::Null;for _ in 0..3000{let r=dispatch(q.clone()).unwrap();if r["state"]!="suspended"{multi=r;break;}q["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(multi["state"],"goal-achieved","{}",multi["progress"]);assert_eq!(multi["result"],json!(["northstar","starnorth","north"]));
    assert_eq!(multi["replayEvidence"]["allOutputsIndependentlyVerified"],true);assert_eq!(multi["replayEvidence"]["outputReceipts"][2]["derived"],false);
    assert_eq!(multi["independentReplayVerified"],true);assert_eq!(multi["externalEffectsAuthorized"],false);
    assert_eq!(multi["reusableTemplate"]["schema"],"asterion.control.grounded-goal-template/2");
    let mut next=json!({"operation":"cognition.language.reuse_grounded_goal","model":m,"inputs":[29,true,false,"east","wind"],"targets":["eastwind","windeast","east"],"sourceRoot":"new-goal/rebound-compound","template":multi["reusableTemplate"],"grant":{"steps":1,"executionSteps":32,"memoryBytes":256<<20}});
    let mut reused=Value::Null;for _ in 0..1000{let r=dispatch(next.clone()).unwrap();if r["state"]!="suspended"{reused=r;break;}next["checkpoint"]=r["checkpoint"].clone();}
    assert_eq!(reused["state"],"goal-achieved","{}",reused);assert_eq!(reused["result"],json!(["eastwind","windeast","east"]));assert_eq!(reused["reusedTemplate"],true);
    assert_eq!(reused["replayEvidence"]["allOutputsIndependentlyVerified"],true);assert_eq!(reused["originEvidenceIsNewProof"],false);
}

#[test]
fn candidate_dependency_reachability_resumes_exact_conditional_proof_without_cross_source_truth(){
    use control_intelligence::voice::scorer::sha256;
    let snapshot="repository-snapshot:".to_owned()+&"a".repeat(64);
    let roots=["reviewed-repository:origin","reviewed-repository:middle","reviewed-repository:destination","reviewed-repository:downstream"];
    let mut sources=vec![];
    for (i,root) in roots.iter().enumerate(){
        let text=format!("Exact owner-reviewed dependency index fixture {i}");
        let mut rows=vec![
            fact(&format!("{root}:descriptor"),"repository_source",json!([root,"Example","original",format!("pkg/{i}.py")]),false,root),
            fact(&format!("{root}:member"),"snapshot_file",json!([snapshot,root]),false,root),
            fact(&format!("{root}:path"),"file_path",json!([root,format!("pkg/{i}.py")]),false,root),
            fact(&format!("{root}:hash"),"has_digest",json!([root,"b".repeat(64)]),false,root)];
        if i==0{
            rows.push(fact("graph-alias","alias_of",json!(["file-origin",root]),false,root));
            rows.push(fact("graph-count","snapshot_file_count",json!([snapshot,4]),false,root));
            rows.push(fact("graph-digest","snapshot_digest",json!([snapshot,"a".repeat(64)]),false,root));
        }
        if i<3{
            let mut edge=fact(&format!("graph-edge-{i}"),"candidate_import_source",json!([root,format!("pkg.{i}"),roots[i+1]]),false,root);
            edge["epistemic"]=json!("hypothesis");rows.push(edge);
        }
        sources.push(json!({"sourceRoot":root,"sourceRevision":"original","sourceSha256":sha256(text.as_bytes()),"kind":"typed-observation","text":text,"facts":rows}));
    }
    let mut original=request("Quels objets observe file-origin ?","owner/possible-repository-path");original["language"]=json!("fr");
    original["reviewedSources"]=json!(sources);
    let proposed=finish(original,20000);
    let choices=proposed["capabilityPlans"]["pendingReferenceChoices"].as_array().expect("conditional contextual choices");
    let option=choices.iter().find(|row|row["conditionalReadOnly"]==true&&row["references"].as_array().is_some_and(|refs|
        refs.iter().any(|r|r["semanticRole"]=="predicate"&&r["candidateMeaning"]=="candidate_dependency_path"))).expect("path interpretation")["option"].as_u64().unwrap();
    let mut selected=request(&format!("Option {option}"),"owner/possible-repository-path-selected");
    selected["knowledge"]=proposed["context"]["knowledge"].clone();selected["discourse"]=proposed["context"]["discourse"].clone();
    selected["reviewedSources"]=json!(sources);
    let whole=finish(selected.clone(),20000);let resumed=finish(selected,2);
    assert_eq!(resumed["context"]["knowledge"]["revision"],whole["context"]["knowledge"]["revision"]);
    assert_eq!(resumed["progress"]["workTotal"],whole["progress"]["workTotal"]);
    assert_eq!(resumed["answers"]["status"],"conditional","{}",brief(&resumed));
    assert_eq!(resumed["objectiveComplete"],false);
    assert!(resumed["answers"]["conditionalSolutions"].as_array().unwrap().iter().any(|row|
        row["evidence"].as_array().is_some_and(|items|items.iter().any(|w|w["atom"]["arguments"]==json!([roots[0],roots[3]])&&
            w["epistemic"]=="hypothesis"&&w["sources"].as_array().is_some_and(|ids|roots.iter().all(|root|ids.contains(&json!(root))))))));
    assert_eq!(resumed["reviewedEvidence"]["reviewedRepositoryDependencyPaths"]["runtimeBindingEstablished"],false);
    let mut withdrawn=request("Control uses Knowledge.","owner/path-target-withdrawn");withdrawn["knowledge"]=resumed["context"]["knowledge"].clone();withdrawn["removeSources"]=json!([roots[2]]);
    let after=finish(withdrawn,20000);
    assert!(!after["context"]["knowledge"]["beliefs"].as_array().unwrap().iter().any(|b|b["atom"]["predicate"]=="candidate_dependency_path"&&(b["atom"]["arguments"]==json!([roots[0],roots[2]])||b["atom"]["arguments"]==json!([roots[0],roots[3]]))));
}

#[test]
fn acquired_compound_requests_preserve_independent_meaning_and_query_evidence(){
    let mut q=request("What does Control use? Does Nexus preserve source?","utterance:compound/read-only");
    q["facts"]=json!([fact("control-use","use",json!(["control","knowledge"]),false,"observation/control"),fact("nexus-refuted","preserve",json!(["nexus","source"]),true,"observation/nexus")]);
    let result=finish(q.clone(),1024);
    assert_eq!(result["state"],"answered","{}",brief(&result));
    assert_eq!(result["answers"]["status"],"compound-answered","{}",brief(&result));
    assert_eq!(result["answers"]["clauses"][0]["answer"]["solutions"][0]["bindings"]["object"],"knowledge");
    assert_eq!(result["answers"]["clauses"][1]["answer"]["status"],"refuted");
    assert_eq!(result["objectiveComplete"],true);
    assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(result["context"]["knowledge"]["bases"].as_array().unwrap().len(),2);
    assert_eq!(result["context"]["discourse"]["independentFocus"],true);assert_eq!(result["context"]["discourse"]["focus"].as_array().unwrap().len(),2);
    q["text"]=json!("What does Control use? Xqzx zqv claim.");
    let partial=finish(q,20000);
    assert_eq!(partial["answers"]["status"],"compound-comprehension-partial","{}",brief(&partial));
    assert_eq!(partial["answers"]["understoodClauses"],1);
    assert_eq!(partial["objectiveComplete"],false);
    assert!(partial["answer"].as_str().unwrap_or("").contains("Xqzx zqv claim."));
    assert_eq!(partial["context"]["knowledge"]["bases"].as_array().unwrap().len(),2);
    assert_eq!(partial["context"]["discourse"]["independentFocus"],false);assert_eq!(partial["context"]["discourse"]["focus"],json!([]));
}

#[test]
fn acquired_compound_ground_objectives_form_a_joint_verified_plan_without_effects(){
    let mut q=request("Use Nexus. Use Knowledge.","utterance:compound/goals");
    q["facts"]=json!([fact("nexus-available","available",json!(["nexus"]),false,"measurement/nexus"),fact("knowledge-available","available",json!(["knowledge"]),false,"measurement/knowledge")]);
    q["operators"]=json!([{"id":"use-available","action":{"perform":"use","target":{"var":"target"}},"preconditions":[atom("available",json!([{"var":"target"}]),false)],
        "add":[atom("use",json!(["control",{"var":"target"}]),false)],"delete":[],"sources":["transition:observed/use"]}]);
    let result=finish(q,20000);
    assert_eq!(result["state"],"awaiting-action","{}",brief(&result));
    assert_eq!(result["meaning"]["composition"],"acquired-compound-goal/1");
    assert_eq!(result["meaning"]["atoms"].as_array().unwrap().len(),2);
    assert_eq!(result["plan"]["verification"]["verified"],true);
    assert_eq!(result["plan"]["plan"].as_array().unwrap().len(),2);
    assert_eq!(result["plan"]["compoundProposalOnly"],true);
    assert_eq!(result["objectiveComplete"],false);assert_eq!(result["grounding"]["worldEffectsExecuted"],false);
}

#[test]
fn exact_acquired_semantic_ambiguity_can_be_resolved_without_retyping_the_request(){
    let extended=dispatch(json!({"operation":"cognition.language.extend_lexicon","model":model(),"observations":[{
        "sourceWork":"independent-control-polysemy","sourceRoots":["original-meaning-example"],"text":"Control refers to the project here.","lexicalSpan":[0,7],
        "lexeme":"en:entity:control","lemma":"Control","category":"entity","language":"en","features":{"language":"en"},"meaning":"control-project"
    }]})).unwrap()["model"].clone();
    let mut q=request("What does Control use?","utterance:polysemy/question");q["model"]=extended.clone();
    q["facts"]=json!([fact("system-use","use",json!(["control","knowledge"]),false,"observed/system"),fact("project-use","use",json!(["control-project","nexus"]),false,"observed/project")]);
    let first=finish(q,20000);assert_eq!(first["answers"]["status"],"acquired-meaning-ambiguous","{}",brief(&first));assert_eq!(first["objectiveComplete"],false);
    let options=first["answers"]["options"].as_array().unwrap();assert_eq!(options.len(),2);
    let chosen=options.iter().find(|row|row["label"].as_str().unwrap_or("").contains("control-project")).unwrap()["option"].as_u64().unwrap();
    let mut next=request(&format!("option {chosen}"),"utterance:polysemy/selection");next["model"]=extended;
    next["knowledge"]=first["context"]["knowledge"].clone();next["discourse"]=first["context"]["discourse"].clone();
    let answer=finish(next,20000);assert_eq!(answer["state"],"answered","{}",brief(&answer));
    assert_eq!(answer["answers"]["solutions"][0]["bindings"]["object"],"nexus");
    assert_eq!(answer["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(answer["meaning"]["clarifiedBy"]["source"],"utterance:polysemy/question");
    assert!(answer["context"]["discourse"].get("pendingAcquiredMeaning").is_none());
    let deleted=dispatch_host(json!({"operation":"cognition.interact","checkpoint":first["checkpoint"],"removeSources":["original-meaning-example"]})).unwrap();
    assert!(deleted["context"]["discourse"].get("pendingAcquiredMeaning").is_none());
}

#[test]
fn native_paraphrase_acquisition_derives_source_trees_and_learns_compositional_request_wrappers(){
    let base=model();
    let goal=|predicate:&str,target:&str|json!({"act":"goal","atoms":[atom(predicate,json!(["control",target]),false)]});
    let pair=|id:&str,inner:&str,outer:&str,meaning:Value,partition:&str|json!({"id":id,"sourceWork":format!("paraphrase:work/{id}"),"innerSource":format!("paraphrase:inner/{id}"),"outerSource":format!("paraphrase:outer/{id}"),"confirmationSource":format!("paraphrase:confirmed/{id}"),
        "innerText":inner,"outerText":outer,"verifiedMeaning":meaning,"partition":partition,"language":"en"});
    let mut request=json!({"operation":"cognition.language.derive_paraphrase_observations","model":base,"pairs":[
        pair("fit-use","Use Nexus.","Please use Nexus.",goal("use","nexus"),"fit"),
        pair("fit-preserve","Preserve source.","Please preserve source.",goal("preserve","source"),"fit"),
        pair("fit-read","Read Knowledge.","Please read Knowledge.",goal("read","knowledge"),"fit"),
        pair("held-use","Use Knowledge.","Please use Knowledge.",goal("use","knowledge"),"selection")],"grant":{"work":2048,"memoryBytes":256<<20}});
    request["pairs"][0].as_object_mut().unwrap().remove("verifiedMeaning");request["pairs"][0]["confirmedEquivalent"]=json!(true);
    let mut derived=Value::Null;
    for _ in 0..100{let result=dispatch(request.clone()).unwrap();if result["complete"]==true{derived=result;break;}request["checkpoint"]=result["checkpoint"].clone();}
    assert_eq!(derived["state"],"derived","{derived}");assert_eq!(derived["observations"].as_array().unwrap().len(),4);
    assert!(derived["derivationReceipts"].as_array().unwrap().iter().all(|row|row["caseVariant"]==true&&row["newWrapperDiscovered"]==true&&row["activationAuthorized"]==false));
    let first=&derived["observations"][0];let nodes=first["tree"]["nodes"].as_array().unwrap();let verb=nodes.iter().find(|row|row["lexeme"]=="en:predicate:use").unwrap();
    assert_eq!(verb["lexicalSpan"],json!([7,10]));assert_eq!(first["tree"]["root"],"derived-wrapper-root");
    let policy=json!({"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.0,
        "grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}});
    let mut integrate=json!({"operation":"cognition.language.integrate","model":base,"paraphrasePairs":request["pairs"],
        "retention":[{"id":"retained-old","sourceRoot":"retention:original-general-language","text":"Control uses Knowledge.","language":"en","meaning":{"act":"assert","atoms":[atom("use",json!(["control","knowledge"]),false)]}}],
        "policy":policy,"grant":{"work":20000,"memoryBytes":256<<20}});
    let mut learned=Value::Null;for _ in 0..100{let result=dispatch(integrate.clone()).unwrap();if result["complete"]==true{learned=result;break;}integrate["checkpoint"]=result["checkpoint"].clone();}
    assert_eq!(learned["state"],"integrated-within-observations","{}",json!({"state":learned["state"],"reason":learned["reason"],"fragmentSelection":learned["fragmentSelection"],"fragmentSurfaceSelection":learned["fragmentSurfaceSelection"],"mergedSelection":learned["mergedSelection"]}));
    assert_eq!(learned["activationAuthorized"],false);assert_eq!(learned["automaticallyDerivedAnnotations"],true);
    let known=dispatch(json!({"operation":"cognition.language.parse","model":base,"text":"Please use Knowledge.","language":"en","grant":{"work":20000,"memoryBytes":256<<20}})).unwrap();
    assert_eq!(known["state"],"unresolved");
    let held=dispatch(json!({"operation":"cognition.language.parse","model":learned["model"],"text":"Please use Knowledge.","language":"en","grant":{"work":20000,"memoryBytes":256<<20}})).unwrap();
    assert_eq!(held["state"],"understood","{held}");assert_eq!(held["interpretations"][0]["meaning"],goal("use","knowledge"));assert_eq!(held["interpretations"][0]["surfaceReplayed"],true);
}

#[test]
fn native_paraphrase_acquisition_learns_reordered_semantic_roles_without_invented_annotations(){
    let base=model();
    let goal=|predicate:&str,target:&str|json!({"act":"goal","atoms":[atom(predicate,json!(["control",target]),false)]});
    let pair=|id:&str,inner:&str,outer:&str,meaning:Value,partition:&str|json!({"id":id,"sourceWork":format!("paraphrase:work/{id}"),"innerSource":format!("paraphrase:inner/{id}"),"outerSource":format!("paraphrase:outer/{id}"),"confirmationSource":format!("paraphrase:confirmed/{id}"),
        "innerText":inner,"outerText":outer,"verifiedMeaning":meaning,"partition":partition,"language":"en"});
    let mut request=json!({"operation":"cognition.language.derive_paraphrase_observations","model":base,"pairs":[
        pair("fit-use","Use Nexus.","Nexus: use it.",goal("use","nexus"),"fit"),
        pair("fit-preserve","Preserve source.","source: preserve it.",goal("preserve","source"),"fit"),
        pair("fit-read","Read Knowledge.","Knowledge: read it.",goal("read","knowledge"),"fit"),
        pair("held-use","Use Knowledge.","Knowledge: use it.",goal("use","knowledge"),"selection")],"grant":{"work":2048,"memoryBytes":256<<20}});
    request["pairs"][0].as_object_mut().unwrap().remove("verifiedMeaning");request["pairs"][0]["confirmedEquivalent"]=json!(true);
    let mut derived=Value::Null;
    for _ in 0..100{let result=dispatch(request.clone()).unwrap();if result["complete"]==true{derived=result;break;}request["checkpoint"]=result["checkpoint"].clone();}
    assert_eq!(derived["state"],"derived","{derived}");assert_eq!(derived["observations"].as_array().unwrap().len(),4);
    assert!(derived["derivationReceipts"].as_array().unwrap().iter().all(|row|row["alignmentMode"]=="root-role-rearrangement"&&row["newWrapperDiscovered"]==false&&row["activationAuthorized"]==false));
    let first=&derived["observations"][0];let nodes=first["tree"]["nodes"].as_array().unwrap();let verb=nodes.iter().find(|row|row["lexeme"]=="en:predicate:use").unwrap();
    assert_eq!(verb["lexicalSpan"],json!([7,10]));assert_ne!(first["tree"]["root"],"derived-wrapper-root");
    let policy=json!({"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.0,
        "grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}});
    let mut integrate=json!({"operation":"cognition.language.integrate","model":base,"paraphrasePairs":request["pairs"],
        "retention":[{"id":"retained-old","sourceRoot":"retention:original-general-language","text":"Control uses Knowledge.","language":"en","meaning":{"act":"assert","atoms":[atom("use",json!(["control","knowledge"]),false)]}}],
        "policy":policy,"grant":{"work":20000,"memoryBytes":256<<20}});
    let mut learned=Value::Null;for _ in 0..100{let result=dispatch(integrate.clone()).unwrap();if result["complete"]==true{learned=result;break;}integrate["checkpoint"]=result["checkpoint"].clone();}
    assert_eq!(learned["state"],"integrated-within-observations","{}",json!({"state":learned["state"],"reason":learned["reason"],"fragmentSelection":learned["fragmentSelection"],"fragmentSurfaceSelection":learned["fragmentSurfaceSelection"],"mergedSelection":learned["mergedSelection"]}));
    assert_eq!(learned["activationAuthorized"],false);assert_eq!(learned["automaticallyDerivedAnnotations"],true);
    let known=dispatch(json!({"operation":"cognition.language.parse","model":base,"text":"Knowledge: use it.","language":"en","grant":{"work":20000,"memoryBytes":256<<20}})).unwrap();
    assert_eq!(known["state"],"unresolved");
    let held=dispatch(json!({"operation":"cognition.language.parse","model":learned["model"],"text":"Knowledge: use it.","language":"en","grant":{"work":20000,"memoryBytes":256<<20}})).unwrap();
    assert_eq!(held["state"],"understood","{held}");assert_eq!(held["interpretations"][0]["meaning"],goal("use","knowledge"));assert_eq!(held["interpretations"][0]["surfaceReplayed"],true);
}

#[test]
fn native_paraphrase_acquisition_learns_new_lexical_forms_from_owner_confirmed_meaning(){
    let base=model();
    let goal=|predicate:&str,target:&str|json!({"act":"goal","atoms":[atom(predicate,json!(["control",target]),false)]});
    let pair=|id:&str,inner:&str,outer:&str,meaning:Value,partition:&str|json!({"id":id,"sourceWork":format!("paraphrase:work/{id}"),"innerSource":format!("paraphrase:inner/{id}"),"outerSource":format!("paraphrase:outer/{id}"),"confirmationSource":format!("paraphrase:confirmed/{id}"),
        "innerText":inner,"outerText":outer,"verifiedMeaning":meaning,"partition":partition,"language":"en"});
    let mut request=json!({"operation":"cognition.language.derive_paraphrase_observations","model":base,"pairs":[
        pair("fit-use","Use Nexus.","Utilize Nexus.",goal("use","nexus"),"fit"),
        pair("fit-preserve","Use source.","Utilize source.",goal("use","source"),"fit"),
        pair("fit-read","Read Knowledge.","Inspect Knowledge.",goal("read","knowledge"),"fit"),
        pair("held-use","Use Knowledge.","Utilize Knowledge.",goal("use","knowledge"),"selection")],"grant":{"work":2048,"memoryBytes":256<<20}});
    request["pairs"][0].as_object_mut().unwrap().remove("verifiedMeaning");request["pairs"][0]["confirmedEquivalent"]=json!(true);
    let mut derived=Value::Null;
    for _ in 0..100{let result=dispatch(request.clone()).unwrap();if result["complete"]==true{derived=result;break;}request["checkpoint"]=result["checkpoint"].clone();}
    assert_eq!(derived["state"],"derived","{derived}");assert_eq!(derived["observations"].as_array().unwrap().len(),4);
    assert!(derived["derivationReceipts"].as_array().unwrap().iter().all(|row|row["alignmentMode"]=="single-lexical-replacement"&&row["newWrapperDiscovered"]==false&&row["activationAuthorized"]==false));
    let first=&derived["observations"][0];let nodes=first["tree"]["nodes"].as_array().unwrap();let verb=nodes.iter().find(|row|row["lexeme"]=="en:predicate:use").unwrap();
    assert_eq!(verb["lexicalSpan"],json!([0,7]));assert_ne!(first["tree"]["root"],"derived-wrapper-root");
    let policy=json!({"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.0,
        "grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}});
    let mut integrate=json!({"operation":"cognition.language.integrate","model":base,"paraphrasePairs":request["pairs"],
        "retention":[{"id":"retained-old","sourceRoot":"retention:original-general-language","text":"Control uses Knowledge.","language":"en","meaning":{"act":"assert","atoms":[atom("use",json!(["control","knowledge"]),false)]}}],
        "policy":policy,"grant":{"work":20000,"memoryBytes":256<<20}});
    let mut learned=Value::Null;for _ in 0..100{let result=dispatch(integrate.clone()).unwrap();if result["complete"]==true{learned=result;break;}integrate["checkpoint"]=result["checkpoint"].clone();}
    assert_eq!(learned["state"],"integrated-within-observations","{}",json!({"state":learned["state"],"reason":learned["reason"],"fragmentSelection":learned["fragmentSelection"],"fragmentSurfaceSelection":learned["fragmentSurfaceSelection"],"mergedSelection":learned["mergedSelection"]}));
    assert_eq!(learned["activationAuthorized"],false);assert_eq!(learned["automaticallyDerivedAnnotations"],true);
    let known=dispatch(json!({"operation":"cognition.language.parse","model":base,"text":"Utilize Knowledge.","language":"en","grant":{"work":20000,"memoryBytes":256<<20}})).unwrap();
    assert_eq!(known["state"],"unresolved");
    let held=dispatch(json!({"operation":"cognition.language.parse","model":learned["model"],"text":"Utilize Knowledge.","language":"en","grant":{"work":20000,"memoryBytes":256<<20}})).unwrap();
    assert_eq!(held["state"],"understood","{held}");assert_eq!(held["interpretations"][0]["meaning"],goal("use","knowledge"));assert_eq!(held["interpretations"][0]["surfaceReplayed"],true);
}
#[test]
fn ordinary_conversation_confirms_source_pairs_and_assesses_local_wording_without_activation(){
    let source=|n:u64|format!("utterance:{n:064x}");
    let mut previous=Value::Null;let mut turn=0u64;
    let mut ask=|text:&str,prior:&Value|{turn+=1;let mut q=request(text,&source(turn));if prior.is_object(){for k in ["knowledge","discourse","nativeLearning"]{q[k]=prior["context"][k].clone();}}finish(q,20000)};
    previous=ask("Control uses Knowledge.",&previous);
    assert_eq!(previous["context"]["nativeLearning"]["paraphrase"]["retention"]["text"],"Control uses Knowledge.");
    for (unknown,known) in [("Utilize Nexus.","Use Nexus."),("Utilize source.","Use source."),("Inspect Knowledge.","Read Knowledge."),("Utilize Knowledge.","Use Knowledge.")]{
        previous=ask(unknown,&previous);assert!(previous["meaning"].is_null(),"{}",brief(&previous));
        previous=ask(known,&previous);let offer=&previous["paraphraseFeedbackOffer"];
        assert_eq!(offer["earlierText"],unknown,"{}",brief(&previous));assert_eq!(offer["verifiedText"],known);assert_eq!(offer["confirmedEquivalent"],false);
        assert!(previous["context"]["sourceDependencies"].as_array().unwrap().contains(&offer["earlierSource"]));
        previous=ask("remember equivalent wording",&previous);assert_eq!(previous["paraphraseFeedback"]["candidateActivationAuthorized"],false,"{}",brief(&previous));
    }
    assert_eq!(previous["paraphraseFeedback"]["state"],"candidate-assessed","{}",brief(&previous));
    assert_ne!(previous["paraphraseFeedback"]["candidateRevision"],model()["revision"]);assert_eq!(previous["context"]["modelRevision"],model()["revision"]);
    assert_eq!(previous["context"]["nativeLearning"]["paraphrase"]["pairs"].as_array().unwrap().len(),4);
    let candidate_revision=previous["paraphraseFeedback"]["candidateRevision"].clone();
    let held=ask("Utilize Control.",&previous);
    assert_eq!(held["answers"]["status"],"paraphrase-goal-confirmation","{}",brief(&held));assert!(held["meaning"].is_null());assert_eq!(held["grounding"]["worldEffectsExecuted"],false);
    let confirmed=ask("confirm learned meaning",&held);
    assert_eq!(confirmed["meaning"]["act"],"goal","{}",brief(&confirmed));assert_eq!(confirmed["meaning"]["atoms"][0],atom("use",json!(["control","control"]),false));assert_eq!(confirmed["grounding"]["worldEffectsExecuted"],false);
    assert_eq!(confirmed["context"]["nativeLearning"]["paraphrase"]["candidate"]["revision"],candidate_revision);assert_eq!(confirmed["context"]["modelRevision"],model()["revision"]);
}
#[test]
fn native_paraphrase_acquisition_separately_confirmed_combination_tests_transfer_without_entering_fit(){
    let base=model();let meaning=|predicate:&str,target:&str|json!({"act":"goal","atoms":[atom(predicate,json!(["control",target]),false)]});
    let pair=|id:&str,inner:&str,outer:&str,meaning:Value,partition:&str|json!({"id":id,"sourceWork":format!("transfer:work/{id}"),"innerSource":format!("transfer:inner/{id}"),"outerSource":format!("transfer:outer/{id}"),"confirmationSource":format!("transfer:confirmed/{id}"),"innerText":inner,"outerText":outer,"verifiedMeaning":meaning,"partition":partition,"language":"en"});
    let pairs=json!([
        pair("fit-order-use","Use Nexus.","Nexus: use it.",meaning("use","nexus"),"fit"),
        pair("fit-order-preserve","Preserve source.","source: preserve it.",meaning("preserve","source"),"fit"),
        pair("fit-order-read","Read Knowledge.","Knowledge: read it.",meaning("read","knowledge"),"fit"),
        pair("fit-word-use","Use Nexus.","Utilize Nexus.",meaning("use","nexus"),"fit"),
        pair("fit-word-source","Use source.","utilize source.",meaning("use","source"),"fit"),
        pair("held-order-use","Use Knowledge.","Knowledge: use it.",meaning("use","knowledge"),"selection"),
        pair("held-combination","Use Knowledge.","Knowledge: utilize it.",meaning("use","knowledge"),"evaluation")]);
    let retention=json!([{"id":"retention","sourceRoot":"transfer:retention","text":"Control uses Knowledge.","language":"en","meaning":{"act":"assert","atoms":[atom("use",json!(["control","knowledge"]),false)]}}]);
    let policy=json!({"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.0,"grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}});
    let mut request=json!({"operation":"cognition.language.integrate","model":base,"paraphrasePairs":pairs,"retention":retention,"policy":policy,"grant":{"work":20000,"memoryBytes":256<<20}});
    let mut learned=Value::Null;for _ in 0..100{let result=dispatch(request.clone()).unwrap();if result["complete"]==true{learned=result;break;}request["checkpoint"]=result["checkpoint"].clone();}
    assert_eq!(learned["state"],"integrated-within-observations","{}",json!({"state":learned["state"],"reason":learned["reason"],"transfer":learned["transferResults"],"fragment":learned["fragmentSelection"],"surface":learned["fragmentSurfaceSelectionState"]}));
    assert_eq!(learned["independentSelectionPassed"],true);assert_eq!(learned["independentRetentionPassed"],true);assert_eq!(learned["independentTransferPassed"],true);assert_eq!(learned["transferResults"][0]["exact"],true);assert_eq!(learned["transferResults"][0]["usedForFitting"],false);assert_eq!(learned["activationAuthorized"],false);
    let receipt=learned["paraphraseDerivationReceipts"].as_array().unwrap().iter().find(|r|r["id"]=="held-combination").unwrap();assert_eq!(receipt["alignmentMode"],"independent-meaning-only");assert_eq!(receipt["usedForFitting"],false);
    assert!(!learned["model"]["sourceWorks"].as_array().unwrap().contains(&json!("transfer:work/held-combination")));
}
#[test]
fn native_paraphrase_acquisition_confirms_multiple_lexical_expressions_without_role_reassignment(){
    let base=model();let meaning=|predicate:&str,left:&str,right:&str|json!({"act":"assert","atoms":[atom(predicate,json!([left,right]),false)]});
    let pair=|id:&str,inner:&str,outer:&str,meaning:Value,partition:&str|json!({"id":id,"sourceWork":format!("multiple:work/{id}"),"innerSource":format!("multiple:inner/{id}"),"outerSource":format!("multiple:outer/{id}"),"confirmationSource":format!("multiple:confirmed/{id}"),"innerText":inner,"outerText":outer,"verifiedMeaning":meaning,"partition":partition,"language":"en"});
    let pairs=json!([
        pair("fit-use","Control uses Nexus.","Coordinator utilizes Nexus.",meaning("use","control","nexus"),"fit"),
        pair("fit-read","Control reads source.","Coordinator inspects source.",meaning("read","control","source"),"fit"),
        pair("fit-preserve","Nexus preserves Knowledge.","Nexus retains Knowledge.",meaning("preserve","nexus","knowledge"),"fit"),
        pair("held-use","Control uses Knowledge.","Coordinator utilizes Knowledge.",meaning("use","control","knowledge"),"selection")]);
    let policy=json!({"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.0,"grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}});
    let mut request=json!({"operation":"cognition.language.integrate","model":base,"paraphrasePairs":pairs,"retention":[{"id":"retained","sourceRoot":"multiple:original-retention","text":"Nexus preserves source.","language":"en","meaning":meaning("preserve","nexus","source")}],"policy":policy,"grant":{"work":20000,"memoryBytes":256<<20}});
    let mut learned=Value::Null;for _ in 0..100{let result=dispatch(request.clone()).unwrap();if result["complete"]==true{learned=result;break;}request["checkpoint"]=result["checkpoint"].clone();}
    assert_eq!(learned["state"],"integrated-within-observations","{}",json!({"reason":learned["reason"],"fragment":learned["fragmentSelection"],"surface":learned["fragmentSurfaceSelectionState"]}));
    assert_eq!(learned["paraphraseDerivationReceipts"][0]["alignmentMode"],"multiple-lexical-replacements");assert_eq!(learned["paraphraseDerivationReceipts"][0]["lexicalWitnesses"].as_array().unwrap().len(),2);
    assert_eq!(learned["independentSelectionPassed"],true);assert_eq!(learned["independentRetentionPassed"],true);assert_eq!(learned["activationAuthorized"],false);
    let held=dispatch(json!({"operation":"cognition.language.parse","model":learned["model"],"text":"Coordinator utilizes Knowledge.","language":"en","grant":{"work":20000,"memoryBytes":256<<20}})).unwrap();
    assert_eq!(held["state"],"understood","{held}");assert_eq!(held["interpretations"][0]["meaning"],meaning("use","control","knowledge"));
}
