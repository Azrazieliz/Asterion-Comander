//! Independent aligned synthetic sources, not a corpus or selection score.
//! No target sentence or meaning is supplied to induction or generalization.
use control_intelligence::cognition::language::execute_cancelable;
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

fn run(request: Value) -> Value {
    execute_cancelable(&request, &AtomicBool::new(false)).unwrap()
}

fn clause(lang: &str, id: &str, who: usize, event: usize, tone: usize, act: &str) -> Value {
    let (people, verbs) = match lang {
        "en" => (["Lena", "Marco"], ["waits", "dances"]),
        "fr" => (["Léa", "Émile"], ["rêve", "danse"]),
        _ => unreachable!(),
    };
    let person = ["first", "second"][who];
    let motion = ["still", "moving"][event];
    let register = ["plain", "emphatic", "rising"][tone];
    let mark = [".", "!", "?"][tone];
    let mut surface = String::new();
    let mut nodes = Vec::new();
    let mut children = Vec::new();
    for (role, word, feature, value) in [
        ("actor", people[who], "participant", person),
        ("predicate", verbs[event], "motion", motion),
        ("mark", mark, "register", register),
    ] {
        if role == "predicate" { surface.push(' '); }
        let start = surface.chars().count();
        surface.push_str(word);
        let end = surface.chars().count();
        let features = json!({"language":lang,(feature):value});
        nodes.push(json!({
            "id":role,"category":role,"features":features,"children":[],
            "lexeme":format!("{lang}:{role}:{value}"),"lemma":word,"language":lang,
            "lexicalFeatures":features,"lexicalSpan":[start,end],"spans":[[start,end]],
            "meaning":value,"lexicalMeaning":value
        }));
        children.push(json!({"role":role,"id":role}));
    }
    nodes.push(json!({
        "id":"clause","category":"clause","lexeme":null,"children":children,
        "features":{"language":lang,"participant":person,"motion":motion,"register":register},
        "spans":[[0,surface.chars().count()]],
        "meaning":{"act":act,"actor":person,"event":motion,"contour":register}
    }));
    json!({"id":id,"sourceWork":format!("work:{id}"),"sourceRoots":[format!("root:{id}")],
        "partition":"fit","language":lang,"text":surface,"events":[],
        "tree":{"root":"clause","nodes":nodes}})
}

fn fit(lang: &str, rows: Vec<Value>) -> Value {
    // Surface selection uses the other off-diagonal composition. A decoy
    // annotation makes accidental use of the selection meaning detectable.
    fit_with_check(rows, clause(lang, "check", 1, 0, 0, "selection-only"))
}

fn fit_with_check(mut rows: Vec<Value>, mut check: Value) -> Value {
    check["partition"] = json!("selection");
    rows.push(check);
    let result = run(json!({"operation":"cognition.language.acquire","observations":rows,
        "evaluateSemanticSelection":false,
        "policy":{"maximumObservations":16,"minimumFitWorks":2,"minimumSelectionWorks":1,
            "maximumRules":64,"maximumLexemes":64,"costScale":1000,"minimumSelectionExactFraction":1.0,
            "grammarLimits":{"maximumNodes":64,"maximumStatesPerNode":256,"maximumCombinations":100000,
                "maximumSegments":8,"maximumTextBytes":4096}},
        "limits":{"work":20000000,"read_bytes":67108864,"output_bytes":33554432,
            "memory_bytes":268435456,"depth":128,"branches":1000000}}));
    assert_eq!(result["state"], "acquired");
    assert_eq!(result["surfaceSelection"][0]["exactSurface"], true);
    result["model"].clone()
}

fn generalize(model: &Value) -> Value {
    let result = run(json!({"operation":"cognition.language.generalize","model":model}));
    assert_eq!(result["selectionUsedToFit"], false);
    assert_eq!(result["generalLanguageQualified"], false);
    result
}

fn diagonal(lang: &str) -> Vec<Value> {
    vec![clause(lang, "a", 0, 0, 0, "assert"), clause(lang, "b", 1, 1, 0, "assert")]
}

fn parse(model: &Value, lang: &str, text: &str) -> Value {
    run(json!({"operation":"cognition.language.parse","model":model,"language":lang,"text":text}))
}

fn diagonal_target() -> Value {
    json!({"act":"assert","actor":"first","event":"moving","contour":"plain"})
}

