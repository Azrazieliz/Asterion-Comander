//! Independently replay the actual acquired lexical choice. A canonical
//! alternative of the same paradigm is not evidence that the source form was
//! invalid. The temporary view uses ordinary WP09 lexemes and exact forms.
use super::*;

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
