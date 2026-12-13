//! Independently replay the actual acquired lexical choice. A canonical
//! alternative of the same paradigm is not evidence that the source form was
//! invalid. The temporary view uses ordinary WP09 lexemes and exact forms.
use super::*;

/// The same inventory is used for parsing, diagnosis and generation. WP09
/// returns every licensed productive alternative in `alternatives`; there is
/// intentionally no top-level `text` when a realization is ambiguous.
pub(super) fn licensed(lexical:&Value,model:&LanguageModel,request:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    let mut forms=array(lexical,"forms")?.clone();
    if model.grammar["morphology"]["schema"]!="asterion.morphology/1"||lexical["lemma"].is_null(){return Ok(forms);}
    let mut used=std::collections::BTreeSet::new();
    for rule in array(&model.grammar["morphology"],"rules")?{
        cancelled(cancel)?;
        if rule["category"]!=lexical["category"]||rule["language"]!=lexical["language"]{continue;}
        let key=digest("language-morphological-features",&rule["features"])?;
        // Explicit lexical forms are the acquired paradigm's exceptions. A
        // productive rule fills missing feature cells, not overwritten ones.
        if !used.insert(key)||forms.iter().any(|f|f["features"]==rule["features"]){continue;}
        let applied=native("text.apply-morphology",json!({"morphology":model.grammar["morphology"],"request":{
            "lemma":lexical["lemma"],"category":lexical["category"],"language":lexical["language"],"features":rule["features"]}}),request,cancel)?;
        for alternative in array(&applied,"alternatives")?{
            forms.push(json!({"id":digest("control-productive-parse-form",alternative)?,"features":rule["features"],"text":alternative["text"],"cost":0}));
        }
    }
    Ok(forms)
}

pub(super) fn anchor(grammar:&mut Value,tree:&mut Value,model:&LanguageModel,request:&Value,cancel:&AtomicBool,retained:u64,memory:u64)->Result<Vec<Value>,String>{
    let mut additions=BTreeMap::<String,Value>::new();let mut anchors=Vec::new();
    for node in tree["nodes"].as_array_mut().ok_or("E_LANGUAGE_PROOF: form-bearing tree")?{
        cancelled(cancel)?;
        let Some(selection)=node.get("controlLexicalForm").filter(|value|!value.is_null()).cloned()else{continue;};
        let lexeme=text(node,"lexeme")?.to_owned();
        let lexical=array(&model.grammar,"lexemes")?.iter().find(|row|row["id"]==lexeme).ok_or("E_LANGUAGE_PROOF: unknown lexical paradigm")?;
        let mut morphology=Value::Null;
        let form=if let Some(form)=array(lexical,"forms")?.iter().find(|form|form["id"]==selection["id"]&&form["features"]==selection["features"]&&form["text"]==selection["text"]){
            form.clone()
        }else{
            if model.grammar["morphology"]["schema"]!="asterion.morphology/1"{
                return Err("E_LANGUAGE_PROOF: selected form is not acquired".into());
            }
            let applied=native_reserved("text.apply-morphology",json!({"morphology":model.grammar["morphology"],"request":{
                "lemma":lexical["lemma"],"category":lexical["category"],"language":lexical["language"],"features":selection["features"]}}),request,cancel,retained,Some(memory))?;
            let mut witnessed=false;
            for alternative in array(&applied,"alternatives")?{
                if alternative["text"]==selection["text"]&&selection["id"]==digest("control-productive-parse-form",alternative)?{witnessed=true;break;}
            }
            if !witnessed{return Err("E_LANGUAGE_PROOF: native morphology does not license selected form".into());}
            morphology=json!({"state":applied["state"],"revision":model.grammar["morphology"]["revision"],"nativeAdmission":applied["controlPhysicalAdmission"]});
            json!({"id":selection["id"],"features":selection["features"],"text":selection["text"],"cost":0})
        };
        let identity=format!("control-form:{}",digest("control-form-anchored-lexeme",&json!({"sourceLexeme":lexeme,"form":form}))?);
        let mut fixed=lexical.clone();fixed["id"]=json!(identity);fixed["forms"]=json!([form]);
        // WP09 already treats a null lemma as a supplied fixed form. This
        // prevents productive alternatives from replacing an explicitly
        // selected form in the private replay view; the model is untouched.
        fixed["lemma"]=Value::Null;fixed["sourceLexeme"]=json!(lexeme);
        if array(grammar,"lexemes")?.iter().any(|entry|entry["id"]==identity){return Err("E_LANGUAGE_MODEL: reserved form-view identity collision".into());}
        additions.entry(identity.clone()).or_insert(fixed);node["lexeme"]=json!(identity);
        anchors.push(json!({"node":node["id"],"sourceLexeme":lexeme,"form":selection["id"],"surface":selection["text"],"nativeMorphology":morphology}));
    }
    grammar["lexemes"].as_array_mut().ok_or("E_LANGUAGE_MODEL: acquired lexical inventory")?.extend(additions.into_values());
    Ok(anchors)
}