#[test]
fn generation_binds_partial_semantic_conditions_from_the_selected_children() {
    let fitted = fit("en", diagonal("en"));
    let result = generalize(&fitted);
    let model = &result["model"];
    let meaning = diagonal_target();
    let understood = parse(model, "en", "Lena dances.");
    assert_eq!(understood["state"], "understood");
    assert_eq!(understood["interpretations"][0]["meaning"], meaning);
    let mut request = json!({"operation":"cognition.language.realize","model":model,
        "language":"en","meaning":meaning});
    let direct = run(request.clone());
    assert_eq!(direct["state"], "realized");
    assert_eq!(direct["text"], "Lena dances.");
    assert_eq!(direct["selected"]["nativeRealization"]["semanticCorrespondencesPinned"], true);
    request["grant"] = json!({"work":1});
    let partial = run(request.clone());
    assert_eq!(partial["state"], "suspended");
    request["generationCheckpoint"] = partial["generationCheckpoint"].clone();
    request["grant"]["work"] = json!(100000);
    let resumed = run(request.clone());
    assert_eq!(resumed["state"], "realized");
    for key in ["tree", "meaning", "text", "evidence", "cost"] {
        assert_eq!(resumed["selected"][key], direct["selected"][key]);
    }
    assert_eq!(resumed["selected"]["nativeRealization"]["semanticCorrespondencesPinned"], true);
    assert_eq!(resumed["progress"]["totalWork"], direct["progress"]["totalWork"]);
    request.as_object_mut().unwrap().remove("generationCheckpoint");
    request["features"] = json!({"participant":"second"});
    assert_eq!(run(request)["state"], "unresolved");
}

#[test]
fn contrastive_composition_in_english() {
    check_contrast("en", "Lena dances.", "Marco waits?", "Lena waits?");
}

#[test]
fn contrastive_composition_in_french() {
    check_contrast("fr", "Léa danse.", "Émile rêve?", "Léa rêve?");
}

fn check_contrast(lang: &str, target: &str, question: &str, unseen: &str) {
    let mut rows = diagonal(lang);
    rows.push(clause(lang, "c", 0, 1, 1, "assert"));
    rows.push(clause(lang, "d", 1, 0, 2, "query"));
    let fitted = fit(lang, rows);
    assert_eq!(parse(&fitted, lang, target)["state"], "unresolved");
    let result = generalize(&fitted);
    let model = &result["model"];
    assert_eq!(generalize(model)["model"], *model);
    let understood = parse(model, lang, target);
    assert_eq!(understood["state"], "understood");
    let chosen = &understood["interpretations"][0];
    assert_eq!(chosen["meaning"], diagonal_target());
    assert_eq!(chosen["surfaceReplayed"], true);
    let slice = run(json!({"operation":"cognition.language.parse","model":model,
        "language":lang,"text":target,"grant":{"work":1}}));
    assert_eq!(slice["state"], "suspended");
    let resumed = run(json!({"operation":"cognition.language.parse","model":model,
        "language":lang,"text":target,"checkpoint":slice["checkpoint"]}));
    assert_eq!(resumed["state"], "understood");
    assert_eq!(resumed["progress"]["totalWork"], understood["progress"]["totalWork"]);
    for key in ["tree", "meaning", "surfaceReplayed", "evidence", "cost"] {
        assert_eq!(resumed["interpretations"][0][key], chosen[key]);
    }
    let proof = run(json!({"operation":"cognition.language.verify_tree","model":model,"tree":chosen["tree"]}));
    assert_eq!(proof["meaning"], diagonal_target());
    let root = chosen["tree"]["nodes"].as_array().unwrap().last().unwrap();
    let rule = root["features"]["controlSemanticCorrespondence"].as_str().unwrap();
    let index = root["controlRecipe"].as_u64().unwrap() as usize;
    let correspondence = &model["ruleMeanings"][rule][index];
    assert_eq!(correspondence["features"], json!({"language":lang,"register":"plain"}));
    assert_eq!(correspondence["sources"], json!(["root:a","root:b","work:a","work:b"]));
    let generated = run(json!({"operation":"cognition.language.realize","model":model,
        "language":lang,"meaning":diagonal_target()}));
    assert_eq!(generated["state"], "realized");
    assert_eq!(generated["text"], target);
    let other = parse(model, lang, question);
    assert_eq!(other["state"], "understood");
    assert_eq!(other["interpretations"][0]["meaning"]["act"], "query");
    assert_eq!(parse(model, lang, unseen)["state"], "unresolved");
    let invalidated = run(json!({"operation":"cognition.language.retract","model":model,"removeSources":["root:a"]}));
    assert_eq!(invalidated["state"], "needs-reacquisition");
    assert!(invalidated["model"].is_null());
}

