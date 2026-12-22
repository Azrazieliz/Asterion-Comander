//! Independently asserted compositions are withheld from fit data. These are
//! mechanism regressions, not a claim of unrestricted natural-language ability.
// These regression requests are owned and persisted by the controlled host.
// Client continuation authority is exercised separately at the public boundary.
use control_intelligence::dispatch_host as dispatch;
use serde_json::{json,Value};

fn atom(predicate:&str,subject:&str,object:&str,negative:bool)->Value{
    json!({"predicate":predicate,"arguments":[subject,object],"negative":negative})
}
fn example(id:&str,language:&str,subject:(&str,&str),verb:(&str,&str),object:(&str,&str),negative:bool,partition:&str)->Value{
    let(s,sm)=subject;let(v,vm)=verb;let(o,om)=object;
    let(before,after)=match(language,negative){("en",true)=>(" does not "," "),("fr",true) if v.starts_with('u')=>(" n'"," pas "),("fr",true)=>(" ne "," pas "),_=>(" "," ")};
    let body=format!("{s}{before}{v}{after}{o}");let literal=format!("{body}.");
    let vs=s.chars().count()+before.chars().count();let ve=vs+v.chars().count();let os=ve+after.chars().count();let end=body.chars().count();
    let features=json!({"language":language,"number":"singular"});
    let vf=json!({"language":language,"number":"singular","polarity":if negative{"negative"}else{"positive"},"onset":if v.starts_with('u'){"vowel"}else{"consonant"}});
    let meaning=atom(vm,sm,om,negative);
    json!({"id":id,"sourceWork":format!("development-fixture:{id}"),"sourceRoots":[format!("development-original:{id}")],"partition":partition,"language":language,
        "text":literal,"events":[],"tree":{"root":"sentence","nodes":[
            {"id":"subject","category":"entity","features":features,"children":[],"lexeme":format!("{language}:entity:{sm}"),"lemma":s,"language":language,"lexicalFeatures":features,"lexicalSpan":[0,s.chars().count()],"spans":[[0,s.chars().count()]],"meaning":sm,"lexicalMeaning":sm},
            {"id":"object","category":"entity","features":features,"children":[],"lexeme":format!("{language}:entity:{om}"),"lemma":o,"language":language,"lexicalFeatures":features,"lexicalSpan":[os,end],"spans":[[os,end]],"meaning":om,"lexicalMeaning":om},
            {"id":"proposition","category":"proposition","features":vf,"children":[{"role":"subject","id":"subject"},{"role":"object","id":"object"}],"lexeme":format!("{language}:predicate:{vm}"),"lemma":vm,"language":language,"lexicalFeatures":vf,"lexicalSpan":[vs,ve],"spans":[[0,end]],"meaning":meaning,"lexicalMeaning":vm},
            {"id":"sentence","category":"utterance","features":features,"children":[{"role":"content","id":"proposition"}],"lexeme":null,"spans":[[0,end+1]],"meaning":meaning}
        ]}})
}
fn policy(count:usize)->Value{json!({"maximumObservations":count+20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":200,"maximumLexemes":200,"costScale":1000,"minimumSelectionExactFraction":1.,
    "grammarLimits":{"maximumNodes":512,"maximumStatesPerNode":1000,"maximumCombinations":1000000,"maximumSegments":8,"maximumTextBytes":65536}})}
fn fixture()->Vec<Value>{vec![
    example("en-one","en",("Control","control"),("uses","use"),("Nexus","nexus"),false,"fit"),
    example("en-two","en",("Artoria","artoria"),("reads","read"),("Knowledge","knowledge"),false,"fit"),
    example("en-three","en",("Control","control"),("use","use"),("Nexus","nexus"),true,"fit"),
    example("en-four","en",("Artoria","artoria"),("read","read"),("Knowledge","knowledge"),true,"fit"),
    example("fr-one","fr",("Control","control"),("utilise","use"),("Nexus","nexus"),false,"fit"),
    example("fr-two","fr",("Artoria","artoria"),("lit","read"),("Knowledge","knowledge"),false,"fit"),
    example("fr-three","fr",("Control","control"),("utilise","use"),("Nexus","nexus"),true,"fit"),
    example("fr-four","fr",("Artoria","artoria"),("lit","read"),("Knowledge","knowledge"),true,"fit"),
    example("en-held","en",("Control","control"),("reads","read"),("Knowledge","knowledge"),false,"selection"),
    example("fr-held","fr",("Artoria","artoria"),("utilise","use"),("Nexus","nexus"),false,"selection")
]}
fn acquire(rows:Vec<Value>)->Value{
    let result=dispatch(json!({"operation":"cognition.language.acquire","policy":policy(rows.len()),"observations":rows})).unwrap();
    assert_eq!(result["state"],"fitted","{result}");
    for row in result["semanticSelection"].as_array().unwrap(){assert_eq!(row["exact"],true,"{row}");}
    assert_eq!(result["selectionParametersUpdated"],false);result["model"].clone()
}
fn parse(model:&Value,text:&str,language:&str)->Value{
    dispatch(json!({"operation":"cognition.language.parse","model":model,"text":text,"language":language})).unwrap()
}

#[test]
fn grounded_acquisition_generalizes_roles_negation_and_bilingual_meaning(){
    let model=acquire(fixture());
    for(language,uses,reads,negative_use,negative_read)in[("en","uses","reads","does not use","does not read"),("fr","utilise","lit","n'utilise pas","ne lit pas")]{
        for(subject,sm)in[("Control","control"),("Artoria","artoria"),("Nexus","nexus")]{
            for(object,om)in[("Knowledge","knowledge"),("Nexus","nexus"),("Artoria","artoria")]{
                for(verb,predicate,negative)in[(uses,"use",false),(reads,"read",false),(negative_use,"use",true),(negative_read,"read",true)]{
                    let text=format!("{subject} {verb} {object}.");let result=parse(&model,&text,language);
                    assert_eq!(result["state"],"understood","{text}: {result}");
                    assert_eq!(result["interpretations"][0]["meaning"],atom(predicate,sm,om,negative),"{text}");
                    assert_eq!(result["interpretations"][0]["surfaceReplayed"],true);
                }
            }
        }
    }
    assert_eq!(parse(&model,"Control repairs Nexus.","en")["state"],"unresolved");
    assert_eq!(parse(&model,"Nexus uses.","en")["state"],"unresolved");
}

#[test]
fn native_surface_proof_replays_the_selected_acquired_form_without_canonical_substitution(){
    let mut rows=fixture();
    // Both witnessed forms carry the same lexical features and meaning. The
    // canonical surface selection is independent of the two new parse inputs.
    rows.retain(|row|row["id"]!="en-held");
    rows.push(example("form-upper-fit","en",("Control","control"),("READS","read"),("Nexus","nexus"),false,"fit"));
    rows.push(example("form-upper-selection","en",("Control","control"),("READS","read"),("Knowledge","knowledge"),false,"selection"));
    let model=acquire(rows);let before=model.clone();
    for form in ["reads","READS"]{
        let surface=format!("Nexus {form} Artoria.");let result=parse(&model,&surface,"en");
        assert_eq!(result["state"],"understood","{surface}: {result}");
        let interpretation=&result["interpretations"][0];
        assert_eq!(interpretation["meaning"],atom("read","nexus","artoria",false));
        assert_eq!(interpretation["surfaceReplayed"],true);
        assert!(interpretation["lexicalFormReplay"].as_array().unwrap().iter().any(|row|row["surface"]==form));
        assert!(interpretation["tree"]["nodes"].as_array().unwrap().iter().any(|row|row["controlLexicalForm"]["text"]==form));
        let reference=dispatch(json!({"operation":"cognition.language.parse","model":model,"text":surface,"language":"en","referenceFullProofGrammar":true})).unwrap();
        assert_eq!(reference["state"],result["state"]);
        assert_eq!(reference["interpretations"][0]["meaning"],interpretation["meaning"]);
        assert_eq!(reference["interpretations"][0]["lexicalFormReplay"],interpretation["lexicalFormReplay"]);
        assert!(interpretation["nativeAdmission"]["observedWork"].as_u64().unwrap()<reference["interpretations"][0]["nativeAdmission"]["observedWork"].as_u64().unwrap());
        assert_eq!(interpretation["proofGrammarView"]["scope"],"exact-verified-tree-dependencies");
    }
    assert_eq!(model,before,"surface proof must leave the acquired model untouched");
    assert_eq!(parse(&model,"Nexus ReAdS Artoria.","en")["state"],"unresolved");
}

