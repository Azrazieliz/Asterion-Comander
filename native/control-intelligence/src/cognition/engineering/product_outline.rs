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
struct Clause{id:u64,requirement:String,entity_terms:BTreeSet<String>,labels:Vec<String>,parent:u64,relation:String,scope:Value}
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
        let parent=frame["parent"].as_u64().unwrap_or(0);
        let relation=frame["parentRelation"].as_str().unwrap_or("").to_owned();
        let marker_ids=children.iter().filter(|n|matches!(n["relation"].as_str(),Some("mark"|"advmod"|"aux"))).filter_map(|row|row["id"].as_u64()).collect::<BTreeSet<_>>();
        let markers=semantic["relationalHypotheses"].as_array().into_iter().flatten().filter(|row|row["marker"].as_u64().is_some_and(|id|marker_ids.contains(&id))).cloned().collect::<Vec<_>>();
        requirements.push(json!({"id":requirement,"sourceRoot":root,"sourceSpan":[start,end],"text":text,"kind":kind,"exactClauseSpans":source_spans,
            "originalClause":id,"originalParent":parent,"originalAttachment":relation,"sourceRelationHypotheses":markers,
            "scopeHypothesis":if parent==0||relation.split(':').next()==Some("conj"){"independent-or-coordinated"}else{"attached-condition-or-detail"},
            "roleEstablished":false}));
        if kind=="constraint"{constraints.push(requirement);continue;}
        let mut terms=BTreeSet::new();let mut labels=vec![predicate["surface"].as_str().unwrap_or("").to_owned()];
        for arg in frame["arguments"].as_array().into_iter().flatten(){
            if !matches!(arg["relation"].as_str().and_then(|v|v.split(':').next()),Some("obj"|"iobj"|"nsubj"|"csubj"|"obl")){continue;}
            if let Some(head)=arg["head"].as_u64().and_then(|id|token(nodes,id)){
                if matches!(head["partOfSpeech"].as_str(),Some("NOUN"|"PROPN")){let label=head["surface"].as_str().unwrap_or("").to_owned();if !label.is_empty(){terms.insert(label.to_lowercase());labels.push(label);}}
            }
        }
        let semantic_scope=semantic["semanticNodes"].as_array().into_iter().flatten().find(|row|row["id"]==json!(id)).cloned().unwrap_or_default();
        clauses.push(Clause{id,requirement,entity_terms:terms,labels,parent,relation,scope:semantic_scope});
    }
    if clauses.is_empty(){return Ok(json!({"schema":"asterion.control.product-idea-outline/1","originalIdea":original,"requirements":requirements,"globalConstraints":constraints,"state":"needs-product-responsibilities","ownerReviewRequired":true,"externalEffectsAuthorized":false}));}
    // Actual source-shared domain entities support cohesion hypotheses. A
    // dependency edge is retained between distinct groups; neither lexical
    // overlap nor source order proves runtime binding.
    // Embedded source clauses can describe prerequisites, causes, temporal
    // boundaries and subordinate behavior rather than independent modules.
    // Keep an explicit candidate attachment to the same owning responsibility.
    let attached=|a:usize,b:usize|{
        let(a,b)=(&clauses[a],&clauses[b]);
        (a.parent==b.id&&a.relation.split(':').next()!=Some("conj"))||
        (b.parent==a.id&&b.relation.split(':').next()!=Some("conj"))
    };
    let mut groups=Vec::<Vec<usize>>::new();
    for i in 0..clauses.len(){
        let mut merged=vec![i];let mut k=0;
        while k<groups.len(){if groups[k].iter().any(|&a|merged.iter().any(|&b|attached(a,b)||!clauses[a].entity_terms.is_disjoint(&clauses[b].entity_terms))){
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
    let mut responsibility_groups=BTreeMap::<u64,Vec<usize>>::new();
    let by_id=clauses.iter().enumerate().map(|(i,c)|(c.id,i)).collect::<BTreeMap<_,_>>();
    for (i,c) in clauses.iter().enumerate(){
        let mut owner=c.id;let mut visited=BTreeSet::new();
        while let Some(&j)=by_id.get(&owner){
            let row=&clauses[j];if !visited.insert(owner)||row.parent==0||row.relation.split(':').next()==Some("conj")||!by_id.contains_key(&row.parent){break;}
            owner=row.parent;
        }
        responsibility_groups.entry(owner).or_default().push(i);
    }
    if responsibility_groups.len()>1&&groups.len()!=responsibility_groups.len(){
        let mut ids=BTreeMap::new();let mut separated=vec![];let mut links=BTreeSet::new();
        for(i,rows)in responsibility_groups.values().enumerate(){
            let mut labels=vec![];let mut required=vec![];let mut scopes=vec![];for &j in rows{
                let c=&clauses[j];ids.insert(c.id,i+1);labels.extend(c.labels.clone());required.push(c.requirement.clone());scopes.push(c.scope.clone());
            }
            separated.push(json!({"component":i+1,"candidateName":camel(&labels),"responsibilities":required,"sourceSemanticRoles":scopes,"typedBehaviorNeeded":true,"implementationEstablished":false}));
        }
        for c in &clauses{if let(Some(&i),Some(&j))=(ids.get(&c.id),ids.get(&c.parent)){if i!=j{links.insert((i,j));}}}
        let mut shared=BTreeMap::<(usize,usize),BTreeSet<String>>::new();
        for(i,a)in clauses.iter().enumerate(){for b in clauses.iter().skip(i+1){
            let(x,y)=(ids[&a.id],ids[&b.id]);if x==y{continue;}
            let terms=a.entity_terms.intersection(&b.entity_terms).cloned().collect::<Vec<_>>();if !terms.is_empty(){shared.entry((x.min(y),x.max(y))).or_default().extend(terms);}
        }}
        let shared=shared.into_iter().map(|((i,j),terms)|json!({"components":[i,j],"sharedOriginalEntities":terms,"runtimeDependencyEstablished":false})).collect::<Vec<_>>();
        alternatives.push(json!({"name":"responsibility-separated source units","components":separated,"proposedComponentCount":responsibility_groups.len(),"crossComponentDependencies":links.len(),"candidateDependencies":links,"sharedDomainEntities":shared,"basis":"independent responsibility boundaries with attached original conditions and source dependencies"}));
    }
    Ok(json!({"schema":"asterion.control.product-idea-outline/1","state":"architecture-hypotheses","originalIdea":original,"originalSha256":asterion_store::persistence::hash(original.as_bytes()),
        "requirements":requirements,"globalConstraints":constraints,"sourceStructure":graph,"sourceSemanticGraph":semantic,
        "alternatives":alternatives,
        "nextRequiredEvidence":"review product responsibilities, choose component ownership, and provide or acquire separate fit, selection and final behavior evidence for new source synthesis",
        "ownerReviewRequired":true,"architectureEstablished":false,"generalEngineeringQualified":false,"externalEffectsAuthorized":false}))
}
