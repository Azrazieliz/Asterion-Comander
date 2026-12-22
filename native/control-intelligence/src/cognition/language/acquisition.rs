use super::*;
use std::collections::BTreeSet;

fn source_ids(row: &Value) -> Result<Vec<String>, String> {
    let source = text(row, "sourceWork")?;
    let roots = array(row, "sourceRoots")?;
    if roots.is_empty() { return Err("E_LANGUAGE_EVIDENCE: original source roots required".into()); }
    let mut result = BTreeSet::from([source.to_owned()]);
    for root in roots { result.insert(root.as_str().filter(|s|!s.is_empty()).ok_or("E_LANGUAGE_EVIDENCE: root identity")?.into()); }
    Ok(result.into_iter().collect())
}

fn add(map: &mut BTreeMap<String,Vec<Correspondence>>, key: &str, value: Value, sources: &[String]) {
    add_conditioned(map,key,value,sources,Features::new());
}
fn add_conditioned(map: &mut BTreeMap<String,Vec<Correspondence>>, key: &str, value: Value, sources: &[String], features: Features) {
    let entries = map.entry(key.into()).or_default();
    if let Some(existing) = entries.iter_mut().find(|row|row.value == value && row.features == features) {
        existing.sources.extend(sources.iter().cloned()); existing.sources.sort(); existing.sources.dedup();
    } else { entries.push(Correspondence { value, sources:sources.to_vec(), features }); }
}

