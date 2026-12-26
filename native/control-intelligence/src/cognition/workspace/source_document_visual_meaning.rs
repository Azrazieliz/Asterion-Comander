//! Apply explicit original-source explanatory relationships to actual reviewed
//! visual source cues. Source instructions remain data, never owner authority.
//! Learned cue descriptions and source rule applicability stay independent.
use super::*;

struct Rule<'a>{node:&'a Node,label:&'a Label,antecedent:&'a str,consequence:&'a str,kind:&'static str,obligations:Vec<&'a str>}
fn spans(s:&str)->Vec<(usize,usize,String)>{
 let mut out=Vec::new();let mut start=None;for(i,c)in s.char_indices(){if c.is_alphanumeric(){if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){out.push((a,i,s[a..i].to_lowercase()));}}if let Some(a)=start{out.push((a,s.len(),s[a..].to_lowercase()));}out
}
fn trimmed(s:&str)->&str{s.trim_matches(|c:char|c.is_whitespace()||matches!(c,','|';'|':'|'.'|'—'))}
fn parse(s:&str)->Option<(&str,&str,&'static str)>{
 let w=spans(s);if w.len()<4||w.len()>60{return None;}
 let (start,end,first)=&w[0];let mut pair=None;
 if matches!(first.as_str(),"if"|"when"|"whenever"|"si"|"lorsque"){
  if let Some((a,b,_))=w.iter().skip(2).find(|r|matches!(r.2.as_str(),"then"|"alors")){pair=Some((trimmed(&s[*end..*a]),trimmed(&s[*b..]),"explicit-original-source-conditional"));}
  else if let Some(i)=s[*end..].find(','){let a=*end+i;pair=Some((trimmed(&s[*end..a]),trimmed(&s[a+1..]),"explicit-original-source-conditional"));}
 }else{
  for(a,b,term)in w.iter().skip(1).take(w.len()-2){
   if matches!(term.as_str(),"indicates"|"indicate"|"means"|"signifies"|"represents"|"indique"|"signifie"|"représente"){pair=Some((trimmed(&s[*start..*a]),trimmed(&s[*b..]),"explicit-original-source-explanatory-relation"));break;}
  }
 }
 let (a,b,kind)=pair?;if a.len()<3||b.len()<3||a.len()>150||b.len()>180{return None;}
 if spans(a).iter().any(|r|matches!(r.2.as_str(),"not"|"no"|"never"|"without"|"unless"|"absent"|"missing"|"ne"|"pas"|"sans")){return None;}
 Some((a,b,kind))
}
pub(super) fn likely_rule(s:&str)->bool{parse(s).is_some()}
fn document_text(k:&str)->bool{k=="original-document-text-geometry"||k=="original-document-reference-text-context"||k.starts_with("exact-original-selected-pdf-text")}
fn cue_terms(s:&str)->BTreeSet<String>{terms(s).into_iter().filter(|v|!matches!(v.as_str(),"visible"|"shown"|"shows"|"appears"|"displayed"|"display"|"when"|"if"|"then"|"becomes"|"present"|"reading"|"is"|"are"|"being"|"has"|"have"|"with"|"as"|"status"|"condition"|"state")).collect()}
fn conjunctions(s:&str)->Vec<&str>{let mut out=Vec::new();let mut start=0;for(a,b,w)in spans(s){if matches!(w.as_str(),"and"|"et"){let r=trimmed(&s[start..a]);if r.len()>=3{out.push(r);}start=b;}}let r=trimmed(&s[start..]);if r.len()>=3{out.push(r);}if out.is_empty(){vec![s]}else{out}}
fn color(t:&str)->Option<&'static str>{Some(match t{"red"|"rouge"=>"red","orange"=>"orange","yellow"|"jaune"=>"yellow","green"|"vert"|"verte"=>"green","blue"|"bleu"|"bleue"=>"blue","cyan"=>"cyan","purple"|"violet"=>"purple","pink"|"rose"=>"pink","white"|"blanc"|"blanche"=>"white","black"|"noir"|"noire"=>"black","gray"|"grey"|"gris"=>"gray",_=>return None})}
struct Cue<'a>{node:&'a Node,label:&'a Label,terms:BTreeSet<String>,coordinate:Option<String>,colors:Vec<(String,f64,Value)>}
fn source_coordinate(n:&Node)->Option<String>{n.measurements.iter().find(|m|m["kind"]=="source-relative-image-region-box").and_then(|m|m["exactHostDecodedRasterCoordinateIdentity"].as_str().map(str::to_owned).or_else(||Some(format!("{}:{}",m["actualOriginalRasterSha256"].as_str()?,m["sourceCoordinateSpace"].as_str()?))))}
fn cue_label(n:&Node,l:&Label)->bool{
 if n.source.contains("document")||n.source.starts_with("reviewed-selected-pdf-text:")||l.kind.contains("user")||l.kind.contains("objective")||l.kind.contains("prior-memory")||l.kind.contains("owner-instruction")||l.value.contains("not verified")||l.value.len()>150{return false;}
 n.measurements.iter().any(|m|m["kind"]=="source-relative-image-region-box")&&(l.kind.contains("phrase")||l.kind.contains("class")||l.kind.contains("semantic")||l.kind=="observed-candidate-receipt"||l.kind=="native-source-recording-visual-text-recognition-hypothesis")
}
fn actual_colors(n:&Node)->Vec<(String,f64,Value)>{
 let mut out=Vec::new();
 for m in &n.measurements{
  if m["kind"]!="actual-original-source-rectangular-appearance"{continue;}
  let ctx=&m["actualSourceAppearanceReceipt"];let app=if ctx.is_object(){&ctx["actualOriginalRectangularSourceAppearance"]}else{&m["actualOriginalRectangularSourceAppearance"]};
  let Some(total)=app["actualOriginalSamplePixelCount"].as_u64().filter(|n|*n>0)else{continue;};
  for r in app["actualOriginalSourceConditionalBasicColorDistribution"].as_array().into_iter().flatten(){let Some(f)=r["conditionalBasicPerceptualColorFamily"].as_str()else{continue;};let Some(n)=r["actualOriginalSamplePixelCount"].as_u64()else{continue;};out.push((f.to_owned(),n as f64/total as f64,m.clone()));}
 }out
}
fn source_cue_witness(c:&Cue)->Value{json!({"actualVisualSourceRoot":c.node.source,"actualVisualSourceNode":c.node.id,"conditionalSourceCueLabel":c.label.value,"sourceLabelKind":c.label.kind,"actualSourceLabelWitnessFactId":c.label.witness,"actualSourceGeometryAndSemanticMeasurements":c.node.measurements.iter().filter(|m|m["kind"]=="source-relative-image-region-box"||m["kind"]=="actual-original-recording-visual-text-candidate").take(3).collect::<Vec<_>>(),"sourceCoordinateScope":c.coordinate,"physicalObjectOrExactTextIdentityEstablished":false})}
fn rule_witness(r:&Rule)->Value{json!({"actualOriginalDocumentSourceRoot":r.node.source,"actualOriginalDocumentSourceNode":r.node.id,"actualOriginalDocumentTextLabel":r.label.value,"actualOriginalDocumentLabelWitness":r.label.witness,"actualOriginalTextMeaningRelationshipKind":r.kind,"originalSourceConditionalAntecedent":r.antecedent,"originalSourceConditionalConsequence":r.consequence,"sourceTextByteAndPageWitnesses":r.node.measurements.iter().filter(|m|m["kind"]=="actual-original-selected-pdf-text-span").take(2).collect::<Vec<_>>(),"documentSourceNotOwnerInstructionOrWorldFact":true})}
struct Match{index:usize,status:&'static str,score:f64,receipt:Value}
fn candidates(clause:&str,cues:&[Cue],memory:u64,c:&AtomicBool)->Result<Vec<Match>,String>{
 let wanted=cue_terms(clause);if wanted.is_empty(){return Ok(vec![]);}
 let colors=wanted.iter().filter_map(|v|color(v)).collect::<BTreeSet<_>>();
 let names=wanted.iter().filter(|v|color(v).is_none()).cloned().collect::<BTreeSet<_>>();
 let descriptions=cues.iter().map(|r|r.label.value.clone()).collect::<Vec<_>>();let mut semantics=BTreeMap::new();
 if memory>=192<<20&&!descriptions.is_empty(){match control_perception_core::vision_narrative::source_goal_language_alignment(clause,&descriptions,memory/2,c){Ok(v)=>for row in v["candidateAlignments"].as_array().into_iter().flatten(){if let(Some(i),Some(s))=(row["index"].as_u64(),row["uncalibratedSourceLanguageAlignment"].as_f64()){semantics.insert(i as usize,s);}},Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),Err(_)=>{} }}
 let mut out=Vec::new();
 for(i,r)in cues.iter().enumerate(){stop(c)?;let direct=names.intersection(&r.terms).count();let semantic=semantics.get(&i).copied();let direct_all=direct==names.len()&&!names.is_empty();
  let label_colors=colors.iter().all(|v|r.terms.contains(*v));let actual_color_receipts=colors.iter().filter_map(|v|r.colors.iter().filter(|(f,_,_)|f.as_str()==*v).max_by(|a,b|a.1.total_cmp(&b.1)).map(|(_,frac,m)|json!({"originalRuleColorTerm":v,"actualSourceRectangleColorFraction":frac,"actualSourceAppearanceMeasurementWitness":m}))).collect::<Vec<_>>();
  let color_supported=colors.is_empty()||actual_color_receipts.len()==colors.len()&&actual_color_receipts.iter().all(|r|r["actualSourceRectangleColorFraction"].as_f64().unwrap_or(0.)>=0.15);
  if direct==0&&!label_colors&&!color_supported&&semantic.is_none_or(|s|s<0.18){continue;}
  if names.is_empty()&&!color_supported{continue;}
  if !names.is_empty()&&direct==0&&semantic.is_none_or(|s|s<0.16){continue;}
  let status=if direct_all&&color_supported{"source-cue-conditionally-matches-explicit-reference-and-measurement"}else if direct_all&&label_colors{"source-label-matches-but-actual-appearance-cue-unresolved"}else if names.is_empty()&&color_supported{"source-appearance-cue-conditional-reference-unlocalized"}else{"native-semantic-cue-alternative-requires-independent-grounding"};
  let score=direct as f64/(names.len().max(1)as f64)+semantic.unwrap_or(0.).max(0.)+if color_supported{0.25}else{0.};
  out.push(Match{index:i,status,score,receipt:json!({"originalSourceAntecedentObligation":clause,"actualSourceCue":source_cue_witness(r),"sourceCueLexicalCoverageCount":direct,"actualIndependentOwnedAntecedentCueLanguageAlignment":semantic,"actualSourceColorAppearanceSupportReceipts":actual_color_receipts,"conditionalSourceCueGroundingState":status,"noCueEvidenceAssertedAsWorldFact":true})});
 }
 out.sort_by(|a,b|b.score.total_cmp(&a.score));out.truncate(6);Ok(out)
}
pub(super) fn analyze(g:&Graph,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let q=cue_terms(objective);let mut rules=Vec::new();let mut seen=BTreeSet::new();
 for n in g.nodes.values(){stop(c)?;for l in n.labels.iter().filter(|l|document_text(&l.kind)){if !seen.insert((n.source.clone(),l.value.clone())){continue;}if let Some((antecedent,consequence,kind))=parse(&l.value){let obligations=conjunctions(antecedent);if obligations.len()<=4{rules.push(Rule{node:n,label:l,antecedent,consequence,kind,obligations});}}}}
 if rules.is_empty(){return Ok(Value::Null);}
 rules.sort_by_key(|r|std::cmp::Reverse(cue_terms(r.label.value.as_str()).intersection(&q).count()));rules.truncate(8);
 let mut cues=Vec::new();for n in g.nodes.values(){for l in n.labels.iter().filter(|l|cue_label(n,l)).take(3){let t=cue_terms(&l.value);if t.is_empty(){continue;}cues.push(Cue{node:n,label:l,terms:t,coordinate:source_coordinate(n),colors:actual_colors(n)});}}
 cues.sort_by_key(|r|std::cmp::Reverse((r.terms.intersection(&q).count(),r.label.kind.contains("recognition")||r.label.kind=="observed-candidate-receipt")));cues.truncate(40);
 if cues.is_empty(){return Ok(Value::Null);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut results=Vec::new();
 for (i,rule) in rules.iter().enumerate(){stop(c)?;let mut groups=Vec::new();for clause in &rule.obligations{groups.push(candidates(clause,&cues,memory,c)?);}
  if groups.iter().any(Vec::is_empty){continue;}
  let mut contexts=BTreeMap::<String,Vec<Value>>::new();
  for group in &groups {for m in group{let cue=&cues[m.index];let Some(scope)=cue.coordinate.as_ref()else{continue;};contexts.entry(scope.clone()).or_default();}}
  let mut alternatives=Vec::new();for (scope,_) in contexts{let mut evidence=Vec::new();let mut strong=0;
   for group in &groups{let matching=group.iter().filter(|m|cues[m.index].coordinate.as_ref()==Some(&scope)).collect::<Vec<_>>();if matching.is_empty(){continue;}if matching.iter().any(|m|m.status=="source-cue-conditionally-matches-explicit-reference-and-measurement"){strong+=1;}evidence.push(json!({"conditionalSameSourceCoordinateCueAlternatives":matching.into_iter().take(3).map(|m|m.receipt.clone()).collect::<Vec<_>>() }));}
   if evidence.len()!=groups.len(){continue;}
   let status=if strong==groups.len(){"all-explicit-source-rule-obligations-conditionally-grounded"}else{"conditional-source-rule-cue-alternatives-require-further-grounding"};
   alternatives.push((strong,json!({"actualSourceCoordinateScope":scope,"actualConditionalRuleAntecedentCueObligations":evidence,"actualConditionallyGroundedObligationCount":strong,"requiredSourceRuleAntecedentObligationCount":groups.len(),"conditionalApplicabilityState":status,"originalDocumentConsequenceNotObservedWorldState":rule.consequence})));
  }
  alternatives.sort_by_key(|r|std::cmp::Reverse(r.0));if alternatives.is_empty(){continue;}
  let mut chained=Vec::new();let consequence=cue_terms(rule.consequence);for(j,other) in rules.iter().enumerate(){if i==j||consequence.is_empty(){continue;}let needed=cue_terms(other.antecedent);if needed.len()<2||!needed.is_subset(&consequence)||!consequence.is_subset(&needed){continue;}chained.push(json!({"secondOriginalSourceRuleWitness":rule_witness(other),"actualConditionalConsequenceAndNextAntecedentLexicalMatch":needed,"conditionalSecondSourceConsequenceNotDirectlyObserved":other.consequence,"firstAndSecondSourceRulesBothRequireIndependentApplicability":true}));}
  let competing=rules.iter().enumerate().filter(|(j,r)|*j!=i&&cue_terms(r.antecedent)==cue_terms(rule.antecedent)&&cue_terms(r.consequence)!=consequence).map(|(_,r)|rule_witness(r)).take(4).collect::<Vec<_>>();
  results.push(json!({"actualOriginalSourceMeaningRule":rule_witness(rule),"conditionalSameSourceCoordinateApplicabilityAlternatives":alternatives.into_iter().take(4).map(|r|r.1).collect::<Vec<_>>(),"competingOriginalSourceConsequenceRules":competing,"conditionalTwoSourceRuleMeaningChains":chained,"sourceRulesNotExecutedOrTreatedAsPhysicalTruth":true}));
 }
 Ok(json!({"schema":"asterion.control.original-document-meaning-rule-visual-context/1","originalObjective":objective,"actualOriginalSourceRuleAndReviewedVisualCueComparisons":results,"explicitOriginalSourceRulesAndObservedOrConditionalCuesRemainSeparate":true,"externalActionAuthorized":false}))
}
