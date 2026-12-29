//! Reconcile exact index call candidates with independent source namespace,
//! import and declaration evidence. A global textual name collision is not a
//! reason to discard actual source relationships or to invent a dispatch.
//! All refinements remain static candidate bindings, usable even when the
//! source interpreter cannot lower the caller, imported module or callee.
use super::*;

fn symbol_candidates(v:&Value)->BTreeMap<String,Value>{
    v.as_array().into_iter().flatten().filter_map(|row|Some((row["symbol"].as_str()?.to_owned(),row.clone()))).collect()
}
fn line(v:&Value)->Option<u64>{v["line"].as_u64()}
fn top_level_import(unit:&Value,import:&Value)->bool{
    let Some(at)=line(import)else{return false;};
    // Index ownership spans distinguish a module import from a declaration
    // body import. Never infer enclosing lexical scope from file order alone.
    !unit["file"]["symbols"].as_array().into_iter().flatten().any(|s|{
        let a=s["line"].as_u64();let z=s["end_line"].as_u64();
        a.zip(z).is_some_and(|(a,z)|a<=at&&at<=z)
    })
}
fn import_locally_named<'a>(import:&'a Value)->Option<&'a str>{
    import["alias"].as_str().or_else(||{
        if import["kind"]=="ImportFrom"{import["importedName"].as_str()}else{import["module"].as_str()?.split('.').next()}
    })
}
fn candidate_path<'a>(row:&'a Value)->Option<&'a str>{row["path"].as_str()}
fn lexical_scope(link:&Value)->Option<&Value>{
    for key in ["kotlinLexicalScope","javaLexicalScope"]{
        if link[key]["candidateSymbols"].as_array().is_some_and(|a|!a.is_empty()){return Some(&link[key]);}
    }
    None
}

/// Source declarations are indexed by stable id, exact path, name and
/// owner. This allows aliases across two independent source files to supply
/// a real candidate not present in the global spelling-only result.
#[derive(Default)]
struct Catalog<'a>{
    units:BTreeMap<&'a str,&'a Value>,
    symbols:BTreeMap<&'a str,&'a Value>,
    top_names:BTreeMap<(String,String),Vec<&'a Value>>,
    imports:BTreeMap<(String,u64,String),Vec<&'a Value>>,
}
impl<'a> Catalog<'a>{
    fn from(index:&'a Value,c:&AtomicBool)->Result<Self,String>{
        let mut out=Self::default();
        for unit in index["units"].as_array().ok_or("E_SCOPE: original structural source units")?{
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source dependency catalog".into());}
            let path=unit["path"].as_str().ok_or("E_SCOPE: original source unit path")?;
            if out.units.insert(path,unit).is_some(){return Err("E_INTEGRITY: duplicate original source path".into());}
            for row in unit["file"]["symbols"].as_array().into_iter().flatten(){
                let Some(id)=row["id"].as_str()else{continue;};
                if out.symbols.insert(id,row).is_some(){return Err("E_INTEGRITY: duplicate original declaration identity".into());}
                if row["kind"]=="function"&&row["parent"].is_null(){if let Some(name)=row["name"].as_str(){out.top_names.entry((path.to_owned(),name.to_owned())).or_default().push(row);}}
            }
        }
        for link in index["links"].as_array().ok_or("E_SCOPE: original structural dependency links")?{
            if link["kind"]!="import"{continue;}
            if let(Some(path),Some(at),Some(target))=(link["path"].as_str(),line(link),link["target"].as_str()){
                out.imports.entry((path.to_owned(),at,target.to_owned())).or_default().push(link);
            }
        }
        Ok(out)
    }
    fn exact_symbol<'s>(&self,s:&'s Value)->bool{
        let Some(id)=s["symbol"].as_str()else{return false;};
        let Some(original)=self.symbols.get(id)else{return false;};
        s["path"]==original["path"]&&original["kind"]=="function"
    }
    fn python_import_candidates(&self,unit:&Value,call:&Value,c:&AtomicBool)->Result<(BTreeMap<String,Value>,Vec<Value>),String>{
        let Some(path)=unit["path"].as_str()else{return Ok((BTreeMap::new(),vec![]));};
        let Some(target)=call["target"].as_str()else{return Ok((BTreeMap::new(),vec![]));};
        let qualifier=call["qualifier"].as_str();
        let mut candidates=BTreeMap::new();let mut proofs=vec![];
        for row in unit["dependencies"].as_array().into_iter().flatten(){
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: original import alias source binding".into());}
            if !top_level_import(unit,row){continue;}
            let Some(local)=import_locally_named(row)else{continue;};
            let Some((at,written))=line(row).zip(row["target"].as_str())else{continue;};
            let (source_name,qualified)=if qualifier==Some(local){(target,true)}else if qualifier.is_none()&&local==target&&row["kind"]=="ImportFrom"{
                let Some(original)=row["importedName"].as_str().filter(|n|*n!="*")else{continue;};(original,false)
            }else{continue;};
            let Some(links)=self.imports.get(&(path.to_owned(),at,written.to_owned()))else{continue;};
            for dep in links{
                for dest in dep["candidateSourcePaths"].as_array().into_iter().flatten().filter_map(Value::as_str){
                    let Some(dest_unit)=self.units.get(dest)else{continue;};
                    if dest_unit["language"]!="python"{continue;}
                    if qualified&&row["kind"]=="ImportFrom"{
                        // `from package import module as alias` binds the
                        // imported child module rather than its parent. If
                        // the declared child cannot be established, abstain.
                        let Some(imported)=row["importedName"].as_str()else{continue;};
                        if dest_unit["module"].as_str().and_then(|m|m.rsplit('.').next())!=Some(imported){continue;}
                    }
                    for d in self.top_names.get(&(dest.to_owned(),source_name.to_owned())).into_iter().flatten(){
                        let id=d["id"].as_str().ok_or("E_INTEGRITY: original imported declaration identity")?;
                        let evidence=json!({"exactOriginalImportDeclaration":row,"exactOriginalIndexedDependency":dep,"actualImportedSourceSymbol":id,"actualImportedSourceUnitSha256":dest_unit["sourceSha256"],"actualImportedAliasOrQualifier":local,"actualPythonDynamicShadowingNotEstablished":true});
                        candidates.insert(id.to_owned(),json!({"symbol":id,"path":dest,"actualImportAliasEvidence":evidence}));proofs.push(evidence);
                    }
                }
            }
        }
        // Independent same-name top-level declaration remains a competing
        // lexical possibility even where an import alias was also observed.
        if qualifier.is_none()&&!candidates.is_empty(){for row in self.top_names.get(&(path.to_owned(),target.to_owned())).into_iter().flatten(){let Some(id)=row["id"].as_str()else{continue;};candidates.entry(id.into()).or_insert_with(||json!({"symbol":id,"path":path,"actualCompetingLocalDeclaration":true}));}}
        Ok((candidates,proofs))
    }
}

