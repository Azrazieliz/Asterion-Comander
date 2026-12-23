//! Ordinary conversation can begin product definition from the original
//! idea, with actual native architecture proposals and durable owner choice.
//! No product requirements, source edits, or approved decisions are
//! invented by a capability match.
use super::*;
const FIELD:&str="productArchitectureDraft";
const SCHEMA:&str="asterion.control.product-definition-dialogue/1";
fn descriptors()->Vec<Value>{vec![
    json!({"id":"product.define","title":"Design and define a software product architecture from original ideas","description":"Develop product responsibilities, decide architecture boundaries, compare component designs, define behavior and source ownership before implementation.","sourceKind":"original-owner-idea","inputFields":["objective"],"argumentContracts":[{"name":"objective","role":"original-user-objective"}],"pure":true,"publicationAuthorized":false}),
    json!({"id":"product.construct","title":"Implement new source components from a reviewed product architecture","description":"Construct actual typed software components and source files from approved product behavior, original value contracts and independently evaluated examples.","sourceKind":"reviewed-product-design","inputFields":["objective","reviewed-design"],"argumentContracts":[{"name":"objective","role":"original-user-objective"},{"name":"reviewed-design","role":"approved-product-contract"}],"pure":true,"publicationAuthorized":false}),
    json!({"id":"source.research","title":"Investigate and answer an unfamiliar question from actual evidence","description":"Find relevant facts and source evidence to understand a question, compare explanations and report established conclusions.","sourceKind":"reviewed-evidence","inputFields":["objective","reviewed-source"],"argumentContracts":[{"name":"objective","role":"original-user-objective"}],"pure":true,"publicationAuthorized":false})
]}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[FIELD]["body"]["sourceDependencies"].as_array().into_iter().flatten()
        .chain(s.discourse["earlierProductArchitectureDrafts"].as_array().into_iter().flatten().flat_map(|record|record["body"]["sourceDependencies"].as_array().into_iter().flatten()))
        .filter_map(Value::as_str)
}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(FIELD);row.remove("earlierProductArchitectureDrafts");}}
fn format_outline(outline:&Value)->String{
    let mut result=String::from("Let's define the product before writing code. Here is a candidate scope based on your original idea, not a finished design.");
    for row in outline["requirements"].as_array().into_iter().flatten(){let text=row["text"].as_str().unwrap_or("").trim();
        if !text.is_empty(){result.push_str("\n• ");if row["kind"]=="constraint"{result.push_str("Constraint: ");}result.push_str(text);}
    }
    result.push_str("\n\nArchitecture options:");
    for(i,row)in outline["alternatives"].as_array().into_iter().flatten().enumerate(){result.push_str(&format!("\n{}. {}",i+1,row["name"].as_str().unwrap_or("Candidate")));
        if let Some(components)=row["components"].as_array(){for component in components{result.push_str(&format!("\n   • {}",component["candidateName"].as_str().filter(|v|!v.is_empty()).unwrap_or("Proposed responsibility")));}}
    }
    if let Some(contract)=outline["alternatives"].as_array().into_iter().flatten().find_map(|r|r.get("systemContract")){
        let assumptions=contract["architecture"]["engineeringAssumptions"].as_array().into_iter().flatten();
        for assumption in assumptions{if let Some(proposal)=assumption["proposal"].as_str(){result.push_str(&format!("\nProposed engineering default for {}: {proposal}",assumption["entity"].as_str().unwrap_or("the system")));}}
        result.push_str(&format!("\nI derived {} prospective workflow scenarios with {} steps from the stated entities, relations, and operation contracts. The cases are specification-derived, not original independent observations. Select the architecture to review the exact source platform; no manually authored examples are required for these explicit requirements.",contract["scenarioCount"],contract["workflowSteps"]));
    }else{result.push_str("\nWhich architecture should we explore? We still need concrete behavior examples and ownership decisions before constructing the source.");}
    result
}
/// Prefer a complete executable contract when the original product
/// objective describes an actual interconnected state system. It remains
/// a reviewable architecture, not permission to change source or publish.
fn system_outline(s:&Interaction,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
    let candidate=super::super::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.system.design","idea":s.text,"sourceRoot":s.source,"grant":{"memoryBytes":memory}}),cancel)?;
    if candidate["state"]!="executable-system-contract-proposed"{return Ok(None);}
    let body=&candidate["body"];let spec=&body["specification"];
    // Require an explicit original product target as well as derived
    // complete behavior. Do not treat arbitrary state-related questions
    // as instructions to launch the engineering workshop.
    let requirements=spec["requirements"].as_array().ok_or("E_PRODUCT: system requirement source")?;
    if !requirements.iter().any(|r|r["role"]=="product-target"){return Ok(None);}
    let requirements=requirements.iter().map(|r|{let mut source=r["source"].clone();source["kind"]=json!("responsibility");source["role"]=r["role"].clone();source}).collect::<Vec<_>>();
    let components=body["architecture"]["components"].as_array().ok_or("E_PRODUCT: source system components")?.iter().enumerate().map(|(i,r)|json!({"component":i+1,"candidateName":r["id"],"responsibilities":r["responsibility"]})).collect::<Vec<_>>();
    let cases=body["scenarioSuite"].as_array().ok_or("E_PRODUCT: prospective system scenarios")?;
    let scenario_count=cases.len();let workflow_steps=cases.iter().map(|r|r["steps"].as_array().map_or(0,Vec::len)).sum::<usize>();
    Ok(Some(json!({"schema":"asterion.control.product-idea-outline/1","state":"architecture-hypotheses","originalIdea":s.text,"requirements":requirements,"globalConstraints":[],
        "alternatives":[{"name":"interconnected source-derived executable system","components":components,"proposedComponentCount":components.len(),
        "systemContract":{"designDigest":candidate["designDigest"],"entityCount":spec["entities"].as_object().map_or(0,|v|v.len()),"scenarioCount":scenario_count,"workflowSteps":workflow_steps,
        "architecture":body["architecture"],"caseOrigin":"specification-derived; not independent original observations","externalEffectsAuthorized":false}}],
        "architectureEstablished":false,"ownerReviewRequired":true,"externalEffectsAuthorized":false,"generalEngineeringQualified":false})))
}
fn record_outline(s:&mut Interaction,outline:Value)->Result<bool,String>{
    let choices=outline["alternatives"].as_array().into_iter().flatten().map(|row|row["name"].clone()).collect::<Vec<_>>();
    if choices.is_empty(){return Ok(false);}
    let previous=s.discourse.get(FIELD).cloned().filter(Value::is_object);
    let predecessor=previous.as_ref().and_then(|row|row["digest"].as_str()).map(str::to_owned);
    let body=json!({"schema":SCHEMA,"originalSource":s.source,"originalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"modelRevision":s.model["revision"],
        "outline":outline,"choices":choices,"sourceDependencies":[s.source],"predecessorDraft":predecessor,"decision":Value::Null,"behaviorExamples":{},"inferredDeclarations":{}});
    let pin=digest("control.product-dialogue",&body)?;
    if !s.discourse.is_object(){s.discourse=json!({});}
    if let Some(previous)=previous{let history=s.discourse["earlierProductArchitectureDrafts"].as_array_mut();
        if let Some(history)=history{history.push(previous);}else{s.discourse["earlierProductArchitectureDrafts"]=json!([previous]);}}
    s.discourse[FIELD]=json!({"body":body,"digest":pin});
    let public=choices.iter().enumerate().map(|(i,name)|json!({"option":i+1,"label":name})).collect::<Vec<_>>();
    s.meaning=json!({"act":"product-architecture-proposal","source":s.source});s.answers=json!({"status":"product-architecture-proposed","outline":outline,"options":public,"architectureEstablished":false,"externalEffectsAuthorized":false});
    s.responses.clear();s.response_meanings.clear();s.response_index=0;s.responses.push(json!({"text":format_outline(&outline)}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
    experience(s,"engineering.product-architecture-proposal",1,None,Value::Null);Ok(true)
}
pub(super) fn try_system(s:&mut Interaction,memory:u64,cancel:&AtomicBool)->Result<bool,String>{
    if !s.objective_analysis_authorized||!s.meaning.is_null(){return Ok(false);}
    match system_outline(s,memory,cancel){Ok(Some(outline))=>record_outline(s,outline),Ok(None)=>Ok(false),Err(error)if error.starts_with("E_RESOURCE")||error.starts_with("E_PRODUCT")=>Ok(false),Err(error)=>Err(error)}
}
pub(super) fn propose(s:&mut Interaction,structure:&control_language_structure::StructureModel,semantic:&control_language_structure::semantic_graph::SemanticGraphModel,boundary:&control_language_structure::boundary::BoundaryModel,memory:u64,cancel:&AtomicBool)->Result<bool,String>{
    if s.meaning!=Value::Null{return Ok(false);}
    if try_system(s,memory,cancel)?{return Ok(true);}
    let result=control_language_structure::objective::formulate_document(structure,Some(semantic),Some(boundary),&s.text,&descriptors(),memory,cancel)?;
    let Some(top)=result["hypotheses"].as_array().and_then(|rows|rows.first())else{return Ok(false);};
    if !matches!(top["capability"].as_str(),Some("product.define"|"product.construct")){return Ok(false);}
    // An actual high lexical/lemma predicate match to the registered design
    // operation is needed, not generic similarity to an arbitrary question.
    let matched=top["clauseEvidence"].as_array().into_iter().flatten().filter(|row|row["primary"]==true)
        .flat_map(|row|row["evidence"].as_array().into_iter().flatten()).any(|row|row["role"]=="predicate"&&
            matches!(row["basis"].as_str(),Some("exact-original-form"|"learned-original-lemma"))&&row["score"].as_f64().unwrap_or(0.)>=0.95);
    if !matched{return Ok(false);}
    if top["capability"]=="product.construct"{
        let Some(record)=s.discourse.get(FIELD).cloned()else{return Ok(false);};let body=&record["body"];
        if body["schema"]!=SCHEMA||body["modelRevision"]!=s.model["revision"]||record["digest"]!=digest("control.product-dialogue",body)?||!body["decision"].is_object(){return Ok(false);}
        if !s.objective_catalog["descriptors"].as_array().into_iter().flatten().any(|d|d["id"]=="product.workshop_design"){return Ok(false);}
        // After the owner decides the product direction, an ordinary request
        // to implement may inspect reviewed original repository contracts
        // even before manually authored value examples exist. A recovered
        // source contract remains a design hypothesis requiring approval.
        let plan=json!({"kind":"local-work","capability":"product.workshop_design","inputs":{"objective":body["outline"]["originalIdea"],"workshopDigest":record["digest"]}});
        s.meaning=json!({"act":"invoke","arguments":plan,"utteranceSource":s.source,"acquiredInvocation":true,"operandSources":body["sourceDependencies"]});
        s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;s.pending=None;
        s.answers=json!({"status":"product-workshop-design-ready","architectureEstablished":false,"externalEffectsAuthorized":false});
        return Ok(true);
    }
    if top["readyForReview"]!=true{return Ok(false);}
    let outline=super::super::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.product.outline","idea":s.text,"sourceRoot":s.source,"grant":{"memoryBytes":memory}}),cancel)?;
    if outline["state"]!="architecture-hypotheses"||outline["architectureEstablished"]!=false||outline["externalEffectsAuthorized"]!=false{return Ok(false);}
    record_outline(s,outline)
}
pub(super) fn choose(s:&mut Interaction)->Result<bool,String>{
    let Some(record)=s.discourse.get(FIELD).cloned()else{return Ok(false);};let body=&record["body"];
    if body["decision"].is_object(){return Ok(false);}
    if body["schema"]!=SCHEMA||record["digest"]!=digest("control.product-dialogue",body)?||body["modelRevision"]!=s.model["revision"]{
        clear(s);return Ok(false);
    }
    let Some(choices)=body["choices"].as_array()else{return Ok(false);};
    let Some(index)=dialogue::select_option(&s.text,choices)else{return Ok(false);};
    let selected=body["outline"]["alternatives"].get(index).ok_or("E_PRODUCT: architecture candidate choice")?.clone();
    let mut updated=body.clone();updated["decision"]=json!({"source":s.source,"alternative":index+1,"selected":selected,"architectureQualified":false,"sourceChangesAuthorized":false});
    updated["sourceDependencies"].as_array_mut().ok_or("E_PRODUCT: original idea attribution")?.push(json!(s.source));
    let pin=digest("control.product-dialogue",&updated)?;s.discourse[FIELD]=json!({"body":updated,"digest":pin});
    if selected["systemContract"].is_object(){
        let registered=s.objective_catalog["descriptors"].as_array().into_iter().flatten().any(|d|d["id"]=="product.workshop_design");
        if registered{
            let plan=json!({"kind":"local-work","capability":"product.workshop_design","inputs":{"objective":updated["outline"]["originalIdea"],"workshopDigest":pin}});
            s.meaning=json!({"act":"invoke","arguments":plan,"utteranceSource":s.source,"acquiredInvocation":true,"operandSources":updated["sourceDependencies"]});
            s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;s.pending=None;
            s.answers=json!({"status":"product-workshop-design-ready","architectureEstablished":false,"externalEffectsAuthorized":false});
            return Ok(true);
        }
    }
    let response=format!("Recorded the architecture direction: {}. Next we need to define each component's expected inputs, outputs and failure conditions. Give a concrete input and expected output, for example name=Alice → Hello Alice. For several components, prefix the example with its component number. I will preserve the original examples and reserve separate cases for verification.",selected["name"].as_str().unwrap_or("selected candidate"));
    s.meaning=json!({"act":"confirm-product-architecture-direction","source":body["originalSource"],"confirmationSource":s.source});
    s.answers=json!({"status":"product-architecture-direction-recorded","decision":updated["decision"],"architectureEstablished":false,"externalEffectsAuthorized":false});
    s.responses.clear();s.response_meanings.clear();s.response_index=0;s.responses.push(json!({"text":response}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}

fn split_outside(text:&str,separator:char)->Option<Vec<&str>>{
    let mut result=vec![];let mut start=0;let mut quote=None;let mut escaped=false;let mut depth=0i32;
    for (at,ch)in text.char_indices(){
        if escaped{escaped=false;continue;}if quote.is_some(){if ch=='\\'{escaped=true;}else if quote==Some(ch){quote=None;}continue;}
        if matches!(ch,'"'|'\''){quote=Some(ch);continue;}if matches!(ch,'['|'{'|'('){depth+=1;}else if matches!(ch,']'|'}'|')'){depth-=1;if depth<0{return None;}}
        if ch==separator&&depth==0{result.push(&text[start..at]);start=at+ch.len_utf8();}
    }
    if quote.is_some()||depth!=0{return None;}result.push(&text[start..]);Some(result)
}
fn value(text:&str)->Option<Value>{
    let literal=text.trim();if literal.is_empty(){return None;}
    if let Ok(value)=serde_json::from_str(literal){return Some(value);}
    // Quoted natural strings and plain user-provided text are data, never
    // Kotlin, shell or other ambient executable expressions.
    if literal.starts_with('\'')&&literal.ends_with('\'')&&literal.len()>=2{return Some(json!(&literal[1..literal.len()-1]));}
    Some(json!(literal))
}
fn behavior_example(text:&str)->Option<(Option<usize>,Value,Value)>{
    let original=text.trim();let mut body=original;let mut component=None;
    if original.to_lowercase().starts_with("component "){
        let(prefix,rest)=original.split_once(':')?;component=Some(prefix["component ".len()..].trim().parse::<usize>().ok()?);body=rest.trim();
    }
    let(left,right)=if let Some(pair)=body.split_once('→'){pair}else{body.split_once("->")?};
    let mut inputs=serde_json::Map::new();for field in split_outside(left,',')?{
        let(name,raw)=field.split_once('=')?;let name=name.trim();
        if name.is_empty()||!name.chars().enumerate().all(|(i,ch)|if i==0{ch.is_alphabetic()||ch=='_'}else{ch.is_alphanumeric()||ch=='_'})||inputs.contains_key(name){return None;}
        inputs.insert(name.into(),value(raw)?);
    }
    if inputs.is_empty(){return None;}Some((component,Value::Object(inputs),value(right)?))
}
fn recordable_components(body:&Value)->Vec<Value>{
    let selected=&body["decision"]["selected"];
    if let Some(rows)=selected["components"].as_array(){return rows.clone();}
    let ids=body["outline"]["requirements"].as_array().into_iter().flatten().filter(|row|row["kind"]=="responsibility").map(|row|row["id"].clone()).collect::<Vec<_>>();
    vec![json!({"component":1,"candidateName":"productBehavior","responsibilities":ids})]
}
/// Explicit original input/output examples in an ordinary product workshop.
/// The draft owns the source identity and partitions; no test cases are
/// fabricated, and held behavior never enters interface inference.
pub(super) fn example(s:&mut Interaction)->Result<bool,String>{
    let Some((choice,input,output))=behavior_example(&s.text)else{return Ok(false);};
    let Some(record)=s.discourse.get(FIELD).cloned()else{return Ok(false);};let body=&record["body"];
    if body["schema"]!=SCHEMA||record["digest"]!=digest("control.product-dialogue",body)?||!body["decision"].is_object(){return Ok(false);}
    if !registered_utterance(&s.source)&&!(s.objective_analysis_authorized&&s.source.strip_prefix("transient:").is_some_and(|id|id.len()==64&&id.bytes().all(|c|c.is_ascii_hexdigit()))){return Ok(false);}
    // Transient direct-owner workshop data may live in the returned scoped
    // context; only the host's history permission can retain that context.
    let components=recordable_components(body);
    let index=match choice{Some(n)if n>0&&n<=components.len()=>n-1,None if components.len()==1=>0,_=>{
        s.meaning=json!({"act":"product-example-clarification"});s.answers=json!({"status":"product-example-needs-component","architectureEstablished":false,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":"Which proposed component should own this example? Prefix it with the component number from the architecture choices."}));s.phase="done".into();return Ok(true);
    }};
    let component=&components[index];let component_id=(index+1).to_string();let mut updated=body.clone();
    if !updated["behaviorExamples"][&component_id].is_array(){updated["behaviorExamples"][&component_id]=json!([]);}
    let rows=updated["behaviorExamples"][&component_id].as_array_mut().ok_or("E_PRODUCT: behavior example journal")?;
    if rows.iter().any(|row|row["input"]==input&&row["output"]!=output){
        s.meaning=json!({"act":"product-example-conflict"});s.answers=json!({"status":"product-example-conflict","architectureEstablished":false,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":"That input already has a different expected output in this product draft. Which behavior should be authoritative? I haven't overwritten the earlier decision."}));s.phase="done".into();return Ok(true);
    }
    if rows.iter().any(|row|row["sourceRoot"]==s.source||row["input"]==input&&row["output"]==output){
        s.meaning=json!({"act":"product-example-repeated"});s.answers=json!({"status":"product-example-repeated","architectureEstablished":false,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":"That example is already retained. A different original example is needed for independent verification."}));s.phase="done".into();return Ok(true);
    }
    let partition=if rows.iter().filter(|row|row["partition"]=="fit").count()<2{"fit"}else if rows.iter().all(|row|row["partition"]!="candidate-selection"){"candidate-selection"}else{"final-evaluation"};
    rows.push(json!({"id":s.source,"sourceRoot":s.source,"originalText":s.text,"originalSha256":asterion_store::persistence::hash(s.text.as_bytes()),"input":input,"output":output,"partition":partition}));
    let fit=rows.iter().filter(|row|row["partition"]=="fit").cloned().collect::<Vec<_>>();let selection=rows.iter().filter(|row|row["partition"]=="candidate-selection").count();let final_count=rows.iter().filter(|row|row["partition"]=="final-evaluation").count();
    let mut note=format!("I retained this {} example for component {}.",partition.replace('-'," "),index+1);
    if fit.len()>=2{
        let raw_name=component["candidateName"].as_str().filter(|name|!name.is_empty()).unwrap_or("productBehavior");
        let name=raw_name.chars().filter(|c|c.is_alphanumeric()||*c=='_').collect::<String>();
        let upper=name.chars().next().map(|c|c.to_uppercase().collect::<String>()+&name[c.len_utf8()..]).unwrap_or_else(||"Component".into());
        match crate::reasoning::source::kotlin::infer_new_declaration(&format!("src/main/kotlin/proposed/product/{upper}.kt"),"proposed.product",&name,&fit){
            Ok(declaration)=>{updated["inferredDeclarations"][&component_id]=declaration.clone();
                note.push_str(&format!(" Proposed Kotlin interface: {}({}) → {}.",name,declaration["parameters"].as_array().into_iter().flatten().map(|row|format!("{}: {}",row["name"].as_str().unwrap_or("input"),row["type"].as_str().unwrap_or("?"))).collect::<Vec<_>>().join(", "),declaration["returnType"].as_str().unwrap_or("?")));
            },
            Err(error)=>{note.push_str(" The examples do not yet establish a compatible value interface. ");note.push_str(&error);}
        }
    }
    if selection==0{note.push_str(" Next, give a separate example for candidate selection.");}
    else if final_count==0{note.push_str(" Next, give a different original case to reserve for final verification.");}
    else{note.push_str(" This component now has separated fitting, selection and final behavior evidence. We still need reviewed source mechanisms and an approved implementation architecture before generating its source.");}
    updated["sourceDependencies"].as_array_mut().ok_or("E_PRODUCT: source attribution")?.push(json!(s.source));
    let pin=digest("control.product-dialogue",&updated)?;s.discourse[FIELD]=json!({"body":updated,"digest":pin});
    let ready=(1..=components.len()).all(|i|{
        let key=i.to_string();let rows=s.discourse[FIELD]["body"]["behaviorExamples"][&key].as_array();
        s.discourse[FIELD]["body"]["inferredDeclarations"][&key].is_object()&&rows.is_some_and(|rows|["fit","candidate-selection","final-evaluation"].iter().all(|part|rows.iter().any(|r|r["partition"]==*part)))
    });
    let registered=s.objective_catalog["descriptors"].as_array().into_iter().flatten().any(|d|d["id"]=="product.workshop_design");
    if ready&&registered{
        let plan=json!({"kind":"local-work","capability":"product.workshop_design","inputs":{"objective":s.discourse[FIELD]["body"]["outline"]["originalIdea"],"workshopDigest":pin}});
        // The actual owner still chooses the exact reviewed repository in
        // the existing Work route. This is a pure proposal, no source effect.
        s.meaning=json!({"act":"invoke","arguments":plan,"utteranceSource":s.source,"acquiredInvocation":true,"operandSources":s.discourse[FIELD]["body"]["sourceDependencies"]});
        s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;s.pending=None;
        s.answers=json!({"status":"product-workshop-design-ready","architectureEstablished":false,"externalEffectsAuthorized":false});
        return Ok(true);
    }
    s.meaning=json!({"act":"product-original-behavior-example","source":s.source});
    s.answers=json!({"status":"product-behavior-example-recorded","component":index+1,"partition":partition,"architectureEstablished":false,"externalEffectsAuthorized":false});
    s.responses.clear();s.response_meanings.clear();s.response_index=0;s.responses.push(json!({"text":note}));s.phase="done".into();s.blocker=Value::Null;Ok(true)
}
