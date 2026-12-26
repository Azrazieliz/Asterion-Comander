//! Ordinary conversation may benefit from a visual representation of the
//! already established semantic answer. This is a supplemental, source-bound
//! projection, not a second answer or an invented dataset. No external
//! observation, action, publication or implicit objective completion.
use super::*;
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="asterion.control.native-conversation-visual/1";
fn words(s:&str)->BTreeSet<String>{s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|v|v.len()>=2).map(str::to_owned).collect()}
fn escape_key(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn path(parent:&str,child:&str)->String{format!("{parent}/{}",escape_key(child))}
fn string(v:&Value)->Option<String>{match v{Value::String(s)if !s.trim().is_empty()&&s.chars().count()<=180&&!s.chars().any(|c|c.is_control())=>Some(s.clone()),Value::Number(n)=>Some(n.to_string()),Value::Bool(b)=>Some(b.to_string()),_=>None}}
fn clean(s:&str,max:usize)->String{s.chars().filter(|c|!c.is_control()).take(max).collect()}
fn trace(root:&Value,p:&str)->Option<Value>{Some(json!({"pointer":p,"originalValue":root.pointer(p)?}))}
fn trace_many(root:&Value,paths:impl IntoIterator<Item=String>)->Vec<Value>{paths.into_iter().filter_map(|p|trace(root,&p)).collect()}
fn valid_trace(root:&Value,rows:&[Value])->bool{!rows.is_empty()&&rows.iter().all(|v|v["pointer"].as_str().and_then(|p|root.pointer(p)).is_some_and(|x|*x==v["originalValue"]))}
fn source_roots(s:&Interaction)->Vec<String>{let mut a=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();a.insert(s.source.clone());a.into_iter().take(32).collect()}
#[derive(Clone)]
struct Candidate{kind:&'static str,score:f64,reason:String,representation:Value,trace:Vec<Value>}
fn qualifier(s:&Interaction)->&'static str{
 if s.answers["worldTruthEstablished"]==false||s.answers["sourceTruthIndependentlyEstablished"]==false||s.answers["reviewedSourceQuery"].is_object(){"Attributed source reading; source or world truth not independently established."}
 else if s.answers["status"]=="source-chart-estimate"{"Estimated source chart values; axis and reading uncertainty retained."}
 else{"Values and relationships from the current native answer; the visual does not add independent evidence."}
}
fn numeric_candidates(root:&Value,q:&BTreeSet<String>,s:&Interaction,budget:&mut u64,c:&AtomicBool)->Vec<Candidate>{
 fn visit(v:&Value,p:&str,depth:usize,q:&BTreeSet<String>,root:&Value,s:&Interaction,budget:&mut u64,out:&mut Vec<Candidate>,c:&AtomicBool){
  if depth>5||*budget==0||out.len()>24||c.load(Ordering::Acquire){return;}*budget=budget.saturating_sub(1);
  if p.contains("/visualAugmentation")||p.contains("/generatedFiles")||p.contains("/candidate")||p.contains("/verification")||p.contains("/workGrant"){return;}
  if let Some(rows)=v.as_array(){
   if (2..=12).contains(&rows.len())&&rows.iter().all(Value::is_object){
    let label_keys=["label","name","title","category","entity","term","sourceName","group","item","mark"];
    let label_key=label_keys.iter().find(|k|rows.iter().all(|r|r[**k].as_str().is_some_and(|s|!s.trim().is_empty()&&s.chars().count()<=100)));
    if let Some(label_key)=label_key{
     let labels=rows.iter().filter_map(|r|r[*label_key].as_str()).collect::<BTreeSet<_>>();
     if labels.len()==rows.len(){
      let fields=rows[0].as_object().into_iter().flatten().map(|(k,_)|k).filter(|k|rows.iter().all(|r|r[*k].as_f64().is_some_and(|n|n.is_finite()&&n.abs()<=1e15)));
      for field in fields{
       let field_words=words(field);let lower=field.to_lowercase();let generic=["score","confidence","loss","residual","identity","index","ordinal","work","memory","elapsed","duration","attempt","precision","pixels"];
       let asked=q.iter().any(|w|lower.contains(w));
       if generic.iter().any(|k|lower.contains(k))&&!asked&&!(p.contains("/marks")&&lower=="estimatedvalue"){continue;}
       let compare=q.iter().any(|w|matches!(w.as_str(),"compare"|"comparison"|"higher"|"lower"|"highest"|"lowest"|"largest"|"smallest"|"difference"|"trend"|"distribution"|"how"|"average"|"total"));
       let explicit_chart=s.answers["status"]=="source-chart-estimate"&&p.ends_with("/marks")&&lower=="estimatedvalue";
       let relevant=field_words.intersection(q).count()+labels.iter().map(|l|words(l).intersection(q).count()).sum::<usize>();
       let semantic_series=p.contains("/comparison")||p.contains("/measurements")||p.contains("/series")||p.ends_with("/rows")||p.contains("/marks");if !explicit_chart&&!asked&&relevant==0&&!(compare&&semantic_series){continue;}
       if rows.len()==2&&!explicit_chart&&!compare{continue;}
       let units=rows.iter().filter_map(|r|r["unit"].as_str()).collect::<BTreeSet<_>>();if units.len()>1||!units.is_empty()&&rows.iter().any(|r|r["unit"].as_str().is_none()){continue;}
       let unit=units.iter().next().copied().unwrap_or(if explicit_chart{"estimated chart units"}else{""});
       let mut entries=vec![];let mut proof=vec![];
       for(i,r)in rows.iter().enumerate(){let row_path=path(p,&i.to_string());let a=path(&row_path,label_key);let b=path(&row_path,field);
        let value=r[field].as_f64().unwrap_or(0.);let label=r[*label_key].as_str().unwrap_or("");
        let uncertainty=if explicit_chart{s.answers["axisCalibration"]["estimatedValueUncertainty"].as_f64().filter(|v|v.is_finite()&&*v>=0.)}else{None};
        entries.push(json!({"label":label,"value":value,"originalValue":r[field],"uncertainty":uncertainty,"labelPointer":a,"valuePointer":b}));
        proof.extend(trace_many(root,[a,b]));
        for witness in ["sourceRoot","sourceEvidence","sourceFactIds","sourceLabelWitness","markIdentity","bounds","measuredPixels"]{if let Some(row)=trace(root,&path(&row_path,witness)){proof.push(row);}}}
       if explicit_chart{if let Some(row)=trace(root,"/answers/axisCalibration/estimatedValueUncertainty"){proof.push(row);}}
       let values=rows.iter().filter_map(|r|r[field].as_f64()).collect::<Vec<_>>();let (min,max)=values.iter().fold((f64::INFINITY,f64::NEG_INFINITY),|(a,b),x|(a.min(*x),b.max(*x)));
       if max-min<1e-12&&!compare{continue;}
       let title=if explicit_chart{"Measured chart value estimates".into()}else{format!("Comparison of {}",field.replace('_'," "))};
       let score=2.+rows.len()as f64*0.45+relevant.min(6)as f64*0.55+if compare{1.8}else{0.}+if explicit_chart{3.5}else{0.};
       out.push(Candidate{kind:"quantitative-comparison",score,reason:"Comparable labelled numeric values share one exact answer field; a common numeric baseline supports comparison.".into(),representation:json!({"kind":"quantitative-comparison","title":title,"metric":field,"unit":unit,"rows":entries,"qualification":qualifier(s),"zeroBaseline":true,"originalSourceUncertaintyRetained":explicit_chart}),trace:proof});
      }
     }
    }
   }
   for(i,x)in rows.iter().take(24).enumerate(){visit(x,&path(p,&i.to_string()),depth+1,q,root,s,budget,out,c);}
  }else if let Some(o)=v.as_object(){for(k,x)in o.iter().take(80){visit(x,&path(p,k),depth+1,q,root,s,budget,out,c);}}
 }
 let mut out=vec![];visit(&root["answers"],"/answers",0,q,root,s,budget,&mut out,c);out
}
fn relation_candidate(root:&Value,s:&Interaction,q:&BTreeSet<String>,budget:&mut u64,c:&AtomicBool)->Option<Candidate>{
 let mut nodes=BTreeMap::<String,Value>::new();let mut edges=Vec::new();let mut proof=Vec::new();let mut seen=BTreeSet::new();
 // First preserve actual source-visual graph nodes, relation labels and
 // conditional paths already used in the ordinary answer.
 let cards=root["answers"]["matchedRegions"].as_array();
 if let Some(cards)=cards{for(i,card)in cards.iter().take(12).enumerate(){if c.load(Ordering::Acquire){return None;}*budget=budget.saturating_sub(1);let n=&card["node"];let id=n["id"].as_str()?;let label=n["labels"].as_array().into_iter().flatten().find_map(|r|r["value"].as_str()).unwrap_or("Unlabelled source region");
   let np=format!("/answers/matchedRegions/{i}/node");nodes.insert(id.into(),json!({"id":id,"label":clean(label,100),"sourcePointer":np,"qualification":"Source candidate, not confirmed object"}));proof.push(trace(root,&np)?);
   for(j,l)in card["evidencePath"].as_array().into_iter().flatten().enumerate(){let(Some(a),Some(b),Some(rel))=(l["from"].as_str(),l["to"].as_str(),l["relation"].as_str())else{continue;};if a==b||!seen.insert((a.to_owned(),b.to_owned(),rel.to_owned())){continue;}
    let p=format!("/answers/matchedRegions/{i}/evidencePath/{j}");edges.push(json!({"from":a,"to":b,"label":clean(rel,100),"sourcePointer":p,"conditional":true,"negative":false,"actualExecutionObserved":false}));proof.push(trace(root,&p)?);
    for id in [a,b]{if !nodes.contains_key(id){nodes.insert(id.into(),json!({"id":id,"label":clean(id.rsplit(':').next().unwrap_or(id),80),"sourcePointer":p,"qualification":"Unlabelled referenced source region"}));}}
   }
  }}
 // Independently grounded binary atoms from semantic answers form the same
 // abstract graph, with polarity and argument order preserved. No causal or
 // physical direction is invented from predicate order.
 fn atoms(v:&Value,p:&str,depth:usize,root:&Value,budget:&mut u64,rows:&mut Vec<(Value,String)>,c:&AtomicBool){if depth>6||*budget==0||rows.len()>48||c.load(Ordering::Acquire){return;}*budget=budget.saturating_sub(1);
  if p.contains("/candidate")||p.contains("/generated")||p.contains("/visualAugmentation")||p.contains("/verification")||p.contains("/diagnostics"){return;}
  if v["atom"].is_object()&&v["atom"]["predicate"].is_string()&&v["atom"]["arguments"].is_array(){let accepted=v["sources"].as_array().is_some_and(|a|!a.is_empty())||v["sourceRoot"].is_string()||v["evidence"].as_array().is_some_and(|a|!a.is_empty());if accepted{rows.push((v.clone(),p.into()));}}
  if let Some(a)=v.as_array(){for(i,x)in a.iter().take(32).enumerate(){atoms(x,&path(p,&i.to_string()),depth+1,root,budget,rows,c);}}
  else if let Some(o)=v.as_object(){for(k,x)in o.iter().take(64){atoms(x,&path(p,k),depth+1,root,budget,rows,c);}}
 }
 if nodes.is_empty(){let mut rows=vec![];atoms(&root["answers"],"/answers",0,root,budget,&mut rows,c);
  for(v,p)in rows{let atom=&v["atom"];let Some(args)=atom["arguments"].as_array().filter(|a|a.len()==2)else{continue;};let(Some(a),Some(b),Some(rel))=(string(&args[0]),string(&args[1]),atom["predicate"].as_str())else{continue;};
   if a==b||edges.len()>=16{continue;}let negative=atom["negative"]==true;let label=if negative{format!("not {rel}")}else{rel.into()};if !seen.insert((a.clone(),b.clone(),label.clone())){continue;}
   let ap=path(&p,"atom");let first=path(&path(&ap,"arguments"),"0");let second=path(&path(&ap,"arguments"),"1");
   for(id,ptr)in [(&a,&first),(&b,&second)]{nodes.entry(id.clone()).or_insert_with(||json!({"id":id,"label":id,"sourcePointer":ptr,"qualification":"Actual native answer argument"}));}
   let conditional=v["epistemic"]=="hypothesis"||v["epistemic"]=="attributed"||p.contains("conditional")||s.answers["worldTruthEstablished"]==false||s.answers["sourceTruthIndependentlyEstablished"]==false;
   edges.push(json!({"from":a,"to":b,"label":clean(&label,100),"sourcePointer":ap,"negative":negative,"conditional":conditional,"actualExecutionObserved":false}));proof.push(trace(root,&ap)?);for key in ["sources","sourceRoot","epistemic","sourceEvidence","id"]{if let Some(w)=trace(root,&path(&p,key)){proof.push(w);}}
  }
 }
 if nodes.len()<3||nodes.len()>16||edges.len()<2||edges.len()>20{return None;}
 let compare=q.iter().any(|w|matches!(w.as_str(),"relation"|"relationships"|"relationship"|"connected"|"context"|"why"|"explain"|"compare"|"how"));
 let score=1.5+nodes.len()as f64*0.27+edges.len()as f64*0.32+if compare{2.1}else{0.};
 if !compare&&nodes.len()<5{return None;}
 Some(Candidate{kind:"relationship-diagram",score,reason:"The current answer has multiple source-attributed relations; a relationship view preserves arguments and polarity without inventing causal direction.".into(),representation:json!({"kind":"relationship-diagram","title":"Relationships in the native answer","nodes":nodes.into_values().collect::<Vec<_>>(),"edges":edges,"qualification":qualifier(s),"predicateOrderNotCausalDirection":true}),trace:proof})
}
fn sequence_candidate(root:&Value,s:&Interaction,q:&BTreeSet<String>)->Option<Candidate>{
 let candidates=[("/plan/plan",&root["plan"]["plan"]),("/answers/transitionPlan",&root["answers"]["transitionPlan"]),("/answers/route/steps",&root["answers"]["route"]["steps"]),("/answers/route/transitionPlan",&root["answers"]["route"]["transitionPlan"])];
 for(p,steps)in candidates{let Some(rows)=steps.as_array().filter(|v|(3..=12).contains(&v.len()))else{continue;};
  let verified=root["plan"]["verification"]["verified"]==true||root["answers"]["independentSymbolicVerification"]["verified"]==true||root["answers"]["state"]=="symbolically-verified-route-proposed";
  if !verified{continue;}let mut values=vec![];let mut trace_rows=vec![];
  for(i,row)in rows.iter().enumerate(){let label=row["action"].as_str().or_else(||row["action"]["label"].as_str()).or_else(||row["action"]["name"].as_str()).or_else(||row["operator"].as_str());
   let Some(label)=label.filter(|s|!s.trim().is_empty()&&s.chars().count()<=180)else{break;};let ptr=path(p,&i.to_string());
   values.push(json!({"ordinal":i+1,"label":label,"sourcePointer":ptr,"executionObserved":false,"conditional":true}));if let Some(v)=trace(root,&ptr){trace_rows.push(v);}}
  if values.len()!=rows.len(){continue;}
  let asked=q.iter().any(|v|matches!(v.as_str(),"plan"|"steps"|"how"|"workflow"|"sequence"|"route"|"process"));
  return Some(Candidate{kind:"ordered-sequence",score:2.5+values.len()as f64*0.45+if asked{2.2}else{0.},reason:"A verified symbolic route has multiple actual ordered steps; a sequence view makes dependencies easier to inspect without claiming execution.".into(),representation:json!({"kind":"ordered-sequence","title":"Proposed source-qualified route","steps":values,"qualification":"Symbolic proposed order; no actual execution or elapsed time implied.","actualExecutionObserved":false}),trace:trace_rows});
 }None
}
fn claim_candidate(root:&Value,s:&Interaction)->Option<Candidate>{
 let agreements=root["answers"]["agreements"].as_array();let conflicts=root["answers"]["oppositions"].as_array();
 if agreements.is_none()&&conflicts.is_none(){return None;}let mut rows=vec![];let mut evidence=vec![];
 let label=|a:&Value|format!("{}{} ({})",if a["negative"]==true{"not "}else{""},a["predicate"].as_str().unwrap_or("relation"),a["arguments"].as_array().into_iter().flatten().filter_map(string).collect::<Vec<_>>().join(", "));
 for(i,r)in agreements.into_iter().flatten().take(12).enumerate(){let p=format!("/answers/agreements/{i}");let sources=r["witnesses"].as_array().into_iter().flatten().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>();if sources.len()<2{continue;}
  rows.push(json!({"label":clean(&label(&r["atom"]),180),"support":sources.len(),"oppose":0,"kind":"shared-attributed-claim","sourcePointer":p}));evidence.push(trace(root,&p)?);}
 for(i,r)in conflicts.into_iter().flatten().take(12).enumerate(){let p=format!("/answers/oppositions/{i}");let a=r["affirmedBy"].as_array().into_iter().flatten().filter_map(|v|v["sourceRoot"].as_str()).collect::<BTreeSet<_>>();let b=r["deniedBy"].as_array().into_iter().flatten().filter_map(|v|v["sourceRoot"].as_str()).collect::<BTreeSet<_>>();
  if a.is_empty()||b.is_empty(){continue;}rows.push(json!({"label":clean(&label(&r["atom"]),180),"support":a.len(),"oppose":b.len(),"kind":"opposing-attributed-claim","sourcePointer":p}));evidence.push(trace(root,&p)?);}
 if rows.len()<2||rows.len()>16{return None;}Some(Candidate{kind:"evidence-comparison",score:4.7+rows.len()as f64*0.40,reason:"Actual source claim witnesses contain agreement or opposition; a comparison matrix shows attributed agreement and disagreement without treating witness counts as truth.".into(),representation:json!({"kind":"evidence-comparison","title":"Comparison of attributed source claims","rows":rows,"qualification":"Counts are distinct attributed sources, not confidence, probability or proof of truth.","sourceTruthEstablished":false}),trace:evidence})
}
fn xml(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;")}
fn short(v:&Value,k:&str)->String{xml(&clean(v[k].as_str().unwrap_or(""),100))}
fn editable_svg(r:&Value)->Option<String>{
 if r["kind"]=="source-evidence-atlas"{return super::visual_source_atlas::svg(r);}
 let w=960u32;let mut body=String::new();let title=short(r,"title");body.push_str(&format!("<text x=\"32\" y=\"45\" font-size=\"26\" font-weight=\"650\" fill=\"#193d40\">{title}</text>"));
 let mut y=82u32;let ink="#1e3e42";let sub="#51716e";let accent="#28796e";
 match r["kind"].as_str()?{
  "quantitative-comparison"=>{let rows=r["rows"].as_array()?;let (min,max)=rows.iter().fold((0.,0.),|(a,b),x|{let v=x["value"].as_f64().unwrap_or(0.);let u=x["uncertainty"].as_f64().unwrap_or(0.);(f64::min(a,v-u),f64::max(b,v+u))});let span=(max-min).max(1e-8);let origin=340.+(-min/span)*560.;
   for row in rows{let v=row["value"].as_f64()?;let endpoint=340.+(v-min)/span*560.;body.push_str(&format!("<text x=\"32\" y=\"{}\" font-size=\"15\" fill=\"{ink}\">{}</text><line x1=\"{origin}\" y1=\"{}\" x2=\"{origin}\" y2=\"{}\" stroke=\"#a9b8b2\"/><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"18\" rx=\"3\" fill=\"{accent}\"/><text x=\"{}\" y=\"{}\" font-size=\"13\" fill=\"{ink}\">{}</text>",y+16,short(row,"label"),y,y+29,origin.min(endpoint),y+5,(endpoint-origin).abs().max(1.),endpoint+6.,y+18,xml(&row["originalValue"].to_string())));
    if let Some(u)=row["uncertainty"].as_f64(){let a=340.+(v-u-min)/span*560.;let b=340.+(v+u-min)/span*560.;body.push_str(&format!("<line x1=\"{a}\" y1=\"{}\" x2=\"{b}\" y2=\"{}\" stroke=\"{ink}\" stroke-width=\"2\"/><line x1=\"{a}\" y1=\"{}\" x2=\"{a}\" y2=\"{}\" stroke=\"{ink}\"/><line x1=\"{b}\" y1=\"{}\" x2=\"{b}\" y2=\"{}\" stroke=\"{ink}\"/>",y+13,y+13,y+8,y+18,y+8,y+18));}y+=46;}
  },
  "relationship-diagram"=>{let nodes=r["nodes"].as_array()?;let edges=r["edges"].as_array()?;let cols=if nodes.len()<=6{3}else{4};let cell=896./cols as f64;let mut pos=BTreeMap::new();for(i,n)in nodes.iter().enumerate(){let x=32.+(i%cols)as f64*cell;let yy=82.+(i/cols)as f64*96.;pos.insert(n["id"].as_str()?,(x+cell*0.42,yy+22.));}
   for e in edges{let Some((a,b))=e["from"].as_str().and_then(|id|pos.get(id)).zip(e["to"].as_str().and_then(|id|pos.get(id)))else{continue;};body.push_str(&format!("<path d=\"M {} {} L {} {}\" stroke=\"{}\" stroke-width=\"1.5\" stroke-dasharray=\"{}\" fill=\"none\"/>",a.0,a.1,b.0,b.1,if e["negative"]==true{"#9c4939"}else{"#648b87"},if e["conditional"]==true||e["negative"]==true{"5 4"}else{"none"}));}
   for(i,n)in nodes.iter().enumerate(){let x=32.+(i%cols)as f64*cell;let yy=82.+(i/cols)as f64*96.;body.push_str(&format!("<rect x=\"{x}\" y=\"{yy}\" width=\"{}\" height=\"46\" rx=\"6\" fill=\"#e1ece7\" stroke=\"#a8bdb4\"/><text x=\"{}\" y=\"{}\" font-size=\"13\" fill=\"{ink}\">{}</text>",cell*0.84,x+10.,yy+27.,xml(&clean(n["label"].as_str().unwrap_or(""),22))));}
   y=82+((nodes.len()+cols-1)/cols)as u32*96+14;
   for e in edges{let label=format!("{} — {} — {}",e["from"].as_str().unwrap_or(""),e["label"].as_str().unwrap_or(""),e["to"].as_str().unwrap_or(""));body.push_str(&format!("<text x=\"32\" y=\"{y}\" font-size=\"13\" fill=\"{ink}\">{}</text>",xml(&clean(&label,95))));y+=23;}
  },
  "ordered-sequence"=>{for row in r["steps"].as_array()?{let n=row["ordinal"].as_u64()?;body.push_str(&format!("<circle cx=\"54\" cy=\"{}\" r=\"17\" fill=\"{accent}\"/><text x=\"54\" y=\"{}\" font-size=\"14\" fill=\"#fff\" text-anchor=\"middle\">{n}</text><rect x=\"92\" y=\"{y}\" width=\"830\" height=\"42\" rx=\"6\" fill=\"#e1ece7\"/><text x=\"106\" y=\"{}\" font-size=\"15\" fill=\"{ink}\">{}</text>",y+21,y+26,y+26,xml(&clean(row["label"].as_str().unwrap_or(""),100))));y+=60;}},
  "evidence-comparison"=>{body.push_str(&format!("<text x=\"670\" y=\"{y}\" font-size=\"14\" fill=\"{sub}\">Supports</text><text x=\"810\" y=\"{y}\" font-size=\"14\" fill=\"{sub}\">Opposes</text>"));y+=25;for row in r["rows"].as_array()?{body.push_str(&format!("<text x=\"32\" y=\"{y}\" font-size=\"13\" fill=\"{ink}\">{}</text><text x=\"700\" y=\"{y}\" font-size=\"15\" fill=\"{accent}\">{}</text><text x=\"840\" y=\"{y}\" font-size=\"15\" fill=\"#95483c\">{}</text>",xml(&clean(row["label"].as_str().unwrap_or(""),80)),row["support"],row["oppose"]));y+=32;}},
  _=>return None,
 }
 body.push_str(&format!("<text x=\"32\" y=\"{}\" font-size=\"12\" fill=\"{sub}\">{}</text>",y+15,xml(&clean(r["qualification"].as_str().unwrap_or(""),130))));
 let h=y+42;Some(format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" role=\"img\"><title>{title}</title><rect width=\"{w}\" height=\"{h}\" fill=\"#f4f7f3\"/>{body}</svg>"))
}
fn build(s:&Interaction,mut budget:u64,c:&AtomicBool)->Option<(Value,u64)>{
 if s.phase!="done"||!s.answers.is_object()||s.answers["visualAugmentation"].is_object()||s.answers["candidate"]["schema"]=="asterion.control.local-visual-document/1"||s.responses.is_empty()||budget<64{return None;}
 let low=s.text.to_lowercase();if ["text only","no chart","no diagram","no visual","without visuals","without a chart","without a diagram","brief answer","one sentence"].iter().any(|v|low.contains(v)){return None;}
 if matches!(s.answers["status"].as_str(),Some("original-native-document-created"|"original-native-source-constructed"|"source-author-preference-retained"|"open-dialogue-clarification"|"translated"|"learning-updated")){return None;}
 if !s.plan.is_object()&&!s.answers.as_object().is_some_and(|o|o.values().any(|v|v.is_array()||v.is_object())){return None;}
 let words=words(&s.text);let before=budget;let root=json!({"answers":s.answers,"meaning":s.meaning,"plan":s.plan,"capabilityPlans":s.capability_plans});
 let mut candidates=Vec::new();let mut atlas_budget=budget.saturating_sub(32).min(1024);let initial_atlas_budget=atlas_budget;
 if let Some((representation,trace,score))=super::visual_source_atlas::derive(&root,&s.text,&mut atlas_budget,c){candidates.push(Candidate{kind:"source-evidence-atlas",score,reason:"The actual semantic answer contains source-coordinate or source-clock evidence suitable for a faithful schematic map rather than reconstructed pixels.".into(),representation,trace});}budget=budget.saturating_sub(initial_atlas_budget.saturating_sub(atlas_budget));
 let mut numeric_budget=budget.saturating_sub(32).min(1536);let initial_numeric_budget=numeric_budget;candidates.extend(numeric_candidates(&root,&words,s,&mut numeric_budget,c));budget=budget.saturating_sub(initial_numeric_budget.saturating_sub(numeric_budget));
 let mut relation_budget=budget.saturating_sub(32);let initial_relation_budget=relation_budget;if let Some(v)=relation_candidate(&root,s,&words,&mut relation_budget,c){candidates.push(v);}budget=budget.saturating_sub(initial_relation_budget.saturating_sub(relation_budget));if let Some(v)=sequence_candidate(&root,s,&words){candidates.push(v);}if let Some(v)=claim_candidate(&root,s){candidates.push(v);}
 candidates.retain(|v|v.score.is_finite()&&v.score>=4.7&&valid_trace(&root,&v.trace));
 if candidates.is_empty()||c.load(Ordering::Acquire){return None;}
 let features=["visual explanation","text explanation","quantitative chart","relationship diagram","ordered sequence","comparison matrix","source evidence map"].iter().map(|v|v.to_string()).collect::<Vec<_>>();
 let author=super::dialogue::author_visual_nominal_orders(s,&features);
 let orders=author["orders"].as_array().cloned().unwrap_or_default();
 if orders.iter().any(|v|v["preferredFeature"]=="text explanation"&&v["otherFeature"]=="visual explanation"){return None;}
 let feature=|k:&str|match k{"quantitative-comparison"=>"quantitative chart","relationship-diagram"=>"relationship diagram","ordered-sequence"=>"ordered sequence","source-evidence-atlas"=>"source evidence map",_=>"comparison matrix"};
 let preference_delta=|v:&Candidate|orders.iter().map(|r|if r["preferredFeature"]==feature(v.kind){0.55}else if r["otherFeature"]==feature(v.kind){-0.55}else{0.}).sum::<f64>();
 candidates.sort_by(|a,b|(b.score+preference_delta(b)).total_cmp(&(a.score+preference_delta(a))));
 let winner=&candidates[0];let svg=editable_svg(&winner.representation)?;
 let mut visual_roots=source_roots(s).into_iter().collect::<BTreeSet<_>>();
 for witness in &winner.trace{let v=&witness["originalValue"];if let Some(root)=v.as_str().filter(|x|x.starts_with("reviewed-")||x.starts_with("utterance:")||x.starts_with("transient:")){visual_roots.insert(root.into());}
  if let Some(rows)=v.as_array(){for root in rows.iter().filter_map(Value::as_str).filter(|x|x.starts_with("reviewed-")||x.starts_with("utterance:")||x.starts_with("transient:")){visual_roots.insert(root.into());}}
 }if svg.len()>128<<10{return None;}
 let objective_sha=crate::voice::scorer::sha256(s.text.as_bytes());let answer_digest=digest("control.visual.original-semantic-answer",&root).ok()?;
 let original_text=s.responses.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join("\n");if original_text.is_empty(){return None;}
 // Reuse an independently acquired source inventory where available. The
 // supplemental figure is not itself a fulfillment audit of the full answer.
 let contract=&s.objective_analysis["sourceObligationContract"];let inventory=if contract["schema"]=="asterion.control.original-objective-obligation-graph/1"&&contract["originalObjective"]==s.text{
  let representation_words=self::words(&winner.representation.to_string());let mut trace=vec![];let mut start=None;
  for(i,ch)in s.text.char_indices().chain(std::iter::once((s.text.len(),' '))){if ch.is_alphanumeric(){if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){let original=&s.text[a..i];let w=original.to_lowercase();if representation_words.contains(&w)||matches!(w.as_str(),"compare"|"comparison"|"explain"|"relationships"|"relation"|"sequence"|"steps"|"trend"|"diagram"|"chart"){trace.push(json!({"originalSpan":[a,i],"originalText":original}));}}}
  super::super::objective_audit::review_contract(&json!({"originalObjective":s.text,"originalSha256":objective_sha,"candidateOriginalObjective":s.text,"candidateTrace":trace,"producerClaimsObjectiveComplete":false}),contract,c).unwrap_or(Value::Null)
 }else{Value::Null};
 Some((json!({"schema":SCHEMA,"state":"source-grounded-visual-representation-derived","sourceRoot":s.source,"sourceRoots":visual_roots.into_iter().take(48).collect::<Vec<_>>(),"originalObjectiveSha256":objective_sha,"originalAnswerDigest":answer_digest,"originalAnswerTextSha256":crate::voice::scorer::sha256(original_text.as_bytes()),
  "selectedRepresentation":winner.representation,"selectionReason":winner.reason,"alternativeRepresentations":candidates.iter().map(|v|json!({"kind":v.kind,"utilityScore":v.score,"authorOrderAdjustment":preference_delta(v),"reason":v.reason})).collect::<Vec<_>>(),
  "sourceTrace":winner.trace,"actualAnswerTraceIndependentlyRechecked":true,"ownerDecisionEvidence":author,"sourceObligationInventory":inventory,"editableVisualSource":{"path":"visual-explanation.svg","mime":"image/svg+xml","source":svg,"sha256":crate::voice::scorer::sha256(svg.as_bytes())},
  "sourceAnswerPreserved":true,"actualVisualSourceCreated":true,"actualVisualRenderedInThisRequest":false,"sourceWorldTruthInferred":false,"originalObjectiveFulfillmentEstablishedByVisual":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"professionalQualityEstablished":false}),
 before.saturating_sub(budget).saturating_add(32)))
}
pub(super) fn observe(s:&mut Interaction,budget:u64,c:&AtomicBool){
 if let Some((candidate,work))=build(s,budget.min(4096),c){if work>budget||c.load(Ordering::Acquire){return;}if super::super::engineering::resident_bytes(&candidate).map_or(true,|v|v>256<<10){return;}
  s.answers["visualAugmentation"]=candidate;experience(s,"visual.ordinary-answer-representation",work,Some(true),Value::Null);
 }
}
