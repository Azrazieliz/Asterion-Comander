//! Synthetic annotations only. Checked against retained source characters and
//! the original dependency interpretation, never a protected evaluation case.
use control_intelligence::cognition::language::execute_cancelable;
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

const PROFILE: &str = "relational-attachments-fused-v1";
const EXAMPLE: &str = "\
# sent_id = synthetic_0
# text = Éloi rêve du grand phare.
1\tÉloi\tÉloi\tPROPN\t_\t_\t2\tnsubj\t_\t_
2\trêve\trêver\tVERB\t_\t_\t0\troot\t_\t_
3-4\tdu\t_\t_\t_\t_\t_\t_\t_\t_
3\tde\tde\tADP\t_\t_\t6\tcase\t_\t_
4\tle\tle\tDET\t_\tNumber=Sing\t6\tdet\t_\t_
5\tgrand\tgrand\tADJ\t_\t_\t6\tamod\t_\t_
6\tphare\tphare\tNOUN\t_\t_\t2\tobl\t_\tSpaceAfter=No
7\t.\t.\tPUNCT\t_\t_\t2\tpunct\t_\t_
";

fn document(id: &str, source: &str, partition: &str) -> Value {
    let sha = asterion_store::persistence::hash(source.as_bytes());
    json!({"id":id,"sourceWork":id,"sourceRoots":[sha],"sourceSha256":sha,
        "partition":partition,"language":"fr","text":source,"constructionProfile":PROFILE})
}
fn run(request: Value) -> Value {
    execute_cancelable(&request, &AtomicBool::new(false)).unwrap()
}
fn import(document: Value) -> Value {
    run(json!({"operation":"cognition.language.import_conllu","documents":[document]}))
}
fn one(document: Value) -> Value {
    let result = import(document);
    assert_eq!(result["unresolvedAlignments"], json!([]));
    result["observations"][0].clone()
}
fn root(row: &Value) -> &Value {
    &row["tree"]["nodes"].as_array().unwrap().last().unwrap()["meaning"]
}

#[test]
fn one_original_interval_ordered_annotations_and_unchanged_dependencies() {
    let doc = document("first", EXAMPLE, "fit");
    let row = one(doc.clone());
    assert_eq!(row["text"], "Éloi rêve du grand phare.");
    assert_eq!(row["sourceDocumentSha256"], doc["sourceSha256"]);
    assert_eq!(row["sourceAlignmentProfile"], PROFILE);
    assert_eq!(row["fusedMultiwordTokenGroups"], 1);
    assert_eq!(row["literalMultiwordTokenGroups"], 0);
    let nodes = row["tree"]["nodes"].as_array().unwrap();
    let mut spans = nodes.iter().filter(|n|!n["lexeme"].is_null())
        .map(|n|n["lexicalSpan"].clone()).collect::<Vec<_>>();
    spans.sort_by_key(|s|s[0].as_u64().unwrap());
    assert_eq!(json!(spans), json!([[0,4],[5,9],[10,12],[13,18],[19,24],[24,25]]));
    let fused = nodes.iter().find(|n|n["lexicalSpan"]==json!([10,12])).unwrap();
    assert!(fused["lemma"].is_null());
    let source = &fused["fusedSource"];
    assert_eq!(source["surface"], "du");
    assert_eq!(source["range"], json!([3,4]));
    assert_eq!(source["originalBlockSha256"], doc["sourceSha256"]);
    let components = source["components"].as_array().unwrap();
    assert_eq!(components.len(), 2);
    for (part, (id, form, role, relation)) in components.iter().zip([
        (3,"de","case#0","case"), (4,"le","det#0","det")
    ]) {
        assert_eq!(part["id"], id);
        assert_eq!(part["form"], form);
        assert_eq!(part["lemma"], form);
        assert_eq!(part["head"], 6);
        assert_eq!(part["role"], role);
        assert_eq!(part["relation"], relation);
        assert!(part.get("lexicalSpan").is_none());
    }
    assert_eq!(components[1]["features"]["Number"], "Sing");
    let unfolded = EXAMPLE.replace("rêve du grand", "rêve de le grand")
        .replace("3-4\tdu\t_\t_\t_\t_\t_\t_\t_\t_\n","");
    let mut reference = document("control", &unfolded, "fit");
    reference["constructionProfile"] = json!("source-tree-v1");
    assert_eq!(root(&row), root(&one(reference)));
}

