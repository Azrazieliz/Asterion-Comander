//! Derive candidate-side behavioral examples from the original lifecycle
//! requirement model, before inspecting any generated implementation output.
//! These are useful executable self-checks, never independently authored
//! acceptance evidence or proof that the inferred original intent is correct.
use super::{Entity,Edge,sha};
use serde_json::{json,Value};
use std::collections::BTreeMap;
fn command(symbol:&str)->String{symbol.replace('_',"-")}
fn step(symbol:&str,input:Value,expect:Value)->Value{json!({"command":command(symbol),"input":input,"expected":expect})}
fn one_subset(v:Value)->Value{json!({"ok":true,"resultSubset":v})}
fn list_subset(v:Value)->Value{json!({"ok":true,"resultCount":1,"firstResultSubset":v})}
fn registration(e:&Entity,id:&str,label:&str)->Value{step(&format!("{}_{}",e.create,e.name),json!({"id":id,"label":label}),one_subset(json!({"id":id,"label":label})))}
fn case(id:String,source:Vec<Value>,steps:Vec<Value>)->Value{json!({"caseId":id,"originalRequirementSources":source,"steps":steps,"separateProcessPerStep":true,"sourceDerivedHypothesisNotIndependentOracle":true})}
fn span(a:usize,z:usize,role:&str)->Value{json!({"originalByteSpan":[a,z],"role":role})}
pub(super) fn derive(objective:&str,entities:&BTreeMap<String,Entity>,edges:&[Edge])->Value{
 let mut cases=Vec::new();
 for entity in entities.values(){
    let input_id=format!("probe-{}-α",entity.name);let next=format!("probe-{}-β",entity.name);let register=format!("{}_{}",entity.create,entity.name);
    let steps=vec![registration(entity,&input_id,"Original example A"),registration(entity,&next,"Original example B"),
        step(&register,json!({"id":input_id,"label":"Unintended replacement"}),json!({"ok":false,"nonzeroExit":true}))];
    cases.push(case(format!("entity-{}-distinct-and-duplicate",entity.name),vec![span(entity.source.0,entity.source.1,"original registration; distinct unique identity is a derived architecture invariant")],steps));
 }
 for edge in edges{
    let (Some(a),Some(b))=(entities.get(&edge.subject),entities.get(&edge.participant))else{continue;};
    let subject_id=format!("probe-{}-a",a.name);let participant_id=format!("probe-{}-b",b.name);let alternative=format!("probe-{}-c",b.name);
    let open=format!("{}_{}",edge.action,a.name);let history=format!("history_{}_{}_{}",edge.action,a.name,b.name);
    let subject_key=format!("{}_id",a.name);let participant_key=format!("{}_id",b.name);
    let mut relation=json!({"opened_at":"2031-02-03T08:00:00.000000+00:00"});relation[subject_key.as_str()]=json!(subject_id);relation[participant_key.as_str()]=json!(participant_id);
    if edge.due.is_some(){relation["due_at"]=json!("2031-02-04T08:00:00.000000+00:00");}
    let mut row=json!({"closed_at":null});row[subject_key.as_str()]=json!(subject_id);row[participant_key.as_str()]=json!(participant_id);
    let mut workflow=vec![registration(a,&subject_id,"Resource example"),registration(b,&participant_id,"Participant example"),registration(b,&alternative,"Independent alternative participant")];
    let mut sources=vec![span(edge.source.0,edge.source.1,"original relation activation"),span(a.source.0,a.source.1,"original registered resource"),span(b.source.0,b.source.1,"original registered participant")];
    let mut bad=relation.clone();bad[subject_key.as_str()]=json!("unregistered-example");workflow.push(step(&open,bad,json!({"ok":false,"nonzeroExit":true})));
    let mut bad=relation.clone();bad[participant_key.as_str()]=json!("unregistered-example");workflow.push(step(&open,bad,json!({"ok":false,"nonzeroExit":true})));
    workflow.push(step(&history,json!({}),json!({"ok":true,"resultCount":0})));workflow.push(step(&open,relation.clone(),one_subset(row.clone())));workflow.push(step(&history,json!({}),list_subset(row.clone())));
    if let Some((x,z))=edge.unique{let mut dup=relation.clone();dup[participant_key.as_str()]=json!(alternative);workflow.push(step(&open,dup,json!({"ok":false,"nonzeroExit":true})));workflow.push(step(&history,json!({}),list_subset(row.clone())));sources.push(span(x,z,"original duplicate rejection"));}
    if let Some((x,z))=edge.due{let overdue=format!("overdue_{}",a.name);
        workflow.push(step(&overdue,json!({"as_of":"2031-02-04T08:00:00.000000+00:00"}),json!({"ok":true,"resultCount":0})));
        workflow.push(step(&overdue,json!({"as_of":"2031-02-04T08:00:01.000000+00:00"}),list_subset(row.clone())));sources.push(span(x,z,"original overdue query; boundary semantics derived"));}
    if let Some((verb,(x,z)))=&edge.end{let close=format!("{}_{}",verb,a.name);let mut closed_input=json!({"closed_at":"2031-02-05T08:00:00.000000+00:00"});closed_input[subject_key.as_str()]=json!(subject_id);let mut closed=row.clone();closed["closed_at"]=json!("2031-02-05T08:00:00.000000+00:00");workflow.push(step(&close,closed_input,one_subset(closed.clone())));workflow.push(step(&history,json!({}),list_subset(closed)));if edge.due.is_some(){workflow.push(step(&format!("overdue_{}",a.name),json!({"as_of":"2031-02-06T08:00:00.000000+00:00"}),json!({"ok":true,"resultCount":0})));}sources.push(span(*x,*z,"original termination with retained history"));}
    cases.push(case(format!("{}-complete-persistent-workflow",open),sources,workflow));
 }
 json!({"schema":"asterion.control.original-goal-derived-lifecycle-scenarios/1","originalObjectiveSha256":sha(objective),"cases":cases,"scenarioSource":"original requirement architecture before candidate execution","expectedValuesWereNotReadFromCandidateOutputs":true,"generatedSyntheticInputExamples":true,"independentOriginalAcceptanceEvidence":false,"actualExecutionEstablished":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false})
}
