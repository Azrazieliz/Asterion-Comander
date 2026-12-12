//! Evidence-grounded language acquisition and bidirectional semantic composition.
//!
//! The grammar, lexical forms and morphology remain WP09 objects. Control adds
//! an inverse chart and learned semantic correspondences, not another file
//! format or a hand-written intent router. Acquired annotations are evidence,
//! not permission to execute a command or establish a world fact.
use asterion_store::operative::{Budget, Limits};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::atomic::{AtomicBool, Ordering}};

#[path="language/acquisition.rs"] mod acquisition;
#[path="language/bootstrap.rs"] mod bootstrap;
#[path="language/corpus.rs"] mod corpus;
#[path="language/generation.rs"] mod generation;
#[path="language/parser.rs"] mod parser;

pub type Features = BTreeMap<String, String>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Correspondence {
    pub value: Value,
    pub sources: Vec<String>,
    /// Witnessed feature conditions retain distinctions such as polarity and
    /// speech act when WP09 generalizes agreement variables.
    #[serde(default)]
    pub features: Features,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModel {
    pub schema: String,
    pub revision: String,
    pub grammar: Value,
    pub lexical_meanings: BTreeMap<String, Vec<Correspondence>>,
    pub rule_meanings: BTreeMap<String, Vec<Correspondence>>,
    pub root_categories: Vec<String>,
    pub evidence: Vec<String>,
    pub source_works: Vec<String>,
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key].as_str().filter(|v| !v.is_empty()).ok_or_else(|| format!("E_LANGUAGE_INPUT: nonempty {key}"))
}

fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>, String> {
    v[key].as_array().ok_or_else(|| format!("E_LANGUAGE_INPUT: array {key}"))
}

fn digest(domain: &str, value: &Value) -> Result<String, String> {
    asterion_store::operative::digest(domain, value).map_err(|e| e.to_string())
}

fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) { Err("E_CANCELLED: native language computation".into()) } else { Ok(()) }
}

pub fn execute_cancelable(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    cancelled(cancel)?;
    match text(request, "operation")? {
        "cognition.language.acquire" => acquire(request, cancel),
        "cognition.language.bootstrap" => bootstrap::bootstrap(request, cancel),
        "cognition.language.parse" => parse(request, cancel),
        "cognition.language.realize" => realize(request, cancel),
        "cognition.language.translate" => translate(request, cancel),
        "cognition.language.extend_lexicon" => acquisition::extend_lexicon(request, cancel),
        "cognition.language.acquire_morphology" => acquisition::acquire_morphology(request, cancel),
        "cognition.language.import_conllu" => corpus::import(request, cancel),
        "cognition.language.acquire_conllu" => corpus::acquire(request, cancel),
        "cognition.language.inspect" => Ok(json!({
            "schema":"asterion.control.language.capabilities/1",
            "mechanisms":["WP09-aligned-syntax-induction","compositional-semantic-correspondence-induction",
                "incremental-inverse-feature-chart","explicit-lexical-and-structural-ambiguity",
                "semantic-to-tree-construction","WP09-grounded-surface-realization",
                "cross-language-semantic-transfer","source-bound-lexical-extension","WP09-productive-morphology"],
            "scope":"acquired annotated linguistic constructions; unknown words and unsupported structures remain unresolved",
            "pretrainedModel":false,"generalLanguageQualified":false,"worldFactsAsserted":false,
            "externalEffectsAuthorized":false,"continuationSchema":"asterion.control.language.parse/1"
        })),
        _ => Err("E_OPERATION: unknown native language operation".into()),
    }
}

pub fn acquire(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    acquisition::acquire(request, cancel)
}

pub fn bootstrap_model(cancel: &AtomicBool) -> Result<Value, String> {
    bootstrap::model(cancel)
}

pub fn parse(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    parser::parse(request, cancel)
}

pub fn realize(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    generation::realize(request, cancel)
}

pub fn translate(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let parsed = parse(request, cancel)?;
    if parsed["state"] != "understood" {
        return Ok(json!({"state":parsed["state"],"source":parsed,"translation":null,
            "reason":"a unique supported interpretation is required before translation"}));
    }
    let mut target = request.clone();
    target["meaning"] = parsed["interpretations"][0]["meaning"].clone();
    target["language"] = request.get("targetLanguage").cloned().ok_or("E_LANGUAGE_INPUT: targetLanguage")?;
    let realized = realize(&target, cancel)?;
    Ok(json!({"state":realized["state"],"source":parsed,"translation":realized,
        "semanticTransfer":true,"generalTranslationQualified":false}))
}

fn read_model(request: &Value) -> Result<LanguageModel, String> {
    let model: LanguageModel = serde_json::from_value(request.get("model").cloned().ok_or("E_LANGUAGE_INPUT: model")?)
        .map_err(|e| format!("E_LANGUAGE_MODEL: {e}"))?;
    if model.schema != "asterion.control.language/1" || model.grammar["schema"] != "asterion.synchronous-grammar/1" {
        return Err("E_LANGUAGE_MODEL: compatible Control/WP09 linguistic revision required".into());
    }
    let actual = model_digest(&model)?;
    if model.revision != actual { return Err("E_LANGUAGE_MODEL: semantic or grammar revision mismatch".into()); }
    Ok(model)
}

fn model_digest(model: &LanguageModel) -> Result<String, String> {
    let mut value = serde_json::to_value(model).map_err(|e| e.to_string())?;
    value.as_object_mut().unwrap().remove("revision");
    digest("control-language-model", &value)
}