#[test]
fn generation_preserves_other_derivations_when_a_correspondence_needs_extra_features(){
    let mut formal=example("form-register-fit","en",("Control","control"),("uses","use"),("Nexus","nexus"),false,"fit");
    formal["tree"]["nodes"][2]["features"]["register"]=json!("formal");
    let mut rows=vec![formal];rows.extend(fixture());let model=acquire(rows);
    let meaning=atom("use","nexus","artoria",false);
    let generated=dispatch(json!({"operation":"cognition.language.realize","model":model,"meaning":meaning,"language":"en"})).unwrap();
    assert_eq!(generated["state"],"realized","{generated}");
    assert_eq!(generated["text"],"Nexus uses Artoria.");
    assert_eq!(generated["meaning"],meaning);
}

#[test]
fn semantic_generation_and_translation_use_actual_acquired_grammar(){
    let model=acquire(fixture());let meaning=atom("read","nexus","artoria",true);
    let generated=dispatch(json!({"operation":"cognition.language.realize","model":model,"meaning":meaning,"language":"en"})).unwrap();
    assert_eq!(generated["state"],"realized","{generated}");assert_eq!(generated["text"],"Nexus does not read Artoria.");
    let translated=dispatch(json!({"operation":"cognition.language.translate","model":model,"text":"Nexus does not read Artoria.","language":"en","targetLanguage":"fr"})).unwrap();
    assert_eq!(translated["state"],"realized","{translated}");assert_eq!(translated["translation"]["text"],"Nexus ne lit pas Artoria.");
    assert_eq!(translated["translation"]["meaning"],meaning);
}

#[test]
fn unknown_words_become_usable_only_after_new_grounded_lexical_evidence(){
    let model=acquire(fixture());assert_eq!(parse(&model,"Nova repairs Nexus.","en")["state"],"unresolved");
    let observations=json!([
        {"sourceWork":"engineering-notes-a","sourceRoots":["engineering-original-a"],"text":"Nova repairs a component.","lexicalSpan":[0,4],"lexeme":"en:entity:nova","lemma":"Nova","category":"entity","language":"en","features":{"language":"en","number":"singular"},"meaning":"nova"},
        {"sourceWork":"engineering-notes-b","sourceRoots":["engineering-original-b"],"text":"Nova repairs a component.","lexicalSpan":[5,12],"lexeme":"en:predicate:repair","lemma":"repair","category":"proposition","language":"en","features":{"language":"en","number":"singular","polarity":"positive","onset":"consonant"},"meaning":"repair"}
    ]);
    let extended=dispatch(json!({"operation":"cognition.language.extend_lexicon","model":model,"observations":observations})).unwrap();
    assert_ne!(extended["model"]["revision"],model["revision"]);
    let result=parse(&extended["model"],"Nova repairs Nexus.","en");
    assert_eq!(result["state"],"understood","{result}");assert_eq!(result["interpretations"][0]["meaning"],atom("repair","nova","nexus",false));
    assert_eq!(parse(&extended["model"],"Control reads Knowledge.","en")["state"],"understood");
}

#[test]
fn physical_parse_grants_resume_real_agenda_and_reject_changed_evidence(){
    let model=acquire(fixture());let mut request=json!({"operation":"cognition.language.parse","model":model,"text":"Artoria does not use Knowledge.","language":"en","grant":{"work":17,"memoryBytes":67108864}});
    let mut previous=0;let mut calls=0;
    loop{
        let reply=dispatch(request.clone()).unwrap();let total=reply["progress"]["totalWork"].as_u64().unwrap();
        assert!(total>previous);assert!(total-previous<=17);previous=total;calls+=1;
        if reply["state"]!="suspended"{assert_eq!(reply["state"],"understood","{reply}");assert_eq!(reply["interpretations"][0]["meaning"],atom("use","artoria","knowledge",true));break;}
        request["checkpoint"]=reply["checkpoint"].clone();
        if calls==1{
            let mut changed=request.clone();changed["text"]=json!("Control uses Nexus.");assert!(dispatch(changed).is_err());
            let mut corrupted=request.clone();corrupted["checkpoint"]["totalWork"]=json!(900000);assert!(dispatch(corrupted).is_err());
        }
        assert!(calls<1000,"finite regression input should finish; this is a test watchdog, not a native task ceiling");
    }
    assert!(calls>1);
}

#[test]
fn generation_continues_across_small_grants_and_preserves_meaning(){
    let model=acquire(fixture());let meaning=atom("use","artoria","knowledge",false);
    let mut request=json!({"operation":"cognition.language.realize","model":model,"meaning":meaning,"language":"fr","grant":{"work":7,"memoryBytes":67108864}});
    let mut last=0;
    for _ in 0..1000{
        let reply=dispatch(request.clone()).unwrap();let work=reply["progress"]["totalWork"].as_u64().unwrap();assert!(work>last);last=work;
        if reply["state"]!="suspended"{assert_eq!(reply["state"],"realized","{reply}");assert_eq!(reply["text"],"Artoria utilise Knowledge.");return;}
        request["generationCheckpoint"]=reply["generationCheckpoint"].clone();
    }
    panic!("finite generation regression did not finish");
}

#[test]
fn production_bootstrap_learns_speech_acts_with_source_pins(){
    let acquired=dispatch(json!({"operation":"cognition.language.bootstrap","includeObservations":true})).unwrap();
    let model=&acquired["model"];
    assert_eq!(acquired["worldFactsAsserted"],false);
    assert!(acquired["observations"].as_array().unwrap().iter().any(|o|o["surfaceProvenance"]=="exact-original-excerpt"));
    for(text,lang,act,expected)in[
        ("Control uses Knowledge.","en","assert",atom("use","control","knowledge",false)),
        ("Does Nexus preserve source?","en","query",atom("preserve","nexus","source",false)),
        ("Quels objets conserve Astra ?","fr","query",json!({"predicate":"store","arguments":["astra",{"var":"object"}],"negative":false})),
        ("What does Control use?","en","query",json!({"predicate":"use","arguments":["control",{"var":"object"}],"negative":false})),
        ("Use Nexus.","en","goal",atom("use","control","nexus",false)),
    ]{
        let parsed=parse(model,text,lang);assert_eq!(parsed["state"],"understood","{text}: {parsed}");
        assert_eq!(parsed["interpretations"][0]["meaning"],json!({"act":act,"atoms":[expected]}));
    }
    let reply=dispatch(json!({"operation":"cognition.language.realize","model":model,"language":"en","meaning":{"act":"assert","atoms":[atom("preserve","control","source",false)]}})).unwrap();
    assert_eq!(reply["state"],"realized","{reply}");assert_eq!(reply["text"],"Control preserves source.");
}

