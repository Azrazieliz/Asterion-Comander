//! Independently asserted compositions are withheld from fit data. These are
//! mechanism regressions, not a claim of unrestricted natural-language ability.
use control_intelligence::dispatch;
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