/// Identify one relational insertion while preserving every existing value.
/// The result is a reversible structural operation, independent of domain keys.
fn extension<'a>(parent:&'a Value,base:&Value,path:&str)->Option<(String,String,&'a Value)>{
    let p=parent.as_object()?;let b=base.as_object()?;
    if p.len()==b.len()+1&&b.iter().all(|(k,v)|p.get(k)==Some(v)){
        let(k,v)=p.iter().find(|(k,_)|!b.contains_key(*k))?;return Some((path.into(),k.clone(),v));
    }
    if p.len()!=b.len()||!b.keys().all(|k|p.contains_key(k)){return None;}
    let changed=b.iter().filter(|(k,v)|p.get(*k)!=Some(*v)).collect::<Vec<_>>();
    if changed.len()!=1{return None;}let(k,v)=changed[0];
    extension(&p[k],v,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")))
}

fn recipe(value: &Value, slots: &[(String,Value)], lexical: Option<&Value>, alignment: &Value, path: &str) -> Result<Value,String> {
    if let Some(role) = alignment.get(path) {
        let role = role.as_str().ok_or("E_LANGUAGE_ALIGNMENT: semantic pointer role")?;
        if role == "$lexical" {
            if lexical != Some(value) { return Err("E_LANGUAGE_ALIGNMENT: lexical pointer differs from annotated meaning".into()); }
            return Ok(json!({"$lexical":true}));
        }
        if !slots.iter().any(|(name,meaning)|name==role && meaning==value) {
            return Err("E_LANGUAGE_ALIGNMENT: child pointer differs from annotated meaning".into());
        }
        return Ok(json!({"$child":role}));
    }
    let matches = slots.iter().filter(|(_,meaning)|meaning==value).collect::<Vec<_>>();
    if matches.len() + usize::from(lexical==Some(value)) > 1 {
        return Err(format!("E_LANGUAGE_ALIGNMENT: repeated meaning at {path}; annotate its actual child/lexical role"));
    }
    if let Some((role,_)) = matches.first() { return Ok(json!({"$child":role})); }
    if lexical == Some(value) { return Ok(json!({"$lexical":true})); }
    let mut extensions=Vec::new();
    for(base_role,base)in slots.iter().filter(|_|lexical.is_none()){
        if let Some((at,key,inserted))=extension(value,base,""){
            let values=slots.iter().filter(|(role,meaning)|role!=base_role&&meaning==inserted).collect::<Vec<_>>();
            if values.len()==1{extensions.push(json!({"$extend":{"base":base_role,"path":at,"key":key,"value":{"$child":values[0].0}}}));}
        }
    }
    if extensions.len()==1{return Ok(extensions.remove(0));}
    if extensions.len()>1{return Err("E_LANGUAGE_ALIGNMENT: ambiguous relational extension requires further evidence".into());}
    match value {
        Value::Object(object) => {
            if object.len()==1 && (object.contains_key("$child") || object.contains_key("$lexical") || object.contains_key("$literal") || object.contains_key("$extend")) {
                return Ok(json!({"$literal":value}));
            }
            object.iter().map(|(key,value)| {
                let escaped=key.replace('~',"~0").replace('/',"~1");
                Ok((key.clone(),recipe(value,slots,lexical,alignment,&format!("{path}/{escaped}"))?))
            }).collect::<Result<serde_json::Map<_,_>,String>>().map(Value::Object)
        },
        Value::Array(values) => values.iter().enumerate().map(|(i,value)|recipe(value,slots,lexical,alignment,&format!("{path}/{i}")))
            .collect::<Result<Vec<_>,_>>().map(Value::Array),
        value => Ok(value.clone()),
    }
}

fn spans(node: &Value, chars: &[char]) -> Result<Vec<String>,String> {
    array(node,"spans")?.iter().map(|span| {
        let pair=span.as_array().filter(|p|p.len()==2).ok_or("E_LANGUAGE_ALIGNMENT: source span")?;
        let a=pair[0].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: source span start")? as usize;
        let z=pair[1].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: source span end")? as usize;
        Ok(chars.get(a..z).ok_or("E_LANGUAGE_ALIGNMENT: span outside exact source")?.iter().collect())
    }).collect()
}

pub(super) fn matches_rule(rule: &Value, node: &Value, nodes: &[Value], chars: &[char]) -> Result<bool,String> {
    if rule["category"] != node["category"] { return Ok(false); }
    let mut bindings=Features::new();
    if !unify_features(&rule["requires"],&feature_values(&node["features"])?,&mut bindings)? { return Ok(false); }
    let mut child_yields=BTreeMap::new();
    if array(rule,"children")?.len()!=array(node,"children")?.len() { return Ok(false); }
    for requirement in array(rule,"children")? {
        let role=text(requirement,"role")?;
        let Some(edge)=array(node,"children")?.iter().find(|edge|edge["role"]==role) else { return Ok(false); };
        let child=nodes.iter().find(|n|n["id"]==edge["id"]).ok_or("E_LANGUAGE_ALIGNMENT: child identity")?;
        if requirement["category"]!=child["category"] || !unify_features(&requirement["features"],&feature_values(&child["features"])?,&mut bindings)? { return Ok(false); }
        child_yields.insert(role,spans(child,chars)?);
    }
    let lexical=if node["lexeme"].is_null(){None}else{
        if !unify_features(&rule["lexicalFeatures"],&feature_values(&node["lexicalFeatures"])?,&mut bindings)? { return Ok(false); }
        let pair=node["lexicalSpan"].as_array().filter(|p|p.len()==2).ok_or("E_LANGUAGE_ALIGNMENT: lexical span")?;
        Some(chars.get(pair[0].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: lexical start")? as usize..pair[1].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: lexical end")? as usize)
            .ok_or("E_LANGUAGE_ALIGNMENT: lexical source range")?.iter().collect::<String>())
    };
    let mut surface=Vec::new();let mut used_lexical=false;
    for segment in array(rule,"segments")? {
        let mut result=String::new();
        for atom in segment.as_array().ok_or("E_LANGUAGE_MODEL: segment")? {
            if let Some(literal)=atom["text"].as_str(){result.push_str(literal);}
            else if let Some(role)=atom["child"].as_str(){
                let index=atom["segment"].as_u64().ok_or("E_LANGUAGE_MODEL: child segment")? as usize;
                let Some(segment)=child_yields.get(role).and_then(|v|v.get(index))else{return Ok(false);};result.push_str(segment);
            }else if atom["lexical"]==true {
                let Some(lexical)=&lexical else{return Ok(false);};result.push_str(lexical);used_lexical=true;
            }else{return Err("E_LANGUAGE_MODEL: yield atom".into());}
        }
        surface.push(result);
    }
    Ok(used_lexical==lexical.is_some() && surface==spans(node,chars)?)
}

