//! Productive affix and exact-form proof regressions, with developer-authored
//! linguistic evidence. These finite checks do not qualify general English.
use control_intelligence::dispatch_host as dispatch;
use serde_json::{json,Value};
fn row(id:&str,lemma:&str,surface:&str,tense:&str,partition:&str)->Value{
    let features=json!({"language":"en","tense":tense});
    json!({"id":id,"sourceWork":format!("syntax:{id}"),"sourceRoots":[format!("source:{id}")],"partition":partition,"language":"en","text":surface,"events":[],
        "tree":{"root":"word","nodes":[{"id":"word","category":"verb","features":features,"children":[],"lexeme":lemma,"lemma":lemma,"language":"en","lexicalFeatures":features,
            "lexicalSpan":[0,surface.len()],"spans":[[0,surface.len()]],"meaning":lemma,"lexicalMeaning":lemma}]}})
}
fn model()->Value{
    let policy=json!({"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":100,"maximumLexemes":100,"costScale":1000,"minimumSelectionExactFraction":1.,
        "grammarLimits":{"maximumNodes":100,"maximumStatesPerNode":1000,"maximumCombinations":100000,"maximumSegments":8,"maximumTextBytes":4096}});
    let rows=vec![row("walk","walk","walked","past","fit"),row("talk","talk","talked","past","fit"),row("look","look","look","present","fit"),
        row("jump","jump","jump","present","fit"),row("surface-selection","walk","walked","past","selection")];
    let acquired=dispatch(json!({"operation":"cognition.language.acquire","observations":rows,"policy":policy})).unwrap();assert_eq!(acquired["state"],"fitted");
    let observations=[("morph-fit-one","walk","walked","fit"),("morph-fit-two","talk","talked","fit"),("morph-selection","jump","jumped","selection")].into_iter().map(|(id,lemma,surface,partition)|
        json!({"id":id,"sourceWork":id,"sourceRoots":[id],"partition":partition,"lemma":lemma,"surface":surface,"language":"en","category":"verb","features":{"language":"en","tense":"past"}})).collect::<Vec<_>>();
    let response=dispatch(json!({"operation":"cognition.language.acquire_morphology","model":acquired["model"],"observations":observations,
        "policy":{"maximumObservations":20,"minimumFitWorks":2,"minimumSelectionWorks":1,"minimumStemCharacters":2,"minimumDistinctLemmas":2,"maximumRules":100,"minimumSelectionExactFraction":1.}})).unwrap();
    assert_eq!(response["state"],"fitted");response["model"].clone()
}
#[test]
fn unobserved_inflection_uses_same_actual_form_in_parse_generation_and_diagnosis(){
    let model=model();
    let parsed=dispatch(json!({"operation":"cognition.language.parse","model":model,"text":"looked","language":"en","features":{"tense":"past"}})).unwrap();
    assert_eq!(parsed["state"],"understood","{parsed}");assert_eq!(parsed["interpretations"][0]["meaning"],"look");
    let generated=dispatch(json!({"operation":"cognition.language.realize","model":model,"meaning":"look","language":"en","features":{"tense":"past"}})).unwrap();
    assert_eq!(generated["state"],"realized","{generated}");assert_eq!(generated["text"],"looked");
    assert_eq!(generated["selected"]["tree"]["nodes"][0]["controlLexicalForm"]["text"],"looked");
    let diagnosis=dispatch(json!({"operation":"cognition.language.diagnose","model":model,"text":"looked","language":"en"})).unwrap();
    assert_eq!(diagnosis["unacquiredSurfaces"],json!([]));assert_eq!(diagnosis["recognizedForms"].as_array().unwrap().len(),1);
}
#[test]
fn unfamiliar_lemma_is_morphologically_recovered_without_inventing_its_meaning(){
    let model=model();let analysis=dispatch(json!({"operation":"cognition.language.analyze_form","model":model,"text":"glorped","language":"en"})).unwrap();
    assert_eq!(analysis["state"],"morphologically-analyzed","{analysis}");assert_eq!(analysis["analyses"][0]["lemma"],"glorp");
    assert_eq!(analysis["analyses"][0]["knownLexemes"],json!([]));assert_eq!(analysis["analyses"][0]["forwardReplayed"],true);assert_eq!(analysis["meaningInferredFromAffix"],false);
    let investigated=dispatch(json!({"operation":"cognition.language.investigate","model":model,"text":"glorped","language":"en","sourceWork":"new-notes","sourceRoots":["new-original"]})).unwrap();
    assert!(matches!(investigated["state"].as_str(),Some("partially-interpreted"|"ambiguous-partial-interpretation")),"{investigated}");
    assert!(investigated["learningObjectives"].as_array().unwrap().iter().any(|r|r["lexicalEvidence"]["lemma"]=="glorp"));assert_eq!(investigated["persistentModelChanged"],false);
}