fn seal_model(mut model: LanguageModel) -> Result<LanguageModel, String> {
    model.revision = model_digest(&model)?;
    Ok(model)
}

fn native(operation: &str, input: Value, request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let limits = request.get("limits").map(|v| serde_json::from_value::<Limits>(v.clone()))
        .transpose().map_err(|e| e.to_string())?.unwrap_or_default();
    let mut body = json!({"op":operation});
    for key in input.as_object().ok_or("E_LANGUAGE_INPUT: native inputs")?.keys() {
        body[key] = json!({"op":"input","path":format!("/{key}")});
    }
    let program = json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body});
    let mut budget = Budget::new(limits, cancel);
    let mut no_call = |_:u32, _: &Value, _:u64, _:u64| -> asterion_store::Result<(Value,u64)> {
        Err("E_PERMISSION: linguistic computation has no external capability".into())
    };
    asterion_store::native_program::execute(&program, &input, &mut budget, &mut no_call).map_err(|e| e.to_string())
}

const SEMANTIC_CORRESPONDENCE: &str = "controlSemanticCorrespondence";

/// Pin the acquired semantic correspondence with WP09's feature mechanism.
/// Different meanings can share one category; an otherwise cheaper surface
/// must not substitute a different polarity or speech act after composition.
fn native_realize(model: &LanguageModel, tree: Value, request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let mut grammar = model.grammar.clone();
    if grammar["featureDomains"].get(SEMANTIC_CORRESPONDENCE).is_some() {
        return Err("E_LANGUAGE_MODEL: reserved Control semantic-correspondence feature".into());
    }
    let ids = array(&grammar,"rules")?.iter().map(|r| r["id"].clone()).collect::<Vec<_>>();
    grammar["featureDomains"][SEMANTIC_CORRESPONDENCE] = json!(ids);
    for rule in grammar["rules"].as_array_mut().ok_or("E_LANGUAGE_MODEL: rules")? {
        let id = rule["id"].clone();
        rule["requires"][SEMANTIC_CORRESPONDENCE] = id.clone();
        rule["exports"][SEMANTIC_CORRESPONDENCE] = id;
    }
    grammar["revision"]=json!(digest("control-semantic-realization-view",&grammar)?);
    let mut result=native("text.realize-grammar",json!({"grammar":grammar,"tree":tree,"events":[]}),request,cancel)?;
    result["acquiredGrammarRevision"]=model.grammar["revision"].clone();
    result["semanticCorrespondencesPinned"]=json!(true);
    Ok(result)
}

fn unify_features(pattern: &Value, actual: &Features, bindings: &mut Features) -> Result<bool, String> {
    for (name, value) in pattern.as_object().ok_or("E_LANGUAGE_MODEL: feature pattern")? {
        let Some(actual) = actual.get(name) else { return Ok(false); };
        let value = value.as_str().ok_or("E_LANGUAGE_MODEL: string feature")?;
        if let Some(var) = value.strip_prefix('$') {
            if let Some(bound) = bindings.get(var) { if bound != actual { return Ok(false); } }
            else { bindings.insert(var.into(), actual.clone()); }
        } else if value != actual { return Ok(false); }
    }
    Ok(true)
}

fn resolve_features(pattern: &Value, bindings: &Features) -> Result<Option<Features>, String> {
    let mut result = Features::new();
    for (name, value) in pattern.as_object().ok_or("E_LANGUAGE_MODEL: feature pattern")? {
        let value = value.as_str().ok_or("E_LANGUAGE_MODEL: string feature")?;
        let value = if let Some(var) = value.strip_prefix('$') {
            let Some(bound) = bindings.get(var) else { return Ok(None); }; bound
        } else { value };
        result.insert(name.clone(), value.into());
    }
    Ok(Some(result))
}

fn feature_values(v: &Value) -> Result<Features, String> {
    serde_json::from_value(v.clone()).map_err(|e| format!("E_LANGUAGE_MODEL: features: {e}"))
}

/// Recipes use reserved *singleton* objects. Ordinary semantic objects,
/// including {"var":"x"}, are retained without interpretation by language.
fn instantiate(recipe: &Value, children: &BTreeMap<String, Value>, lexical: Option<&Value>) -> Result<Value, String> {
    match recipe {
        Value::Object(object) if object.len() == 1 && object.contains_key("$child") => {
            children.get(object["$child"].as_str().ok_or("E_SEMANTIC_RECIPE: child role")?)
                .cloned().ok_or("E_SEMANTIC_RECIPE: absent grounded child".into())
        }
        Value::Object(object) if object.len() == 1 && object.get("$lexical") == Some(&Value::Bool(true)) => {
            lexical.cloned().ok_or("E_SEMANTIC_RECIPE: absent lexical meaning".into())
        }
        Value::Object(object) if object.len() == 1 && object.contains_key("$literal") => Ok(object["$literal"].clone()),
        Value::Object(object) => object.iter().map(|(k,v)| Ok((k.clone(), instantiate(v,children,lexical)?)))
            .collect::<Result<serde_json::Map<_,_>,String>>().map(Value::Object),
        Value::Array(values) => values.iter().map(|v|instantiate(v,children,lexical)).collect::<Result<Vec<_>,_>>().map(Value::Array),
        value => Ok(value.clone()),
    }
}