#[test]
fn final_native_verification_is_resumable_and_finished_semantics_are_replayed(){
    let model=acquire(fixture());let text="Control does not read Artoria.";
    let tiny=json!({"work":1,"read_bytes":67108864,"output_bytes":16777216,"memory_bytes":268435456,"depth":128,"branches":100000});
    let mut parse_request=json!({"operation":"cognition.language.parse","model":model,"text":text,"language":"en","limits":tiny});
    let pending=dispatch(parse_request.clone()).unwrap();assert_eq!(pending["state"],"suspended","{pending}");assert_eq!(pending["suspension"],"native-verification-resource");
    parse_request["grant"]=json!({"work":100000,"primitiveWork":1000000,"memoryBytes":67108864});parse_request["checkpoint"]=pending["checkpoint"].clone();
    let understood=dispatch(parse_request).unwrap();assert_eq!(understood["state"],"understood","{understood}");
    let admission=&understood["interpretations"][0]["nativeAdmission"];assert_eq!(admission["work"],1000000);
    assert_eq!(admission["memoryBytes"].as_u64().unwrap()+admission["retainedEstimateBytes"].as_u64().unwrap(),67108864);
    assert_eq!(admission["outputBytes"],admission["memoryBytes"]);
    let mut tree=understood["interpretations"][0]["tree"].clone();
    let verified=dispatch(json!({"operation":"cognition.language.verify_tree","model":model,"tree":tree})).unwrap();
    assert_eq!(verified["meaning"],atom("read","control","artoria",true));
    tree["nodes"][0]["controlLexicalMeaning"]=json!("invented-identity");
    assert!(dispatch(json!({"operation":"cognition.language.verify_tree","model":model,"tree":tree})).is_err());
    let mut generate=json!({"operation":"cognition.language.realize","model":model,"meaning":atom("use","nexus","knowledge",false),"language":"en","limits":tiny});
    let pending=dispatch(generate.clone()).unwrap();assert_eq!(pending["state"],"suspended","{pending}");assert_eq!(pending["suspension"],"native-realization-resource");
    generate["grant"]=json!({"work":100000,"primitiveWork":1000000,"memoryBytes":67108864});generate["generationCheckpoint"]=pending["generationCheckpoint"].clone();
    let realized=dispatch(generate).unwrap();assert_eq!(realized["state"],"realized","{realized}");assert_eq!(realized["text"],"Nexus uses Knowledge.");
}

#[test]
fn polysemy_is_preserved_and_source_deletion_removes_derived_linguistic_state(){
    let model=acquire(fixture());
    let extended=dispatch(json!({"operation":"cognition.language.extend_lexicon","model":model,"observations":[{
        "sourceWork":"conversation-new-sense","sourceRoots":["conversation-original-new-sense"],"text":"Knowledge refers to the project here.","lexicalSpan":[0,9],
        "lexeme":"en:entity:knowledge","lemma":"Knowledge","category":"entity","language":"en","features":{"language":"en","number":"singular"},"meaning":"knowledge-project"
    }]})).unwrap();
    let parsed=parse(&extended["model"],"Control reads Knowledge.","en");assert_eq!(parsed["state"],"ambiguous","{parsed}");assert_eq!(parsed["interpretations"].as_array().unwrap().len(),2);
    let unrelated=dispatch(json!({"operation":"cognition.language.retract","model":extended["model"],"removeSources":["unrelated-source"]})).unwrap();assert_eq!(unrelated["state"],"unchanged");
    let deleted=dispatch(json!({"operation":"cognition.language.retract","model":extended["model"],"removeSources":["conversation-new-sense"]})).unwrap();
    assert_eq!(deleted["state"],"needs-reacquisition");assert!(deleted["model"].is_null());assert_eq!(deleted["derivedLexiconRetained"],false);
    assert!(!deleted.to_string().contains("knowledge-project"));
}

fn conjunction(id:&str,left:Value,right:Value)->Value{
    let l=left["text"].as_str().unwrap();let r=right["text"].as_str().unwrap();let literal=format!("Both ({l}) and ({r}).");
    let mut nodes=Vec::<Value>::new();let mut roots=Vec::new();let mut meanings=Vec::new();
    for(prefix,row,offset)in[("left",&left,6usize),("right",&right,6+l.chars().count()+7)]{
        let old_nodes=row["tree"]["nodes"].as_array().unwrap();let root=row["tree"]["root"].as_str().unwrap();meanings.push(old_nodes.iter().find(|n|n["id"]==root).unwrap()["meaning"].clone());roots.push(format!("{prefix}-{root}"));
        for old in old_nodes{let mut n=old.clone();n["id"]=json!(format!("{prefix}-{}",old["id"].as_str().unwrap()));
            for edge in n["children"].as_array_mut().unwrap(){edge["id"]=json!(format!("{prefix}-{}",edge["id"].as_str().unwrap()));}
            for span in n["spans"].as_array_mut().unwrap(){span[0]=json!(span[0].as_u64().unwrap()+offset as u64);span[1]=json!(span[1].as_u64().unwrap()+offset as u64);}
            if let Some(span)=n.get_mut("lexicalSpan").and_then(Value::as_array_mut){span[0]=json!(span[0].as_u64().unwrap()+offset as u64);span[1]=json!(span[1].as_u64().unwrap()+offset as u64);}nodes.push(n);
        }
    }
    nodes.push(json!({"id":"both","category":"utterance","features":{"language":"en","number":"singular"},"children":[{"role":"left","id":roots[0]},{"role":"right","id":roots[1]}],"lexeme":null,"spans":[[0,literal.chars().count()]],"meaning":{"all":meanings},"semanticAlignment":{"/all/0":"left","/all/1":"right"}}));
    json!({"id":id,"sourceWork":format!("original-compositional-annotation:{id}"),"sourceRoots":[format!("annotation-bytes:{id}")],"partition":"fit","language":"en","text":literal,"events":[],"tree":{"root":"both","nodes":nodes}})
}
#[test]
fn new_structural_concept_generalizes_recursively_without_a_new_parser_rule(){
    let mut rows=fixture();rows.push(conjunction("structural-concept",rows[0].clone(),rows[1].clone()));let model=acquire(rows);
    let a="Nexus reads Artoria.";let b="Control uses Knowledge.";let c="Artoria does not use Nexus.";
    let text=format!("Both (Both ({a}) and ({b}).) and ({c}).");
    let expected=json!({"all":[{"all":[atom("read","nexus","artoria",false),atom("use","control","knowledge",false)]},atom("use","artoria","nexus",true)]});
    let result=parse(&model,&text,"en");assert_eq!(result["state"],"understood","{result}");assert_eq!(result["interpretations"][0]["meaning"],expected);
    let generated=dispatch(json!({"operation":"cognition.language.realize","model":model,"language":"en","meaning":expected})).unwrap();assert_eq!(generated["state"],"realized","{generated}");assert_eq!(generated["text"],text);
}

#[test]
fn unfamiliar_heldout_words_are_counted_as_misses_and_never_added_to_the_fit(){
    let mut rows=fixture();rows.push(example("strictly-unfamiliar-selection","en",("Nova","nova"),("reads","read"),("Knowledge","knowledge"),false,"selection"));
    let result=dispatch(json!({"operation":"cognition.language.acquire","observations":rows,"policy":policy(11)})).unwrap();
    assert_eq!(result["state"],"unresolved");let selection=result["surfaceSelection"].as_array().unwrap();assert_eq!(selection.len(),3);
    let miss=selection.iter().find(|r|r["observation"]=="strictly-unfamiliar-selection").unwrap();assert_eq!(miss["exactSurface"],false);assert_eq!(miss["result"]["reason"],"unacquired-linguistic-evidence");
    assert!(result["model"]["grammar"]["lexemes"].as_array().unwrap().iter().all(|l|l["id"]!="en:entity:nova"));
    for recipes in result["model"]["ruleMeanings"].as_object().unwrap().values(){for recipe in recipes.as_array().unwrap(){assert!(!recipe["sources"].to_string().contains("strictly-unfamiliar-selection"));}}
    assert_eq!(parse(&result["model"],"Nova reads Knowledge.","en")["state"],"unresolved");
    let deleted=dispatch(json!({"operation":"cognition.language.retract","model":result["model"],"removeSources":["development-fixture:strictly-unfamiliar-selection"]})).unwrap();assert_eq!(deleted["state"],"needs-reacquisition");
    let limited=dispatch(json!({"operation":"cognition.language.acquire","observations":fixture(),"policy":policy(10),"limits":{"work":1,"read_bytes":67108864,"output_bytes":16777216,"memory_bytes":268435456,"depth":128,"branches":100000}}));
    assert!(limited.is_err(),"physical admission failure must not become unsuccessful evidence");
}

