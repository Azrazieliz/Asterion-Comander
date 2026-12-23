//! Product definition is a candidate coherent architecture over the owner's
//! original requirements, not a fixed app template or a claim that code exists.
use super::{digest,nonempty};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn span(v:&Value)->Option<(usize,usize)>{let a=v.as_array()?;if a.len()!=2{return None;};Some((a[0].as_u64()?as usize,a[1].as_u64()?as usize))}
fn token(nodes:&[Value],id:u64)->Option<&Value>{nodes.get(id.checked_sub(1)?as usize).filter(|n|n["id"]==json!(id))}
fn camel(words:&[String])->String{
    let mut name=String::new();for word in words{let part=word.chars().filter(|c|c.is_alphanumeric()).collect::<String>().to_lowercase();
        if part.is_empty(){continue;}if name.is_empty(){name.push_str(&part);}else{let mut chars=part.chars();if let Some(c)=chars.next(){name.extend(c.to_uppercase());name.push_str(chars.as_str());}}}
    if name.chars().next().is_some_and(|c|!c.is_alphabetic()){name.insert_str(0,"component");}name
}
struct Clause{id:u64,requirement:String,entity_terms:BTreeSet<String>,labels:Vec<String>,parent:u64,scope:Value}
pub(super) fn outline(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let original=nonempty(q,"idea")?;let root=nonempty(q,"sourceRoot")?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    use control_language_structure::{embedded,embedded_semantic,embedded_boundary,discourse};
    let model=embedded::model(memory)?;let semantic=embedded_semantic::model(model,memory.saturating_sub(embedded::RESIDENT_BYTES))?;
    let boundary=embedded_boundary::model(memory.saturating_sub(embedded::RESIDENT_BYTES))?;
    let graph=discourse::analyze_document(model,boundary,&original,memory,cancel)?;
    let semantic=discourse::annotate_document(semantic,model,&original,&graph,memory,cancel)?;
    let nodes=graph["tokens"].as_array().ok_or("E_PRODUCT: original idea tokens")?;
    let frames=graph["frames"].as_array().ok_or("E_PRODUCT: original idea clauses")?;
    let mut requirements=vec![];let mut clauses=vec![];let mut constraints=vec![];
    for frame in frames{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: product outline".into());}
        let id=frame["head"].as_u64().ok_or("E_PRODUCT: original idea clause")?;let predicate=token(nodes,id).ok_or("E_PRODUCT: original clause head")?;
        let source_spans=frame["sourceSpans"].as_array().ok_or("E_PRODUCT: requirement source")?;
        let start=source_spans.iter().filter_map(span).map(|(a,_)|a).min().ok_or("E_PRODUCT: requirement start")?;
        let end=source_spans.iter().filter_map(span).map(|(_,b)|b).max().ok_or("E_PRODUCT: requirement end")?;
        let text=original.get(start..end).ok_or("E_PRODUCT: requirement source span")?;
        let children=nodes.iter().filter(|n|n["head"]==json!(id)).collect::<Vec<_>>();
        let directive=frame["directiveMorphology"]==true||children.iter().any(|row|row["relation"]=="aux"&&row["tag"].as_str().is_some_and(|tag|tag.contains("Mood=Imp")));
        let negative=children.iter().any(|n|n["tag"].as_str().is_some_and(|tag|tag.contains("Polarity=Neg")));
        let kind=if directive&&negative{"constraint"}else{"responsibility"};
        let requirement=digest("control.product.original-requirement",&json!({"source":root,"start":start,"end":end,"clause":id}))?;
        requirements.push(json!({"id":requirement,"sourceRoot":root,"sourceSpan":[start,end],"text":text,"kind":kind,"exactClauseSpans":source_spans,"roleEstablished":false}));
        if kind=="constraint"{constraints.push(requirement);continue;}
        let mut terms=BTreeSet::new();let mut labels=vec![predicate["surface"].as_str().unwrap_or("").to_owned()];
        for arg in frame["arguments"].as_array().into_iter().flatten(){
            if !matches!(arg["relation"].as_str().and_then(|v|v.split(':').next()),Some("obj"|"iobj"|"nsubj"|"csubj"|"obl")){continue;}
            if let Some(head)=arg["head"].as_u64().and_then(|id|token(nodes,id)){
                if matches!(head["partOfSpeech"].as_str(),Some("NOUN"|"PROPN")){let label=head["surface"].as_str().unwrap_or("").to_owned();if !label.is_empty(){terms.insert(label.to_lowercase());labels.push(label);}}
            }
        }
        let semantic_scope=semantic["semanticNodes"].as_array().into_iter().flatten().find(|row|row["id"]==json!(id)).cloned().unwrap_or_default();
        clauses.push(Clause{id,requirement,entity_terms:terms,labels,parent:frame["parent"].as_u64().unwrap_or(0),scope:semantic_scope});
    }
    if clauses.is_empty(){return Ok(json!({"schema":"asterion.control.product-idea-outline/1","originalIdea":original,"requirements":requirements,"globalConstraints":constraints,"state":"needs-product-responsibilities","ownerReviewRequired":true,"externalEffectsAuthorized":false}));}
    // Actual source-shared domain entities support cohesion hypotheses. A
    // dependency edge is retained between distinct groups; neither lexical
    // overlap nor source order proves runtime binding.
    let mut groups=Vec::<Vec<usize>>::new();
    for i in 0..clauses.len(){
        let mut merged=vec![i];let mut k=0;
        while k<groups.len(){if groups[k].iter().any(|&a|merged.iter().any(|&b|!clauses[a].entity_terms.is_disjoint(&clauses[b].entity_terms))){
            merged.extend(groups.remove(k));k=0;
        }else{k+=1;}}
        merged.sort_unstable();groups.push(merged);
    }
    let mut map=BTreeMap::new();let mut components=vec![];for (i,group)in groups.iter().enumerate(){
        let mut labels=vec![];let mut requirements=vec![];let mut source_roles=vec![];
        for &idx in group{let clause=&clauses[idx];map.insert(clause.id,i+1);labels.extend(clause.labels.clone());requirements.push(clause.requirement.clone());source_roles.push(clause.scope.clone());}
        labels.dedup();let name=camel(&labels);
        components.push(json!({"component":i+1,"candidateName":name,"responsibilities":requirements,"sourceSemanticRoles":source_roles,
            "typedBehaviorNeeded":true,"requiredDecision":"Identify original inputs, outputs, state transitions and independently authored behavior examples for this responsibility.",
            "implementationEstablished":false}));
    }
    let mut edges=BTreeSet::new();for clause in &clauses{if let(Some(&from),Some(&to))=(map.get(&clause.id),map.get(&clause.parent)){if from!=to{edges.insert((from,to));}}}
    let mut alternatives=vec![json!({"name":"cohesive source unit","proposedComponentCount":1,"crossComponentDependencies":0,"basis":"all responsibility clauses together; ownership not yet decided"})];
    if groups.len()>1{
        alternatives.push(json!({"name":"source-cohesive component groups","components":components,"proposedComponentCount":groups.len(),"crossComponentDependencies":edges.len(),"candidateDependencies":edges,"basis":"exact shared original entity roles and observed inter-clause attachment"}));
    }
    // A requirement boundary can be a better component boundary than a
    // shared noun. Explicitly compare those architectures when they differ.
    if clauses.len()>1&&groups.len()!=clauses.len(){
        let ids=clauses.iter().enumerate().map(|(i,c)|(c.id,i+1)).collect::<BTreeMap<_,_>>();
        let mut separated=vec![];let mut links=BTreeSet::new();
        for(i,c)in clauses.iter().enumerate(){
            separated.push(json!({"component":i+1,"candidateName":camel(&c.labels),"responsibilities":[c.requirement],"sourceSemanticRoles":[c.scope],"typedBehaviorNeeded":true,"implementationEstablished":false}));
            if let Some(&j)=ids.get(&c.parent){if i+1!=j{links.insert((i+1,j));}}
        }
        let shared=clauses.iter().enumerate().flat_map(|(i,a)|clauses.iter().enumerate().skip(i+1).filter_map(move |(j,b)|{
            let terms=a.entity_terms.intersection(&b.entity_terms).cloned().collect::<Vec<_>>();(!terms.is_empty()).then(||json!({"components":[i+1,j+1],"sharedOriginalEntities":terms,"runtimeDependencyEstablished":false}))
        })).collect::<Vec<_>>();
        alternatives.push(json!({"name":"responsibility-separated source units","components":separated,"proposedComponentCount":clauses.len(),"crossComponentDependencies":links.len(),"candidateDependencies":links,"sharedDomainEntities":shared,"basis":"distinct original responsibility clauses with explicit shared-domain boundaries and observed clause dependencies"}));
    }
    Ok(json!({"schema":"asterion.control.product-idea-outline/1","state":"architecture-hypotheses","originalIdea":original,"originalSha256":asterion_store::persistence::hash(original.as_bytes()),
        "requirements":requirements,"globalConstraints":constraints,"sourceStructure":graph,"sourceSemanticGraph":semantic,
        "alternatives":alternatives,
        "nextRequiredEvidence":"review product responsibilities, choose component ownership, and provide or acquire separate fit, selection and final behavior evidence for new source synthesis",
        "ownerReviewRequired":true,"architectureEstablished":false,"generalEngineeringQualified":false,"externalEffectsAuthorized":false}))
}