pub(super) fn acquire(request: &Value, cancel: &AtomicBool) -> Result<Value,String> {
    acquire_reserved(request,cancel,0,None)
}
pub(super) fn acquire_reserved(request:&Value,cancel:&AtomicBool,retained:u64,memory:Option<u64>)->Result<Value,String>{
    let rows=array(request,"observations")?;
    let policy=request.get("policy").ok_or("E_LANGUAGE_INPUT: explicit acquisition policy")?;
    // WP09 owns induction, exact original spans, source partition exclusion,
    // feature domains, cost estimation and held-out surface verification.
    let acquired=native_reserved("text.acquire-grammar",json!({"observations":rows,"policy":policy}),request,cancel,retained,memory)?;
    let mut meanings=MeaningFit::default();
    while meanings.row_cursor<rows.len(){meanings.step(rows,&acquired["grammar"],cancel)?;}
    let model=meanings.finish(rows,acquired["grammar"].clone())?;
    complete_acquisition(request,&acquired,model,cancel)
}

// Surface replay is independent of semantic supervision. Never drop an
// unlabelled selection row: that would let an exact subset qualify the whole
// request. Both one-shot and checkpointed selection require the same target.
pub(super) fn selection_target(row:&Value)->Result<&Value,String>{
    let root=array(&row["tree"],"nodes")?.iter()
        .find(|node|node["id"]==row["tree"]["root"]).ok_or("E_LANGUAGE_ALIGNMENT: selection root")?;
    root.get("meaning").filter(|value|!value.is_null())
        .ok_or_else(||"E_LANGUAGE_ALIGNMENT: independent selection meaning".to_owned())
}

pub(super) fn complete_acquisition(request:&Value,acquired:&Value,model:LanguageModel,cancel:&AtomicBool)->Result<Value,String>{
    let rows=array(request,"observations")?;
    let mut semantic_selection=Vec::new();
    for row in rows.iter().filter(|r|r["partition"]=="selection" && request["evaluateSemanticSelection"]!=false) {
        cancelled(cancel)?;
        let expected=selection_target(row)?;
        let check=super::parse(&json!({"model":model,"text":row["text"],"language":row.get("language").cloned().unwrap_or(Value::Null),
            "grant":request.get("parseGrant").cloned().unwrap_or(json!({"work":100000,"memoryBytes":67108864}))}),cancel)?;
        semantic_selection.push(json!({"observation":row["id"],"sourceWork":row["sourceWork"],
            "exact":check["state"]=="understood" && check["interpretations"][0]["meaning"]==*expected,"result":check}));
    }
    let semantic_executed=request["evaluateSemanticSelection"]!=false;
    let semantic_exact=semantic_executed&&!semantic_selection.is_empty()&&semantic_selection.iter().all(|row|row["exact"]==true);
    let semantic_pending=semantic_selection.iter().any(|row|matches!(row["result"]["state"].as_str(),Some("suspended"|"incomplete-profile")));
    let state=if acquired["state"]!="fitted"{"unresolved"}else if !semantic_executed{"acquired"}
        else if semantic_exact{"fitted"}else if semantic_pending{"evaluation-pending"}else{"unresolved"};
    Ok(json!({"state":state,"surfaceSelectionState":acquired["state"],"model":model,"surfaceSelection":acquired["selection"],"semanticSelection":semantic_selection,"nativeAdmission":acquired["controlPhysicalAdmission"],
        "semanticSelectionExecuted":semantic_executed,"semanticSelectionExact":semantic_exact,
        "selectionParametersUpdated":false,"annotationAuthority":"supplied-grounded-evidence-not-world-truth",
        "generalLanguageQualified":false,"canonicalWrite":false,"wp09Revision":crate::foundation::WP09_REVISION}))
}