#[test]
fn surface_replay_cannot_qualify_an_incorrect_or_unevaluated_meaning(){
    let mut rows=fixture();
    let selected=rows.iter_mut().find(|row|row["partition"]=="selection").unwrap();
    let root=selected["tree"]["root"].clone();
    selected["tree"]["nodes"].as_array_mut().unwrap().iter_mut().find(|node|node["id"]==root).unwrap()["meaning"]=json!({"unacquiredConcept":"different-selection-meaning"});
    let result=dispatch(json!({"operation":"cognition.language.acquire","observations":rows,"policy":policy(10)})).unwrap();
    assert_eq!(result["surfaceSelectionState"],"fitted");assert_eq!(result["state"],"unresolved");
    assert_eq!(result["semanticSelectionExact"],false);assert!(result["semanticSelection"].as_array().unwrap().iter().any(|row|row["exact"]==false));
    let unevaluated=dispatch(json!({"operation":"cognition.language.acquire","observations":fixture(),"policy":policy(10),"evaluateSemanticSelection":false})).unwrap();
    assert_eq!(unevaluated["surfaceSelectionState"],"fitted");assert_eq!(unevaluated["state"],"acquired");assert_eq!(unevaluated["semanticSelectionExact"],false);
}

#[test]
fn no_fitted_verdict_from_an_exact_subset_of_the_requested_meanings(){
    for operation in ["cognition.language.acquire","cognition.language.learn"]{
        for absent in [true,false]{
            let mut rows=fixture();
            // The first selection still parses exactly. The second has a valid
            // surface but no independent meaning to compare against.
            let row=rows.iter_mut().find(|row|row["id"]=="fr-held").unwrap();
            let root=row["tree"]["root"].clone();
            let target=row["tree"]["nodes"].as_array_mut().unwrap().iter_mut()
                .find(|node|node["id"]==root).unwrap().as_object_mut().unwrap();
            if absent{target.remove("meaning");}else{target.insert("meaning".into(),Value::Null);}
            if absent && operation=="cognition.language.acquire"{
                let deferred=dispatch(json!({"operation":operation,"observations":rows,"policy":policy(rows.len()),
                    "evaluateSemanticSelection":false})).unwrap();
                assert_eq!(deferred["state"],"acquired");
                assert_eq!(deferred["semanticSelectionExecuted"],false);
                assert_eq!(deferred["semanticSelectionExact"],false);
                assert_eq!(deferred["generalLanguageQualified"],false);
            }
            let outcome=dispatch(json!({"operation":operation,"observations":rows,"policy":policy(rows.len())}));
            if let Ok(receipt)=&outcome{
                panic!("{operation}: missing target (absent={absent}) produced {} from {} of {} selections",
                    receipt["state"],receipt["semanticSelection"].as_array().unwrap().len(),
                    receipt["surfaceSelection"].as_array().unwrap().len());
            }
            assert!(outcome.unwrap_err().starts_with("E_LANGUAGE_ALIGNMENT: independent selection meaning"));
        }
    }
}

#[test]
fn exact_bilingual_selection_is_narrow_evidence_not_general_language_readiness(){
    let rows=fixture();
    for operation in ["cognition.language.acquire","cognition.language.learn"]{
        let receipt=dispatch(json!({"operation":operation,"observations":rows,"policy":policy(rows.len())})).unwrap();
        assert_eq!(receipt["state"],"fitted");
        assert_eq!(receipt["semanticSelectionExact"],true);
        assert_eq!(receipt["selectionParametersUpdated"],false);
        assert_eq!(receipt["generalLanguageQualified"],false);
        let selected=receipt["semanticSelection"].as_array().unwrap();
        assert_eq!(selected.len(),2);
        for (row,id) in selected.iter().zip(["en-held","fr-held"]){
            assert_eq!(row["observation"],id);
            assert_eq!(row["exact"],true);
            let parse=&row["result"];
            assert_eq!(parse["state"],"understood");
            assert_eq!(parse["completeSearch"],true);
            assert_eq!(parse["interpretations"].as_array().unwrap().len(),1);
            assert_eq!(parse["interpretations"][0]["surfaceReplayed"],true);
            assert_eq!(parse["generalLanguageQualified"],false);
            assert_eq!(parse["worldFactsAsserted"],false);
        }
    }
}