#[test]
fn proposed_masks_must_not_collide_at_a_previously_unobserved_cell() {
    let mut rows = diagonal("en");
    rows.push(clause("en", "c", 0, 1, 1, "echo"));
    rows.push(clause("en", "d", 0, 1, 2, "echo"));
    // The projected assert family licenses any plain clause, the echo
    // family any contour of this actor/event. Neither hits a direct
    // counterexample, but they would disagree about "Lena dances.".
    let result = generalize(&fit("en", rows));
    let model = &result["model"];
    assert_eq!(parse(model, "en", "Lena dances.")["state"], "unresolved");
    assert_eq!(parse(model, "en", "Lena dances!")["interpretations"][0]["meaning"]["act"], "echo");
    assert_eq!(parse(model, "en", "Lena waits.")["interpretations"][0]["meaning"]["act"], "assert");
}

#[test]
fn competing_direct_evidence_preserves_both_interpretations_and_their_sources() {
    let mut rows = diagonal("en");
    rows.push(clause("en", "c", 0, 0, 0, "echo"));
    let fitted = fit("en", rows);
    let result = generalize(&fitted);
    for model in [&fitted, &result["model"]] {
        let ambiguous = parse(model, "en", "Lena waits.");
        assert_eq!(ambiguous["state"], "ambiguous");
        let choices = ambiguous["interpretations"].as_array().unwrap();
        assert_eq!(choices.len(), 2);
        for (act, source) in [("assert", "a"), ("echo", "c")] {
            let item = choices.iter().find(|row| row["meaning"]["act"] == act).unwrap();
            assert_eq!(item["surfaceReplayed"], true);
            let root = item["tree"]["nodes"].as_array().unwrap().last().unwrap();
            let rule = root["features"]["controlSemanticCorrespondence"].as_str().unwrap();
            let index = root["controlRecipe"].as_u64().unwrap() as usize;
            assert_eq!(model["ruleMeanings"][rule][index]["sources"],
                json!([format!("root:{source}"), format!("work:{source}")]));
        }
    }
}

#[test]
fn unexportable_constraints_do_not_vote() {
    let mut rows = diagonal("en");
    let mut extra = clause("en", "c", 1, 1, 0, "echo");
    extra["tree"]["nodes"][3]["features"]["audience"] = json!("local");
    rows.push(extra);
    let result = generalize(&fit("en", rows));
    let parsed = parse(&result["model"], "en", "Lena dances.");
    assert_eq!(parsed["state"], "understood");
    assert_eq!(parsed["interpretations"][0]["meaning"], diagonal_target());
}

#[test]
fn a_domain_alone_cannot_choose_an_unexpressed_condition_of_a_new_composition() {
    // The setting is annotated only on the parent. Neither lexical material
    // nor a selected child binds it. The original complete rows remain valid.
    let mut rows = diagonal("en");
    rows[0]["tree"]["nodes"][3]["features"]["setting"] = json!("field");
    rows[1]["tree"]["nodes"][3]["features"]["setting"] = json!("hall");
    let mut check = clause("en", "check", 1, 0, 0, "selection-only");
    check["tree"]["nodes"][3]["features"]["setting"] = json!("hall");
    let fitted = fit_with_check(rows, check);
    let result = generalize(&fitted);
    let model = &result["model"];
    assert_eq!(parse(model, "en", "Lena waits.")["state"], "understood");
    let mut request = json!({"operation":"cognition.language.parse","model":model,
        "language":"en","text":"Lena dances."});
    let unsupported = run(request.clone());
    assert_eq!(unsupported["state"], "unresolved");
    assert_eq!(unsupported["interpretations"], json!([]));
    let generated = json!({"operation":"cognition.language.realize","model":model,
        "language":"en","meaning":diagonal_target()});
    assert_eq!(run(generated.clone())["state"], "unresolved");
    request["grant"] = json!({"work":1});
    let slice = run(request.clone());
    assert_eq!(slice["state"], "suspended");
    request["checkpoint"] = slice["checkpoint"].clone();
    request["grant"]["work"] = json!(100000);
    assert_eq!(run(request.clone())["state"], "unresolved");
    request.as_object_mut().unwrap().remove("checkpoint");
    for setting in ["field", "hall"] {
        request["features"] = json!({"setting":setting});
        let parsed = run(request.clone());
        assert_eq!(parsed["state"], "understood");
        let proof = &parsed["interpretations"][0];
        assert_eq!(proof["meaning"], diagonal_target());
        assert_eq!(proof["surfaceReplayed"], true);
        let root = proof["tree"]["nodes"].as_array().unwrap().last().unwrap();
        assert_eq!(root["features"]["setting"], setting);
        let mut constrained = generated.clone();
        constrained["features"] = json!({"setting":setting});
        let supplied = run(constrained);
        assert_eq!(supplied["state"], "realized");
        assert_eq!(supplied["text"], "Lena dances.");
    }
}