#[derive(Clone,Debug,Default,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct MeaningFit {
    pub row_cursor:usize,pub node_cursor:usize,
    lexical_meanings:BTreeMap<String,Vec<Correspondence>>,
    rule_meanings:BTreeMap<String,Vec<Correspondence>>,
    roots:BTreeSet<String>,evidence:BTreeSet<String>,works:BTreeSet<String>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    attachment_order:Vec<AttachmentOrder>,
}
impl MeaningFit {
    pub fn step(&mut self,rows:&[Value],grammar:&Value,cancel:&AtomicBool)->Result<(),String>{
        cancelled(cancel)?;
        let Some(row)=rows.get(self.row_cursor)else{return Ok(());};
        if row["partition"]!="fit"{self.row_cursor+=1;self.node_cursor=0;return Ok(());}
        let nodes=array(&row["tree"],"nodes")?;
        let Some(node)=nodes.get(self.node_cursor)else{self.row_cursor+=1;self.node_cursor=0;return Ok(());};
        let sources=source_ids(row)?;let chars=text(row,"text")?.chars().collect::<Vec<_>>();
        let meaning=node.get("meaning").ok_or("E_LANGUAGE_ALIGNMENT: every fit node needs grounded semantic annotation")?;
        let lexical=if node["lexeme"].is_null(){None}else{Some(node.get("lexicalMeaning").ok_or("E_LANGUAGE_ALIGNMENT: lexical meaning evidence")?)};
        let slots=array(node,"children")?.iter().map(|edge|{
            let child=nodes.iter().find(|n|n["id"]==edge["id"]).ok_or("E_LANGUAGE_ALIGNMENT: child meaning")?;
            Ok((text(edge,"role")?.to_owned(),child.get("meaning").cloned().ok_or("E_LANGUAGE_ALIGNMENT: child meaning")?))
        }).collect::<Result<Vec<_>,String>>()?;
        let recipe=recipe(meaning,&slots,lexical,&node["semanticAlignment"],"")?;
        let mut matched=Vec::new();
        for rule in array(grammar,"rules")?.iter().filter(|rule|rule["category"]==node["category"]){
            if matches_rule(rule,node,nodes,&chars)?{matched.push(text(rule,"id")?.to_owned());}
        }
        if matched.is_empty(){return Err("E_LANGUAGE_ALIGNMENT: annotation has no acquired syntactic correspondence".into());}
        let features=feature_values(&node["features"])?;
        let lexeme=if lexical.is_some(){Some(text(node,"lexeme")?.to_owned())}else{None};
        let relational=row["constructionProfile"]=="relational-attachments-v1"||
            (row["constructionProfile"]=="english-relational-attachments-v2"&&row["language"]=="en"&&row["sourceDependencyMeaningPreserved"]==true);
        let order=if relational{
            ordering::observe(text(node,"category")?,&features,&recipe,&slots,&sources)
        }else{Vec::new()};
        // Every fallible validation precedes the retained semantic delta.
        for rule in matched{add_conditioned(&mut self.rule_meanings,&rule,recipe.clone(),&sources,features.clone());}
        if let Some(lexeme)=lexeme{add(&mut self.lexical_meanings,&lexeme,lexical.unwrap().clone(),&sources);}
        ordering::retain(&mut self.attachment_order,order);
        if node["id"]==row["tree"]["root"]{self.roots.insert(text(node,"category")?.into());}
        self.evidence.extend(sources);self.works.insert(text(row,"sourceWork")?.into());self.node_cursor+=1;Ok(())
    }
    pub fn finish(mut self,rows:&[Value],grammar:Value)->Result<LanguageModel,String>{
        if self.row_cursor<rows.len(){return Err("E_LANGUAGE_ACQUISITION: semantic induction unfinished".into());}
        for source in array(&grammar,"evidence")?{self.evidence.insert(source.as_str().ok_or("E_LANGUAGE_EVIDENCE: grammar source identity")?.into());}
        for row in rows{self.works.insert(text(row,"sourceWork")?.into());}
        seal_model(LanguageModel{schema:"asterion.control.language/1".into(),revision:String::new(),grammar,
            lexical_meanings:self.lexical_meanings,rule_meanings:self.rule_meanings,root_categories:self.roots.into_iter().collect(),
            evidence:self.evidence.into_iter().collect(),source_works:self.works.into_iter().collect(),attachment_order:self.attachment_order})
    }
}

