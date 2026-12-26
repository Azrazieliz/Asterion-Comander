//! Original source-role language partition, not runtime wrappers. A composed
//! callable is independently derived only where source order and exact typed
//! source projections establish one unambiguous connected computation.
use super::*;
fn lex(s:&str)->Vec<(usize,usize,String)>{
 let mut out=vec![];let mut start=None;
 for(i,c)in s.char_indices(){if c.is_alphanumeric()||matches!(c,'_'|'+' ){if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){out.push((a,i,s[a..i].to_ascii_lowercase()));}}
 if let Some(a)=start{out.push((a,s.len(),s[a..].to_ascii_lowercase()));}out
}
fn explicit_language(tokens:&[(usize,usize,String)],i:usize)->Option<&'static str>{
 let t=tokens.get(i)?;if i==0||!matches!(tokens[i-1].2.as_str(),"to"|"in"|"using"|"into"){return None;}
 super::super::source_backends::canonical(&t.2)
}
pub(super) fn requested(objective:&str)->bool{
 let t=lex(objective);(0..t.len()).filter_map(|i|explicit_language(&t,i)).collect::<BTreeSet<_>>().len()>1
}
pub(super) fn assign(objective:&str,ports:&[&source_port_inventory::Port],lifted:&[Lifted])->Result<(BTreeMap<String,String>,Vec<usize>,Value),String>{
 let t=lex(objective);let mut assigned=BTreeMap::new();let mut ordered=vec![];let mut evidence=vec![];
 for(i,(port,lift))in ports.iter().zip(lifted).enumerate(){
   let name=nonempty(&port.declaration.entry,"symbol")?.to_ascii_lowercase();let symbol=t.iter().enumerate().filter(|(_,r)|r.2==name).map(|(i,_)|i).collect::<Vec<_>>();
   let mut choices=vec![];
   for &j in &symbol{for k in j+1..t.len().min(j+9){if matches!(t[k].2.as_str(),"then"|"port"|"translate"|"migrate"|"rewrite"|"convert"|"reimplement"){break;}
      if let Some(language)=explicit_language(&t,k){let between=&objective[t[j].1..t[k].0];if between.contains(';')||between.contains('.')||between.contains('\n'){break;}
       choices.push((j,k,language));break;}
      if ports.iter().any(|other|other.declaration.entry["symbol"].as_str().is_some_and(|s|s.eq_ignore_ascii_case(&t[k].2))){break;}
   }}
   let langs=choices.iter().map(|(_,_,l)|*l).collect::<BTreeSet<_>>();if langs.len()!=1{return Err(format!("E_SCOPE: original language ownership unresolved for {name}"));}
   let (j,k,lang)=choices[0];assigned.insert(lift.module.clone(),lang.to_owned());ordered.push((t[j].0,i));
   evidence.push(json!({"actualOriginalEntry":port.declaration.entry,"targetModule":lift.module,"targetLanguage":lang,"originalLanguageRoleSpan":[t[j].0,t[k].1],"exactOriginalLanguageRoleText":&objective[t[j].0..t[k].1]}));
 }
 if assigned.values().cloned().collect::<BTreeSet<_>>().len()<2{return Err("E_SCOPE: original mixed language assignment did not establish distinct source owners".into());}
 ordered.sort();Ok((assigned,ordered.into_iter().map(|(_,i)|i).collect(),json!(evidence)))
}
fn ty(s:&Value)->Option<&'static str>{match s["kind"].as_str()?{"integer"=>Some("int"),"boolean"=>Some("bool"),"number"=>Some("float"),"string"=>Some("str"),_=>None}}
fn same(a:&Value,b:&Value)->bool{a==b&&ty(a).is_some()}
fn is_identifier(s:&str)->bool{!s.is_empty()&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()||b==b'_')&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')}
// Exact original source symbol or explicit source-return field only. Do not
// equate same primitive types with same meaning.
pub(super) fn compose(objective:&str,ports:&[&source_port_inventory::Port],lifted:&[Lifted],order:&[usize],assignment:&mut BTreeMap<String,String>)->Result<Option<(Value,Value)>,String>{
 let terms=super::super::repository_autodiscovery::words(objective);if !terms.iter().any(|w|matches!(w.as_str(),"then"|"compose"|"pipeline"|"orchestrate"|"chain")){return Ok(None);}
 if order.len()<2||lifted.iter().map(|l|&l.name).collect::<BTreeSet<_>>().len()!=lifted.len(){return Err("E_SCOPE: direct composition requires distinct actual target callable names".into());}
 let mut bindings=BTreeMap::<String,Value>::new();let mut outputs=BTreeMap::<String,Vec<(usize,Value)>>::new();let mut deps=BTreeMap::<usize,BTreeSet<usize>>::new();let mut text=String::new();let mut edges=vec![];let mut stage_evidence=vec![];
 for &i in order{
   let port=ports[i];let lift=&lifted[i];let input=&port.signature["inputProjection"]["shape"];let output=&port.signature["returnProjection"]["shape"];
   let Some(output_ty)=ty(output)else{return Err("E_SCOPE: mixed direct scalar public return ABI not established for source role".into());};
   let fields=input["fields"].as_object().ok_or("E_SCOPE: native typed direct source input fields")?;
   let params=lift.interfaces["targetOrderedSourceParameters"].as_array().ok_or("E_INTEGRITY: exact emitted source parameter order")?;
   let mut args=vec![];let mut stage=BTreeSet::new();let mut plan=BTreeMap::new();
   for p in params{let n=p.as_str().ok_or("E_TYPE: source parameter identity")?;let shape=fields.get(n).ok_or("E_INTEGRITY: source type field")?;if ty(shape).is_none()||!is_identifier(n){return Err("E_SCOPE: direct mixed source input ABI unresolved".into());}
     let prior=outputs.get(n).into_iter().flatten().filter(|(_,s)|same(s,shape)).collect::<Vec<_>>();
     let arg=match prior.as_slice(){[(j,_)]=>{stage.insert(*j);edges.push(json!({"fromSourceStage":j,"toSourceStage":i,"exactSharedSourceIdentity":n,"typedCompatibility":true}));plan.insert(n.to_owned(),json!({"priorStage":j}));format!("stage_{j}")},[]=>{
       if bindings.get(n).is_some_and(|old|!same(old,shape)){return Err("E_TYPE: contradictory shared public input shape".into());}
       bindings.insert(n.to_owned(),shape.clone());plan.insert(n.to_owned(),json!({"publicInput":n}));format!("input_{n}")
     },_=>return Err(format!("E_SCOPE: competing actual source producers for {n}"))};args.push(arg);
   }
   text.push_str(&format!("    stage_{i}: {output_ty} = {}({})\n",lift.name,args.join(", ")));deps.insert(i,stage);
   let symbol=nonempty(&port.declaration.entry,"symbol")?;outputs.entry(symbol).or_default().push((i,output.clone()));
   stage_evidence.push(json!({"actualSourceStage":i,"sourceProgramDigest":port.program_digest,"argumentBindings":plan,"targetCallable":lift.name}));
 }
 let last=*order.last().unwrap();let mut connected=BTreeSet::from([last]);loop{let before=connected.len();for i in connected.clone(){connected.extend(deps[&i].iter());}if connected.len()==before{break;}}
 if connected.len()!=order.len(){return Err("E_SCOPE: original ordered source roles do not form one connected typed computation".into());}
 let return_shape=&ports[last].signature["returnProjection"]["shape"];let output_ty=ty(return_shape).unwrap();
 let params=bindings.iter().map(|(n,s)|format!("input_{n}: {}",ty(s).unwrap())).collect::<Vec<_>>().join(", ");
 let mut code=format!("def compose_original_source({params}) -> {output_ty}:\n{text}    return stage_{last}\n");
 // The typed IR resolves every static unique source symbol to its source
 // module; these imports are ordinary source intent, never a runtime wrapper.
 for &i in order.iter().rev(){code=format!("from {} import {}\n{code}",lifted[i].module,lifted[i].name);}
 let module="native_original_source_composition";let owner=assignment[&lifted[last].module].clone();assignment.insert(module.into(),owner.clone());
 let row=json!({"path":format!("{module}.py"),"module":module,"source":code,"sha256":hash(&code)});
 let report=json!({"newDirectOriginalSourceCallable":"compose_original_source","newSourceModule":module,"derivedTargetLanguage":owner,"actualSourceRoleOrder":order,"actualSourceTypedDependencies":edges,"actualSourceStageBindings":stage_evidence,"publicInputInterface":{"kind":"record","fields":bindings,"additional":false},"publicOutputInterface":return_shape,"targetRuntimeWrapperUsed":false,"actualIndependentCompositeBehaviorEstablished":false});
 Ok(Some((row,report)))
}