#[test]
fn old_profiles_literal_groups_and_digest_remain_strict() {
    for profile in ["source-tree-v1", "relational-attachments-v1"] {
        let mut old = document("old", EXAMPLE, "fit");
        old["constructionProfile"] = json!(profile);
        assert_eq!(import(old)["unresolvedAlignments"][0]["reason"],
            "annotated-form-not-present-in-original-text");
    }
    let literal = EXAMPLE.replace("3\tde\t", "3\td\t").replace("4\tle\t", "4\tu\t");
    let mut doc = document("literal", &literal, "fit");
    let mut row = one(doc.clone());
    assert_eq!(row["literalMultiwordTokenGroups"],1);
    assert_eq!(row["fusedMultiwordTokenGroups"],0);
    for key in ["fusedMultiwordTokenGroups", "sourceAlignmentProfile"] {
        row.as_object_mut().unwrap().remove(key);
    }
    doc["constructionProfile"] = json!("relational-attachments-v1");
    assert_eq!(row, one(doc.clone()));
    doc["text"] = json!(EXAMPLE);
    assert!(execute_cancelable(&json!({"operation":"cognition.language.import_conllu",
        "documents":[doc]}),&AtomicBool::new(false)).is_err());
}

#[test]
fn never_fabricate_character_ranges_or_drop_unresolved_links() {
    for malformed in [
        EXAMPLE.replace("rêve du grand", "rêve xxx du grand"),
        EXAMPLE.replace("3-4\tdu", "3-4\tau"),
        EXAMPLE.replace("3-4\tdu", "3-9\tdu"),
        EXAMPLE.replace("6\tdet", "2\tdet"),
        EXAMPLE.replace("6\tamod", "4\tamod"),
        EXAMPLE.replace("4\tle\tle", "4\t_\tle"),
        EXAMPLE.replace("4\tle\tle", "4\tle\t_"),
        EXAMPLE.replace("4\tle\tle", "5\tle\tle"),
        EXAMPLE.replace("3-4\tdu\t_", "3-4\tdu\twrong"),
    ] {
        let doc = document("negative", &malformed, "selection");
        let result = import(doc.clone());
        assert_eq!(result["observations"], json!([]));
        assert_eq!(result["unresolvedAlignments"][0]["originalBlockSha256"], doc["sourceSha256"]);
    }
}

#[test]
fn fused_annotations_recompose_without_inventing_component_surfaces() {
    let other = EXAMPLE.replace("Éloi","Nina").replace("phare","pont")
        .replace(" du ", " au ").replace("3-4\tdu", "3-4\tau").replace("3\tde\tde","3\tà\tà");
    let selection = EXAMPLE.replace("Éloi","Nina").replace("phare","pont");
    let docs = [document("fit-a",EXAMPLE,"fit"), document("fit-b",&other,"fit"),
        document("selection",&selection,"selection")];
    let expected = one(docs[2].clone());
    let result = run(json!({"operation":"cognition.language.acquire_conllu","documents":docs,
        "policy":{"maximumObservations":16,"minimumFitWorks":2,"minimumSelectionWorks":1,
            "maximumRules":64,"maximumLexemes":64,"costScale":1000,"minimumSelectionExactFraction":1.0,
            "grammarLimits":{"maximumNodes":64,"maximumStatesPerNode":256,"maximumCombinations":100000,
                "maximumSegments":8,"maximumTextBytes":4096}},
        "limits":{"work":20000000,"read_bytes":67108864,"output_bytes":33554432,
            "memory_bytes":268435456,"depth":128,"branches":1000000}}));
    assert_eq!(result["unresolvedAlignments"],json!([]));
    assert_eq!(result["acquisition"]["surfaceSelection"][0]["exactSurface"], true);
    assert_eq!(result["acquisition"]["semanticSelection"][0]["exact"], true);
    let generated = run(json!({"operation":"cognition.language.realize","model":result["model"],
        "language":"fr","meaning":root(&expected)}));
    assert_eq!(generated["state"], "realized");
    assert_eq!(generated["text"], expected["text"]);
    assert_eq!(generated["selected"]["nativeRealization"]["semanticCorrespondencesPinned"],true);
}