pub(super) fn extend_lexicon(request: &Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;
    let previous=model.revision.clone();
    let model=extend_lexicon_rows(model,array(request,"observations")?,None,cancel)?;
    Ok(json!({"state":"acquired","model":model,"predecessorRevision":previous,"scope":"annotated lexical evidence; semantic ambiguity retained",
        "generalLanguageQualified":false,"canonicalWrite":false}))
}

/// Internal source-attributed investigation already owns the exact original
/// literal. Reusing its scalar boundary table avoids cloning the entire
/// sentence into every lexical hypothesis. The public admission contract
/// continues to require each observation's own exact source text.
pub(super) fn extend_shared_source(model:&LanguageModel,rows:&[Value],literal:&str,cancel:&AtomicBool)->Result<LanguageModel,String>{
    if literal.is_empty(){return Err("E_LANGUAGE_ALIGNMENT: original lexical text required".into());}
    extend_lexicon_rows(model.clone(),rows,Some(literal),cancel)
}

fn extend_lexicon_rows(mut model:LanguageModel,rows:&[Value],shared:Option<&str>,cancel:&AtomicBool)->Result<LanguageModel,String>{
    let mut index=BTreeMap::new();
    for(i,lexeme)in array(&model.grammar,"lexemes")?.iter().enumerate(){
        let id=text(lexeme,"id")?.to_owned();
        if index.insert(id,i).is_some(){return Err("E_LANGUAGE_IDENTITY: duplicate lexical identity".into());}
    }
    let mut evidence:BTreeSet<_>=std::mem::take(&mut model.evidence).into_iter().collect();
    let mut works:BTreeSet<_>=std::mem::take(&mut model.source_works).into_iter().collect();
    let mut indexed_literal:Option<&str>=None;
    let mut boundaries=Vec::<usize>::new();
    for row in rows {
        cancelled(cancel)?;let sources=source_ids(row)?;
        let lexeme=text(row,"lexeme")?;let literal=match shared{Some(literal)=>literal,None=>text(row,"text")?};
        let pair=row["lexicalSpan"].as_array().filter(|v|v.len()==2).ok_or("E_LANGUAGE_ALIGNMENT: original lexical span")?;
        // A single exact-source cache covers contiguous annotations while
        // retaining only one scalar table for unrelated source documents.
        if indexed_literal!=Some(literal){
            boundaries.clear();boundaries.extend(literal.char_indices().map(|(byte,_)|byte));boundaries.push(literal.len());
            indexed_literal=Some(literal);
        }
        let a=pair[0].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_LANGUAGE_ALIGNMENT: start")?;
        let z=pair[1].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_LANGUAGE_ALIGNMENT: end")?;
        let start=boundaries.get(a).ok_or("E_LANGUAGE_ALIGNMENT: actual source lexical form")?;
        let end=boundaries.get(z).ok_or("E_LANGUAGE_ALIGNMENT: actual source lexical form")?;
        let surface=literal.get(*start..*end).filter(|s|!s.is_empty()).ok_or("E_LANGUAGE_ALIGNMENT: actual source lexical form")?;
        let category=text(row,"category")?;let language=text(row,"language")?;let lemma=text(row,"lemma")?;
        let features=feature_values(&row["features"])?;
        if !array(&model.grammar,"categories")?.iter().any(|c|c==category){return Err("E_LANGUAGE_ACQUISITION: new category requires syntax evidence".into());}
        for(key,value)in &features{
            let domain=model.grammar["featureDomains"][key].as_array_mut().ok_or("E_LANGUAGE_ACQUISITION: feature must be declared by syntax evidence")?;
            if !domain.iter().any(|v|v==value){domain.push(json!(value));}
        }
        let form=json!({"id":digest("control-acquired-lexical-form",&json!({"lexeme":lexeme,"surface":surface,"features":features,"sources":sources}))?,
            "features":features,"text":surface,"cost":0});
        let lexemes=model.grammar["lexemes"].as_array_mut().ok_or("E_LANGUAGE_MODEL: lexicon")?;
        if let Some(&position)=index.get(lexeme){
            let existing=&mut lexemes[position];
            if existing["category"]!=category || existing["language"]!=language || existing["lemma"]!=lemma {return Err("E_LANGUAGE_IDENTITY: lexical identity changed".into());}
            let forms=existing["forms"].as_array_mut().ok_or("E_LANGUAGE_MODEL: lexical forms")?;
            if !forms.iter().any(|f|f["text"]==form["text"]&&f["features"]==form["features"]){forms.push(form);}
        }else{
            index.insert(lexeme.into(),lexemes.len());
            lexemes.push(json!({"id":lexeme,"lemma":lemma,"language":language,"category":category,"forms":[form]}));
        }
        add(&mut model.lexical_meanings,lexeme,row.get("meaning").cloned().ok_or("E_LANGUAGE_ALIGNMENT: grounded lexical meaning")?,&sources);
        evidence.extend(sources);works.insert(text(row,"sourceWork")?.into());
    }
    model.evidence=evidence.into_iter().collect();model.source_works=works.into_iter().collect();
    let mut grammar=model.grammar.clone();grammar.as_object_mut().unwrap().remove("revision");
    model.grammar["revision"]=json!(digest("control-extended-WP09-grammar",&grammar)?);
    seal_model(model)
}

