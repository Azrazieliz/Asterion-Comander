//! General semantic role induction over the corpus-trained dependency graph.
//! Original verified meaning annotations teach arbitrary JSON graph templates
//! and source-relative dependency paths; new lexical values are grounded
//! from the owned lexical inventory. Unrepresented content is never erased.
use super::{analyze,hash,StructureModel,Result,cancelled,morphology::{self,Morphology}};
#[path="meaning_role_composition.rs"] mod role_composition;
use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::{Arc,atomic::AtomicBool}};
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Edge{pub direction:String,pub relation:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Slot{pub pointer:String,pub path:Vec<Edge>,pub category:String,pub original_type:String,pub position:i8,pub observed_pos:String}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct FunctionalOccurrence{pub surface:String,pub part_of_speech:String,pub path:Vec<Edge>,pub relation:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Frame{pub id:String,pub template:Value,pub slots:Vec<Slot>,pub root_pos:String,pub root_mood:String,pub question:bool,pub interrogative:bool,pub polarity:bool,pub functional_witnesses:BTreeSet<(String,String)>,pub source_works:BTreeSet<String>,pub source_roots:BTreeSet<String>,#[serde(default,skip_serializing_if="Option::is_none")]pub functional_scope:Option<Vec<FunctionalOccurrence>>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Bank{pub schema:String,pub revision:String,pub structure_revision:String,pub frames:Vec<Frame>,pub fit_observations:usize,pub unresolved_observations:usize,pub independent_selection:Value,#[serde(default,skip_serializing_if="Vec::is_empty")]role_witnesses:Vec<role_composition::Witness>,#[serde(default,skip_serializing_if="Vec::is_empty")]role_compositions:Vec<role_composition::Composition>}
fn array<'a>(v:&'a Value,key:&str)->Result<&'a Vec<Value>>{v[key].as_array().ok_or_else(||format!("E_SEMANTIC_FRAME: {key}"))}
fn text<'a>(v:&'a Value,key:&str)->Result<&'a str>{v[key].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_SEMANTIC_FRAME: {key}"))}
fn token<'a>(nodes:&'a[Value],id:usize)->Option<&'a Value>{nodes.get(id.checked_sub(1)?).filter(|v|v["id"].as_u64()==Some(id as u64))}
fn id(v:&Value,key:&str)->Option<usize>{v[key].as_u64().and_then(|n|usize::try_from(n).ok())}
fn span(value:&Value)->Option<(usize,usize)>{let a=value.as_array()?;if a.len()!=2{return None;}let(start,end)=(a[0].as_u64()?as usize,a[1].as_u64()?as usize);(start<end).then_some((start,end))}
fn coarse(value:&Value)->String{value["partOfSpeech"].as_str().unwrap_or("").to_owned()}
fn mood(value:&Value)->String{value["tag"].as_str().unwrap_or("").split('|').find(|s|s.starts_with("Mood=")).unwrap_or("").to_owned()}
fn question(graph:&Value)->bool{graph["questionPunctuation"]==true}
fn polarity(nodes:&[Value])->bool{nodes.iter().any(|n|n["tag"].as_str().is_some_and(|tag|tag.contains("Polarity=Neg")))}
fn interrogative(nodes:&[Value])->bool{nodes.iter().any(|n|n["tag"].as_str().is_some_and(|tag|tag.contains("PronType=Int")))}
fn path(nodes:&[Value],from:usize,to:usize)->Option<Vec<Edge>>{
    let mut ancestors=BTreeMap::new();let mut current=from;let mut upward=vec![];
    loop{if ancestors.insert(current,upward.clone()).is_some(){return None;}if current==0{break;}let row=token(nodes,current)?;upward.push(Edge{direction:"up".into(),relation:text(row,"relation").ok()?.into()});current=id(row,"head")?;}
    let mut current=to;let mut downward=vec![];let mut seen=BTreeSet::new();
    loop{if let Some(mut found)=ancestors.get(&current).cloned(){downward.reverse();found.extend(downward);return Some(found);}if current==0||!seen.insert(current){return None;}let row=token(nodes,current)?;downward.push(Edge{direction:"down".into(),relation:text(row,"relation").ok()?.into()});current=id(row,"head")?;}
}
fn role_head(nodes:&[Value],spans:&[(usize,usize)])->Option<usize>{
    let covered=nodes.iter().filter(|node|span(&node["byteSpan"]).is_some_and(|(a,b)|spans.iter().any(|(x,y)|*x<=a&&b<=*y))).filter_map(|row|id(row,"id")).collect::<BTreeSet<_>>();
    let mut heads=covered.iter().copied().filter(|&n|token(nodes,n).and_then(|row|id(row,"head")).is_some_and(|parent|!covered.contains(&parent)));
    let h=heads.next()?;heads.next().is_none().then_some(h)
}
fn aligned_spans(node:&Value,offsets:&[usize],lexical:bool)->Option<Vec<(usize,usize)>>{
    let rows=if lexical{vec![&node["lexicalSpan"]]}else{node["spans"].as_array()?.iter().collect()};
    rows.into_iter().map(|row|{let(a,b)=span(row)?;Some((*offsets.get(a)?,*offsets.get(b)?))}).collect()
}
fn value_type(v:&Value)->String{match v{Value::String(_)=>"string",Value::Number(_)=>"number",Value::Bool(_)=>"boolean",Value::Object(_)=>"object",Value::Array(_)=>"array",Value::Null=>"null"}.into()}
/// A source occurrence can participate in several semantic relationships.
/// Keep its binding identity separate from the graph addresses it fills.
/// The existing placeholder index encodes this without a bank format change.
fn slot_layout(frame:&Frame)->Option<Vec<Vec<String>>>{
    let mut layout=vec![Vec::<String>::new();frame.slots.len()];
    let mut pending=vec![(String::new(),&frame.template)];
    while let Some((pointer,node))=pending.pop(){
        match node{
            Value::Object(object)=>{
                if let Some(role)=object.get("$structuralRole"){
                    if object.len()!=1{return None;}
                    let index=usize::try_from(role.as_u64()?).ok()?;
                    layout.get_mut(index)?.push(pointer);
                    continue;
                }
                for(key,value)in object{let escaped=key.replace('~',"~0").replace('/',"~1");pending.push((format!("{pointer}/{escaped}"),value));}
            }
            Value::Array(values)=>for(index,value)in values.iter().enumerate(){pending.push((format!("{pointer}/{index}"),value));},
            _=>{}
        }
    }
    for(slot,addresses)in frame.slots.iter().zip(&mut layout){
        addresses.sort();
        if !addresses.contains(&slot.pointer){return None;}
    }
    Some(layout)
}
fn fill_slot(meaning:&mut Value,addresses:&[String],value:&Value)->Result<()>{
    for pointer in addresses{*meaning.pointer_mut(pointer).ok_or("E_SEMANTIC_FRAME: structural role address no longer present")?=value.clone();}Ok(())
}
fn shared_addresses(row:&mut Value,slot:&Slot,addresses:&[String]){
    if addresses.len()>1{row["actualSharedSemanticCopyPointers"]=json!(addresses.iter().filter(|v|*v!=&slot.pointer).collect::<Vec<_>>());}
}
fn frame_id(frame:&Frame)->Result<String>{
    let mut body=json!({"template":frame.template,"slots":frame.slots,"rootPos":frame.root_pos,"rootMood":frame.root_mood,"question":frame.question,"interrogative":frame.interrogative,"polarity":frame.polarity,"functionalWitnesses":frame.functional_witnesses});
    if let Some(scope)=&frame.functional_scope{body["functionalScope"]=json!(scope);}
    Ok(hash(&serde_json::to_vec(&body).map_err(|e|e.to_string())?))
}
fn functional_scope(nodes:&[Value],root:usize,covered:&BTreeSet<usize>)->Option<Vec<FunctionalOccurrence>>{
    let mut scope=vec![];
    for node in nodes{let index=id(node,"id")?;if covered.contains(&index)||node["partOfSpeech"]=="PUNCT"{continue;}
        scope.push(FunctionalOccurrence{surface:node["surface"].as_str()?.to_lowercase(),part_of_speech:coarse(node),path:path(nodes,root,index)?,relation:node["relation"].as_str()?.to_owned()});
    }
    scope.sort();Some(scope)
}
fn original_placeholder_free(value:&Value)->bool{
    let mut pending=vec![value];
    while let Some(node)=pending.pop(){match node{Value::Object(o)=>{if o.contains_key("$structuralRole"){return false;}pending.extend(o.values());},Value::Array(a)=>pending.extend(a),_=>{}}}true
}
fn template(model:&StructureModel,observation:&Value,memory:u64,c:&AtomicBool)->Result<Option<Frame>>{
    let original=text(observation,"text")?;let analyzed=analyze(model,original,memory,c)?;let nodes=array(&analyzed,"tokens")?;
    let tree=&observation["tree"];let annotations=array(tree,"nodes")?;let Some(root)=annotations.iter().find(|row|row["id"]==tree["root"])else{return Ok(None);};
    let Some(mapping)=root["semanticAlignment"].as_object()else{return Ok(None);};if mapping.is_empty()||root["meaning"].is_null(){return Ok(None);}
    if mapping.keys().any(|a|mapping.keys().any(|b|a!=b&&b.strip_prefix(a).is_some_and(|suffix|suffix.starts_with('/')))){return Ok(None);}
    let offsets=original.char_indices().map(|(i,_)|i).chain(std::iter::once(original.len())).collect::<Vec<_>>();
    let predicate=if root["lexeme"].is_string(){aligned_spans(root,&offsets,true).and_then(|spans|role_head(nodes,&spans))}else{id(&analyzed,"root")};
    let Some(predicate)=predicate else{return Ok(None);};let Some(predicate_node)=token(nodes,predicate)else{return Ok(None);};let mut meaning=root["meaning"].clone();let mut slots=vec![];let mut original_covered=BTreeSet::new();let mut occurrences=BTreeMap::<String,usize>::new();if !original_placeholder_free(&meaning){return Ok(None);}
    for (pointer,role)in mapping{cancelled(c)?;let Some(role)=role.as_str()else{return Ok(None);};
        let source_node=if role=="$lexical"{root}else{let Some(edge)=root["children"].as_array().and_then(|rows|rows.iter().find(|edge|edge["role"]==role))else{return Ok(None);};let Some(child)=annotations.iter().find(|row|row["id"]==edge["id"])else{return Ok(None);};child};
        let spans=aligned_spans(source_node,&offsets,role=="$lexical"||source_node["lexeme"].is_string());let Some(head)=spans.as_ref().and_then(|spans|role_head(nodes,spans))else{return Ok(None);};
        if let Some(spans)=spans.as_ref(){for n in nodes{if span(&n["byteSpan"]).is_some_and(|(a,b)|spans.iter().any(|(x,y)|*x<=a&&b<=*y)){if let Some(token_id)=id(n,"id"){original_covered.insert(token_id);}}}}
        let Some(path)=path(nodes,predicate,head)else{return Ok(None);};let Some(value)=meaning.pointer_mut(pointer)else{return Ok(None);};let original_type=value_type(value);
        let category=text(source_node,"category")?.to_owned();
        let occurrence=serde_json::to_string(&json!([source_node["id"],spans,head,category,value])).map_err(|e|e.to_string())?;
        let index=if let Some(&known)=occurrences.get(&occurrence){known}else{let index=slots.len();slots.push(Slot{pointer:pointer.clone(),path,category,original_type,position:if head<predicate{-1}else if head>predicate{1}else{0},observed_pos:coarse(token(nodes,head).ok_or("E_SEMANTIC_FRAME: original role head")?)});occurrences.insert(occurrence,index);index};
        *value=json!({"$structuralRole":index});
    }
    let functional_witnesses=nodes.iter().filter(|n|id(n,"id").is_some_and(|i|!original_covered.contains(&i))).filter_map(|n|Some((n["relation"].as_str()?.to_owned(),n["surface"].as_str()?.to_lowercase()))).collect::<BTreeSet<_>>();
    let body=json!({"template":meaning,"slots":slots,"rootPos":coarse(predicate_node),"rootMood":mood(predicate_node),"question":question(&analyzed),"interrogative":interrogative(nodes),"polarity":polarity(nodes),"functionalWitnesses":functional_witnesses});
    let source=text(observation,"sourceWork")?.to_owned();let roots=array(observation,"sourceRoots")?.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if roots.is_empty(){return Ok(None);}
    Ok(Some(Frame{id:hash(&serde_json::to_vec(&body).map_err(|e|e.to_string())?),template:meaning,slots,root_pos:coarse(predicate_node),root_mood:mood(predicate_node),question:question(&analyzed),interrogative:interrogative(nodes),polarity:polarity(nodes),functional_witnesses,source_works:BTreeSet::from([source]),source_roots:roots,functional_scope:None}))
}
fn traverse(nodes:&[Value],predicate:usize,path:&[Edge])->Option<usize>{let mut current=predicate;for edge in path{let node=token(nodes,current)?;
    if edge.direction=="up"{if node["relation"]!=edge.relation{return None;}current=id(node,"head")?;if current==0{return None;}}
    else{let mut choices=nodes.iter().filter(|row|id(row,"head")==Some(current)&&row["relation"]==edge.relation).filter_map(|row|id(row,"id"));let next=choices.next()?;if choices.next().is_some(){return None;}current=next;}
}Some(current)}
#[derive(Clone)]
struct Lexical{meaning:Value,sources:Value}
struct LexicalIndex{morphology:Option<Arc<Morphology>>,exact:BTreeMap<String,BTreeMap<String,Vec<Lexical>>>,owned_lemmas:BTreeMap<String,BTreeMap<String,Vec<Lexical>>>,lemmas:BTreeMap<String,BTreeMap<String,Vec<Lexical>>>,maximum:BTreeMap<String,usize>}
fn lexical_inventory(model:&StructureModel,language_model:&Value,include_morphology:bool,c:&AtomicBool)->Result<LexicalIndex>{
    let mut index=LexicalIndex{morphology:if include_morphology{model.semantic.as_ref().map(|space|morphology::owned(space,c)).transpose()?}else{None},exact:BTreeMap::new(),owned_lemmas:BTreeMap::new(),lemmas:BTreeMap::new(),maximum:BTreeMap::new()};
    for lexeme in array(&language_model["grammar"],"lexemes")?{if lexeme["language"]!=model.language{continue;}let id=text(lexeme,"id")?;let category=text(lexeme,"category")?;let meanings=language_model["lexicalMeanings"][id].as_array().ok_or("E_SEMANTIC_FRAME: original lexical meaning")?;
        for form in array(lexeme,"forms")?{let surface=text(form,"text")?;let known=index.maximum.entry(category.into()).or_default();*known=(*known).max(surface.len());
            for meaning in meanings{if meaning["features"].as_object().is_some_and(|conditions|conditions.iter().any(|(k,v)|form["features"][k]!=*v)){continue;}
                let lexical=Lexical{meaning:meaning["value"].clone(),sources:meaning["sources"].clone()};index.exact.entry(category.into()).or_default().entry(surface.into()).or_default().push(lexical.clone());
                if let Some(lemma)=lexeme["lemma"].as_str().filter(|v|!v.is_empty()){index.owned_lemmas.entry(category.into()).or_default().entry(lemma.to_lowercase()).or_default().push(lexical.clone());}
                if let Some(space)=&model.semantic{for lemma in space.lemmas(surface){index.lemmas.entry(category.into()).or_default().entry(lemma).or_default().push(lexical.clone());}}
            }}
    }Ok(index)
}
fn candidates(model:&StructureModel,bank:&Bank,language_model:&Value,original:&str,graph:&Value,admitted:&BTreeSet<String>,c:&AtomicBool)->Result<Vec<Value>>{
    let nodes=array(graph,"tokens")?;let inventory=lexical_inventory(model,language_model,false,c)?;let mut out=vec![];
    let predicate=id(graph,"root").ok_or("E_SEMANTIC_FRAME: learned predicate root")?;let Some(predicate_node)=token(nodes,predicate)else{return Ok(out);};
    let evidence=language_model["evidence"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
    let works=language_model["sourceWorks"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
    for frame in &bank.frames{cancelled(c)?;
        if bank.role_compositions.iter().any(|proof|proof.generated_frame_id==frame.id){continue;}
        if !frame.source_roots.iter().all(|v|evidence.contains(v.as_str())||admitted.contains(v))||!frame.source_works.iter().all(|v|works.contains(v.as_str())||admitted.contains(v)){continue;}
        if coarse(predicate_node)!=frame.root_pos||interrogative(nodes)!=frame.interrogative||(!frame.interrogative&&question(graph)!=frame.question)||polarity(nodes)!=frame.polarity||(!frame.root_mood.is_empty()&&mood(predicate_node)!=frame.root_mood){continue;}
        let Some(layout)=slot_layout(frame)else{continue;};let mut meaning=frame.template.clone();let mut resolved=vec![];let mut covered=BTreeSet::new();let mut unknown=vec![];
        for (index,slot) in frame.slots.iter().enumerate(){cancelled(c)?;let Some(head)=traverse(nodes,predicate,&slot.path)else{unknown.push(json!({"pointer":slot.pointer,"reason":"unacquired-structural-role"}));continue;};let row=token(nodes,head).ok_or("E_SEMANTIC_FRAME: role head")?;
            let(a,b)=span(&row["byteSpan"]).ok_or("E_SEMANTIC_FRAME: original role span")?;let original_surface=original.get(a..b).ok_or("E_SEMANTIC_FRAME: exact source boundary")?;
            let nodes_for_form=|start:usize,end:usize|nodes.iter().filter(|n|span(&n["byteSpan"]).is_some_and(|(x,y)|start<=x&&y<=end)).filter_map(|n|id(n,"id")).collect::<Vec<_>>();
            // Multiword lexemes may bind only if actual original spans match,
            // not by silently omitting intervening modifiers or other roles.
            let mut options=BTreeMap::<String,(Value,Vec<usize>,Value,String)>::new();let mut maximum=0usize;
            let max_form=inventory.maximum.get(&slot.category).copied().unwrap_or(0);
            if let Some(forms)=inventory.exact.get(&slot.category){
                // Index exact forms by original source substring, rather than
                // scanning the whole learned lexicon for every potential role.
                let starts=nodes.iter().filter_map(|n|span(&n["byteSpan"]).map(|(a,_)|a)).filter(|&start|start<=a&&b-start<=max_form).collect::<Vec<_>>();
                let ends=nodes.iter().filter_map(|n|span(&n["byteSpan"]).map(|(_,b)|b)).filter(|&end|end>=b&&end-a<=max_form).collect::<Vec<_>>();
                for start in starts{for &end in &ends{cancelled(c)?;let len=end-start;if len<maximum||len>max_form{continue;}let Some(surface)=original.get(start..end)else{continue;};let Some(rows)=forms.get(surface)else{continue;};let ids=nodes_for_form(start,end);
                    for lex in rows.iter().filter(|lex|value_type(&lex.meaning)==slot.original_type){if len>maximum{maximum=len;options.clear();}let key=serde_json::to_string(&json!([lex.meaning,ids])).map_err(|e|e.to_string())?;options.entry(key).or_insert((lex.meaning.clone(),ids.clone(),lex.sources.clone(),"original-acquired-form".into()));}
                }}
            }
            if options.is_empty(){if let(Some(space),Some(lemmas))=(&model.semantic,inventory.lemmas.get(&slot.category)){for lemma in space.lemmas(original_surface){if let Some(rows)=lemmas.get(&lemma){for lex in rows.iter().filter(|lex|value_type(&lex.meaning)==slot.original_type){let key=serde_json::to_string(&lex.meaning).map_err(|e|e.to_string())?;options.entry(key).or_insert((lex.meaning.clone(),vec![head],lex.sources.clone(),"learned-lemma-hypothesis".into()));}}}}}
            if options.len()==1{let (_, (value,ids,sources,basis))=options.pop_first().unwrap();fill_slot(&mut meaning,&layout[index],&value)?;covered.extend(ids.iter().copied());let mut role=json!({"pointer":slot.pointer,"head":head,"originalSurface":original_surface,"value":value,"sourceTokens":ids,"basis":basis,"lexicalEvidence":sources});shared_addresses(&mut role,slot,&layout[index]);resolved.push(role);}
            else{let unresolved=json!({"kind":"unresolved-structure-role","pointer":slot.pointer,"head":head,"originalSurface":original_surface,"sourceSpan":[a,b],"alternatives":options.values().map(|v|v.0.clone()).collect::<Vec<_>>() });fill_slot(&mut meaning,&layout[index],&unresolved)?;unknown.push(unresolved);}
        }
        if frame.functional_scope.as_ref().is_some_and(|required|functional_scope(nodes,predicate,&covered).as_ref()!=Some(required)){continue;}
        let unrepresented=nodes.iter().filter(|row|id(row,"id").is_some_and(|i|!covered.contains(&i))&&
            !frame.functional_witnesses.contains(&(row["relation"].as_str().unwrap_or("").to_owned(),row["surface"].as_str().unwrap_or("").to_lowercase()))&&
            (matches!(row["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"VERB"|"ADJ"|"ADV"|"NUM"|"X"|"SCONJ"|"CCONJ"|"PART"|"ADP"))||matches!(row["relation"].as_str(),Some("advcl"|"advmod"|"mark"|"neg"|"cc"|"case")))&&
            !(frame.interrogative&&row["tag"].as_str().is_some_and(|tag|tag.contains("PronType=Int")))).map(|row|json!({"surface":row["surface"],"sourceSpan":row["byteSpan"],"relation":row["relation"]})).collect::<Vec<_>>();
        let exact=unknown.is_empty()&&unrepresented.is_empty()&&resolved.iter().all(|row|row["basis"]=="original-acquired-form");
        out.push(json!({"frame":frame.id,"meaningHypothesis":meaning,"resolvedRoles":resolved,"unresolvedRoles":unknown,"unrepresentedConstraints":unrepresented,"allContentGrounded":exact,"sourceWorks":frame.source_works,"sourceRoots":frame.source_roots,"semanticMeaningEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}));
    }
    out.sort_by(|a,b|b["allContentGrounded"].as_bool().unwrap_or(false).cmp(&a["allContentGrounded"].as_bool().unwrap_or(false)).then(a["unresolvedRoles"].as_array().map_or(usize::MAX,Vec::len).cmp(&b["unresolvedRoles"].as_array().map_or(usize::MAX,Vec::len))).then(a["frame"].as_str().cmp(&b["frame"].as_str())));Ok(out)
}
#[derive(Clone)]
struct Binding{value:Value,ids:Vec<usize>,head:usize,surface:String,span:(usize,usize),evidence:Value,basis:&'static str,alias_fact_ids:Vec<String>,morphology_evidence:Value,lexical_relation_evidence:Value}
fn bindings(model:&StructureModel,inventory:&LexicalIndex,slot:&Slot,original:&str,nodes:&[Value],aliases:&[Value],c:&AtomicBool)->Result<Vec<Binding>>{
    let mut result=BTreeMap::<String,Binding>::new();
    let max=inventory.maximum.get(&slot.category).copied().unwrap_or(0);
    if let Some(forms)=inventory.exact.get(&slot.category){
        for (i,node)in nodes.iter().enumerate(){cancelled(c)?;let Some((start,_))=span(&node["byteSpan"])else{continue;};
            for end_node in &nodes[i..]{let Some((_,end))=span(&end_node["byteSpan"])else{continue;};
                if end-start>max{break;}let Some(surface)=original.get(start..end)else{continue;};
                let Some(values)=forms.get(surface)else{continue;};
                let ids=nodes.iter().filter(|n|span(&n["byteSpan"]).is_some_and(|(a,b)|start<=a&&b<=end)).filter_map(|n|id(n,"id")).collect::<Vec<_>>();
                let head=role_head(nodes,&[(start,end)]).unwrap_or_else(||ids[0]);
                for value in values.iter().filter(|v|value_type(&v.meaning)==slot.original_type){let key=serde_json::to_string(&json!([value.meaning,ids])).map_err(|e|e.to_string())?;
                    result.entry(key).or_insert(Binding{value:value.meaning.clone(),ids:ids.clone(),head,surface:surface.into(),span:(start,end),evidence:value.sources.clone(),basis:"original-acquired-form",alias_fact_ids:vec![],morphology_evidence:Value::Null,lexical_relation_evidence:Value::Null});}
            }
        }
    }
    // A lemma declared in the acquired original grammar has stronger
    // evidence than an unrelated distributional neighbor, but still does
    // not prove that the new literal form was independently replayed.
    if let Some(known)=inventory.owned_lemmas.get(&slot.category){for node in nodes{cancelled(c)?;
        let Some(head)=id(node,"id")else{continue;};let Some((a,b))=span(&node["byteSpan"])else{continue;};let Some(surface)=original.get(a..b)else{continue;};
        if let Some(values)=known.get(&surface.to_lowercase()){for value in values.iter().filter(|v|value_type(&v.meaning)==slot.original_type){
            let key=serde_json::to_string(&json!([value.meaning,[head]])).map_err(|e|e.to_string())?;
            result.entry(key).or_insert(Binding{value:value.meaning.clone(),ids:vec![head],head,surface:surface.into(),span:(a,b),evidence:value.sources.clone(),basis:"original-acquired-lemma",alias_fact_ids:vec![],morphology_evidence:Value::Null,lexical_relation_evidence:Value::Null});
        }}
    }}
    // A native learned inflection is a separate proposal, never exact
    // evidence of an original surface or a change to the incumbent lexicon.
    if let(Some(space),Some(known))=(&model.semantic,inventory.lemmas.get(&slot.category)){
        for node in nodes{cancelled(c)?;let Some(head)=id(node,"id")else{continue;};let Some((a,b))=span(&node["byteSpan"])else{continue;};let Some(surface)=original.get(a..b)else{continue;};
            for lemma in space.lemmas(surface){if let Some(values)=known.get(&lemma){for value in values.iter().filter(|v|value_type(&v.meaning)==slot.original_type){
                let key=serde_json::to_string(&json!([value.meaning,[head]])).map_err(|e|e.to_string())?;
                result.entry(key).or_insert(Binding{value:value.meaning.clone(),ids:vec![head],head,surface:surface.into(),span:(a,b),evidence:value.sources.clone(),basis:"learned-lemma-hypothesis",alias_fact_ids:vec![],morphology_evidence:Value::Null,lexical_relation_evidence:Value::Null});
            }}}
        }
    }
    // For an unseen form, acquire candidate lemma edits from the actual
    // original corpus, independently witnessed across different stems.
    // The target must still be a lemma owned by the active language model.
    if let(Some(morphology),Some(known))=(&inventory.morphology,inventory.owned_lemmas.get(&slot.category)){
        let owned=known.keys().cloned().collect::<BTreeSet<_>>();
        for node in nodes{cancelled(c)?;let Some(head)=id(node,"id")else{continue;};let Some((a,b))=span(&node["byteSpan"])else{continue;};let Some(surface)=original.get(a..b)else{continue;};
            if result.values().any(|binding|binding.ids==vec![head]){continue;}
            for(lemma,distinct,count)in morphology.infer(surface,&owned,c)?{if let Some(values)=known.get(&lemma){for value in values.iter().filter(|v|value_type(&v.meaning)==slot.original_type){
                let key=serde_json::to_string(&json!([value.meaning,[head]])).map_err(|e|e.to_string())?;
                result.entry(key).or_insert(Binding{value:value.meaning.clone(),ids:vec![head],head,surface:surface.into(),span:(a,b),evidence:value.sources.clone(),basis:"learned-morphology-hypothesis",alias_fact_ids:vec![],
                    morphology_evidence:json!({"lemma":lemma,"distinctOriginalStems":distinct,"originalPairOccurrences":count,"sourceSemanticRevision":model.semantic.as_ref().map(|space|&space.revision)}),lexical_relation_evidence:Value::Null});
            }}}
        }
    }
    // Current admitted source aliases can fill the actual entity-valued
    // arguments of a relational meaning, not predicate definitions or
    // arbitrary invocation slots. This is source reference evidence only.
    if slot.original_type=="string"&&slot.pointer.starts_with("/atoms/")&&slot.pointer.contains("/arguments/"){
        for alias in aliases{cancelled(c)?;let Some((a,b))=span(&alias["sourceSpan"])else{continue;};
            let Some(surface)=original.get(a..b).filter(|v|alias["surface"]==*v)else{continue;};
            let Some(ids)=alias["sourceTokens"].as_array().map(|rows|rows.iter().filter_map(Value::as_u64).map(|id|id as usize).collect::<Vec<_>>())else{continue;};
            if ids.is_empty()||alias["meaning"].as_str().is_none()||alias["sourceRoots"].as_array().is_none_or(Vec::is_empty){continue;}
            if ids.iter().any(|id|token(nodes,*id).and_then(|row|span(&row["byteSpan"])).is_none_or(|(x,y)|x<a||y>b)){continue;}
            let roots=alias["sourceRoots"].clone();let facts=alias["factIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
            if facts.is_empty(){continue;}
            let head=role_head(nodes,&[(a,b)]).unwrap_or(ids[0]);let key=serde_json::to_string(&json!([alias["meaning"],ids])).map_err(|e|e.to_string())?;
            result.entry(key).or_insert(Binding{value:alias["meaning"].clone(),ids,head,surface:surface.into(),span:(a,b),evidence:roots,basis:"reviewed-source-alias",alias_fact_ids:facts,morphology_evidence:Value::Null,lexical_relation_evidence:Value::Null});
        }
    }
    // A verified host source can propose an unfamiliar predicate from the
    // actual grammatical verb head and the acquired corpus lemma inventory.
    // It is only a lexical hypothesis until explicitly confirmed by its owner.
    if slot.original_type=="string"&&slot.pointer.starts_with("/atoms/")&&slot.pointer.ends_with("/predicate"){
        for alias in aliases{cancelled(c)?;
            let basis=match alias["kind"].as_str(){Some("source-predicate-hypothesis")=>"source-predicate-lemma-hypothesis",Some("source-predicate-synset-hypothesis")=>"source-predicate-synset-hypothesis",Some("owner-confirmed-predicate")=>"owner-confirmed-predicate",_=>continue};
            let Some((a,b))=span(&alias["sourceSpan"])else{continue;};let Some(surface)=original.get(a..b).filter(|v|alias["surface"]==*v)else{continue;};
            let Some(ids)=alias["sourceTokens"].as_array().filter(|v|v.len()==1)else{continue;};let Some(head)=ids[0].as_u64().map(|n|n as usize)else{continue;};
            if token(nodes,head).is_none_or(|row|coarse(row)!=slot.observed_pos||!matches!(row["partOfSpeech"].as_str(),Some("VERB"|"NOUN"|"ADJ"|"ADV"))||span(&row["byteSpan"])!=Some((a,b)))||alias["meaning"].as_str().is_none()||alias["sourceRoots"].as_array().is_none_or(Vec::is_empty){continue;}
            // An exact acquired binding remains strongest for its own
            // semantic value. A different original sense is a competing
            // hypothesis, not a replacement of that known binding.
            let key=serde_json::to_string(&json!([alias["meaning"],[head]])).map_err(|e|e.to_string())?;
            let proof=alias["sourceLexicalRelationEvidence"].clone();
            let candidate=Binding{value:alias["meaning"].clone(),ids:vec![head],head,surface:surface.into(),span:(a,b),evidence:alias["sourceRoots"].clone(),basis,alias_fact_ids:vec![],morphology_evidence:Value::Null,lexical_relation_evidence:proof.clone()};
            match result.entry(key){std::collections::btree_map::Entry::Vacant(slot)=>{slot.insert(candidate);},std::collections::btree_map::Entry::Occupied(mut old)=>{
                if !proof.is_null(){
                    // A sense proof is more informative than a bare
                    // proposed lemma but cannot upgrade known surface
                    // evidence to automatic contextual selection.
                    if old.get().basis=="source-predicate-lemma-hypothesis"{old.insert(candidate);}
                    else if old.get().lexical_relation_evidence.is_null(){old.get_mut().lexical_relation_evidence=proof;}
                }
            }}
        }
    }
    Ok(result.into_values().collect())
}
fn distance(a:&[Edge],b:&[Edge])->usize{
    let mut prev=(0..=b.len()).collect::<Vec<_>>();for(i,x)in a.iter().enumerate(){let mut next=vec![i+1];for(j,y)in b.iter().enumerate(){next.push((prev[j+1]+1).min(next[j]+1).min(prev[j]+usize::from(x!=y)));}prev=next;}prev[b.len()]
}
struct Assignment{choices:Vec<usize>,score:i64,covered:BTreeSet<usize>,predicate:usize}
/// Joint role inference can recover a candidate when one greedy syntactic
/// attachment is wrong. It uses exact acquired lexical evidence, relative
/// source order and original dependency paths together. It does NOT turn
/// this candidate into the independent exact source-replay gate.
fn question_evidence(graph:&Value,nodes:&[Value],semantic:&Value)->bool{
    question(graph)||interrogative(nodes)||semantic["semanticNodes"].as_array().into_iter().flatten().any(|row|
        row["hypotheses"]["construction"]["labels"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|label|label.starts_with("Interrogative-")))
}
fn joint_hypotheses(model:&StructureModel,bank:&Bank,language_model:&Value,original:&str,graph:&Value,semantic:&Value,aliases:&[Value],admitted:&BTreeSet<String>,memory:u64,c:&AtomicBool)->Result<Vec<Value>>{
    let required=model.semantic.as_ref().map_or(0,morphology::required_bytes);
    if required>memory{return Err(format!("E_RESOURCE: native source morphology requires {required} bytes"));}
    let nodes=array(graph,"tokens")?;let inventory=lexical_inventory(model,language_model,true,c)?;
    let evidence=language_model["evidence"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
    let works=language_model["sourceWorks"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
    let mut out=BTreeMap::<String,Value>::new();let mut result_bytes=0u64;let extent=(nodes.len()as u64).saturating_mul(1024);
    if extent>memory{return Err("E_RESOURCE: joint semantic original token workspace".into());}
    for frame in &bank.frames{cancelled(c)?;
        let composed=bank.role_compositions.iter().any(|proof|proof.generated_frame_id==frame.id);
        if !frame.source_roots.iter().all(|v|evidence.contains(v.as_str())||admitted.contains(v))||!frame.source_works.iter().all(|v|works.contains(v.as_str())||admitted.contains(v)){continue;}
        if frame.question!=question_evidence(graph,nodes,semantic)||frame.polarity!=polarity(nodes)||composed&&frame.interrogative!=interrogative(nodes){continue;}
        let Some(layout)=slot_layout(frame)else{continue;};
        let Some(root_slot)=frame.slots.iter().position(|slot|slot.path.is_empty())else{continue;};
        let lists=frame.slots.iter().map(|slot|bindings(model,&inventory,slot,original,nodes,aliases,c)).collect::<Result<Vec<_>>>()?;
        if lists.iter().any(Vec::is_empty){continue;}
        let mut order=vec![root_slot];order.extend((0..lists.len()).filter(|i|*i!=root_slot));
        let mut states=vec![];
        for (i,binding)in lists[root_slot].iter().enumerate(){
            if (composed||frame.functional_scope.is_some())&&token(nodes,binding.head).is_none_or(|n|coarse(n)!=frame.root_pos||!frame.root_mood.is_empty()&&mood(n)!=frame.root_mood){continue;}
            let mut choices=vec![usize::MAX;lists.len()];choices[root_slot]=i;
            let score=if binding.basis=="original-acquired-form"{12}else{4}+if id(graph,"root")==Some(binding.head){4}else{0};
            states.push(Assignment{choices,score,covered:binding.ids.iter().copied().collect(),predicate:binding.head});
        }
        let state_bytes=(lists.len()as u64).saturating_mul(8).saturating_add((nodes.len()as u64).saturating_mul(32)).saturating_add(128);
        for &slot_index in &order[1..]{cancelled(c)?;let slot=&frame.slots[slot_index];let mut next=vec![];
            for prior in &states{for (k,binding)in lists[slot_index].iter().enumerate(){cancelled(c)?;
                if binding.ids.iter().any(|id|prior.covered.contains(id)){continue;}
                let observed=path(nodes,prior.predicate,binding.head).unwrap_or_default();
                let same_position=if binding.head<prior.predicate{-1}else if binding.head>prior.predicate{1}else{0}==slot.position;
                let compatible_pos=token(nodes,binding.head).is_some_and(|n|coarse(n)==slot.observed_pos);
                if (composed||frame.functional_scope.is_some())&&(!same_position||!compatible_pos||observed!=slot.path){continue;}
                let mut score=prior.score+if binding.basis=="original-acquired-form"{12}else{4};
                score+=if same_position{4}else{-4};score+=if compatible_pos{3}else{-2};
                score+=if observed==slot.path{8}else{-(distance(&observed,&slot.path)as i64)};
                let mut choices=prior.choices.clone();choices[slot_index]=k;let mut covered=prior.covered.clone();covered.extend(&binding.ids);
                if (next.len()as u64+1).saturating_mul(state_bytes).saturating_add((states.len()as u64).saturating_mul(state_bytes)).saturating_add(extent)>memory{
                    return Err("E_RESOURCE: joint semantic role hypotheses need renewable physical memory".into());
                }
                next.push(Assignment{choices,covered,score,predicate:prior.predicate});
            }}
            states=next;if states.is_empty(){break;}
        }
        for state in states{cancelled(c)?;if state.choices.iter().any(|&v|v==usize::MAX){continue;}
            let mut meaning=frame.template.clone();let mut resolved=vec![];let mut all_exact=true;let mut all_source_grounded=true;
            for (slot_index,&choice)in state.choices.iter().enumerate(){let slot=&frame.slots[slot_index];let binding=&lists[slot_index][choice];
                fill_slot(&mut meaning,&layout[slot_index],&binding.value)?;
                all_exact&=binding.basis=="original-acquired-form";all_source_grounded&=matches!(binding.basis,"original-acquired-form"|"original-acquired-lemma"|"reviewed-source-alias");
                let observed=path(nodes,state.predicate,binding.head).unwrap_or_default();
                let mut role=json!({"pointer":slot.pointer,"sourceTokens":binding.ids,"sourceSpan":[binding.span.0,binding.span.1],"originalSurface":binding.surface,"value":binding.value,"basis":binding.basis,"lexicalEvidence":binding.evidence,"aliasFactIds":binding.alias_fact_ids,"morphologyEvidence":binding.morphology_evidence,"expectedDependencyPath":slot.path,"observedDependencyPath":observed,"actualSourceRoleCategory":slot.category,"actualSourceRolePartOfSpeech":slot.observed_pos});
                if !binding.lexical_relation_evidence.is_null(){role["sourceLexicalRelationEvidence"]=binding.lexical_relation_evidence.clone();}shared_addresses(&mut role,slot,&layout[slot_index]);resolved.push(role);
            }
            // Functional words must have actual original witnesses. In
            // particular, negation, modality, conditions, time and other
            // modifiers are never discarded to force a complete reading.
            let unrepresented=nodes.iter().filter(|row|id(row,"id").is_some_and(|id|!state.covered.contains(&id))&&
                row["partOfSpeech"]!="PUNCT"&&!frame.functional_witnesses.iter().any(|(relation,surface)|row["surface"].as_str().is_some_and(|v|v.to_lowercase()==*surface)&&(!composed||row["relation"]==*relation)))
                .map(|row|json!({"surface":row["surface"],"sourceSpan":row["byteSpan"],"relation":row["relation"]})).collect::<Vec<_>>();
            if frame.functional_scope.as_ref().is_some_and(|required|functional_scope(nodes,state.predicate,&state.covered).as_ref()!=Some(required)){continue;}
            if composed{
                let current=nodes.iter().filter(|row|id(row,"id").is_some_and(|id|!state.covered.contains(&id))&&row["relation"]!="punct").filter_map(|row|Some((row["relation"].as_str()?.to_owned(),row["surface"].as_str()?.to_lowercase()))).collect::<BTreeSet<_>>();
                let required=frame.functional_witnesses.iter().filter(|(relation,_)|relation!="punct").cloned().collect::<BTreeSet<_>>();
                if current!=required{continue;}
            }
            let owner_confirmable=all_source_grounded&&unrepresented.is_empty();
            let contextual=resolved.iter().filter_map(|r|{let proof=&r["sourceLexicalRelationEvidence"];if proof["actualContextualRankingAvailableForAllOriginalLemmas"]!=true{return None;}let rank=proof["sourceContextualSense"]["rank"].as_u64()?;let count=proof["sourceContextualSense"]["originalSenseCount"].as_u64()?;if rank==0||count==0||rank>count{return None;}Some(json!({"sourceTokens":r["sourceTokens"],"candidateSynset":proof["synset"],"originalWithinLexemeRank":rank,"originalInventoryCount":count,"actualContextRankPenalty":rank.saturating_sub(1).saturating_mul(1024)/count,"actualOrderingOnly":true}))}).collect::<Vec<_>>();
            let penalty=if contextual.is_empty(){u64::MAX}else{contextual.iter().filter_map(|r|r["actualContextRankPenalty"].as_u64()).sum::<u64>()/contextual.len()as u64};
            let candidate=json!({"actualContextualSourceRoleOrdering":contextual,"actualContextualSourceRoleOrderingPenalty":penalty,"actualContextualOrderingNotSemanticQualification":true,"frame":frame.id,"meaningHypothesis":meaning,"resolvedRoles":resolved,"unrepresentedConstraints":unrepresented,
                "jointScore":state.score,"allRolesBound":true,"actualFitDerivedComposedRoleFrame":composed,"actualComposedFrameIndependentlyQualifiedInBank":composed&&bank.independent_selection["independentTransferPassed"]==true,"originalLexicalFormsExact":all_exact,"allLexicalValuesSourceGrounded":all_source_grounded,"ownerConfirmable":owner_confirmable,"ownerReviewablePartial":true,"independentOriginalSurfaceReplay":false,
                "sourceWorks":frame.source_works,"sourceRoots":frame.source_roots,"semanticMeaningEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
            // Equal normalized atoms do not erase different source role
            // occurrences or negation/context coverage. Compact only
            // equivalent original structural bindings, not all meanings.
            let scope= candidate["resolvedRoles"].as_array().into_iter().flatten().map(|r|json!([r["pointer"],r["sourceTokens"],r["sourceSpan"],r["value"],r["observedDependencyPath"],r["expectedDependencyPath"]])).collect::<Vec<_>>();
            let key=serde_json::to_string(&json!([candidate["meaningHypothesis"],scope,candidate["unrepresentedConstraints"]])).map_err(|e|e.to_string())?;
            if out.get(&key).is_none_or(|old|candidate["ownerConfirmable"]==true&&old["ownerConfirmable"]!=true||
                candidate["ownerConfirmable"]==old["ownerConfirmable"]&&(candidate["jointScore"].as_i64()>old["jointScore"].as_i64()||candidate["jointScore"]==old["jointScore"]&&candidate["actualContextualSourceRoleOrderingPenalty"].as_u64()<old["actualContextualSourceRoleOrderingPenalty"].as_u64())){
                let bytes=(serde_json::to_vec(&candidate).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4);
                let old=out.get(&key).map(|value|serde_json::to_vec(value).map(|v|(v.len()as u64).saturating_mul(4))).transpose().map_err(|e|e.to_string())?.unwrap_or(0);
                result_bytes=result_bytes.saturating_sub(old).saturating_add(bytes);
                if result_bytes.saturating_add(extent)>memory{return Err("E_RESOURCE: joint semantic alternatives require renewable memory".into());}
                out.insert(key,candidate);
            }
        }
    }
    let mut result=out.into_values().collect::<Vec<_>>();
    result.sort_by(|a,b|b["ownerConfirmable"].as_bool().cmp(&a["ownerConfirmable"].as_bool()).then(b["jointScore"].as_i64().cmp(&a["jointScore"].as_i64())).then(a["actualContextualSourceRoleOrderingPenalty"].as_u64().cmp(&b["actualContextualSourceRoleOrderingPenalty"].as_u64())));Ok(result)
}
/// Fit arbitrary original meaning graphs and independently compare held
/// semantic readings. Failed transfer remains a hypothesis, never activation.
pub fn learn(model:&StructureModel,language_model:&Value,observations:&[Value],memory:u64,c:&AtomicBool)->Result<Bank>{
    let mut frames=BTreeMap::<String,Frame>::new();let mut fitting=BTreeSet::new();let mut held=BTreeSet::new();let mut fitting_roots=BTreeSet::new();let mut held_roots=BTreeSet::new();let mut fit_count=0;let mut unresolved=0;
    for row in observations{cancelled(c)?;if row["language"]!=model.language{continue;}let work=text(row,"sourceWork")?;match row["partition"].as_str(){Some("fit")=>{fitting.insert(work);fitting_roots.extend(array(row,"sourceRoots")?.iter().filter_map(Value::as_str));fit_count+=1;if let Some(frame)=template(model,row,memory,c)?{if let Some(prior)=frames.get_mut(&frame.id){prior.source_roots.extend(frame.source_roots);prior.source_works.extend(frame.source_works);}else{frames.insert(frame.id.clone(),frame);}}else{unresolved+=1;}},Some("selection")=>{held.insert(work);held_roots.extend(array(row,"sourceRoots")?.iter().filter_map(Value::as_str));},_=>return Err("E_SCOPE: semantic frame fit/selection partition".into())}}
    if fitting.len()<2||held.is_empty()||!fitting.is_disjoint(&held)||!fitting_roots.is_disjoint(&held_roots){return Err("E_SCOPE: independent original semantic frames required".into());}
    let mut bank=Bank{schema:"asterion.control.dependency-semantic-frame-bank/1".into(),revision:String::new(),structure_revision:model.revision.clone(),frames:frames.into_values().collect(),fit_observations:fit_count,unresolved_observations:unresolved,independent_selection:Value::Null,role_witnesses:vec![],role_compositions:vec![]};
    let mut selected=vec![];for row in observations.iter().filter(|r|r["partition"]=="selection"&&r["language"]==model.language){
        let original=text(row,"text")?;let graph=analyze(model,original,memory,c)?;let rows=candidates(model,&bank,language_model,original,&graph,&BTreeSet::new(),c)?;let expected=&row["tree"]["nodes"].as_array().and_then(|nodes|nodes.last()).ok_or("E_SEMANTIC_FRAME: held original meaning")?["meaning"];
        let unique=rows.iter().filter(|r|r["allContentGrounded"]==true).map(|r|&r["meaningHypothesis"]).collect::<Vec<_>>();let exact=!unique.is_empty()&&unique.iter().all(|meaning|*meaning==expected);
        selected.push(json!({"sourceWork":row["sourceWork"],"exact":exact,"candidateCount":rows.len(),"allContentGroundedCount":unique.len()}));
    }
    let exact=selected.iter().all(|row|row["exact"]==true);bank.independent_selection=json!({"results":selected,"exactWithinSuppliedObservations":exact,"selectionParametersUpdated":false,"generalUnderstandingQualified":false,"activationAuthorized":false});bank.revision=hash(&serde_json::to_vec(&bank).map_err(|e|e.to_string())?);Ok(bank)
}
/// A learned event template has explicit native event-role atoms; these
/// are productive semantic bindings rather than a fixed argument-index
/// convention. They can identify arbitrary original role variables,
/// including several interrogatives, through a fully transported original
/// structural role inventory. The original source event identity and
/// independently witnessed tense remain part of the resulting query.
pub fn transported_event_predicate_slot(frame:&Frame,slot:&Slot)->bool{
 if !slot.path.is_empty()||slot.category!="utterance"{return false;}
 let Some(pointer)=slot.pointer.strip_prefix("/atoms/")else{return false;};let Some((index,tail))=pointer.split_once('/')else{return false;};let Some(index)=index.parse::<usize>().ok()else{return false;};
 tail=="arguments/1"&&frame.template["atoms"].get(index).is_some_and(|atom|atom["predicate"]=="event_relation")
}
fn transported_event_frame(frame:&Frame,predicate:&Value,mapped_roles:&BTreeMap<String,Value>,operator:&Value)->Result<Option<Value>>{
 let event_scope=&operator["actualOriginalScopedEvent"];let role_names=&operator["actualNativeEventTargetRoles"];
 if operator["act"]!="query"||frame.template["act"]!="query"||!frame.question||!event_scope.is_object()||!role_names.is_object()||frame.polarity!=operator["negative"].as_bool().unwrap_or(false)||!predicate.is_string()||!frame.template.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"act"|"atoms"|"coordination"|"excludedBinding")))||!frame.template["coordination"].is_null()&&frame.template["coordination"]!="conjunction"||frame.template["excludedBinding"]!=operator["excludedBinding"]{return Ok(None);}
 let roles=role_names.as_object().unwrap();if roles.len()!=mapped_roles.len()||roles.keys().any(|k|!mapped_roles.contains_key(k)){return Ok(None);}
 let mut by_native=BTreeMap::<String,String>::new();for(key,role)in roles{let Some(role)=role.as_str().filter(|v|!v.is_empty())else{return Ok(None);};if by_native.insert(role.into(),key.clone()).is_some(){return Ok(None);}}
 let Some(atoms)=frame.template["atoms"].as_array()else{return Ok(None);};let relation=atoms.iter().filter(|a|a["predicate"]=="event_relation").collect::<Vec<_>>();let [relation]=relation.as_slice()else{return Ok(None);};
 let Some(event_var)=relation["arguments"][0]["var"].as_str().filter(|v|!v.is_empty())else{return Ok(None);};let original_event=&relation["arguments"][0];let target_event=&event_scope["event"];if target_event["var"].as_str().is_none_or(|v|v.is_empty())||relation["negative"]!=frame.polarity{return Ok(None);}
 let requested_tense=event_scope["grammaticalTense"].as_str().unwrap_or("");if !matches!(requested_tense,"present"|"past"|"future"){return Ok(None);}let tense_atoms=atoms.iter().filter(|v|v["predicate"]=="event_grammatical_tense").collect::<Vec<_>>();let [tense]=tense_atoms.as_slice()else{return Ok(None);};if tense["arguments"][0]!=*original_event||tense["arguments"][1]!=requested_tense||tense["negative"]!=false{return Ok(None);}
 let mut substitutions=BTreeMap::from([(event_var.to_owned(),target_event.clone())]);let mut event_roles=BTreeSet::<String>::new();let mut consumed=BTreeSet::<String>::new();let mut bindings=Vec::<Value>::new();
 for atom in atoms.iter().filter(|a|a["predicate"]=="event_argument"){
  if atom["arguments"][0]!=*original_event||atom["negative"]!=false{return Ok(None);}let Some(role)=atom["arguments"][1].as_str()else{return Ok(None);};let Some(key)=by_native.get(role)else{return Ok(None);};if !event_roles.insert(role.into()){return Ok(None);}let value=&mapped_roles[key];let actual=&atom["arguments"][2];
  if actual.get("$structuralRole").is_some(){continue;}
  if let Some(var)=actual["var"].as_str(){if var==event_var||substitutions.insert(var.into(),value.clone()).is_some_and(|old|old!=*value){return Ok(None);}consumed.insert(key.clone());bindings.push(json!({"actualAcquiredSemanticQueryVariable":var,"actualExactTransportedRole":key,"actualExplicitNativeEventRole":role,"actualTransportedRoleValue":value,"actualRoleVariableDerivation":"original-event-argument-slot"}));}
  else if actual==value{consumed.insert(key.clone());}else{return Ok(None);}
 }
 if event_roles.len()!=by_native.len(){return Ok(None);}
 fn variables(v:&Value,out:&mut BTreeSet<String>){match v{Value::Object(o)=>{if o.len()==1&&o.get("var").and_then(Value::as_str).is_some(){if let Some(name)=o.get("var").and_then(Value::as_str){out.insert(name.into());}}else{for v in o.values(){variables(v,out);}}},Value::Array(a)=>for v in a{variables(v,out);},_=>{}}}
 let mut reserved=BTreeSet::new();for value in mapped_roles.values(){variables(value,&mut reserved);}if reserved.contains(target_event["var"].as_str().unwrap_or("")){return Ok(None);}variables(target_event,&mut reserved);
 let mut donor_vars=BTreeSet::new();variables(&frame.template,&mut donor_vars);let mut latent=Vec::new();let mut next=0u64;
 for var in donor_vars{if substitutions.contains_key(&var){continue;}let name=loop{let name=format!("__acquired_event_latent_{next}");next=next.checked_add(1).ok_or("E_RESOURCE: native event variable identity")?;if reserved.insert(name.clone()){break name;}};substitutions.insert(var.clone(),json!({"var":name}));latent.push(json!({"actualOriginalDonorVariable":var,"actualDistinctLatentQueryVariable":name,"actualNotOwnerAnswerVariable":true}));}
 // Simultaneous substitution: do not accidentally rewrite a newly
 // transported answer variable that happens to share a donor's name.
 fn substitute(v:&mut Value,bindings:&BTreeMap<String,Value>){match v{Value::Object(o)=>{if o.len()==1{if let Some(var)=o.get("var").and_then(Value::as_str){if let Some(value)=bindings.get(var){*v=value.clone();return;}}}for v in o.values_mut(){substitute(v,bindings);}},Value::Array(a)=>for v in a{substitute(v,bindings);},_=>{}}}
 let Some(layout)=slot_layout(frame)else{return Ok(None);};let mut meaning=frame.template.clone();substitute(&mut meaning,&substitutions);let mut predicate_slots=0;
 for (index,slot) in frame.slots.iter().enumerate(){
  let (key,value)=if transported_event_predicate_slot(frame,slot){predicate_slots+=1;("$event-predicate".to_owned(),predicate.clone())}
   else{if slot.path.is_empty(){return Ok(None);}let key=if let Some(pointer)=slot.pointer.strip_prefix("/atoms/").and_then(|v|v.split_once('/')).filter(|(_,part)|*part=="arguments/2"){
      let Some(index)=pointer.0.parse::<usize>().ok()else{return Ok(None);};if atoms.get(index).is_some_and(|a|a["predicate"]=="event_argument"){
       let Some(role)=atoms[index]["arguments"][1].as_str()else{return Ok(None);};let Some(key)=by_native.get(role)else{return Ok(None);};
       let base=key.split('[').next().unwrap_or(key);if slot.path.len()!=1||slot.path[0].direction!="down"||slot.path[0].relation!=base{return Ok(None);}key.clone()
      }else if slot.path.len()==1&&slot.path[0].direction=="down"{slot.path[0].relation.clone()}else{slot.path.iter().map(|edge|format!("{}:{}",edge.direction,edge.relation)).collect::<Vec<_>>().join("/")}
     }else if slot.path.len()==1&&slot.path[0].direction=="down"{slot.path[0].relation.clone()}else{slot.path.iter().map(|edge|format!("{}:{}",edge.direction,edge.relation)).collect::<Vec<_>>().join("/")};
     let Some(value)=mapped_roles.get(&key)else{return Ok(None);};consumed.insert(key.clone());(key,value.clone())};
  // A queried role value is a logical variable, not a concrete value of a
  // donor's observed lexical type. It may fill the exact transported
  // native event role in a read-only query, without inventing a type or
  // asserting a new value.
  let is_variable=value.as_object().is_some_and(|v|v.len()==1&&v.get("var").is_some_and(Value::is_string));
  if value_type(&value)!=slot.original_type&&(!is_variable||key=="$event-predicate"){return Ok(None);}fill_slot(&mut meaning,&layout[index],&value)?;let mut proof=json!({"actualAcquiredSemanticPointer":slot.pointer,"actualExactTransportedRole":key,"actualTransportedRoleValue":value,"actualOriginalFrameDependencyPath":slot.path});shared_addresses(&mut proof,slot,&layout[index]);bindings.push(proof);
 }
 if predicate_slots!=1||consumed.len()!=mapped_roles.len(){return Ok(None);}let Some(realized)=meaning["atoms"].as_array()else{return Ok(None);};
 let mut resolved_roles=BTreeMap::<String,Value>::new();let mut exact_relation=0;let mut exact_tense=0;
 for atom in realized{
  if !atom["predicate"].is_string()||!atom["arguments"].is_array(){return Ok(None);}
  match atom["predicate"].as_str().unwrap_or(""){
   "event_relation"=>{if atom["arguments"][0]!=*target_event||atom["arguments"][1]!=*predicate||atom["negative"]!=frame.polarity{return Ok(None);}exact_relation+=1;}
   "event_grammatical_tense"=>{if atom["arguments"][0]!=*target_event||atom["arguments"][1]!=requested_tense||atom["negative"]!=false{return Ok(None);}exact_tense+=1;}
   "event_argument"=>{let Some(role)=atom["arguments"][1].as_str()else{return Ok(None);};if atom["arguments"][0]!=*target_event||atom["negative"]!=false||resolved_roles.insert(role.into(),atom["arguments"][2].clone()).is_some(){return Ok(None);}}
   "event_source_statement"=>return Ok(None), // no copying donor source testimony into another event
   "event_grammatical_form"=>{if atom["arguments"][0]!=*target_event||atom["negative"]!=false||atom["arguments"][1]["kind"]!="simple-finite-indicative"{return Ok(None);}}
   _=>{if atom["negative"]!=false{return Ok(None);}} // no fabricated distribution of source event negation
  }
 }
 if exact_relation!=1||exact_tense!=1||resolved_roles.len()!=by_native.len()||by_native.iter().any(|(role,key)|resolved_roles.get(role)!=mapped_roles.get(key)){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.transported-acquired-semantic-frame/1","meaning":meaning,"actualAcquiredFrameIdentity":frame.id,"actualRoleBindings":bindings,"actualOriginalRoleInventoryCompletelyRepresented":true,"actualOriginalQueryOperatorPreserved":true,"actualNativeEventRoleInventory":resolved_roles,"actualOriginalEventIdentityPreserved":target_event,"actualOriginalGenericEventTensePreserved":requested_tense,"actualOriginalEventPolarityPreserved":frame.polarity,"actualEventInternalVariableNotOwnerAnswerRole":true,"actualAcquiredLatentVariableRenamings":latent,"actualSourceSpecificGrammaticalFormNotEquated":true,"actualSourceFrameRoots":frame.source_roots,"actualSourceFrameWorks":frame.source_works,"actualForeignOriginalSourceTextNotReconstructed":true,"actualSemanticIdentityIndependentlyEstablished":false,"externalEffectsAuthorized":false})))
}
/// Instantiate an acquired native read-only semantic construction from a
/// completely transported grammatical role inventory. Original foreign role
/// values remain original values, not substituted source text. The caller
/// must independently establish lexical meaning and review the exact role
/// mapping. This routine verifies only structural completeness, including
/// original query operator and every literal/variable-bearing role.
pub fn instantiate_transported_read_only_frame(frame:&Frame,predicate:&Value,mapped_roles:&BTreeMap<String,Value>,original_operator:&Value)->Result<Option<Value>>{
 if frame.functional_scope.is_some(){return Ok(None);} // requires independently transported functional occurrences, not only lexical roles
 if original_operator["actualOriginalScopedEvent"].is_object(){return transported_event_frame(frame,predicate,mapped_roles,original_operator);}
 let act=original_operator["act"].as_str().unwrap_or("");if !matches!(act,"query"|"count-query"|"alternative-query")||frame.template["act"]!=act||!frame.question{return Ok(None);}
 if frame.polarity!=original_operator["negative"].as_bool().unwrap_or(false)||!frame.template.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"act"|"atoms"|"coordination"|"excludedBinding"))){return Ok(None);}
 if !frame.template["coordination"].is_null()&&frame.template["coordination"]!="conjunction"||frame.template["excludedBinding"]!=original_operator["excludedBinding"]{return Ok(None);}
 let Some(layout)=slot_layout(frame)else{return Ok(None);};let mut meaning=frame.template.clone();let mut consumed=BTreeSet::<String>::new();let mut bindings=Vec::<Value>::new();let mut predicate_slots=0;
 for (index,slot) in frame.slots.iter().enumerate(){
  let (key,value)=if slot.path.is_empty(){if slot.category!="utterance"||!slot.pointer.starts_with("/atoms/")||!slot.pointer.ends_with("/predicate"){return Ok(None);}predicate_slots+=1;("$predicate".to_owned(),predicate.clone())}
   else{let key=if slot.path.len()==1&&slot.path[0].direction=="down"{slot.path[0].relation.clone()}else{slot.path.iter().map(|edge|format!("{}:{}",edge.direction,edge.relation)).collect::<Vec<_>>().join("/")};let Some(value)=mapped_roles.get(&key)else{return Ok(None);};if !consumed.insert(key.clone()){return Ok(None);} (key,value.clone())};
  if value_type(&value)!=slot.original_type{return Ok(None);}fill_slot(&mut meaning,&layout[index],&value)?;let mut proof=json!({"actualAcquiredSemanticPointer":slot.pointer,"actualExactTransportedRole":key,"actualTransportedRoleValue":value,"actualOriginalFrameDependencyPath":slot.path});shared_addresses(&mut proof,slot,&layout[index]);bindings.push(proof);
 }
 if predicate_slots!=1{return Ok(None);}
 fn variables(v:&Value,out:&mut BTreeSet<String>){match v{Value::Object(o)=>{if o.len()==1&&o.get("var").and_then(Value::as_str).is_some(){if let Some(name)=o.get("var").and_then(Value::as_str){out.insert(name.into());}}else{for v in o.values(){variables(v,out);}}},Value::Array(a)=>for v in a{variables(v,out);},_=>{}}}
 fn substitute(v:&mut Value,old:&str,new:&Value){match v{Value::Object(o)=>{if o.len()==1&&o.get("var").and_then(Value::as_str)==Some(old){*v=new.clone();}else{for v in o.values_mut(){substitute(v,old,new);}}},Value::Array(a)=>for v in a{substitute(v,old,new);},_=>{}}}
 let residual=mapped_roles.iter().filter(|(k,_)|!consumed.contains(*k)).collect::<Vec<_>>();let mut acquired_vars=BTreeSet::new();variables(&meaning,&mut acquired_vars);
 if !residual.is_empty(){
  // Literal interrogative variables are semantic operators rather than
  // ordinary lexical slots. An independent one-to-one mapping can bind
  // the single unfilled role. Multiple unaligned operator identities
  // must be learned, never matched by convenient array order.
  let [entry]=residual.as_slice()else{return Ok(None);};let (key,value)=*entry;let Some(var)=acquired_vars.iter().next().filter(|_|acquired_vars.len()==1)else{return Ok(None);};if value.as_object().is_none_or(|o|o.len()!=1||!o.get("var").is_some_and(Value::is_string))||!frame.functional_witnesses.iter().any(|(relation,_)|relation==key){return Ok(None);}substitute(&mut meaning,var,value);consumed.insert((*key).clone());bindings.push(json!({"actualAcquiredSemanticQueryVariable":var,"actualExactTransportedRole":key,"actualTransportedRoleValue":value}));
 }else if !acquired_vars.is_empty(){return Ok(None);}
 if consumed.len()!=mapped_roles.len(){return Ok(None);}let Some(atoms)=meaning["atoms"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};
 // One original Boolean negation cannot be distributed across a newly
 // invented conjunction without a source scope proof.
 if frame.polarity&&atoms.len()!=1{return Ok(None);}
 if atoms.iter().any(|a|!a["predicate"].is_string()||!a["arguments"].is_array()||a["negative"]!=frame.polarity){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.transported-acquired-semantic-frame/1","meaning":meaning,"actualAcquiredFrameIdentity":frame.id,"actualRoleBindings":bindings,"actualOriginalRoleInventoryCompletelyRepresented":true,"actualOriginalQueryOperatorPreserved":true,"actualSourceFrameRoots":frame.source_roots,"actualSourceFrameWorks":frame.source_works,"actualForeignOriginalSourceTextNotReconstructed":true,"actualSemanticIdentityIndependentlyEstablished":false,"externalEffectsAuthorized":false})))
}

pub fn validate_bank(model:&StructureModel,bank:&Bank)->Result<()>{
    if bank.schema!="asterion.control.dependency-semantic-frame-bank/1"||bank.structure_revision!=model.revision{return Err("E_SCOPE: structural semantic model changed".into());}
    let mut unsealed=bank.clone();unsealed.revision.clear();let actual=hash(&serde_json::to_vec(&unsealed).map_err(|e|e.to_string())?);
    if bank.revision!=actual{return Err("E_SCOPE: semantic frame bank identity changed".into());}role_composition::validate(bank)?;Ok(())
}
pub fn interpret_graph(model:&StructureModel,bank:&Bank,language_model:&Value,original:&str,graph:&Value,semantic:&Value,memory:u64,c:&AtomicBool)->Result<Value>{
    interpret_graph_with_aliases(model,bank,language_model,original,graph,semantic,&[],memory,c)
}
pub fn interpret_graph_with_aliases(model:&StructureModel,bank:&Bank,language_model:&Value,original:&str,graph:&Value,semantic:&Value,aliases:&[Value],memory:u64,c:&AtomicBool)->Result<Value>{
    interpret_graph_admitted(model,bank,language_model,original,graph,semantic,aliases,&BTreeSet::new(),memory,c)
}
pub fn interpret_graph_admitted(model:&StructureModel,bank:&Bank,language_model:&Value,original:&str,graph:&Value,semantic:&Value,aliases:&[Value],admitted:&BTreeSet<String>,memory:u64,c:&AtomicBool)->Result<Value>{
    validate_bank(model,bank)?;
    if graph["modelRevision"]!=model.revision||graph["originalSha256"]!=hash(original.as_bytes()){return Err("E_SCOPE: joint semantic source graph changed".into());}
    let meanings=candidates(model,bank,language_model,original,graph,admitted,c)?;let joint=joint_hypotheses(model,bank,language_model,original,graph,semantic,aliases,admitted,memory,c)?;
    Ok(json!({"schema":"asterion.control.dependency-semantic-hypotheses/1","originalSha256":hash(original.as_bytes()),"frameRevision":bank.revision,"meanings":meanings,"jointHypotheses":joint,"meaningEstablished":false,"externalEffectsAuthorized":false}))
}
pub fn interpret(model:&StructureModel,bank:&Bank,language_model:&Value,original:&str,memory:u64,c:&AtomicBool)->Result<Value>{
    let graph=analyze(model,original,memory,c)?;let mut result=interpret_graph(model,bank,language_model,original,&graph,&Value::Null,memory,c)?;
    result["structure"]=graph;Ok(result)
}

fn sealed(mut bank:Bank)->Result<Bank>{bank.revision.clear();bank.revision=hash(&serde_json::to_vec(&bank).map_err(|e|e.to_string())?);Ok(bank)}
fn confirmed_identity(row:&Value,model:&StructureModel)->Result<(String,String,String)>{
    let original=text(row,"originalText")?;let source=text(row,"originalSource")?;let confirmation=text(row,"confirmationSource")?;
    if source==confirmation||row["ownerMeaningConfirmed"]!=true||row["independentOriginalSurfaceReplay"]!=false||
        row["canonicalModelActivationAuthorized"]!=false||row["structureRevision"]!=model.revision||row["originalSha256"]!=hash(original.as_bytes())||
        row["meaning"].is_null(){return Err("E_SEMANTIC_FRAME: original confirmed observation identity".into());}
    Ok((source.into(),confirmation.into(),original.into()))
}
/// Build the source-side witness for a novel meaning graph proposed by
/// another independently source-covered ordinary reader. This does not
/// accept the meaning, invent an alignment, or depend on an incumbent
/// graph. It independently reopens each proposed original role binding.
pub fn propose_original_graph_roles(model:&StructureModel,language_model:&Value,original:&str,graph:&Value,meaning:&Value,alignments:&Value,memory:u64,c:&AtomicBool)->Result<Option<Value>>{
    if graph["modelRevision"]!=model.revision||graph["originalSha256"]!=hash(original.as_bytes())||!original_placeholder_free(meaning){return Ok(None);}
    let nodes=array(graph,"tokens")?;let Some(root)=id(graph,"root")else{return Ok(None);};
    let Some(alignments)=alignments.as_array().filter(|v|!v.is_empty())else{return Ok(None);};
    let inventory=lexical_inventory(model,language_model,true,c)?;let mut cached=BTreeMap::<(String,String),Vec<Binding>>::new();let mut resident=0u64;
    let mut resolved=vec![];let mut seen=BTreeSet::<String>::new();let mut covered=BTreeSet::<usize>::new();let mut operators=vec![];
    for alignment in alignments{cancelled(c)?;
        let Some(pointer)=alignment["pointer"].as_str()else{return Ok(None);};
        if !seen.insert(pointer.to_owned()){return Ok(None);}
        let Some(value)=meaning.pointer(pointer)else{return Ok(None);};
        let Some(range)=span(&alignment["sourceSpan"])else{return Ok(None);};
        let Some(surface)=original.get(range.0..range.1)else{return Ok(None);};
        let ids=nodes.iter().filter(|n|span(&n["byteSpan"]).is_some_and(|(a,b)|range.0<=a&&b<=range.1)).filter_map(|n|id(n,"id")).collect::<Vec<_>>();
        let Some(head)=role_head(nodes,&[range])else{return Ok(None);};let Some(observed)=path(nodes,root,head)else{return Ok(None);};
        // An explicitly asked source operator can remain a logical
        // variable rather than being mislearned as a lexical entity. It
        // must independently be observed as an original WH occurrence.
        if value.as_object().is_some_and(|m|m.len()==1&&m.get("var").is_some_and(Value::is_string)){
            if !question_evidence(graph,nodes,&Value::Null)||ids.len()!=1||!token(nodes,head).and_then(|n|n["tag"].as_str()).is_some_and(|tag|tag.contains("PronType=Int")){return Ok(None);}
            operators.push(json!({"pointer":pointer,"sourceSpan":[range.0,range.1],"sourceTokens":ids,"originalSurface":surface,"value":value,"actualOriginalInterrogativeDependencyPath":observed}));continue;
        }
        let kind=value_type(value);let mut alternatives=vec![];
        for category in inventory.maximum.keys(){cancelled(c)?;
            let key=(category.clone(),kind.clone());if !cached.contains_key(&key){
                let slot=Slot{pointer:pointer.into(),path:vec![],category:category.clone(),original_type:kind.clone(),position:0,observed_pos:String::new()};
                let rows=bindings(model,&inventory,&slot,original,nodes,&[],c)?;
                for binding in &rows{resident=resident.saturating_add((serde_json::to_vec(&json!([binding.value,binding.evidence,binding.surface,binding.ids])).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4)).saturating_add(256);}
                if resident>memory/3{return Err("E_RESOURCE: original graph lexical alignment frontier".into());}cached.insert(key.clone(),rows);
            }
            if let Some(rows)=cached.get(&key){for binding in rows.iter().filter(|b|b.span==range&&b.value==*value&&b.surface==surface&&b.head==head&&b.ids==ids&&matches!(b.basis,"original-acquired-form"|"original-acquired-lemma"|"learned-lemma-hypothesis"|"learned-morphology-hypothesis")){
                alternatives.push((category.clone(),binding.clone()));
            }}
        }
        // A category ambiguity is a real unresolved role, not permission
        // to make the new template whichever category was listed first.
        let [(category,binding)]=alternatives.as_slice()else{return Ok(None);};
        covered.extend(ids);let Some(head_node)=token(nodes,head)else{return Ok(None);};
        resolved.push(json!({"pointer":pointer,"sourceTokens":binding.ids,"sourceSpan":[range.0,range.1],"originalSurface":surface,"value":value,"basis":binding.basis,"lexicalEvidence":binding.evidence,"expectedDependencyPath":observed,"observedDependencyPath":observed,"actualSourceRoleCategory":category,"actualSourceRolePartOfSpeech":coarse(head_node)}));
    }
    if resolved.is_empty()||seen.iter().any(|a|seen.iter().any(|b|a!=b&&b.strip_prefix(a).is_some_and(|rest|rest.starts_with('/')))){return Ok(None);}
    let Some(scope)=functional_scope(nodes,root,&covered)else{return Ok(None);};
    if scope.iter().any(|op|!matches!(op.part_of_speech.as_str(),"AUX"|"DET"|"ADP"|"PART"|"SCONJ"|"CCONJ"|"PRON"|"PUNCT")){return Ok(None);}
    Ok(Some(json!({"schema":"asterion.control.original-graph-role-induction-proposal/1","meaningHypothesis":meaning,"resolvedRoles":resolved,"actualOriginalOperatorBindings":operators,"actualOriginalRoleGraphSha256":hash(&serde_json::to_vec(graph).map_err(|e|e.to_string())?),"actualOriginalStructureRevision":model.revision,"actualOriginalSourceSha256":hash(original.as_bytes()),"unrepresentedConstraints":[],"unresolvedRoles":[],"allRolesBound":true,"ownerConfirmable":true,"ownerReviewablePartial":true,"independentOriginalSurfaceReplay":false,"semanticMeaningEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false})))
}
/// Independent constructive induction from a completely reviewed source
/// meaning. Exact current vocabulary and graph observation establish each
/// lexical attachment; the owner establishes the original semantic graph,
/// not a made-up new general rule. Later held-out transfer is still required.
fn induce_confirmed_graph(model:&StructureModel,inventory:&LexicalIndex,row:&Value,graph:&Value,source:&str,confirmation:&str,original:&str,c:&AtomicBool)->Result<Option<Frame>>{
    let proof=&row["hypothesis"];let roles=array(proof,"resolvedRoles")?;
    if roles.is_empty()||!proof["unrepresentedConstraints"].as_array().is_some_and(Vec::is_empty)||
        !(proof["unresolvedRoles"].is_null()||proof["unresolvedRoles"].as_array().is_some_and(Vec::is_empty))||
        !original_placeholder_free(&row["meaning"]){return Ok(None);}
    let nodes=array(graph,"tokens")?;let Some(root)=id(graph,"root")else{return Ok(None);};let Some(root_node)=token(nodes,root)else{return Ok(None);};
    if proof["schema"]=="asterion.control.original-graph-role-induction-proposal/1"{
        if proof["actualOriginalRoleGraphSha256"]!=hash(&serde_json::to_vec(graph).map_err(|e|e.to_string())?)||proof["actualOriginalStructureRevision"]!=model.revision||proof["actualOriginalSourceSha256"]!=hash(original.as_bytes()){return Ok(None);}
        let Some(operators)=proof["actualOriginalOperatorBindings"].as_array()else{return Ok(None);};
        for op in operators{cancelled(c)?;let Some(pointer)=op["pointer"].as_str()else{return Ok(None);};let Some(value)=row["meaning"].pointer(pointer)else{return Ok(None);};let Some(range)=span(&op["sourceSpan"])else{return Ok(None);};let Some(head)=role_head(nodes,&[range])else{return Ok(None);};let Some(dependency)=path(nodes,root,head)else{return Ok(None);};let Some(node)=token(nodes,head)else{return Ok(None);};
            if !question_evidence(graph,nodes,&Value::Null)||node["byteSpan"]!=op["sourceSpan"]||op["sourceTokens"]!=json!([head])||original.get(range.0..range.1)!=op["originalSurface"].as_str()||op["actualOriginalInterrogativeDependencyPath"]!=json!(dependency)||value!=&op["value"]||!value.as_object().is_some_and(|m|m.len()==1&&m.get("var").is_some_and(Value::is_string))||!node["tag"].as_str().is_some_and(|v|v.contains("PronType=Int")){return Ok(None);}
        }
    }
    let mut occurrences=BTreeMap::<String,(Slot,Binding,Vec<String>)>::new();let mut pointers=BTreeSet::<String>::new();
    for role in roles{cancelled(c)?;
        let Some(primary)=role["pointer"].as_str()else{return Ok(None);};
        let Some(value)=row["meaning"].pointer(primary).filter(|v|**v==role["value"])else{return Ok(None);};
        let Some(category)=role["actualSourceRoleCategory"].as_str().filter(|v|!v.is_empty())else{return Ok(None);};
        let Some(range)=span(&role["sourceSpan"])else{return Ok(None);};
        let Some(surface)=original.get(range.0..range.1).filter(|v|role["originalSurface"]==*v)else{return Ok(None);};
        let Some(basis)=role["basis"].as_str().filter(|v|matches!(*v,"original-acquired-form"|"original-acquired-lemma"|"learned-lemma-hypothesis"|"learned-morphology-hypothesis"))else{return Ok(None);};
        let mut slot=Slot{pointer:primary.into(),path:vec![],category:category.into(),original_type:value_type(value),position:0,observed_pos:String::new()};
        // Recompute lexical meaning, exact source occurrence and head from
        // the independently owned lexical bank. Similarity alone is not
        // evidence for an invented role binding.
        let mut reopened=bindings(model,inventory,&slot,original,nodes,&[],c)?.into_iter().filter(|binding|binding.span==range&&binding.value==*value&&binding.surface==surface&&binding.basis==basis&&json!(binding.ids)==role["sourceTokens"]&&binding.evidence==role["lexicalEvidence"]);
        let Some(binding)=reopened.next()else{return Ok(None);};if reopened.next().is_some(){return Ok(None);}
        let Some(observed)=path(nodes,root,binding.head)else{return Ok(None);};
        if role["observedDependencyPath"]!=json!(observed){return Ok(None);}
        let Some(head)=token(nodes,binding.head)else{return Ok(None);};
        slot.path=observed;slot.position=if binding.head<root{-1}else if binding.head>root{1}else{0};slot.observed_pos=coarse(head);
        let mut addresses=vec![primary.to_owned()];
        if let Some(copies)=role["actualSharedSemanticCopyPointers"].as_array(){for copy in copies{let Some(address)=copy.as_str()else{return Ok(None);};if row["meaning"].pointer(address)!=Some(value){return Ok(None);}addresses.push(address.into());}}
        for address in &addresses{if !pointers.insert(address.clone()){return Ok(None);}}
        // Group only the very same independently reopened original
        // occurrence. Two identical words at different source offsets
        // remain two distinct variables, even when their values agree.
        let key=serde_json::to_string(&json!([category,binding.ids,binding.span,binding.head,binding.value,slot.path])).map_err(|e|e.to_string())?;
        if let Some((_,_,prior))=occurrences.get_mut(&key){prior.extend(addresses);}else{occurrences.insert(key,(slot,binding,addresses));}
    }
    if pointers.iter().any(|a|pointers.iter().any(|b|a!=b&&b.strip_prefix(a).is_some_and(|rest|rest.starts_with('/')))){return Ok(None);}
    let mut covered=BTreeSet::new();let mut roles=occurrences.into_values().collect::<Vec<_>>();
    for(_,binding,addresses)in &mut roles{if binding.ids.iter().any(|id|!covered.insert(*id)){return Ok(None);}addresses.sort();}
    if roles.iter().filter(|(slot,_,_)|slot.path.is_empty()).count()!=1{return Ok(None);}
    let Some(scope)=functional_scope(nodes,root,&covered)else{return Ok(None);};
    // Unaligned content words cannot become memorized constants by
    // accident. A real, separately observed grammar operator may remain
    // fixed; a missing lexical role requires another source observation.
    if scope.iter().any(|op|!matches!(op.part_of_speech.as_str(),"AUX"|"DET"|"ADP"|"PART"|"SCONJ"|"CCONJ"|"PRON"|"PUNCT")){return Ok(None);}
    roles.sort_by(|a,b|a.2[0].cmp(&b.2[0]));let mut template=row["meaning"].clone();let mut slots=vec![];
    for(mut slot,_,addresses)in roles{cancelled(c)?;slot.pointer=addresses[0].clone();fill_slot(&mut template,&addresses,&json!({"$structuralRole":slots.len()}))?;slots.push(slot);}
    let functional_witnesses=nodes.iter().filter(|n|id(n,"id").is_some_and(|i|!covered.contains(&i))).filter_map(|n|Some((n["relation"].as_str()?.to_owned(),n["surface"].as_str()?.to_lowercase()))).collect::<BTreeSet<_>>();
    let mut frame=Frame{id:String::new(),template,slots,root_pos:coarse(root_node),root_mood:mood(root_node),question:question_evidence(graph,nodes,&Value::Null),interrogative:interrogative(nodes),polarity:polarity(nodes),functional_witnesses,source_works:BTreeSet::from([confirmation.to_owned()]),source_roots:BTreeSet::from([source.to_owned(),confirmation.to_owned()]),functional_scope:Some(scope)};
    if slot_layout(&frame).is_none(){return Ok(None);}frame.id=frame_id(&frame)?;Ok(Some(frame))
}
fn confirmed_frame(model:&StructureModel,base:&Bank,language_model:&Value,row:&Value,memory:u64,c:&AtomicBool)->Result<Option<Frame>>{
    let(source,confirmation,original)=confirmed_identity(row,model)?;
    let source_graph=analyze(model,&original,memory,c)?;
    let proof=&row["hypothesis"];if (proof["ownerConfirmable"]!=true&&proof["ownerReviewablePartial"]!=true)||proof["meaningHypothesis"]!=row["meaning"]||
        proof["allRolesBound"]!=true||
        proof["independentOriginalSurfaceReplay"]!=false{return Ok(None);}
    let nodes=array(&source_graph,"tokens")?;let roles=array(proof,"resolvedRoles")?;let inventory=lexical_inventory(model,language_model,true,c)?;
    // Validate original role bindings against the owned lexical inventory
    // and exact bytes, instead of requiring the incumbent syntactic search
    // to reproduce an already-confirmed interpretation. This is how a
    // newly confirmed construction can expand beyond the previous frame.
    for prior in &base.frames{cancelled(c)?;
        if prior.slots.len()!=roles.len(){continue;}
        let Some(layout)=slot_layout(prior)else{continue;};let mut reconstructed=prior.template.clone();
        let mut valid=true;let mut selected=vec![];
        for (index,slot) in prior.slots.iter().enumerate(){cancelled(c)?;
            let Some(role)=roles.iter().find(|role|role["pointer"]==slot.pointer)else{valid=false;break;};
            let Some(target)=row["meaning"].pointer(&slot.pointer)else{valid=false;break;};
            if layout[index].iter().any(|pointer|row["meaning"].pointer(pointer)!=Some(target)){valid=false;break;}
            if layout[index].len()>1&&role["actualSharedSemanticCopyPointers"]!=json!(layout[index].iter().filter(|p|*p!=&slot.pointer).collect::<Vec<_>>()){valid=false;break;}
            fill_slot(&mut reconstructed,&layout[index],target)?;
            if role["value"]!=*target||!matches!(role["basis"].as_str(),Some("original-acquired-form"|"original-acquired-lemma"|"learned-lemma-hypothesis"|"learned-morphology-hypothesis")){valid=false;break;}
            let Some(range)=span(&role["sourceSpan"])else{valid=false;break;};
            let options=bindings(model,&inventory,slot,&original,nodes,&[],c)?;
            let Some(binding)=options.into_iter().find(|binding|binding.span==range&&binding.value==*target&&binding.basis==role["basis"].as_str().unwrap_or("")&&binding.surface==role["originalSurface"].as_str().unwrap_or(""))else{valid=false;break;};
            selected.push(binding);
        }
        if !valid||reconstructed!=row["meaning"]||selected.len()!=prior.slots.len(){continue;}
        let Some(root_slot)=prior.slots.iter().position(|slot|slot.path.is_empty())else{continue;};
        let predicate=selected[root_slot].head;let Some(root_node)=token(nodes,predicate)else{continue;};
        let mut slots=vec![];let mut covered=BTreeSet::new();
        for (slot,binding)in prior.slots.iter().zip(&selected){
            let Some(new_path)=path(nodes,predicate,binding.head)else{valid=false;break;};
            covered.extend(binding.ids.iter().copied());
            let mut learned=slot.clone();learned.path=new_path;learned.position=if binding.head<predicate{-1}else if binding.head>predicate{1}else{0};
            learned.observed_pos=coarse(token(nodes,binding.head).ok_or("E_SEMANTIC_FRAME: acquired original role head")?);slots.push(learned);
        }
        if !valid{continue;}
        let functional_witnesses=nodes.iter().filter(|n|id(n,"id").is_some_and(|id|!covered.contains(&id))).filter_map(|n|Some((n["relation"].as_str()?.to_owned(),n["surface"].as_str()?.to_lowercase()))).collect::<BTreeSet<_>>();
        let new_scope=if prior.functional_scope.is_some(){let Some(scope)=functional_scope(nodes,predicate,&covered)else{continue;};Some(scope)}else{None};
        let mut frame=Frame{id:String::new(),template:prior.template.clone(),slots,root_pos:coarse(root_node),root_mood:mood(root_node),question:prior.question,
            interrogative:interrogative(nodes),polarity:polarity(nodes),functional_witnesses,source_works:BTreeSet::from([confirmation.clone()]),source_roots:BTreeSet::from([source.clone(),confirmation.clone()]),functional_scope:new_scope};
        frame.id=frame_id(&frame)?;return Ok(Some(frame));
    }
    // A genuinely new confirmed meaning graph need not resemble any
    // incumbent template. Reopen every original role, then induce the
    // smallest reusable binding graph while preserving the operator scope.
    induce_confirmed_graph(model,&inventory,row,&source_graph,&source,&confirmation,&original,c)
}
fn top_meaning(rows:&[Value])->Option<Value>{
    let eligible=|r:&&Value|r["allRolesBound"]==true&&r["ownerReviewablePartial"]==true&&r["unrepresentedConstraints"].as_array().is_some_and(Vec::is_empty);
    let best=rows.iter().filter(eligible).filter_map(|r|r["jointScore"].as_i64()).max()?;
    let meanings=rows.iter().filter(eligible).filter(|r|r["jointScore"].as_i64()==Some(best)).map(|r|r["meaningHypothesis"].clone()).collect::<Vec<_>>();
    let first=meanings.first()?;meanings.iter().all(|m|m==first).then(||first.clone())
}
/// Source-separated autonomous frame acquisition from explicit, independently
/// authored owner confirmations. A held question is opened for assessment
/// only after all fit frames are sealed. Candidate stays local/hypothetical;
/// there is no canonical replacement or automatic factual assertion.
pub fn fit_confirmed(model:&StructureModel,base:&Bank,language_model:&Value,observations:&[Value],memory:u64,c:&AtomicBool)->Result<Value>{
    fit_confirmed_continual(model,base,None,language_model,observations,memory,c)
}
/// Continual acquisition keeps the active predecessor and its original,
/// independently held observations separate from subsequent fitting.
pub fn fit_confirmed_continual(model:&StructureModel,base:&Bank,incumbent:Option<&Bank>,language_model:&Value,observations:&[Value],memory:u64,c:&AtomicBool)->Result<Value>{
    validate_bank(model,base)?;
    let parent=incumbent.unwrap_or(base);validate_bank(model,parent)?;
    if observations.len()<3{return Ok(json!({"state":"awaiting-independent-evidence","confirmationCount":observations.len(),"canonicalWrite":false,"candidateActivationAuthorized":false}));}
    let mut authored=BTreeSet::new();let mut original_texts=BTreeSet::new();let mut all=BTreeMap::new();
    for row in observations{cancelled(c)?;let(source,confirmation,original)=confirmed_identity(row,model)?;
        if !authored.insert(source.clone())||!authored.insert(confirmation)||!original_texts.insert(original){
            return Err("E_SEMANTIC_FRAME: distinct authored fit and held confirmations required".into());
        }all.insert(source,row);
    }
    let mut protected=BTreeSet::<String>::new();
    if let Some(bank)=incumbent{
        if bank.independent_selection["independentTransferPassed"]!=true{return Err("E_SCOPE: continual predecessor lacks independent transfer".into());}
        protected.extend(bank.independent_selection["protectedHeldSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        if let Some(previous)=bank.independent_selection["heldSource"].as_str(){protected.insert(previous.to_owned());}
        if protected.iter().any(|id|!all.contains_key(id)){return Err("E_SCOPE: original retained independent assessment source unavailable".into());}
    }
    let Some(last)=observations.iter().rev().find(|row|row["originalSource"].as_str().is_some_and(|id|!protected.contains(id)))else{return Ok(json!({"state":"awaiting-independent-evidence","canonicalWrite":false}));};
    let latest=text(last,"originalSource")?;
    let prior_roots=parent.frames.iter().flat_map(|frame|frame.source_roots.iter().chain(frame.source_works.iter())).filter(|id|authored.contains(*id)).cloned().collect::<BTreeSet<_>>();
    // Never use an incumbent training example as fresh held evidence.
    if prior_roots.contains(latest){return Ok(json!({"state":"awaiting-independent-evidence","canonicalWrite":false,"assessment":{"independentTransferPassed":false,"reason":"no-untouched-new-held-observation"}}));}
    let fit=observations.iter().filter(|row|row["originalSource"].as_str().is_some_and(|id|id!=latest&&!protected.contains(id)&&!prior_roots.contains(id))).collect::<Vec<_>>();
    if fit.is_empty(){return Ok(json!({"state":"awaiting-independent-evidence","canonicalWrite":false,"assessment":{"independentTransferPassed":false,"reason":"need-new-disjoint-fit-observation"}}));}
    let mut direct=parent.clone();let mut sources=prior_roots.clone();let mut additions=0usize;let mut unresolved=0usize;
    for row in &fit{cancelled(c)?;if let Some(frame)=confirmed_frame(model,parent,language_model,row,memory,c)?{
        sources.extend(frame.source_roots.iter().cloned());let w=role_composition::witness(&frame,row)?;
        if !direct.role_witnesses.iter().any(|prior|prior.id==w.id){direct.role_witnesses.push(w);}
        if let Some(known)=direct.frames.iter_mut().find(|known|known.id==frame.id){known.source_roots.extend(frame.source_roots);known.source_works.extend(frame.source_works);}
        else{direct.frames.push(frame);additions+=1;}
    }else{unresolved+=1;}}
    // Older validated banks did not retain per-confirmation role witnesses.
    // Recover only previously fitted original sources, never independently
    // reserved hands-off assessments or inferred/generated meanings.
    let known=direct.role_witnesses.iter().map(|w|w.source.clone()).collect::<BTreeSet<_>>();
    for row in observations.iter().filter(|row|row["originalSource"].as_str().is_some_and(|id|prior_roots.contains(id)&&!protected.contains(id)&&!known.contains(id))){
        cancelled(c)?;if let Some(original_frame)=confirmed_frame(model,parent,language_model,row,memory,c)?{
            if let Some(frame)=direct.frames.iter_mut().find(|f|f.id==original_frame.id){let w=role_composition::witness(&original_frame,row)?;frame.source_roots.extend(original_frame.source_roots);frame.source_works.extend(original_frame.source_works);direct.role_witnesses.push(w);}
        }
    }
    direct.frames.sort_by(|a,b|a.id.cmp(&b.id));direct.role_witnesses.sort_by(|a,b|a.id.cmp(&b.id));direct.fit_observations+=fit.len();direct.unresolved_observations+=unresolved;
    direct.independent_selection=json!({"predecessorRevision":parent.revision,"heldSelectionPending":true,"fitConfirmedCount":fit.len(),"newFrames":additions,"canonicalWrite":false});
    direct=sealed(direct)?;
    // Freeze precisely one fit-selected structurally novel competitor.
    // All participating roles, law evidence, and transformed frame are
    // constructed before the independent original objective is opened.
    let (proposed,composition_deferred)=match role_composition::propose(&direct,memory,c){
        Ok(v)=>(v,Value::Null),
        Err(e) if e.starts_with("E_RESOURCE")=>(None,json!({"state":"source-role-composition-deferred","detail":e,"constructionUsedHeldOutcomes":false})),
        Err(e)=>return Err(e),
    };
    let mut composed=None;let mut composition_proof=Value::Null;
    if let Some((frame,proof))=proposed{let mut competitor=direct.clone();composition_proof=serde_json::to_value(&proof).map_err(|e|e.to_string())?;competitor.frames.push(frame);competitor.frames.sort_by(|a,b|a.id.cmp(&b.id));competitor.role_compositions.push(proof);competitor=sealed(competitor)?;validate_bank(model,&competitor)?;composed=Some(competitor);}
    let assess=|row:&Value,bank:&Bank,admitted:&BTreeSet<String>|->Result<(bool,Option<String>)>{cancelled(c)?;let(_,_,original)=confirmed_identity(row,model)?;let graph=analyze(model,&original,memory,c)?;
        let hypotheses=joint_hypotheses(model,bank,language_model,&original,&graph,&Value::Null,&[],admitted,memory,c)?;
        let exact=top_meaning(&hypotheses).as_ref()==Some(&row["meaning"]);let frame=if exact{hypotheses.iter().filter(|r|r["allRolesBound"]==true&&r["ownerReviewablePartial"]==true&&r["unrepresentedConstraints"].as_array().is_some_and(Vec::is_empty)&&r["meaningHypothesis"]==row["meaning"]).max_by_key(|r|r["jointScore"].as_i64().unwrap_or(i64::MIN)).and_then(|r|r["frame"].as_str().map(str::to_owned))}else{None};Ok((exact,frame))
    };
    let(baseline_exact,_)=assess(last,parent,&prior_roots)?;let(direct_exact,_)=assess(last,&direct,&sources)?;
    let(composed_exact,composed_frame)=if let Some(bank)=&composed{assess(last,bank,&sources)?}else{(false,None)};
    let actual_composition_transfer=!direct_exact&&composed_exact&&composed_frame.as_deref()==composition_proof["generated_frame_id"].as_str();
    // Exact serde field names on the private proof use Rust snake_case.
    let mut candidate=if actual_composition_transfer{composed.take().unwrap()}else{direct};
    let revised_exact=if actual_composition_transfer{composed_exact}else{direct_exact};
    let mut regressions=vec![];let mut previous=vec![];
    for id in &protected{let(before,_)=assess(all[id],parent,&prior_roots)?;let(after,_)=assess(all[id],&candidate,&sources)?;if !after{regressions.push(id.clone());}previous.push(json!({"source":id,"predecessorExact":before,"candidateExact":after}));}
    let passed=(additions>0||actual_composition_transfer)&&revised_exact&&!baseline_exact&&regressions.is_empty();protected.insert(latest.to_owned());
    let assessment=json!({"predecessorRevision":parent.revision,"fitConfirmedCount":fit.len(),"fitSources":sources,"heldSource":last["originalSource"],"heldConfirmationSource":last["confirmationSource"],"protectedHeldSources":protected,"priorIndependentAssessment":previous,"regressions":regressions,"baselineExact":baseline_exact,"directWholeFrameOnlyCandidateExact":direct_exact,"candidateExact":revised_exact,"newFrames":additions,"actualFitFrozenCrossFamilyRoleCompositionProof":composition_proof,"actualDeferredOptionalRoleComposition":composition_deferred,"actualWholeUnseenMeaningImprovementFromDerivedRoleComposition":actual_composition_transfer&&passed,"actualComposedCandidateExact":composed_exact,"actualComposedIndependentFrameIdentity":composed_frame,"candidateHeldParametersUpdated":false,"heldSemanticHypothesisTransferOnly":true,"independentOriginalSurfaceReplay":false,"priorFramesPreserved":true,"independentTransferPassed":passed,"generalUnderstandingQualified":false,"canonicalWrite":false});
    if passed{candidate.independent_selection=assessment.clone();candidate=sealed(candidate)?;}
    Ok(json!({"state":if passed{"local-candidate-assessed"}else{"retained-prior"},"assessment":assessment,"candidate":if passed{json!(candidate)}else{Value::Null},"canonicalWrite":false,"candidateActivationAuthorized":false,"externalEffectsAuthorized":false}))
}