/// Returns the same source-link vocabulary consumed by the ordinary
/// architecture repair and requirement graph. The original source index is
/// embedded for provenance; no observation or authorization is replaced.
pub(super) fn call_links(index:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
    let catalog=Catalog::from(index,c)?;
    let mut result=vec![];
    for original in index["links"].as_array().into_iter().flatten().filter(|l|l["kind"]=="call-site"){
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source call evidence reconciliation".into());}
        let mut row=original.clone();let mut global=symbol_candidates(&original["candidateSymbols"]);global.retain(|_,s|catalog.exact_symbol(s));
        let mut refined:Option<(BTreeMap<String,Value>,Value)>=None;
        if let Some(scope)=lexical_scope(original){
            let mut candidates=symbol_candidates(&scope["candidateSymbols"]);candidates.retain(|_,s|catalog.exact_symbol(s));
            if !candidates.is_empty(){refined=Some((candidates,json!({"kind":"indexed-java-or-kotlin-lexical-declaration-scope","actualOriginalLexicalScope":scope})));}
        }else if let Some(unit)=candidate_path(original).and_then(|p|catalog.units.get(p)){
            if unit["language"]=="python"{
                let (candidates,proofs)=catalog.python_import_candidates(unit,original,c)?;
                if !candidates.is_empty(){refined=Some((candidates,json!({"kind":"exact-original-import-alias-and-source-declaration","actualOriginalImportAndDeclarationWitnesses":proofs})));}
            }
        }
        let Some((candidates,evidence))=refined else{result.push(original.clone());continue;};
        row["candidateSymbols"]=json!(candidates.values().collect::<Vec<_>>());
        row["resolution"]=json!(if candidates.is_empty(){"unresolved"}else if candidates.len()==1{"candidate"}else{"ambiguous"});
        row["actualReconciledStaticSourceBindingEvidence"]=evidence;
        row["actualUnselectedOriginalIndexCandidateSymbols"]=json!(global.values().filter(|s|s["symbol"].as_str().is_some_and(|id|!candidates.contains_key(id))).collect::<Vec<_>>());
        row["actualOriginalIndexCallLink"]=original.clone();
        row["runtimeBindingEstablished"]=json!(false);
        result.push(row);
    }
    Ok(result)
}
