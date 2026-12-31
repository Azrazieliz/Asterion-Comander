//! Compositional argument generation from actual native proof hypergraphs.
//! Logical support, source attribution, explicit contradiction, alternative
//! route, hypothetical model and causal evidence are different operators.
//! Rhetorical realization cannot create facts, implications or causal links.
use super::*;
#[path="argument_discourse/connected_proof.rs"] mod connected_proof;
#[path="argument_discourse/premise_frontier.rs"] mod premise_frontier;
const SCHEMA:&str="asterion.control.source-argument-discourse/1";
#[derive(Clone)]
struct Node{slot:usize,belief:String,atom:Atom,parents:Vec<usize>,rule:Option<String>,roots:BTreeSet<String>,conditional:bool}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Kind{Premise,Entailment,Conditional,Contrast,Alternative,Gap,Model}
#[derive(Clone)]
struct Move{kind:Kind,claims:Vec<usize>,premises:Vec<usize>,source_roots:BTreeSet<String>,relation:Value}
struct Graph{nodes:BTreeMap<usize,Node>,roots:Vec<usize>,omitted:usize,witness_count:usize}
fn graph(s:&Interaction,witnesses:&[String],bound:usize)->Graph{
 let index=s.knowledge.beliefs.iter().enumerate().filter_map(|(slot,b)|b.as_ref().map(|b|(b.id.as_str(),slot))).collect::<BTreeMap<_,_>>();
 let mut roots=witnesses.iter().filter_map(|id|index.get(id.as_str()).copied()).collect::<Vec<_>>();roots.sort_unstable();roots.dedup();let witness_count=roots.len();let mut pending=roots.clone();let mut nodes=BTreeMap::new();let mut omitted=0;
 while let Some(slot)=pending.pop(){if nodes.contains_key(&slot){continue;}if nodes.len()>=bound{omitted+=1;continue;}
  let Some(b)=s.knowledge.beliefs.get(slot).and_then(Option::as_ref)else{omitted+=1;continue;};if !b.valid.contains(s.time){omitted+=1;continue;}
  if b.parents.iter().any(|i|*i>=slot){omitted+=1;continue;}pending.extend(b.parents.iter().copied());
  nodes.insert(slot,Node{slot,belief:b.id.clone(),atom:b.atom.clone(),parents:b.parents.clone(),rule:b.rule.clone(),roots:b.sources.clone(),conditional:b.epistemic.conditional()});
 }
 roots.retain(|i|nodes.contains_key(i));Graph{nodes,roots,omitted,witness_count}
}
fn actual_witness_ids(s:&Interaction)->Vec<String>{
 fn walk(v:&Value,out:&mut BTreeSet<String>,depth:usize){if depth>10||out.len()>128{return;}match v{Value::Object(m)=>for(k,v)in m{if k=="belief"{if let Some(id)=v.as_str(){out.insert(id.to_owned());}}else if !matches!(k.as_str(),"checkpoint"|"sourceConversationIntent"|"argumentDiscourse"){walk(v,out,depth+1);}},Value::Array(a)=>for v in a.iter().take(128){walk(v,out,depth+1)},_=>{}}}
 let mut ids=BTreeSet::new();
 if s.meaning["purposeExplanation"].is_object(){ids.extend(s.answers["purposeExplanation"]["selectedWitnesses"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 else if s.answers["status"]=="supported"{walk(&s.answers["solutions"],&mut ids,0);}
 else if s.answers["status"]=="conditional"{walk(&s.answers["conditionalSolutions"],&mut ids,0);walk(&s.answers["conditionalRefutations"],&mut ids,0);}
 else{walk(&s.answers["conjuncts"],&mut ids,0);walk(&s.answers["conflicts"],&mut ids,0);walk(&s.answers["alternatives"],&mut ids,0);}
 ids.into_iter().collect()
}
fn roots(nodes:&BTreeMap<usize,Node>,ids:&[usize])->BTreeSet<String>{ids.iter().filter_map(|i|nodes.get(i)).flat_map(|n|n.roots.iter().cloned()).collect()}
fn route_signature(g:&Graph,slot:usize)->(BTreeSet<String>,BTreeSet<String>){
 let mut seen=BTreeSet::new();let mut agenda=vec![slot];let mut actual=BTreeSet::new();let mut rules=BTreeSet::new();while let Some(i)=agenda.pop(){if !seen.insert(i){continue;}let Some(n)=g.nodes.get(&i)else{continue;};if let Some(r)=&n.rule{rules.insert(r.clone());agenda.extend(n.parents.iter().copied());}else{actual.extend(n.roots.iter().cloned());}}
 (actual,rules)
}
fn moves(s:&Interaction,g:&Graph)->Vec<Move>{
 let mut out=vec![];let mut groups:BTreeMap<(bool,Vec<usize>,Option<String>),Vec<usize>>=BTreeMap::new();
 for n in g.nodes.values(){
  if n.parents.iter().any(|p|!g.nodes.contains_key(p)){out.push(Move{kind:Kind::Gap,claims:vec![n.slot],premises:n.parents.clone(),source_roots:n.roots.clone(),relation:json!({"missingProofParent":true})});continue;}
  groups.entry((n.conditional,n.parents.clone(),n.rule.clone())).or_default().push(n.slot);
 }
 // Topological order over actual proof hyperedges; premises are emitted once
 // per attributable evidence family and can be referred to in later moves.
 let mut ordered=groups.into_iter().collect::<Vec<_>>();ordered.sort_by_key(|((_,p,_),c)|(c.first().copied().unwrap_or(usize::MAX),p.len()));
 for((conditional,premises,rule),claims)in ordered{
  let kind=if conditional{Kind::Conditional}else if rule.is_some(){Kind::Entailment}else{Kind::Premise};
  let actual_rule=rule.as_ref().and_then(|id|s.knowledge.rules.iter().find(|r|r.id==*id));
  // A relation is licensed only by actual native rule identity and every
  // parent witness, not by sharing an entity or a plausible word association.
  let relation=if let Some(r)=actual_rule{json!({"sourceRule":r.id,"sourceRulePremises":r.premises,"sourceRuleConclusion":r.conclusion,"sourceRuleRoots":r.sources,"allOriginalParentsIncluded":true,"causalIdentificationEstablished":false})}else if rule.is_some(){json!({"missingSourceRule":true})}else{json!({"attributedPremises":true})};
  out.push(Move{kind:if rule.is_some()&&actual_rule.is_none(){Kind::Gap}else{kind},source_roots:roots(&g.nodes,&claims),claims,premises,relation});
 }
 let mut families=BTreeMap::<String,Vec<usize>>::new();for &i in &g.roots{if let Some(n)=g.nodes.get(&i){families.entry(n.atom.key()).or_default().push(i);}}
 for ids in families.values().filter(|v|v.len()>1){let mut alternatives=vec![];for(i,&a)in ids.iter().enumerate(){for &b in &ids[i+1..]{let (ar,ap)=route_signature(g,a);let (br,bp)=route_signature(g,b);if ar==br&&ap==bp{continue;}alternatives.push(json!({"witnesses":[a,b],"firstPremiseRoots":ar,"secondPremiseRoots":br,"premiseSourcesDisjoint":!ar.is_empty()&&!br.is_empty()&&ar.is_disjoint(&br),"firstRules":ap,"secondRules":bp}));}}
  if !alternatives.is_empty(){out.push(Move{kind:Kind::Alternative,claims:ids.clone(),premises:vec![],source_roots:roots(&g.nodes,ids),relation:json!({"alternativeProofRoutes":alternatives,"logicalIndependenceNotAssumed":true})});}
 }
 let mut contrasted=BTreeSet::new();for &i in &g.roots{let Some(n)=g.nodes.get(&i)else{continue;};for &j in &g.roots{let Some(b)=g.nodes.get(&j)else{continue;};if n.atom.opposite()==b.atom&&contrasted.insert((i.min(j),i.max(j))){let pair=vec![i,j];out.push(Move{kind:Kind::Contrast,source_roots:roots(&g.nodes,&pair),claims:pair,premises:vec![],relation:json!({"exactOppositePolarity":true,"conditionalScope":[n.conditional,b.conditional],"conflictNotResolvedByPresentation":true})});}}}
 if g.omitted>0||matches!(s.answers["status"].as_str(),Some("unknown"|"inconsistent"|"conditional")){out.push(Move{kind:Kind::Gap,claims:g.roots.clone(),premises:vec![],source_roots:roots(&g.nodes,&g.roots),relation:json!({"queryStatus":s.answers["status"],"omittedProofNodes":g.omitted,"unknownIsNotFalse":true})});}
 out
}
fn kname(kind:Kind)->&'static str{match kind{Kind::Premise=>"source-premises",Kind::Entailment=>"logical-entailment",Kind::Conditional=>"conditional-entailment",Kind::Contrast=>"explicit-contrast",Kind::Alternative=>"distinct-proof-routes",Kind::Gap=>"uncertainty-or-incomplete-proof",Kind::Model=>"causal-model-contrast"}}
fn symbol(a:&Atom)->String{format!("{}{}({})",if a.negative{"¬"}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))}
fn surface(s:&Interaction,a:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let language=s.language.as_str();
 let exact=if matches!(language,"fr"|"de"|"ja"){surface_graph::realize_multilingual(s,a,grant,cancel)?}else{open_realization::realize(s,&json!(a),grant,cancel)?};
 if let Some(record)=exact{if let Some(text)=record["text"].as_str(){return Ok(json!({"atom":a,"realizedAtom":record["realizedTargetAtom"].as_object().map(|_|record["realizedTargetAtom"].clone()).unwrap_or_else(||json!(a)),"text":text,"surfaceWitness":record,"sourceRoleMapping":record["independentlyQualifiedSourceRoleMapping"],"exactNativeRealization":true}));}}
 if language=="en"{if let Some(text)=realize_scoped_leaf(s,&json!(a),grant,cancel)?{return Ok(json!({"atom":a,"text":text,"exactNativeRealization":false,"existingScopedRealization":true}));}}
 Ok(json!({"atom":a,"text":symbol(a),"exactNativeRealization":false,"symbolicFallback":true,"language":language}))
}
fn text_for(s:&Interaction,g:&Graph,ids:&[usize],rendered:&BTreeMap<usize,Value>,grant:&Value,cancel:&AtomicBool,compose_budget:&mut usize)->Result<(String,Value),String>{
 let mut seen=BTreeSet::new();let claims=ids.iter().filter_map(|i|{let n=g.nodes.get(i)?;let r=rendered.get(i)?;if !seen.insert(n.atom.key()){return None;}Some(json!({"atom":n.atom,"text":r["text"],"sources":n.roots,"epistemic":if n.conditional{"conditional"}else{"source-supported"}}))}).collect::<Vec<_>>();
 if claims.is_empty(){return Ok((String::new(),Value::Null));}
 let grouped=if claims.iter().any(|r|r["atom"]["predicate"].as_str().is_some_and(|p|p.starts_with("event_")))&&*compose_budget>0{*compose_budget-=1;surface_graph::grouped_claims(s,&claims,grant,cancel)?}else{claims.clone()};
 let event_grouped=grouped.iter().any(|r|r["nativeEventFrameRealization"].is_object());
 if s.language=="en"&&!event_grouped&&claims.len()>1&&claims.len()<=12&&*compose_budget>0{*compose_budget-=1;if let Some((text,plan))=compositional_response::realize(s,&claims,grant,cancel)?{return Ok((text,plan));}}
 Ok((grouped.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(if s.language=="ja"{""}else{" "}),if event_grouped{json!({"actualEventSourceClaimGrouping":grouped,"sourceScopePreserved":true})}else{Value::Null}))
}
fn trim_end(text:&str)->&str{text.trim_end_matches(['.','。','!','?','！','？']).trim_end()}
/// Language-specific grammatical realizations of abstract argument operators.
/// All propositions and selected relation operands are supplied by the actual
/// graph. These are discourse connectives, not complete stored task replies.
fn rhetorical(language:&str,kind:Kind,premises:&str,claims:&str,relation:&Value)->String{
 let p=trim_end(premises);let c=trim_end(claims);let status=relation["queryStatus"].as_str().unwrap_or("");
 match language{
 "fr"=>match kind{Kind::Premise=>format!("Les prémisses consignées sont les suivantes : {c}."),Kind::Entailment=>format!("La règle enregistrée part de ces prémisses : {p}. Elle permet de déduire : {c}."),Kind::Conditional=>if p.is_empty(){format!("Selon la source, sous réserve de vérification : {c}.")}else{format!("Si {p}, la règle permet de déduire conditionnellement : {c}.")},Kind::Contrast=>format!("Les éléments se contredisent : {c}. Cette contradiction reste ouverte."),Kind::Alternative=>format!("Plusieurs chaînes de justification aboutissent à : {c}."),Kind::Gap=>if status=="unknown"{"Les éléments disponibles ne suffisent pas à établir la réponse complète.".into()}else{"La portée de cette conclusion reste limitée aux éléments établis.".into()},Kind::Model=>format!("Dans le modèle fourni : {c}.")},
 "de"=>match kind{Kind::Premise=>format!("Die dokumentierten Prämissen sind: {c}."),Kind::Entailment=>format!("Die dokumentierte Regel verwendet diese Prämissen: {p}. Daraus folgt: {c}."),Kind::Conditional=>if p.is_empty(){format!("Laut Quelle, unter Vorbehalt: {c}.")}else{format!("Falls {p}, folgt nach der Regel bedingt: {c}.")},Kind::Contrast=>format!("Die Aussagen widersprechen einander: {c}. Der Widerspruch bleibt offen."),Kind::Alternative=>format!("Mehrere Begründungswege führen zu: {c}."),Kind::Gap=>if status=="unknown"{"Die vorhandenen Belege reichen für eine vollständige Antwort nicht aus.".into()}else{"Die Aussage gilt nur im belegten Umfang.".into()},Kind::Model=>format!("Im angegebenen Modell: {c}.")},
 "ja"=>match kind{Kind::Premise=>format!("記録された前提は、{c}。"),Kind::Entailment=>format!("{p}。この記録された規則から、{c}と導かれます。"),Kind::Conditional=>if p.is_empty(){format!("条件付きの情報として、{c}。")}else{format!("{p}という条件の下では、{c}と導かれます。")},Kind::Contrast=>format!("情報には矛盾があります：{c}。この矛盾は未解決です。"),Kind::Alternative=>format!("複数の根拠の経路が、{c}という結論を支持しています。"),Kind::Gap=>"確認できた根拠の範囲を超える内容は未確定です。".into(),Kind::Model=>format!("提示されたモデルでは、{c}。")},
 _=>match kind{Kind::Premise=>format!("The recorded source premises are: {c}."),Kind::Entailment=>format!("The recorded rule takes these premises: {p}. It entails {c}."),Kind::Conditional=>if p.is_empty(){format!("The attributed source only conditionally supports {c}.")}else{format!("Under these premises: {p}. The rule conditionally entails {c}.")},Kind::Contrast=>format!("The evidence supports opposing propositions: {c}. The conflict remains unresolved."),Kind::Alternative=>format!("Distinct proof routes lead to {c}."),Kind::Gap=>if status=="unknown"{"The available evidence does not establish a complete answer.".into()}else{"The conclusion remains limited to the supported scope.".into()},Kind::Model=>format!("Under the supplied model: {c}.")}
 }
}
fn graph_value(g:&Graph)->Value{json!({"nodes":g.nodes.values().map(|n|json!({"slot":n.slot,"belief":n.belief,"atom":n.atom,"parentSlots":n.parents,"sourceRule":n.rule,"sourceRoots":n.roots,"conditional":n.conditional})).collect::<Vec<_>>(),"targetSlots":g.roots,"omittedNodes":g.omitted,"originalWitnessCount":g.witness_count,"sourceTruthNotAltered":true})}
pub(super) fn compose(s:&Interaction,ids:&[String],grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{compose_with_claims(s,ids,&[],grant,cancel)}
pub(super) fn compose_with_claims(s:&Interaction,ids:&[String],prior_claims:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if ids.is_empty()||!s.knowledge.complete(){return Ok(None);}let g=graph(s,ids,64);if g.nodes.is_empty(){return Ok(None);}
 let mut rendered=BTreeMap::new();let mut cached=BTreeMap::<String,Value>::new();let mut new_surface=0usize;
 if s.language=="en"{
  for row in &s.responses{if let Some(atom)=row["meaning"]["atoms"].as_array().and_then(|a|a.first()).and_then(|v|decode::<Atom>(v,"previous source proof surface").ok()){
   let text=row["surfaceRealization"]["text"].as_str().or_else(||row["text"].as_str().and_then(|v|v.split_once(" — ").map(|(_,t)|t)));
   if let Some(text)=text{cached.entry(atom.key()).or_insert(json!({"atom":atom,"text":text,"existingProofSurface":true,"surfaceWitness":row["surfaceRealization"]}));}
  }}
  for row in prior_claims{if let(Ok(atom),Some(text))=(decode::<Atom>(&row["atom"],"existing source synthesis claim"),row["text"].as_str()){cached.entry(atom.key()).or_insert(json!({"atom":atom,"text":text,"existingSourceRealization":true}));}}
 }
 for n in g.nodes.values(){if cancel.load(Ordering::Acquire){return Ok(None);}let key=n.atom.key();let row=if let Some(row)=cached.get(&key){row.clone()}else if new_surface<16{new_surface+=1;let row=surface(s,&n.atom,grant,cancel)?;cached.insert(key,row.clone());row}else{json!({"atom":n.atom,"text":symbol(&n.atom),"symbolicFallback":true,"surfaceBudgetExhausted":true})};rendered.insert(n.slot,row);}
 let Some(plan)=connected_proof::plan(s,&g,&rendered,grant,cancel)?else{return Ok(None);};
 Ok(Some(json!({"schema":SCHEMA,"originalSpeechMeaning":s.meaning,"originalQuestionProjection":s.meaning["act"],"originalQueryStatus":s.answers["status"],"actualProofGraph":graph_value(&g),"surfaceClauses":rendered,"newNativeSurfaceSearches":new_surface,"rhetoricalMoves":plan["rhetoricalMoves"],"connectedProofPresentation":plan,"text":plan["text"],"unknownIsNotFalse":true,"causalRelationInvented":false,"actualWorldFactsAdded":false,"externalEffectsAuthorized":false})))

}
/// A causal model is distinct from a graph of proof entailments. Actual
/// paired intervention distributions are expressed as such, never described
/// as real-world cause unless independently identified by an external proof.
fn model_discourse(s:&Interaction)->Option<Value>{
 if s.answers["status"]!="causal-model-evaluated"||s.answers["hypotheticalComputationComplete"]!=true{return None;}
 let rows=s.answers["pairedContrasts"].as_array()?;if rows.is_empty(){return None;}let mut paragraphs=vec![];let mut moves=vec![];
 for row in rows.iter().take(12){let factual=row["factual"].as_object()?;let alternative=row["alternative"].as_object()?;let chance=row["probability"].as_f64()?;
  let mut transitions=vec![];for(k,v)in factual{let Some(next)=alternative.get(k)else{continue;};let body=if v==next{format!("{k} = {v}")}else{format!("{k}: {v} → {next}")};transitions.push(body);}
  let represented_mass=format!("{:.3}%",chance*100.0);let body=transitions.join("; ");let c=match s.language.as_str(){"fr"=>format!("{body} (masse des cas appariés : {represented_mass})"),"de"=>format!("{body} (Gewicht der gepaarten Fälle: {represented_mass})"),"ja"=>format!("{body}（対応するモデル事例の重み：{represented_mass}）"),_=>format!("{body} ({represented_mass} of paired background-case mass)")};
  paragraphs.push(rhetorical(&s.language,Kind::Model,"",&c,&Value::Null));moves.push(json!({"operator":kname(Kind::Model),"actualPairedContrast":row,"modelOnly":true}));
 }
 if rows.len()>12{paragraphs.push(match s.language.as_str(){"fr"=>format!("{} autres résultats appariés sont conservés dans le relevé structuré.",rows.len()-12),"de"=>format!("{} weitere gepaarte Ergebnisse bleiben im strukturierten Nachweis erhalten.",rows.len()-12),"ja"=>format!("残り{}件の対応する結果は構造化された記録に保持されています。",rows.len()-12),_=>format!("{} additional paired outcomes remain in the structured record.",rows.len()-12)});}
 paragraphs.push(match s.language.as_str(){"fr"=>"Ces résultats restent conditionnels au modèle causal fourni ; ils n’établissent pas une causalité dans le monde réel.","de"=>"Diese Ergebnisse gelten unter dem vorgegebenen Kausalmodell; sie identifizieren keine tatsächlich beobachtete Ursache.","ja"=>"これらは提示された因果モデルに基づく条件付きの結果であり、現実の因果関係を実証したものではありません。",_=>"These are conditional results under the supplied causal model, not independently established real-world causes."}.into());
 Some(json!({"schema":SCHEMA,"text":paragraphs.join("\n\n"),"rhetoricalMoves":moves,"actualFactualDistribution":s.answers["factualDistribution"],"actualInterventionDistribution":s.answers["distribution"],"mechanismSourceRoots":s.answers["mechanismSourceRoots"],"causalIdentificationEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked")||budget<64||s.answers["argumentDiscourse"].is_object()||cancel.load(Ordering::Acquire){return Ok(());}
 if s.meaning["act"]=="counterfactual-query"&&s.answers["reportedCausalNetworkCounterfactual"].is_null(){
  let mut bounded=grant.clone();bounded["work"]=json!(budget);
  if let Some(report)=event_reasoning::contextual_counterfactual(s,&bounded,cancel)?{
   if let Some(text)=report["text"].as_str().filter(|v|!v.is_empty()){s.responses.push(json!({"text":text,"basis":"native-reported-causal-network-counterfactual"}));}
   s.answers["reportedCausalNetworkCounterfactual"]=report;
  }
 }
 if let Some(report)=model_discourse(s){s.answers["argumentDiscourse"]=report;return Ok(());}
 let explicit=s.meaning["explain"]==true||s.meaning["purposeExplanation"].is_object()||s.meaning["conversationIntent"]["explanatoryPurpose"]==true;
 if !explicit{return Ok(());}
 if let Some(frontier)=premise_frontier::explain(s,grant,budget,cancel)?{
  if let Some(text)=frontier["text"].as_str().filter(|x|!x.is_empty()){s.responses.push(json!({"text":text,"basis":"source-premise-obligation-explanation"}));}
  s.answers["sourcePremiseObligationFrontier"]=frontier;
 }
 let ids=actual_witness_ids(s);
 // Existing proof enumerations are retained in responses for API and audit;
 // only the human-facing answer can use this newly composed discourse.
 if let Some(mut report)=compose(s,&ids,grant,cancel)?{
  if let Some(extra)=s.answers["sourcePremiseObligationFrontier"]["text"].as_str().filter(|v|!v.is_empty()){
   let text=report["text"].as_str().unwrap_or("");report["text"]=json!(format!("{text}\n\n{extra}"));report["sourcePremiseObligationFrontier"]=s.answers["sourcePremiseObligationFrontier"].clone();
  }
  s.answers["argumentDiscourse"]=report;experience(s,"language.native-argument-discourse",1,Some(true),Value::Null);
 }else if let Some(text)=s.answers["sourcePremiseObligationFrontier"]["text"].as_str().filter(|v|!v.is_empty()){
  s.answers["argumentDiscourse"]=json!({"schema":SCHEMA,"text":text,"sourcePremiseObligationFrontier":s.answers["sourcePremiseObligationFrontier"],"originalStatusUnchanged":s.answers["status"]});
 }
 Ok(())
}