/// Invert only transformations actually acquired by WP09, then independently
/// replay them. An unfamiliar recovered lemma remains a lexical hypothesis;
/// an affix alone never supplies a word's meaning.
pub(super) fn inverse(model:&LanguageModel,surface:&str,language:Option<&str>,request:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    if model.grammar["morphology"]["schema"]!="asterion.morphology/1"{return Ok(Vec::new());}
    let mut found=BTreeMap::<String,Value>::new();
    for rule in array(&model.grammar["morphology"],"rules")?{
        cancelled(cancel)?;
        if language.is_some_and(|language|rule["language"]!=language){continue;}
        let transform=&rule["transform"];
        let prefix=transform["addPrefix"].as_str().ok_or("E_LANGUAGE_MODEL: morphology prefix")?;
        let suffix=transform["addSuffix"].as_str().ok_or("E_LANGUAGE_MODEL: morphology suffix")?;
        let Some(stem)=surface.strip_prefix(prefix).and_then(|v|v.strip_suffix(suffix))else{continue;};
        let minimum=transform["minimumStemCharacters"].as_u64().ok_or("E_LANGUAGE_MODEL: morphology stem extent")?;
        if (stem.chars().count()as u64)<minimum{continue;}
        let lemma=format!("{}{}{}",transform["removePrefix"].as_str().ok_or("E_LANGUAGE_MODEL: lemma prefix")?,stem,
            transform["removeSuffix"].as_str().ok_or("E_LANGUAGE_MODEL: lemma suffix")?);
        let applied=native("text.apply-morphology",json!({"morphology":model.grammar["morphology"],"request":{
            "lemma":lemma,"category":rule["category"],"language":rule["language"],"features":rule["features"]}}),request,cancel)?;
        if !array(&applied,"alternatives")?.iter().any(|a|a["text"]==surface){continue;}
        let known=array(&model.grammar,"lexemes")?.iter().filter(|l|l["lemma"]==lemma&&l["category"]==rule["category"]&&l["language"]==rule["language"])
            .map(|l|l["id"].clone()).collect::<Vec<_>>();
        let key=digest("control-inverse-morphological-analysis",&json!({"lemma":lemma,"category":rule["category"],"language":rule["language"],"features":rule["features"]}))?;
        let record=found.entry(key).or_insert_with(||json!({"lemma":lemma,"surface":surface,"category":rule["category"],"language":rule["language"],
            "features":rule["features"],"knownLexemes":known,"rules":[],"sourceWorks":[],"forwardReplayed":true,"meaningInferredFromAffix":false}));
        record["rules"].as_array_mut().unwrap().push(rule["id"].clone());
        for source in array(rule,"sourceWorks")?{if !record["sourceWorks"].as_array().unwrap().contains(source){record["sourceWorks"].as_array_mut().unwrap().push(source.clone());}}
    }
    Ok(found.into_values().collect())
}

pub(super) fn analyze(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let surface=text(request,"text")?;
    let analyses=inverse(&model,surface,request["language"].as_str(),request,cancel)?;
    Ok(json!({"state":match analyses.len(){0=>"unresolved",1=>"morphologically-analyzed",_=>"ambiguous"},"analyses":analyses,
        "modelRevision":model.revision,"morphologyRevision":model.grammar["morphology"]["revision"],
        "meaningInferredFromAffix":false,"modelMutated":false,"generalLanguageQualified":false}))
}