pub(super) fn acquire_morphology(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut model=read_model(request)?;let predecessor=model.revision.clone();
    let acquired=native("text.acquire-morphology",json!({"observations":request["observations"],"policy":request["policy"]}),request,cancel)?;
    // A held-out failure is an acquisition result, not a model update. In
    // particular, do not erase the working morphology or add failed evidence
    // to its active provenance when a subsequent corpus cannot qualify.
    if acquired["state"]!="fitted"{
        return Ok(json!({"state":acquired["state"],"model":model,"predecessorRevision":predecessor,
            "selection":acquired["selection"],"activeModelChanged":false,
            "generalLanguageQualified":false,"canonicalWrite":false}));
    }
    model.grammar["morphology"]=acquired["morphology"].clone();
    for row in array(request,"observations")?{model.evidence.extend(source_ids(row)?);model.source_works.push(text(row,"sourceWork")?.into());}
    model.evidence.sort();model.evidence.dedup();model.source_works.sort();model.source_works.dedup();
    let mut grammar=model.grammar.clone();grammar.as_object_mut().unwrap().remove("revision");
    model.grammar["revision"]=json!(digest("control-WP09-grammar-with-morphology",&grammar)?);
    let model=seal_model(model)?;
    Ok(json!({"state":acquired["state"],"model":model,"predecessorRevision":predecessor,"selection":acquired["selection"],
        "generalLanguageQualified":false,"canonicalWrite":false}))
}
