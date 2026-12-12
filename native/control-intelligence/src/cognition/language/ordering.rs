//! Fit-observed partial ordering of semantic attachments. No punctuation,
//! relation label or language-specific order is built into these constraints.
//! Contradictory witnessed orders remain alternatives rather than a hard rule.
use super::*;

pub(super) fn observe(category:&str,features:&Features,recipe:&Value,slots:&[(String,Value)],sources:&[String])->Vec<AttachmentOrder>{
    let Some(extension)=recipe.get("$extend")else{return Vec::new();};
    let Some(base)=slots.iter().find(|(role,_)|extension["base"]==*role).map(|(_,value)|value)else{return Vec::new();};
    let Some(path)=extension["path"].as_str()else{return Vec::new();};
    let Some(after)=extension["key"].as_str()else{return Vec::new();};
    let Some(prior)=base.pointer(path).and_then(Value::as_object)else{return Vec::new();};
    prior.keys().map(|before|AttachmentOrder{category:category.into(),language:features.get("language").cloned(),path:path.into(),
        before:before.clone(),after:after.into(),sources:sources.to_vec()}).collect()
}

pub(super) fn retain(orders:&mut Vec<AttachmentOrder>,observed:Vec<AttachmentOrder>){
    for order in observed{
        if let Some(previous)=orders.iter_mut().find(|old|old.category==order.category&&old.language==order.language&&old.path==order.path&&old.before==order.before&&old.after==order.after){
            previous.sources.extend(order.sources);previous.sources.sort();previous.sources.dedup();
        }else{orders.push(order);}
    }
}

pub(super) fn allows(model:&LanguageModel,category:&str,features:&Features,recipe:&Value,children:&BTreeMap<String,Value>)->bool{
    let Some(extension)=recipe.get("$extend")else{return true;};
    let Some(base)=extension["base"].as_str().and_then(|role|children.get(role))else{return true;};
    let Some(path)=extension["path"].as_str()else{return true;};
    let Some(added)=extension["key"].as_str()else{return true;};
    let Some(prior)=base.pointer(path).and_then(Value::as_object)else{return false;};
    // Chart exploration may propose an already attached relation. This is an
    // inapplicable candidate, not an instruction to overwrite meaning and not
    // a fatal error for every other interpretation of the original text.
    if prior.contains_key(added){return false;}
    let language=features.get("language");
    let witnessed=|before:&str,after:&str|model.attachment_order.iter().any(|order|order.category==category&&order.language.as_ref()==language&&order.path==path&&order.before==before&&order.after==after);
    prior.keys().all(|existing|!witnessed(added,existing)||witnessed(existing,added))
}
