//! Derive a relational program from typed source identities and ordinary
//! quantified predicates. Output names are source-bound variables, not
//! application selectors. Unsupported clauses remain explicit obligations.
use super::*;
use super::requirement_original_data_model::Model;
use super::application_computation_project::HostPlan;
use control_language_structure::lexical_knowledge::Bank;

fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|s|!s.is_empty()).map(str::to_lowercase).collect()}
fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn cn(x:Value)->Value{json!({"op":"const","value":x})}
fn g(x:Value,key:&str)->Value{json!({"op":"get","value":x,"path":format!("/{}",esc(key))})}
fn rec(fields:impl IntoIterator<Item=(String,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn map(x:Value,n:&str,body:Value)->Value{json!({"op":"map","value":x,"itemName":n,"indexName":format!("index_{n}"),"body":body})}
fn filter(x:Value,n:&str,body:Value)->Value{json!({"op":"filter","value":x,"itemName":n,"indexName":format!("index_{n}"),"body":body})}
fn cmp(operator:&str,a:Value,z:Value)->Value{json!({"op":"compare","operator":operator,"args":[a,z]})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn atom(relation:&str,args:&[&str])->Value{json!({"relation":relation,"args":args})}
fn rule(head:Value,positive:Vec<Value>,negative:Vec<Value>,source:usize)->Value{json!({"head":head,"positive":positive,"negative":negative,"comparisons":[],"joinOrder":[],"sourceClause":source})}
fn port(kind:&str,arity:usize,input:bool)->Value{json!({"fields":if arity==1{vec![("entity",kind)]}else{vec![("entity",kind),("related",kind)]},"input":input})}
fn pred_name(field:&str,truth:bool)->String{format!("source_predicate_{}_{}",&hash(field)[..16],if truth{"true"}else{"false"})}
fn singular(s:&str)->String{if s.ends_with("ies")&&s.len()>3{format!("{}y",&s[..s.len()-3])}else if s.ends_with('s')&&s.len()>2{s[..s.len()-1].into()}else{s.into()}}
fn contains_role(w:&[String],role:&str)->bool{w.iter().any(|a|singular(a)==singular(role))}
fn lexical_ids(value:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for row in value["senses"].as_array().into_iter().flatten(){if let Some(id)=row["lexicalSense"]["synset"].as_str(){out.insert(id.into());}for id in row["originalSynset"]["similar"].as_array().into_iter().flatten().filter_map(Value::as_str){out.insert(id.into());}}out}
/// Exact source field binding or a source-lexical relation with negative
/// morphology independently supported by the actual adjective definition.
fn predicate(w:&[String],fields:&[String],bank:&mut Bank,c:&AtomicBool,b:&mut Budget)->Result<Option<(String,bool,Value)>,String>{
 let mut candidates=BTreeMap::new();
 for (i,t) in w.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source relational predicate".into());}let neg=i>0&&matches!(w[i-1].as_str(),"not"|"never"|"non");
  for f in fields{if t==f{candidates.insert((f.clone(),!neg),json!({"actualSourcePredicate":t,"actualField":f,"actualExplicitNegation":neg}));}}
 }
 if candidates.is_empty(){
  let mut source_fields=vec![];for f in fields{b.spend(1,1)?;let lexical=bank.lookup(f,Some("a"),"",c)?;let ids=lexical_ids(&lexical);if !ids.is_empty(){source_fields.push((f,lexical,ids));}}
  for (i,t) in w.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source relational concept association".into());}b.spend(1,1)?;let actual=bank.lookup(t,Some("a"),"",c)?;let direct_ids=lexical_ids(&actual);let explicit_neg=i>0&&matches!(w[i-1].as_str(),"not"|"never"|"non");
   for(f,source,ids)in &source_fields{let shared=ids.intersection(&direct_ids).cloned().collect::<Vec<_>>();if !shared.is_empty(){candidates.insert(((*f).clone(),!explicit_neg),json!({"actualSourcePredicate":t,"actualField":f,"actualExplicitNegation":explicit_neg,"actualSharedSourceConceptIds":shared,"actualOriginalPredicateConcept":actual,"actualOriginalFieldConcept":source}));}}
   let negative_definition=actual["senses"].as_array().into_iter().flatten().any(|s|s["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|words(s).iter().any(|x|matches!(x.as_str(),"not"|"without"|"lacking"))));if !negative_definition{continue;}
   for base in ["un","in","im","non"].into_iter().filter_map(|p|t.strip_prefix(p)).filter(|s|s.len()>2){b.spend(1,1)?;let positive=bank.lookup(base,Some("a"),"",c)?;let positive_ids=lexical_ids(&positive);if positive_ids.is_empty(){continue;}for(f,source,ids)in &source_fields{let shared=positive_ids.intersection(ids).cloned().collect::<Vec<_>>();if !shared.is_empty(){candidates.insert(((*f).clone(),explicit_neg),json!({"actualSourcePredicate":t,"actualField":f,"actualNegativeMorphologyBase":base,"actualSharedSourceConceptIds":shared,"actualOriginalNegativeDefinitionEvidence":actual,"actualOriginalPositiveConcept":positive,"actualOriginalFieldConcept":source}));}}}
  }
 }
 if candidates.len()!=1{return Ok(None);}let ((field,truth),proof)=candidates.into_iter().next().unwrap();b.memory(&proof)?;Ok(Some((field,truth,proof)))
}
fn file(path:&str,source:String)->Value{json!({"path":path,"sha256":hash(&source),"source":source})}
fn json_file_cli(objective:&str)->Option<(String,String,Value)>{let toks=objective.split_whitespace().map(|x|x.trim_matches(|c|matches!(c,'`'|'"'|'\''|'.'|','|';'|':'))).collect::<Vec<_>>();for t in toks.windows(4){if t[0]!="python"&&t[0]!="python3"{continue;}if !t[1].ends_with(".py")||!t[2].ends_with(".json")||!t[3].ends_with(".json"){continue;}if t[1].contains('/')||t[1].contains('\\')||t[1].contains("..")||!t[1].chars().all(|c|c.is_ascii_alphanumeric()||matches!(c,'_'|'-'|'.')){continue;}let source=r#"import argparse, json, os, sys, tempfile
from system import run

def object_from_pairs(pairs):
    value={}
    for key,item in pairs:
        if key in value: raise ValueError('duplicate JSON object field: '+key)
        value[key]=item
    return value

def invalid_number(token):
    raise ValueError('nonfinite JSON value: '+token)

def main():
    p=argparse.ArgumentParser(); p.add_argument('input'); p.add_argument('output'); a=p.parse_args()
    temporary=None
    try:
        with open(a.input,encoding='utf-8') as f: data=json.load(f,object_pairs_hook=object_from_pairs,parse_constant=invalid_number)
        result=run(data)
        with tempfile.NamedTemporaryFile(mode='w',encoding='utf-8',dir=os.path.dirname(os.path.abspath(a.output)),delete=False) as f:
            temporary=f.name; json.dump(result,f,ensure_ascii=False,allow_nan=False); f.flush(); os.fsync(f.fileno())
        os.replace(temporary,a.output); temporary=None
        return 0
    except Exception as e:
        print(str(e),file=sys.stderr); return 1
    finally:
        if temporary is not None:
            try: os.unlink(temporary)
            except FileNotFoundError: pass
if __name__=='__main__': sys.exit(main())
"#;return Some((t[1].into(),source.into(),json!({"actualOriginalCommandTokens":t,"actualAtomicOutputPublicationAfterSuccessfulComputation":true})));}None}
/// The original collection gives each relation its identity and argument
/// types. Quantifier scope is compiled to rule conjunction/negation, and a
/// recursive relationship is compiled to a finite least fixed point.
/// No result label or instance-specific expected answer selects these rules.
pub(super) fn acquire(q:&Value,host:&HostPlan,objective:&str,root:&str,model:&Model,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !super::source_relation_objective_generalized::requires_generalized(host,model){if let Some(candidate)=acquire_single_relation(q,host,objective,root,model,b,c)?{return Ok(Some(candidate));}}
 super::source_relation_objective_generalized::acquire(q,host,objective,root,model,b,c)
}
fn acquire_single_relation(q:&Value,host:&HostPlan,objective:&str,root:&str,model:&Model,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let [collection]=model.proof["actualOriginalCollectionStructureHypotheses"].as_array().map(Vec::as_slice).unwrap_or(&[])else{return Ok(None);};
 let Some(role)=collection["actualOriginalCollectionRole"].as_str()else{return Ok(None);};let Some(shape)=model.public.get(role)else{return Ok(None);};let Some(fields)=shape["items"]["fields"].as_object()else{return Ok(None);};let evidence=&collection["actualTypeConstraintsFromOriginalComputation"];
 let identities=fields.iter().filter(|(k,_)|evidence[*k].as_array().into_iter().flatten().any(|e|e["actualOriginalUniqueIdentityQualifier"]==true)).collect::<Vec<_>>();let [(id,id_shape)]=identities.as_slice()else{return Ok(None);};let Some(kind)=id_shape["kind"].as_str().filter(|k|matches!(*k,"string"|"integer"))else{return Ok(None);};
 let refs=fields.iter().filter(|(k,v)|v["kind"]=="array"&&v["items"]==**id_shape&&evidence[*k].as_array().into_iter().flatten().any(|e|e["actualReferenceTargetTypeDerivedFromOriginalDeclaration"]==true&&e["actualOriginalReferencedUniqueIdentityRole"]==**id)).collect::<Vec<_>>();let [(reference,_)]=refs.as_slice()else{return Ok(None);};let ref_proof=evidence[*reference].as_array().unwrap().iter().find(|e|e["actualReferenceTargetTypeDerivedFromOriginalDeclaration"]==true).unwrap();let entity_role=collection["actualOriginalElementRole"].as_str().unwrap_or(role);let ref_tokens=ref_proof["actualOriginalReferenceMemberTokens"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|token|singular(token)!=singular(role)&&singular(token)!=singular(entity_role)&&singular(token)!=singular(id)).collect::<Vec<_>>();
 let booleans=fields.iter().filter(|(_,v)|v["kind"]=="boolean").map(|(k,_)|k.clone()).collect::<Vec<_>>();if booleans.is_empty(){return Ok(None);}
 let clauses=super::super::repository_probe_objective::clause_spans(&host.core);let mut output_names=vec![];let mut output_span=None;
 for &(a,z) in &clauses{let text=host.core[a..z].trim();let low=text.to_lowercase();if !matches!(words(&low).first().map(String::as_str),Some("return"|"output"|"produce"|"emit")){continue;}let Some((_,tail))=low.split_once(" containing ").or_else(||low.split_once(" with "))else{continue;};let names=words(tail).into_iter().filter(|w|w!="and").collect::<Vec<_>>();if names.is_empty()||names.iter().any(|n|!n.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'))||names.iter().collect::<BTreeSet<_>>().len()!=names.len(){continue;}if output_span.is_some(){return Ok(None);}output_names=names;output_span=Some((a,z));}
 if output_names.is_empty(){return Ok(None);}
 let original_rows=json!({"op":"input","path":format!("/{}",esc(role))});let ids=map(original_rows.clone(),"source_row",g(v("source_row"),id));let unique_ids=json!({"op":"fold","value":ids.clone(),"initial":cn(json!([])),"itemName":"identity","indexName":"identity_index","accumulatorName":"identities","body":{"op":"if","condition":cmp("in",v("identity"),v("identities")),"then":v("identities"),"else":{"op":"concat","args":[v("identities"),{"op":"array","items":[v("identity")]}]}}});let valid_id=cmp("eq",len(ids.clone()),len(unique_ids));
 let edges=json!({"op":"fold","value":original_rows.clone(),"initial":cn(json!([])),"itemName":"source_row","indexName":"source_row_index","accumulatorName":"edges","body":{"op":"concat","args":[v("edges"),map(g(v("source_row"),reference),"source_ref",rec([("entity".into(),g(v("source_row"),id)),("related".into(),v("source_ref"))]))]}});
 let bad_ref=filter(edges.clone(),"edge",json!({"op":"not","value":cmp("in",g(v("edge"),"related"),ids.clone())}));let edge_checked=json!({"op":"assert","condition":{"op":"and","items":[valid_id,cmp("eq",len(bad_ref),cn(json!(0)))]},"code":"E_ORIGINAL_SOURCE_IDENTITY_OR_REFERENCE_INVALID","value":edges});
 let mut adapters=BTreeMap::from([("source_edges".into(),edge_checked)]);let mut relations=BTreeMap::from([("source_edges".into(),port(kind,2,true))]);
 for field in &booleans{for truth in [false,true]{let n=pred_name(field,truth);relations.insert(n.clone(),port(kind,1,true));adapters.insert(n,map(filter(original_rows.clone(),"source_row",cmp("eq",g(v("source_row"),field),cn(json!(truth)))),"source_row",rec([("entity".into(),g(v("source_row"),id))])));}}
 let mut rules=vec![];let mut domain_by_output=BTreeMap::<String,String>::new();let mut derivations=vec![];let mut bank=Bank::new(b.memory_limit()/4);let mut consumed=BTreeSet::new();
 // Named clauses are collected from source, then resolved as a dependency
 // graph. An earlier declaration need not appear before its consumer.
 let mut pending=Vec::<(String,usize,usize,String)>::new();for &(a,z) in &clauses{let text=host.core[a..z].trim().to_lowercase();for (i,name) in output_names.iter().enumerate(){if text.starts_with(&format!("{name} ")){let rest=&text[name.len()..];if rest.contains(" are ")||rest.starts_with(" is "){pending.push((format!("derived_{i}"),a,z,text.clone()));break;}}}}
 if pending.len()!=output_names.len(){return Ok(None);}while !pending.is_empty(){let mut next=vec![];let mut progress=false;for (name,a,z,text) in pending{let w=words(&text);let Some(copula)=w.iter().position(|v|matches!(v.as_str(),"is"|"are"))else{next.push((name,a,z,text));continue;};let stop=w.iter().skip(copula+1).position(|v|matches!(v.as_str(),"whose"|"that")).map(|i|copula+1+i).unwrap_or(w.len());let domain_words=&w[copula+1..stop];let near_identity=domain_words.iter().position(|v|singular(v)==singular(role)).filter(|i|*i>0).map(|i|&domain_words[i.saturating_sub(2)..i]);let Some((field,truth,grounding))=predicate(near_identity.unwrap_or(domain_words),&booleans,&mut bank,c,b)?else{next.push((name,a,z,text));continue;};let domain=pred_name(&field,truth);let mut additions=vec![];let mut new_relations=BTreeMap::new();let referenced=contains_role(&w,reference)||ref_tokens.iter().any(|v|contains_role(&w,v));
 if let Some(i)=w.iter().position(|v|v=="whose") {let rest=&w[i+1..];if !referenced||!rest.iter().any(|v|v=="all"){next.push((name,a,z,text));continue;}let Some((other,other_truth,other_grounding))=predicate(rest.iter().position(|v|matches!(v.as_str(),"is"|"are")).map(|i|&rest[i+1..]).unwrap_or(rest),&booleans,&mut bank,c,b)?else{next.push((name,a,z,text));continue;};let failed=format!("{name}_counterexample");new_relations.insert(failed.clone(),port(kind,1,false));additions.push(rule(atom(&failed,&["x"]),vec![atom("source_edges",&["x","y"])],vec![atom(&pred_name(&other,other_truth),&["y"])],a));additions.push(rule(atom(&name,&["x"]),vec![atom(&domain,&["x"])],vec![atom(&failed,&["x"])],a));derivations.push(json!({"actualQuantifier":"universal over declared reference relationship","actualSourcePredicateGrounding":other_grounding,"actualNativeCounterexampleRelation":failed}));
 }else if w.windows(2).any(|p|p[0]=="every"&&p[1]=="other"){let alternatives=domain_by_output.iter().filter(|(_,d)|*d==&domain).map(|(n,_)|n.clone()).collect::<Vec<_>>();if alternatives.len()!=1{next.push((name,a,z,text));continue;}additions.push(rule(atom(&name,&["x"]),vec![atom(&domain,&["x"])],vec![atom(&alternatives[0],&["x"])],a));
 }else if referenced&&w.iter().any(|v|v=="cycle"||v=="cycles")&&w.iter().any(|v|v=="belongs"||v=="member"){let restricted=format!("{name}_eligible_edges");let reach=format!("{name}_reachability");new_relations.insert(restricted.clone(),port(kind,2,false));new_relations.insert(reach.clone(),port(kind,2,false));additions.push(rule(atom(&restricted,&["x","y"]),vec![atom("source_edges",&["x","y"]),atom(&domain,&["x"]),atom(&domain,&["y"])],vec![],a));additions.push(rule(atom(&reach,&["x","y"]),vec![atom(&restricted,&["x","y"])],vec![],a));additions.push(rule(atom(&reach,&["x","z"]),vec![atom(&reach,&["x","y"]),atom(&restricted,&["y","z"])],vec![],a));additions.push(rule(atom(&name,&["x"]),vec![atom(&reach,&["x","x"])],vec![],a));
 }else{next.push((name,a,z,text));continue;}
 new_relations.insert(name.clone(),port(kind,1,false));relations.extend(new_relations);rules.extend(additions);domain_by_output.insert(name.clone(),domain);derivations.push(json!({"actualOriginalOutputRelation":name,"actualSourceClauseSpan":host.span((a,z)),"actualSourceClause":text,"actualPredicateGrounding":grounding}));consumed.insert((a,z));progress=true;}
 if !progress{return Ok(None);}pending=next;}
 let returns=(0..output_names.len()).map(|i|format!("derived_{i}")).collect::<Vec<_>>();let semantics=json!({"relations":relations,"rules":rules,"strata":{},"returns":returns});let output=rec(output_names.iter().enumerate().map(|(i,name)|(name.clone(),map(g(v("original_source_relation_results"),&returns[i]),"result_row",g(v("result_row"),"entity")))));
 let constructed=super::super::relational_fixed_point_invention::compile_source_bound_rules(&semantics,&adapters,&output,b,c)?;let p=&constructed["program"];let input_shape=json!({"kind":"record","fields":model.public,"additional":false});let output_shape=json!({"kind":"record","fields":output_names.iter().map(|n|(n.clone(),json!({"kind":"array","items":id_shape}))).collect::<BTreeMap<_,_>>(),"additional":false});
 let local_file_cli=json_file_cli(objective);let sort_requested=words(objective).iter().any(|w|w=="sorted");let explicit_target=q["targetLanguage"].as_str().and_then(super::super::source_backends::canonical);if q["targetLanguage"].is_string()&&explicit_target.is_none(){return Ok(None);}
 let (mut files,target,backend_complete)=if local_file_cli.is_some(){if explicit_target.is_some_and(|s|s!="python"){return Ok(None);}let files=super::super::repository_system_invention::package_ordinary_python_project("from source_program import solve\n",&input_shape,&output_shape,objective)?;(files,json!({"selectedLanguage":"python","actualOriginalFileCommandTarget":true}),true)}else{
   super::super::repository_system_invention::package_invented_algorithm(p,&input_shape,&output_shape,objective,&[])?
 };
 if files.is_empty(){return Ok(None);}if explicit_target.is_some_and(|language|target["selectedLanguage"]!=language){return Ok(None);}
 // The inferred native relation graph is independent of the host. A file
 // command is merely one optional presentation of its typed results. For
 // Python, every authorized host entry (CLI or local application) uses
 // the same actual source program and requested ordering, not two solvers.
 let mut ordering_supported=!sort_requested;let mut cli_evidence=Value::Null;
 if target["selectedLanguage"]=="python"{
   let emitted=super::super::source_backends::emit(&json!({"program":p,"language":"python"}))?;if emitted["pythonInputAbi"]!="exact complete native input value"{return Ok(None);}let mut source=nonempty(&emitted["generatedFiles"][0],"source")?.to_owned();
   if sort_requested{if !source.contains("def solve(argument):"){return Ok(None);}source=source.replacen("def solve(argument):","def _relation_result(argument):",1);source.push_str("\n\ndef solve(argument):\n    result=_relation_result(argument)\n    return {name: sorted(values) for name, values in result.items()}\n");ordering_supported=true;}
   for (path,text) in [("source_program.py",source),("engine.py","from source_program import solve\n".to_owned())]{let replacement=file(path,text);if let Some(row)=files.iter_mut().find(|r|r["path"]==path){*row=replacement}else{files.push(replacement);}}
   if let Some((path,source,evidence))=local_file_cli{if files.iter().any(|r|r["path"]==path){return Ok(None);}files.push(file(&path,source));cli_evidence=evidence; if let Some(row)=files.iter_mut().find(|r|r["path"]=="README.md"){if let Some(usage)=cli_evidence["actualOriginalCommandTokens"].as_array(){let command=usage.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");let readme=format!("{}\n\nRequested file invocation: `{}`\nThe output path is replaced only after successful validation and computation.\n",row["source"].as_str().unwrap_or(""),command);*row=file("README.md",readme);}}}
 }
 let graph=output_names.iter().enumerate().map(|(i,name)|json!({"name":name,"actualNativeDerivedRelation":returns[i],"actualRelationalRulesFromOriginalObjective":true})).collect::<Vec<_>>();let host_candidate=super::application_computation_project::integrate(host,objective,&mut files,&target,&input_shape,&output_shape,p,&json!(graph))?;
 let unreviewed=clauses.iter().filter(|s|!consumed.contains(s)&&Some(**s)!=output_span&&!model.consumed.iter().any(|(a,z)|*a<=s.0&&s.1<=*z)).map(|(a,z)|json!({"actualOriginalSpan":host.span((*a,*z)),"actualOriginalUnreviewedClause":&host.core[*a..*z]})).collect::<Vec<_>>();
 let out=json!({"schema":"asterion.control.original-invented-typed-project/1","state":"native-original-relational-source-candidate","originalObjective":objective,"sourceRoot":root,"actualOriginalDataModel":model.proof,"actualOriginalRelationalConstruction":constructed,"actualOriginalSourceRuleDerivations":derivations,"actualOriginalPackageBoundary":cli_evidence,"actualOriginalSourceComputationApplication":host_candidate,"targetLanguageSelection":target,"actualTargetBackendPackageGenerated":backend_complete,"actualOriginalOrderingRequested":sort_requested,"actualRequestedBackendOrderingConstructed":ordering_supported,"derivedPublicInputInterface":input_shape,"derivedPublicOutputInterface":output_shape,"program":p,"generatedFiles":files,"actualRemainingOriginalUnreviewedObligations":unreviewed,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"completeTargetSourcePackage":false,"actualHostCompilationEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"receipt":b.receipt()});b.memory(&out)?;Ok(Some(out))
}