#[test]
fn morphology_source_deletion_invalidates_every_dependent_derived_form(){
    let row=|id:&str,lemma:&str,surface:&str,partition:&str|json!({"id":id,"sourceWork":format!("morphology-work:{id}"),"sourceRoots":[format!("morphology-original:{id}")],
        "lemma":lemma,"surface":surface,"language":"en","category":"proposition","partition":partition,
        "features":{"language":"en","number":"singular","polarity":"positive","onset":"consonant"}});
    let result=dispatch(json!({"operation":"cognition.language.acquire_morphology","model":acquire(fixture()),
        "observations":[row("a","walk","walks","fit"),row("b","jump","jumps","fit"),row("c","talk","talks","selection")],
        "policy":{"maximumObservations":10,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":10,"minimumStemCharacters":2,"minimumDistinctLemmas":2,"minimumSelectionExactFraction":1.0}})).unwrap();
    assert_eq!(result["state"],"fitted");
    for source in ["morphology-work:a","morphology-original:c"]{
        let deleted=dispatch(json!({"operation":"cognition.language.retract","model":result["model"],"removeSources":[source]})).unwrap();
        assert_eq!(deleted["state"],"needs-reacquisition");assert!(deleted["model"].is_null());assert!(!deleted.to_string().contains("removeSuffix"));
    }
}

fn discontinuous_example(id:&str,language:&str,subject:&str,verb:&str,predicate:&str,object:&str,partition:&str)->Value{
    let features=json!({"language":language});let subject_end=subject.chars().count();
    let lexical=|id:&str,category:&str,surface:&str,meaning:Value,spans:Value,anchor:Value|json!({"id":id,"category":category,"features":features,"children":[],
        "lexeme":format!("{language}:{category}:{surface}"),"lemma":surface,"language":language,"lexicalFeatures":features,"lexicalSpan":anchor,"spans":spans,"meaning":meaning,"lexicalMeaning":meaning});
    let mut nodes=vec![lexical("subject","entity",subject,json!(subject.to_lowercase()),json!([[0,subject_end]]),json!([0,subject_end]))];
    let literal;
    if language=="en"{
        literal=format!("{subject} {verb} {object} up.");let a=subject_end+1;let z=a+verb.chars().count();let oa=z+1;let oz=oa+object.chars().count();let pa=oz+1;
        nodes.push(lexical("verb","predicate",verb,json!(predicate),json!([[a,z],[pa,pa+2]]),json!([a,z])));
        nodes.push(lexical("object","entity",object,json!(object.to_lowercase()),json!([[oa,oz]]),json!([oa,oz])));
        nodes.push(json!({"id":"root","category":"utterance","features":features,"children":[{"role":"subject","id":"subject"},{"role":"predicate","id":"verb"},{"role":"object","id":"object"}],
            "lexeme":null,"spans":[[0,literal.chars().count()]],"meaning":atom(predicate,&subject.to_lowercase(),&object.to_lowercase(),false)}));
    }else{
        literal=format!("{subject} ne {verb} pas {object}.");let na=subject_end+1;let va=na+3;let vz=va+verb.chars().count();let pa=vz+1;let oa=pa+4;let oz=oa+object.chars().count();
        nodes.push(lexical("polarity","polarity","ne",json!(true),json!([[na,na+2],[pa,pa+3]]),json!([na,na+2])));
        nodes.push(lexical("object","entity",object,json!(object.to_lowercase()),json!([[oa,oz]]),json!([oa,oz])));
        nodes.push(json!({"id":"root","category":"utterance","features":features,"children":[{"role":"subject","id":"subject"},{"role":"polarity","id":"polarity"},{"role":"object","id":"object"}],
            "lexeme":format!("fr:utterance:{verb}"),"lemma":verb,"language":language,"lexicalFeatures":features,"lexicalSpan":[va,vz],"lexicalMeaning":predicate,
            "spans":[[0,literal.chars().count()]],"meaning":atom(predicate,&subject.to_lowercase(),&object.to_lowercase(),true)}));
    }
    json!({"id":id,"sourceWork":format!("developer-discontinuous-evidence:{id}"),"sourceRoots":[format!("developer-discontinuous-original:{id}")],
        "partition":partition,"language":language,"text":literal,"events":[],"tree":{"root":"root","nodes":nodes}})
}

#[test]
fn acquired_discontinuous_yields_preserve_semantics_child_identity_and_renewable_gaps(){
    for(language,first,fp,second,sp,target,expected)in[
        ("en","picked","pick-up","lifted","lift-up","Nexus lifted Knowledge up.",atom("lift-up","nexus","knowledge",false)),
        ("fr","lit","read","conserve","store","Control ne conserve pas Knowledge.",atom("store","control","knowledge",true)),
    ]{
        let rows=vec![discontinuous_example(&format!("{language}-a"),language,"Control",first,fp,"Knowledge","fit"),
            discontinuous_example(&format!("{language}-b"),language,"Nexus",second,sp,"memory","fit"),
            discontinuous_example(&format!("{language}-selection"),language,"Nexus",first,fp,"memory","selection")];
        let model=acquire(rows);assert!(model["grammar"]["rules"].as_array().unwrap().iter().any(|rule|rule["segments"].as_array().unwrap().len()>1));
        let mut request=json!({"operation":"cognition.language.parse","model":model,"language":language,"text":target,"grant":{"work":1,"memoryBytes":67108864}});
        let mut observed_gap=false;let mut total=0;
        loop{
            let reply=dispatch(request.clone()).unwrap();assert!(reply["progress"]["totalWork"].as_u64().unwrap()>total);total=reply["progress"]["totalWork"].as_u64().unwrap();
            if reply["state"]!="suspended"{assert_eq!(reply["state"],"understood","{reply}");assert_eq!(reply["interpretations"][0]["meaning"],expected);assert_eq!(reply["completeSearch"],true);break;}
            assert_eq!(reply["checkpoint"]["schema"],"asterion.control.language.parse/2");
            // Single-step until the indexed scanner actually suspends at a gap.
            // A 19-step slice can now consume the entire gap between two observations.
            observed_gap|=reply["checkpoint"]["agenda"].as_array().unwrap().iter().any(|task|
                task.get("Gap").is_some_and(|gap|gap["cursor"].is_u64()&&gap["item"].is_object()));
            if observed_gap{request["grant"]["work"]=json!(19);}
            request["checkpoint"]=serde_json::from_slice(&serde_json::to_vec(&reply["checkpoint"]).unwrap()).unwrap();
        }
        assert!(observed_gap,"segmented source positions must survive persistent suspension");
        let generated=dispatch(json!({"operation":"cognition.language.realize","model":model,"language":language,"meaning":expected})).unwrap();
        assert_eq!(generated["state"],"realized","{generated}");assert_eq!(generated["text"],target);
    }
}

#[test]
fn generation_consumes_every_child_segment_before_selecting_a_derivation(){
    fn continuous(id:&str,subject:&str,verb:&str,predicate:&str,object:&str,partition:&str)->Value{
        let mut row=discontinuous_example(id,"en",subject,verb,predicate,object,partition);
        let text=format!("{subject} {verb} up {object}.");let a=subject.chars().count()+1;let z=a+verb.chars().count();
        let oa=z+4;let oz=oa+object.chars().count();
        row["text"]=json!(text);row["tree"]["nodes"][1]["spans"]=json!([[a,z+3]]);
        row["tree"]["nodes"][2]["spans"]=json!([[oa,oz]]);row["tree"]["nodes"][2]["lexicalSpan"]=json!([oa,oz]);
        row["tree"]["nodes"][3]["spans"]=json!([[0,text.chars().count()]]);row
    }
    let mut first=discontinuous_example("segment-a","en","Control","picked","pick-up","Knowledge","fit");
    let mut second=discontinuous_example("segment-b","en","Nexus","lifted","lift-up","memory","fit");
    first["tree"]["nodes"][3]["category"]=json!("demonstration");second["tree"]["nodes"][3]["category"]=json!("demonstration");
    // Independent demonstration frames make a two-segment child cheaper.
    // The acquired utterance parent nevertheless requires its complete yield.
    let model=acquire(vec![first,second,continuous("segment-c","Control","picked","pick-up","Knowledge","fit"),
        continuous("segment-selection","Nexus","picked","pick-up","memory","selection")]);
    let meaning=atom("pick-up","nexus","knowledge",false);
    let generated=dispatch(json!({"operation":"cognition.language.realize","model":model,"language":"en","rootCategories":["utterance"],"meaning":meaning})).unwrap();
    assert_eq!(generated["state"],"realized","{generated}");assert_eq!(generated["text"],"Nexus picked up Knowledge.");
    let parsed=parse(&model,generated["text"].as_str().unwrap(),"en");
    assert_eq!(parsed["state"],"understood","{parsed}");assert_eq!(parsed["interpretations"][0]["meaning"],meaning);
}

#[test]
fn predecessor_continuous_checkpoint_migrates_without_replaying_committed_work(){
    let model=acquire(fixture());let mut request=json!({"operation":"cognition.language.parse","model":model,"language":"en","text":"Nexus reads Knowledge.","grant":{"work":17,"memoryBytes":67108864}});
    let pending=dispatch(request.clone()).unwrap();assert_eq!(pending["state"],"suspended");
    // Controlled host fixture for the earlier schema: its unchanged fields and
    // tasks are byte-equivalent to the continuous predecessor representation.
    let mut predecessor=pending["checkpoint"].clone();predecessor["schema"]=json!("asterion.control.language.parse/1");predecessor["stateDigest"]=json!("");
    predecessor["stateDigest"]=json!(asterion_store::operative::digest("control-language-parse-checkpoint",&predecessor).unwrap());
    request["checkpoint"]=predecessor;request["grant"]["work"]=json!(100000);
    let resumed=dispatch(request.clone()).unwrap();assert_eq!(resumed["state"],"understood","{resumed}");
    request.as_object_mut().unwrap().remove("checkpoint");let uninterrupted=dispatch(request).unwrap();
    let semantic_receipts=|value:&Value|{let mut result=value["interpretations"].clone();for row in result.as_array_mut().unwrap(){row.as_object_mut().unwrap().remove("nativeAdmission");}result};
    assert_eq!(semantic_receipts(&resumed),semantic_receipts(&uninterrupted));
    assert_eq!(resumed["progress"]["totalWork"],uninterrupted["progress"]["totalWork"]);
    assert_eq!(resumed["progress"]["grantWork"].as_u64().unwrap()+17,resumed["progress"]["totalWork"].as_u64().unwrap());
}

#[test]
fn translation_owns_one_resumable_source_to_target_computation_without_parse_replay(){
    let model=acquire(fixture());let text="Nexus does not read Artoria.";
    let mut request=json!({"operation":"cognition.language.translate","model":model,"text":text,"sourceLanguage":"en","targetLanguage":"fr", "grant":{"work":17,"memoryBytes":67108864}});
    let mut total=0;let mut completed_source=None;let mut target_suspensions=0;
    let finished=loop{
        let reply=dispatch(request.clone()).unwrap();let next=reply["progress"]["totalWork"].as_u64().unwrap();
        assert!(next>total);assert!(next-total<=17);assert_eq!(next-total,reply["progress"]["grantWork"].as_u64().unwrap());total=next;
        if reply["stage"]=="generate"{
            let source_work=reply["progress"]["sourceWork"].as_u64().unwrap();
            if let Some(previous)=completed_source{assert_eq!(source_work,previous);assert_eq!(reply["sourceParseReused"],true);}else{completed_source=Some(source_work);}
        }
        if reply["state"]!="suspended"{assert_eq!(reply["state"],"realized","{reply}");break reply;}
        assert_eq!(reply["checkpoint"]["schema"],"asterion.control.language.translate/1");
        request["checkpoint"]=serde_json::from_slice::<Value>(&serde_json::to_vec(&reply["checkpoint"]).unwrap()).unwrap();
        if reply["stage"]=="generate"{
            target_suspensions+=1;assert!(request["checkpoint"]["sourceCheckpoint"].is_null());assert_eq!(request["checkpoint"]["source"]["state"],"understood");
            if target_suspensions==1{
                let mut changed=request.clone();changed["targetLanguage"]=json!("en");assert!(dispatch(changed).is_err());
                let mut changed=request.clone();changed["text"]=json!("Control uses Knowledge.");assert!(dispatch(changed).is_err());
            }
        }
    };
    assert!(target_suspensions>1);assert_eq!(finished["translation"]["text"],"Nexus ne lit pas Artoria.");
    let parsed=parse(&model,text,"en");assert_eq!(finished["progress"]["sourceWork"],parsed["progress"]["totalWork"]);
    let generated=dispatch(json!({"operation":"cognition.language.realize","model":model,"language":"fr","meaning":parsed["interpretations"][0]["meaning"]})).unwrap();
    assert_eq!(finished["progress"]["generationWork"],generated["progress"]["totalWork"]);
    assert_eq!(finished["translation"]["meaning"],parsed["interpretations"][0]["meaning"]);
}

#[test]
fn explicit_source_checkpoint_preserves_originals_before_grammar_allocation(){
    let mut request=json!({"operation":"cognition.language.learn","observations":fixture(),"policy":policy(10),
        "grant":{"work":100000,"memoryBytes":67108864,"checkpointAfterSources":true}});
    let aligned=dispatch(request.clone()).unwrap();
    assert_eq!(aligned["state"],"suspended");assert_eq!(aligned["phase"],"induction");
    assert_eq!(aligned["suspension"],"source-checkpoint");
    assert_eq!(aligned["progress"]["importedObservations"],10);
    assert_eq!(aligned["progress"]["committedInductionSteps"],0);
    assert!(aligned["checkpoint"]["grammarFit"].is_null());
    request["checkpoint"]=aligned["checkpoint"].clone();
    request["grant"].as_object_mut().unwrap().remove("checkpointAfterSources");
    let completed=dispatch(request).unwrap();
    assert_eq!(completed["state"],"fitted","{completed}");
    assert_eq!(completed["model"]["revision"],acquire(fixture())["revision"]);
    assert_eq!(completed["selectionParametersUpdated"],false);
}

#[test]
fn renewable_learning_preserves_grammar_and_semantic_induction_across_process_serialization(){
    let mut request=json!({"operation":"cognition.language.learn","observations":fixture(),"policy":policy(10),"grant":{"work":3,"memoryBytes":67108864},
        "limits":{"work":1,"read_bytes":67108864,"output_bytes":16777216,"memory_bytes":268435456,"depth":128,"branches":100000}});
    let first=dispatch(request.clone()).unwrap();assert_eq!(first["state"],"suspended");assert_eq!(first["progress"]["sourceCursor"],3);assert!(first["model"].is_null());
    request["checkpoint"]=first["checkpoint"].clone();let mut previous=first["progress"]["totalWork"].as_u64().unwrap();
    let mut saw_resource=false;let mut saw_nodes=false;let mut saw_semantics=false;
    let finished=loop{
        let reply=dispatch(request.clone()).unwrap();let total=reply["progress"]["totalWork"].as_u64().unwrap();assert!(total>=previous);previous=total;
        assert_eq!(reply["inductionBoundary"]["internalInductionCheckpoint"],true);assert_eq!(reply["inductionBoundary"]["atomic"],false);
        if reply["state"]!="suspended"{assert_eq!(reply["state"],"fitted","{reply}");break reply;}
        request["checkpoint"]=serde_json::from_slice::<Value>(&serde_json::to_vec(&reply["checkpoint"]).unwrap()).unwrap();
        if reply["suspension"]=="induction-resource"{
            assert!(!saw_resource);saw_resource=true;assert_eq!(reply["reason"],"primitive-grant");assert_eq!(reply["progress"]["sourceCursor"],10);
            let mut changed=request.clone();changed["policy"]["minimumSelectionExactFraction"]=json!(0.5);assert!(dispatch(changed).is_err());
            request["grant"]["primitiveWork"]=json!(1000000);request["grant"]["work"]=json!(3);
        }
        if reply["checkpoint"]["grammarFit"]["nodeCursor"].as_u64().is_some_and(|v|v>0){saw_nodes=true;}
        if reply["phase"]=="semantics"{saw_semantics=true;}
        if saw_nodes&&saw_semantics{request["grant"]["work"]=json!(200);}
    };
    assert!(saw_resource&&saw_nodes&&saw_semantics);assert_eq!(finished["semanticSelectionExact"],true);
    assert_eq!(finished["model"]["revision"],acquire(fixture())["revision"]);
    assert_eq!(parse(&finished["model"],"Nexus reads Artoria.","en")["interpretations"][0]["meaning"],atom("read","nexus","artoria",false));
}

#[test]
fn original_corpus_acquisition_persists_exact_document_and_sentence_cursor(){
    let manifest:Value=serde_json::from_str(include_str!("../examples/language-corpus/manifest.json")).unwrap();
    let source=manifest["sources"].as_array().unwrap().iter().find(|source|source["file"]=="en-dev.conllu").unwrap();
    let document=json!({"id":"en-dev.conllu","sourceWork":source["sourceWork"],"sourceRoots":[source["sourceSha256"]],"sourceSha256":source["sourceSha256"],
        "language":"en","partition":"fit","text":include_str!("../examples/language-corpus/en-dev.conllu")});
    let mut request=json!({"operation":"cognition.language.learn","documents":[document],"policy":policy(100),"grant":{"work":2,"memoryBytes":67108864}});
    let first=dispatch(request.clone()).unwrap();assert_eq!(first["phase"],"sources");assert_eq!(first["checkpoint"]["sentenceOrdinal"],1);assert!(first["progress"]["sourceByteOffset"].as_u64().unwrap()>0);
    request["checkpoint"]=first["checkpoint"].clone();let second=dispatch(request.clone()).unwrap();assert_eq!(second["checkpoint"]["sentenceOrdinal"],3);
    let document=&second["sourceDocuments"][0];assert_eq!(document["acceptedSentences"].as_u64().unwrap()+document["rejectedSentences"].as_u64().unwrap(),3);
    assert_eq!(second["worldFactsAsserted"],false);assert_eq!(second["rawTextUnderstood"],false);
    request["documents"][0]["text"]=json!("changed original");assert!(dispatch(request).is_err());
}

#[test]
fn acquisition_profile_limits_remain_distinct_from_renewable_physical_work(){
    let mut request=json!({"operation":"cognition.language.learn","observations":fixture(),"policy":policy(1),
        "grant":{"work":100000,"primitiveWork":1000000,"memoryBytes":67108864}});
    request["policy"]["maximumObservations"]=json!(1);
    let pending=dispatch(request.clone()).unwrap();assert_eq!(pending["state"],"suspended");assert_eq!(pending["policyBoundary"]["kind"],"acquisition-admission-profile");
    assert_eq!(pending["policyBoundary"]["renewableByPrimitiveGrant"],false);assert_eq!(pending["progress"]["sourceCursor"],10);
    request["checkpoint"]=pending["checkpoint"].clone();request["grant"]["primitiveWork"]=json!(2000000);
    let same_profile=dispatch(request.clone()).unwrap();assert_eq!(same_profile["policyBoundary"]["kind"],"acquisition-admission-profile");assert_eq!(same_profile["progress"]["sourceCursor"],10);
    // This is an explicit trusted admission-profile change, separate from the
    // application's restricted physical-grant renewal API. Acceptance is fixed.
    request["checkpoint"]=same_profile["checkpoint"].clone();request["policy"]["maximumObservations"]=json!(10);
    let result=dispatch(request).unwrap();assert_eq!(result["state"],"fitted","{result}");assert_eq!(result["progress"]["sourceCursor"],10);
    assert_eq!(result["inductionBoundary"]["nativeAdmission"]["work"],2000000);
}

#[test]
fn semantic_abstraction_transfers_features_without_erasing_counterexamples(){
    let mut rows=fixture();
    let mut varied=example("independent-plural-fit","en",("They","they"),("read","read"),("Knowledge","knowledge"),false,"fit");
    for node in varied["tree"]["nodes"].as_array_mut().unwrap(){node["features"]["number"]=json!("plural");if !node["lexeme"].is_null(){node["lexicalFeatures"]["number"]=json!("plural");}}
    rows.push(varied);let model=acquire(rows);
    let result=dispatch(json!({"operation":"cognition.language.generalize","model":model})).unwrap();
    assert!(result["abstractions"].as_array().unwrap().iter().any(|r|r["state"]=="fit-supported-abstraction"));
    let revised=&result["model"];
    for text in ["They read Knowledge.","Control reads Artoria.","Control does not read Artoria."]{
        assert_eq!(parse(revised,text,"en")["state"],"understood","{text}");
    }
    assert_eq!(result["selectionUsedToFit"],false);
}

#[test]
fn execution_grounding_rejects_counterexamples_retains_evidence_and_applies_to_unseen_inputs(){
    let model=acquire(fixture());
    let input=json!({"op":"input"});let two=json!({"op":"const","value":2});
    let program=|operator:&str|json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"integer","operator":operator,"args":[input,two]}});
    let context=dispatch(json!({"operation":"cognition.language.investigate","model":model,"text":"Control glides Nexus.","language":"en",
        "sourceWork":"original-procedure-description","sourceRoots":["original-procedure-source"]})).unwrap();
    let objectives=context["learningObjectives"].as_array().unwrap();assert!(!objectives.is_empty(),"{context}");
    assert!(objectives.iter().all(|row|row["surface"]=="glides"&&row["structurallySupportedCategory"]=="proposition"),"{context}");
    let lexical=json!(objectives.iter().map(|row|row["lexicalEvidence"].clone()).collect::<Vec<_>>());
    let grounded_lexeme=lexical[0]["lexeme"].clone();
    let mut request=json!({"operation":"cognition.language.ground","model":model,"lexicalEvidence":lexical,
        "candidates":[{"program":program("add")},{"program":program("mul")}],
        "observations":[{"id":"fit-zero","sourceRoot":"execution-fit-original","partition":"fit","input":2,"output":4}],
        "evaluation":[{"id":"independent-five","sourceRoot":"execution-independent-original","partition":"evaluation","input":5,"output":10}],
        "grant":{"steps":1,"executionSteps":1,"memoryBytes":67108864}});
    let mut attempts=0;
    let result=loop{let response=dispatch(request.clone()).unwrap();attempts+=1;
        if response["state"]!="suspended"{break response;}request["checkpoint"]=serde_json::from_str(&response["checkpoint"].to_string()).unwrap();
        assert!(attempts<200,"regression watchdog, not a native lifetime bound");};
    assert_eq!(result["state"],"grounded-within-observations","{result}");
    assert_eq!(result["supportedCandidateIndices"],json!([1]));
    assert_eq!(result["candidateResults"][0]["state"],"independent-counterexample");
    let revised=&result["model"];
    let parsed=parse(revised,"Artoria glides Knowledge.","en");assert_eq!(parsed["state"],"understood","{parsed}");
    assert_eq!(parsed["interpretations"][0]["meaning"]["predicate"]["kind"],"executable-concept");
    let applied=dispatch(json!({"operation":"cognition.language.apply_grounded","model":revised,"lexeme":grounded_lexeme,"input":-9,"grant":{"steps":100}})).unwrap();
    assert_eq!(applied["state"],"completed","{applied}");assert_eq!(applied["result"],-18);
    let deleted=dispatch(json!({"operation":"cognition.language.retract","model":revised,"removeSources":["execution-independent-original"]})).unwrap();
    assert_eq!(deleted["state"],"needs-reacquisition");assert!(deleted["model"].is_null());
    let mut overlap=request.clone();overlap.as_object_mut().unwrap().remove("checkpoint");overlap["evaluation"][0]["sourceRoot"]=json!("execution-fit-original");assert!(dispatch(overlap).is_err());
}

#[test]
fn unknown_language_yields_actionable_evidence_gaps_without_learning_evaluator_answers(){
    let model=acquire(fixture());let before=model["revision"].clone();
    let held=example("protected-new","en",("Nova","nova"),("repairs","repair"),("Nexus","nexus"),false,"selection");
    let diagnostic=dispatch(json!({"operation":"cognition.language.diagnose","model":model,"text":held["text"],"language":"en","observation":held})).unwrap();
    assert_eq!(diagnostic["modelRevision"],before);assert_eq!(diagnostic["modelMutated"],false);assert_eq!(diagnostic["selectionUsedToFit"],false);
    assert_eq!(diagnostic["causeCounts"]["unacquired-lexical-identity"],2);
    assert!(diagnostic["unacquiredSurfaces"].as_array().unwrap().iter().any(|r|r["text"]=="repairs"));
    let result=parse(&model,"Nova repairs Nexus.","en");assert_eq!(result["state"],"unresolved");
    assert_eq!(result["completionProof"]["kind"],"uncovered-acquired-terminal-bytes");
    assert_eq!(result["completionProof"]["expectedMeaningAccessed"],false);assert_eq!(result["completeSearch"],true);
}

#[test]
fn learned_relational_attachments_compose_an_unseen_dependency_structure_bidirectionally(){
    let training_a="# sent_id = a\n# text = Control uses Nexus.\n1\tControl\tControl\tPROPN\t_\t_\t2\tnsubj\t_\t_\n2\tuses\tuse\tVERB\t_\t_\t0\troot\t_\t_\n3\tNexus\tNexus\tPROPN\t_\t_\t2\tobj\t_\tSpaceAfter=No\n4\t.\t.\tPUNCT\t_\t_\t2\tpunct\t_\t_";
    let training_b="# sent_id = b\n# text = Artoria reads quickly.\n1\tArtoria\tArtoria\tPROPN\t_\t_\t2\tnsubj\t_\t_\n2\treads\tread\tVERB\t_\t_\t0\troot\t_\t_\n3\tquickly\tquickly\tADV\t_\t_\t2\tadvmod\t_\tSpaceAfter=No\n4\t.\t.\tPUNCT\t_\t_\t2\tpunct\t_\t_";
    let held="# sent_id = held\n# text = Artoria reads Nexus quickly.\n1\tArtoria\tArtoria\tPROPN\t_\t_\t2\tnsubj\t_\t_\n2\treads\tread\tVERB\t_\t_\t0\troot\t_\t_\n3\tNexus\tNexus\tPROPN\t_\t_\t2\tobj\t_\t_\n4\tquickly\tquickly\tADV\t_\t_\t2\tadvmod\t_\tSpaceAfter=No\n5\t.\t.\tPUNCT\t_\t_\t2\tpunct\t_\t_";
    let make=|profile:&str|[training_a,training_b,held].into_iter().enumerate().map(|(i,text)|{
        let source=asterion_store::persistence::hash(text.as_bytes());
        json!({"id":format!("construction-regression-{i}"),"sourceWork":format!("development-authored-{i}"),"sourceRoots":[source],"sourceSha256":source,
            "text":text,"language":"en","partition":if i==2{"selection"}else{"fit"},"constructionProfile":profile})
    }).collect::<Vec<_>>();
    let original=dispatch(json!({"operation":"cognition.language.acquire_conllu","documents":make("source-tree-v1"),"policy":policy(3)})).unwrap();
    assert_eq!(parse(&original["model"],"Artoria reads Nexus quickly.","en")["state"],"unresolved");
    let acquired=dispatch(json!({"operation":"cognition.language.acquire_conllu","documents":make("relational-attachments-v1"),"policy":policy(3)})).unwrap();
    assert_eq!(acquired["state"],"fitted","{acquired}");
    let interpreted=parse(&acquired["model"],"Artoria reads Nexus quickly.","en");assert_eq!(interpreted["state"],"understood","{interpreted}");
    let meaning=&interpreted["interpretations"][0]["meaning"];
    assert_eq!(meaning["content"]["relations"]["obj#0"]["head"],"Nexus");
    assert_eq!(meaning["content"]["relations"]["advmod#0"]["head"],"quickly");
    let generated=dispatch(json!({"operation":"cognition.language.realize","model":acquired["model"],"meaning":meaning,"language":"en"})).unwrap();
    assert_eq!(generated["state"],"realized","{generated}");assert_eq!(generated["text"],"Artoria reads Nexus quickly.");
    assert!(!acquired["model"]["attachmentOrder"].as_array().unwrap().is_empty());
    assert_eq!(parse(&acquired["model"],"Artoria reads. quickly Nexus","en")["state"],"unresolved");
    assert_eq!(parse(&acquired["model"],"Artoria reads Nexus quickly..","en")["state"],"unresolved");
    assert_eq!(acquired["acquisition"]["selectionParametersUpdated"],false);
}

#[test]
fn exact_parse_indexes_preserve_all_interpretations_and_reduce_rejected_transitions(){
    let model=acquire(fixture());let text="Artoria does not use Knowledge.";
    let indexed=parse(&model,text,"en");
    let linear=dispatch(json!({"operation":"cognition.language.parse","model":model,"text":text,"language":"en","referenceLinearScans":true,
        "grant":{"work":1000000}})).unwrap();
    assert_eq!(indexed["state"],linear["state"]);
    let meanings=|result:&Value|result["interpretations"].as_array().unwrap().iter().map(|row|row["meaning"].clone()).collect::<Vec<_>>();
    assert_eq!(meanings(&indexed),meanings(&linear));
    for result in [&indexed,&linear]{assert!(result["interpretations"].as_array().unwrap().iter().all(|row|row["surfaceReplayed"]==true));}
    assert!(indexed["progress"]["totalWork"].as_u64().unwrap()<linear["progress"]["totalWork"].as_u64().unwrap());
}

#[test]
fn native_fitting_failure_retries_only_the_uncommitted_transition(){
    use asterion_store::{native_program::linguistic_acquisition::GrammarFit,owned_inference::Budget};
    use std::sync::atomic::AtomicBool;
    let rows=json!(fixture());let policy=policy(10);let cancel=AtomicBool::new(false);
    let mut budget=Budget::new(64<<20,1000000);let mut full=GrammarFit::start(&rows,&policy,&mut budget,&cancel).unwrap();
    full.advance(&rows,&policy,u64::MAX,&mut budget,&cancel).unwrap();let expected=full.result(&policy).unwrap();
    let mut budget=Budget::new(64<<20,1000000);let mut partial=GrammarFit::start(&rows,&policy,&mut budget,&cancel).unwrap();
    let mut committed=0;let mut saw_partial_failure=false;
    for _ in 0..200{
        let small=partial.phase=="induction";let mut grant=Budget::new(64<<20,if small{150}else{1000000});
        let outcome=partial.advance(&rows,&policy,5,&mut grant,&cancel);
        assert!(partial.total_steps>=committed);
        if outcome.is_err(){assert!(partial.total_steps>committed,"grant should admit a committed prefix before the next node blocks");saw_partial_failure=true;}
        committed=partial.total_steps;
        partial=serde_json::from_slice(&serde_json::to_vec(&partial).unwrap()).unwrap();
        if partial.phase=="done"{assert!(saw_partial_failure);assert_eq!(partial.result(&policy).unwrap(),expected);return;}
    }
    panic!("finite regression watchdog; native acquisition has no lifetime cap");
}

#[test]
fn unfamiliar_lexical_roles_are_investigated_from_raw_context_without_assigning_meanings(){
    let model=acquire(fixture());let original=model["revision"].clone();
    let mut request=json!({"operation":"cognition.language.investigate","model":model,"text":"Nova repairs Nexus.","language":"en",
        "sourceWork":"unannotated-original-context","sourceRoots":["new-original-context-identity"],"grant":{"work":17,"memoryBytes":67108864}});
    let mut checkpoints=0;
    for _ in 0..10000{
        let result=dispatch(request.clone()).unwrap();
        if result["state"]=="suspended"{
            request["checkpoint"]=serde_json::from_slice::<Value>(&serde_json::to_vec(&result["checkpoint"]).unwrap()).unwrap();
            if checkpoints==0{
                assert!(request["checkpoint"]["descriptors"].as_object().unwrap().values().all(|row|row.get("text").is_none()),
                    "New investigation cursor duplicated the same source literal per candidate");
                let mut changed=request.clone();changed["sourceRoots"]=json!(["substituted-original"]);assert!(dispatch(changed).is_err());
                // Predecessor checkpoints stored the complete original
                // literal per descriptor. Their authenticated cursors remain valid.
                let mut old=request.clone();
                for row in old["checkpoint"]["descriptors"].as_object_mut().unwrap().values_mut(){
                    row["text"]=json!("Nova repairs Nexus.");
                }
                let cp=&old["checkpoint"];
                let body=json!({"binding":cp["binding"],"model":cp["model"],"descriptors":cp["descriptors"],
                    "diagnosis":cp["diagnosis"],"parse":cp["parse"]});
                old["checkpoint"]["digest"]=json!(asterion_store::operative::digest("control-language-investigation-checkpoint",&body).unwrap());
                let resumed=dispatch(old).unwrap();
                assert!(matches!(resumed["state"].as_str(),Some("suspended"|"partially-interpreted"|"ambiguous-partial-interpretation")));
            }
            checkpoints+=1;continue;
        }
        assert!(checkpoints>0,"contextual inference must serialize its actual partial chart");
        assert!(matches!(result["state"].as_str(),Some("partially-interpreted"|"ambiguous-partial-interpretation")),"{result}");
        assert_eq!(result["persistentModelRevision"],original);assert_eq!(result["persistentModelChanged"],false);assert_eq!(result["unresolvedMeaningsInstalled"],false);
        let objectives=result["learningObjectives"].as_array().unwrap();
        assert!(objectives.iter().any(|row|row["surface"]=="Nova"&&row["structurallySupportedCategory"]=="entity"),"{result}");
        assert!(objectives.iter().any(|row|row["surface"]=="repairs"&&row["structurallySupportedCategory"]=="proposition"),"{result}");
        assert!(objectives.iter().all(|row|row["actualMeaningKnown"]==false&&row["lexicalEvidence"].get("meaning").is_none()&&
            row["lexicalEvidence"]["text"]=="Nova repairs Nexus."));

        assert_eq!(parse(&model,"Nova repairs Nexus.","en")["state"],"unresolved");return;
    }
    panic!("finite regression watchdog; contextual inference has no lifetime grant cap");
}

#[test]
fn terminal_impossibility_proof_preserves_overlapping_surface_occurrences(){
    let make=|id:&str,left:(&str,&str),right:(&str,&str),partition:&str|{
        let literal=format!("{}{}",left.0,right.0);let split=left.0.len();let end=literal.len();
        let node=|id:&str,pair:(&str,&str),start,end|json!({"id":id,"category":"atom","features":{"language":"z"},"children":[],
            "lexeme":pair.1,"lemma":pair.0,"language":"z","lexicalFeatures":{"language":"z"},"lexicalSpan":[start,end],"spans":[[start,end]],
            "meaning":pair.1,"lexicalMeaning":pair.1});
        json!({"id":id,"sourceWork":format!("development-overlap-source:{id}"),"sourceRoots":[format!("development-overlap-root:{id}")],
            "language":"z","partition":partition,"text":literal,"events":[],"tree":{"root":"sentence","nodes":[
                node("left",left,0,split),node("right",right,split,end),
                {"id":"sentence","category":"utterance","features":{"language":"z"},"children":[{"role":"left","id":"left"},{"role":"right","id":"right"}],
                    "lexeme":null,"spans":[[0,end]],"meaning":[left.1,right.1],"semanticAlignment":{"/0":"left","/1":"right"}}
            ]}})
    };
    let model=acquire(vec![make("a",("ab","alpha"),("aba","beta"),"fit"),make("b",("aba","beta"),("aba","beta"),"fit"),
        make("held",("aba","beta"),("ab","alpha"),"selection")]);
    let result=parse(&model,"ababa","z");assert_eq!(result["state"],"understood","{result}");
    assert_eq!(result["interpretations"][0]["meaning"],json!(["alpha","beta"]));
    assert!(result.get("completionProof").is_none());
    // The ambiguous original comes first, before the contrasting fit source.
    // No answer from the protected selection row may disambiguate its roles.
    let mut repeated=make("unannotated-repeat",("aba","beta"),("aba","beta"),"fit");
    repeated["tree"]["nodes"][2].as_object_mut().unwrap().remove("semanticAlignment");
    let inferred=acquire(vec![repeated,make("contrasting-original",("ab","alpha"),("aba","beta"),"fit"),
        make("held-inference",("aba","beta"),("ab","alpha"),"selection")]);
    assert_eq!(parse(&inferred,"abaab","z")["interpretations"][0]["meaning"],json!(["beta","alpha"]));
    assert_eq!(parse(&inferred,"abaaba","z")["interpretations"][0]["meaning"],json!(["beta","beta"]));
    assert!(inferred["evidence"].as_array().unwrap().iter().any(|root|root=="development-overlap-root:contrasting-original"));
}
