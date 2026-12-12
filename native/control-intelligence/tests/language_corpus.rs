//! Real source-byte/annotation acquisition regression. Corpus acceptance is not
//! world understanding, and unfamiliar held-out failure remains measurable.
use control_intelligence::dispatch;
use serde_json::{json,Value};
fn documents()->Vec<Value>{
    let manifest:Value=serde_json::from_str(include_str!("../examples/language-corpus/manifest.json")).unwrap();
    manifest["sources"].as_array().unwrap().iter().map(|source|{
        let text=match source["file"].as_str().unwrap(){
            "en-dev.conllu"=>include_str!("../examples/language-corpus/en-dev.conllu"),
            "en-test.conllu"=>include_str!("../examples/language-corpus/en-test.conllu"),
            "fr-dev.conllu"=>include_str!("../examples/language-corpus/fr-dev.conllu"),
            "fr-test.conllu"=>include_str!("../examples/language-corpus/fr-test.conllu"),_=>unreachable!()};
        json!({"id":source["file"],"sourceWork":source["sourceWork"],"sourceRoots":[source["sourceSha256"]],"sourceSha256":source["sourceSha256"],"language":source["language"],"partition":source["partition"],"text":text})
    }).collect()
}
#[test]
fn original_bilingual_corpus_is_byte_pinned_and_every_sentence_accounted_for(){
    let docs=documents();let result=dispatch(json!({"operation":"cognition.language.import_conllu","documents":docs})).unwrap();
    assert_eq!(result["worldFactsAsserted"],false);assert_eq!(result["rawTextUnderstood"],false);
    let accepted=result["observations"].as_array().unwrap();let unresolved=result["unresolvedAlignments"].as_array().unwrap();
    assert_eq!(accepted.len()+unresolved.len(),96);
    assert!(accepted.iter().any(|o|o["language"]=="en"));assert!(accepted.iter().any(|o|o["language"]=="fr"));
    for row in accepted{assert_eq!(row["tree"]["nodes"].as_array().unwrap().last().unwrap()["meaning"]["kind"],"linguistic-dependency-interpretation");}
    let mut corrupted=docs;corrupted[0]["text"]=json!("changed source");assert!(dispatch(json!({"operation":"cognition.language.import_conllu","documents":corrupted})).is_err());
}
