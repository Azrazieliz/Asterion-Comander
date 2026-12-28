//! An independently grounded source is evidence about its own content, not
//! about the truth of every embedded proposition. The two channels below
//! preserve that distinction while composing exact typed expressions.
use super::*;

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Grade { Conditional, Attributed, Measurement, LiveProof }
impl Grade {
 fn label(self)->&'static str { match self {Self::Conditional=>"conditional-source-interpretation",Self::Attributed=>"source-attributed",Self::Measurement=>"exact-source-measurement",Self::LiveProof=>"current-native-proof-reference"} }
}
#[derive(Clone,Debug)]
struct Witness { grade:Grade,pins:BTreeSet<String>,expressions:BTreeSet<String> }
impl Witness {
 fn new(grade:Grade,pins:BTreeSet<String>,id:&str)->Self{Self{grade,pins,expressions:BTreeSet::from([id.into()])}}
 fn join(mut self,other:&Self)->Self{self.grade=self.grade.min(other.grade);self.pins.extend(other.pins.iter().cloned());self.expressions.extend(other.expressions.iter().cloned());self}
 fn capped(mut self,grade:Grade)->Self{self.grade=self.grade.min(grade);self}
 fn value(&self)->Value{json!({"actualGrade":self.grade.label(),"actualCurrentSourcePinIds":self.pins,"actualWitnessExpressionIds":self.expressions})}
}
fn prefer(a:Option<Witness>,b:Option<Witness>)->Option<Witness>{match(a,b){(Some(a),Some(b))=>if b.grade>a.grade||b.grade==a.grade&&(b.pins.len(),b.expressions.len(),&b.pins,&b.expressions)<(a.pins.len(),a.expressions.len(),&a.pins,&a.expressions){Some(b)}else{Some(a)},(a,b)=>a.or(b)}}
fn join(a:Option<Witness>,b:Option<Witness>)->Option<Witness>{Some(a?.join(&b?))}
#[derive(Clone,Debug,Default)]
struct Support { yes:Option<Witness>,no:Option<Witness> }
impl Support {
 fn status(&self)->&'static str{match(self.yes.is_some(),self.no.is_some()){(true,true)=>"both",(true,false)=>"supported",(false,true)=>"contrary",(false,false)=>"unknown"}}
 fn combine(parts:&[Support],all:bool)->Self{
  let Some(first)=parts.first()else{return Self::default();};let mut out=first.clone();
  for part in &parts[1..]{if all{out.yes=join(out.yes,part.yes.clone());out.no=prefer(out.no,part.no.clone());}else{out.yes=prefer(out.yes,part.yes.clone());out.no=join(out.no,part.no.clone());}}
  out
 }
 fn cap(self,w:&Witness)->Self{Self{yes:self.yes.map(|x|x.join(w)),no:self.no.map(|x|x.join(w))}}
 fn value(&self)->Value{json!({"status":self.status(),"positive":self.yes.as_ref().map(Witness::value),"negative":self.no.as_ref().map(Witness::value)})}
}
#[derive(Clone,Debug,Default)]
struct ResultRow {
 reading:Option<Witness>,
 evidence:Support,
 expression_support:Support,
 unresolved:BTreeSet<String>,
 contested:BTreeSet<String>,
 conditional:BTreeSet<String>,
 superseded:BTreeSet<String>,
 dependencies:BTreeSet<String>,
 supporting:BTreeSet<String>,
 contrary:BTreeSet<String>,
}
struct Evaluation<'a> {
 graph:&'a MeaningGraph,current:&'a BTreeSet<String>,knowledge:Option<&'a ReasonState>,time:Option<i64>,
 nested:BTreeSet<String>,admitted:BTreeSet<String>,competing:BTreeSet<String>,corrected:BTreeMap<String,BTreeSet<String>>,
 links:BTreeMap<String,Vec<&'a ContextLink>>,memo:BTreeMap<String,ResultRow>,cycles:BTreeSet<String>,
}
impl<'a> Evaluation<'a> {
 fn valid_pins(&self,row:&ExpressionNode)->Option<BTreeSet<String>>{row.source_support_sets.iter().filter(|set|!set.is_empty()&&set.is_subset(self.current)&&set.iter().all(|p|self.graph.sources.contains_key(p))).min_by(|a,b|a.len().cmp(&b.len()).then_with(||a.cmp(b))).cloned()}
 fn same_project(a:&ExpressionNode,b:&ExpressionNode)->bool{a.scope.project_identity==b.scope.project_identity}
 fn new(graph:&'a MeaningGraph,current:&'a BTreeSet<String>,knowledge:Option<&'a ReasonState>,time:Option<i64>)->Self{
  let mut out=Self{graph,current,knowledge,time,nested:BTreeSet::new(),admitted:BTreeSet::new(),competing:BTreeSet::new(),corrected:BTreeMap::new(),links:BTreeMap::new(),memo:BTreeMap::new(),cycles:BTreeSet::new()};
  for node in graph.expressions.values(){out.nested.extend(node.expression.children().into_iter().map(str::to_owned));}
  for alternative in &graph.alternatives{if current.contains(&alternative.original_source_pin){match alternative.admission{Admission::IndependentlyAdmitted=>{out.admitted.insert(alternative.expression.clone());},Admission::CompetingCompleteReading|Admission::StructuralAlternative=>{out.competing.insert(alternative.expression.clone());},_=>{}}}}
  for link in &graph.context_links{
   out.links.entry(link.from.clone()).or_default().push(link);
   if link.kind!=ContextLinkKind::ExplicitCorrection||link.source_pins.is_empty()||!link.source_pins.is_subset(current){continue;}
   let(Some(new),Some(old))=(graph.expressions.get(&link.from),graph.expressions.get(&link.to))else{continue;};
   if !Self::same_project(new,old)||out.valid_pins(new).is_none()||out.valid_pins(old).is_none()||new.qualification==Qualification::Unresolved||matches!(new.qualification,Qualification::Hypothetical|Qualification::Desired)||matches!(new.scope.mode,ScopeMode::Hypothetical|ScopeMode::Desired|ScopeMode::Unresolved){continue;}
   // The correction link is source-authorized and exact, not a match
   // of spelling, confidence, predicate name or approximate similarity.
   // A sense choice endorses the selected old candidate through the
   // same typed roles. It is not a contradictory replacement of it.
   if matches!((&new.expression,&old.expression),(Expression::SourceRole{predicate,roles,..},Expression::SourceRole{roles:prior,..}) if predicate=="owner-confirmed-original-concept-sense"&&roles==prior){continue;}
   if !new.source_support_sets.iter().any(|set|set.is_subset(&link.source_pins))||!old.source_support_sets.iter().any(|set|set.is_subset(&link.source_pins)){continue;}
   out.corrected.entry(link.to.clone()).or_default().insert(link.from.clone());
  }
  out
 }
 fn children(&self,id:&str)->Vec<String>{
  let mut children=self.graph.expressions.get(id).into_iter().flat_map(|r|r.expression.children()).map(str::to_owned).collect::<Vec<_>>();
  children.extend(self.links.get(id).into_iter().flatten().filter(|l|matches!(l.kind,ContextLinkKind::SourceDependency|ContextLinkKind::SupportingEvidence|ContextLinkKind::ContraryEvidence)&&l.source_pins.is_subset(self.current)).map(|l|l.to.clone()));children
 }
 fn evaluate(&mut self,root:&str){
  // Iterative traversal: shared DAGs are computed once. Dependency
  // cycles cannot serve as their own independent witnesses.
  let mut pending=vec![(root.to_owned(),false)];let mut visiting=BTreeSet::new();
  while let Some((id,close))=pending.pop(){
   if self.memo.contains_key(&id){continue;}
   if close{visiting.remove(&id);let row=self.finish(&id);self.memo.insert(id,row);continue;}
   if !visiting.insert(id.clone()){self.cycles.insert(id);continue;}
   pending.push((id.clone(),true));for child in self.children(&id).into_iter().rev(){if visiting.contains(&child){self.cycles.insert(child);self.cycles.insert(id.clone());}else if !self.memo.contains_key(&child){pending.push((child,false));}}
  }
 }
 fn grade(&self,node:&ExpressionNode)->Option<Grade>{
  if matches!(node.scope.mode,ScopeMode::Hypothetical|ScopeMode::Desired|ScopeMode::Unresolved){return None;}
  match node.qualification {
   Qualification::ObservedSourceMeasurement=>Some(Grade::Measurement),
   Qualification::SourceAttributed|Qualification::ExplicitOwnerStatement=>Some(Grade::Attributed),
   Qualification::CompetingInterpretation=>Some(Grade::Conditional),
   Qualification::ProofBacked|Qualification::NativeAdmittedMeaning if self.knowledge.is_some_and(|k|node.proof_references.iter().any(|p|p.current(k,self.time)))=>Some(Grade::LiveProof),
   _=>None,
  }
 }
 fn finish(&self,id:&str)->ResultRow{
  let mut out=ResultRow::default();
  let Some(node)=self.graph.expressions.get(id)else{out.unresolved.insert(id.into());return out;};
  let Some(pins)=self.valid_pins(node)else{out.unresolved.insert(id.into());return out;};
  if self.cycles.contains(id){out.unresolved.insert(id.into());return out;}
  if let Some(by)=self.corrected.get(id){out.superseded.extend(by.iter().cloned());out.unresolved.insert(id.into());return out;}
  if matches!(node.qualification,Qualification::Unresolved)||matches!(node.expression,Expression::Unresolved{..}){out.unresolved.insert(id.into());return out;}
  let mut original=Witness::new(self.grade(node).unwrap_or(Grade::Conditional),pins,id);
  let children=node.expression.children();
  let mut parts=Vec::new();let mut readable=true;
  for child in &children{
   let Some(c)=self.graph.expressions.get(*child)else{out.unresolved.insert((*child).into());readable=false;continue;};
   if !Self::same_project(node,c){out.unresolved.insert((*child).into());readable=false;continue;}
   let Some(row)=self.memo.get(*child)else{out.unresolved.insert((*child).into());readable=false;continue;};
   out.superseded.extend(row.superseded.iter().cloned());out.unresolved.extend(row.unresolved.iter().cloned());
   if let Some(read)=&row.reading{original=original.join(read);}else{readable=false;}
   parts.push(row.expression_support.clone());
  }
  let mut dependency_witness=Some(original.clone());let mut support=None;let mut counter=None;
  for link in self.links.get(id).into_iter().flatten(){
   if !matches!(link.kind,ContextLinkKind::SourceDependency|ContextLinkKind::SupportingEvidence|ContextLinkKind::ContraryEvidence){continue;}
   if link.kind==ContextLinkKind::SourceDependency{out.dependencies.insert(link.to.clone());}
   let exact=link.source_pins.is_subset(self.current)&&self.graph.expressions.get(&link.to).is_some_and(|target|Self::same_project(node,target));
   if !exact{if link.kind==ContextLinkKind::SourceDependency{out.unresolved.insert(link.to.clone());dependency_witness=None;}continue;}
   let Some(row)=self.memo.get(&link.to)else{if link.kind==ContextLinkKind::SourceDependency{out.unresolved.insert(link.to.clone());dependency_witness=None;}continue;};
   let edge_witness=Witness::new(Grade::LiveProof,link.source_pins.clone(),id);
   if link.kind==ContextLinkKind::SourceDependency{
    out.dependencies.extend(row.dependencies.iter().cloned());out.unresolved.extend(row.unresolved.iter().cloned());out.superseded.extend(row.superseded.iter().cloned());out.contested.extend(row.contested.iter().cloned());out.conditional.extend(row.conditional.iter().cloned());
    match (&row.expression_support.yes,&row.expression_support.no){
     (Some(w),None)=>{if w.grade==Grade::Conditional{out.conditional.insert(link.to.clone());}dependency_witness=join(dependency_witness,Some(w.clone().join(&edge_witness)));},
     (Some(_),Some(_))=>{out.contested.insert(link.to.clone());dependency_witness=None;},
     _=>{out.unresolved.insert(link.to.clone());dependency_witness=None;},
    }
   }else if let Some(w)=row.expression_support.yes.as_ref().filter(|_|row.unresolved.is_empty()&&row.superseded.is_empty()&&row.contested.is_empty()){
    // An evidence edge must terminate in actual independently qualified
    // support, not in an unconfirmed candidate or its own dependency.
    let actual=w.clone().join(&edge_witness).capped(Grade::Conditional);
    if link.kind==ContextLinkKind::SupportingEvidence{out.supporting.insert(link.to.clone());support=prefer(support,Some(actual));}
    else{out.contrary.insert(link.to.clone());counter=prefer(counter,Some(actual));}
    if row.expression_support.no.is_some(){out.contested.insert(link.to.clone());}
   }
  }
  if readable&&out.superseded.is_empty(){out.reading=Some(original.clone());}
  // A nested clause inherits representational availability but not
  // assertion authority: e.g. the consequent of "if A, B", or either
  // disjunct of "A or B", is not separately stated as established.
  let independently_stated=self.admitted.contains(id)||!self.nested.contains(id)||matches!(node.expression,Expression::SourceObservation{..})||self.grade(node)==Some(Grade::LiveProof);
  let is_competing=self.competing.contains(id)&&!self.admitted.contains(id);
  let assertion=match &node.expression{Expression::Speech{force,..}=>matches!(force,SpeechForce::Assert|SpeechForce::Correct|SpeechForce::Report),Expression::Goal{..}|Expression::Hypothetical{..}|Expression::QueryScope{..}|Expression::Answer{..}=>false,_=>true};
  let explicit=if independently_stated&&!is_competing&&readable&&assertion{self.grade(node).filter(|g|*g!=Grade::Conditional).map(|g|original.clone().capped(g))}else{None};
  let complete=parts.len()==children.len();
  let derived=if complete {match &node.expression {
   Expression::All{..}=>Support::combine(&parts,true),
   Expression::Any{..}=>Support::combine(&parts,false),
   Expression::Not{..}=>parts.first().map(|p|Support{yes:p.no.clone(),no:p.yes.clone()}).unwrap_or_default(),
   // Never infer a consequence from an unresolved, refuted or merely
   // embedded guard; no material implication or negation by absence.
   Expression::Conditional{necessary_only:false,source_operator:Some(_),..} if parts.len()==2&&parts[0].yes.is_some()&&parts[0].no.is_none()=>Support{yes:join(parts[0].yes.clone(),parts[1].yes.clone()).map(|w|w.capped(Grade::Conditional)),no:join(parts[0].yes.clone(),parts[1].no.clone()).map(|w|w.capped(Grade::Conditional))},
   _=>Support::default(),
  }}else{Support::default()};
  out.evidence=Support{yes:prefer(derived.yes,support),no:prefer(derived.no,counter)};
  if let Some(dep)=dependency_witness{
   out.evidence=out.evidence.cap(&dep);
   // Qualification of a source role can derive from exact independent
   // premises, but is still a projected interpretation, not observation.
   let projected=if node.qualification==Qualification::CompetingInterpretation&&!out.dependencies.is_empty()&&out.unresolved.is_empty()&&out.contested.is_empty(){Some(dep.clone().capped(Grade::Conditional))}else{None};
   out.expression_support=Support{yes:prefer(prefer(explicit.map(|w|w.join(&dep)),projected),out.evidence.yes.clone()),no:out.evidence.no.clone()};
  }
  // Corrections supersede old readings, not prove their negation.
  if !out.superseded.is_empty(){out.expression_support=Support::default();out.evidence=Support::default();}
  out
 }
}
fn render(evaluation:&Evaluation<'_>,root:&str)->Option<Value>{
 let graph=evaluation.graph;
 let node=graph.expressions.get(root)?;
 if evaluation.valid_pins(node).is_none(){return Some(json!({"expression":root,"status":"original-source-scope-unavailable","worldTruthEstablished":false}));}
 let row=evaluation.memo.get(root)?;
 let direct=graph.linked_from(root).filter(|l|l.kind==ContextLinkKind::SourceDependency).map(|l|&l.to).collect::<Vec<_>>();
 let status=if !row.superseded.is_empty(){"source-interpretation-superseded"}else if row.expression_support.yes.is_some()&&row.expression_support.no.is_some(){"source-interpretation-contested"}else if !row.contested.is_empty(){"source-dependency-contested"}else if !row.unresolved.is_empty(){"source-dependency-unresolved"}else if row.expression_support.no.is_some(){"source-interpretation-contrary"}else{match node.qualification {
  Qualification::ObservedSourceMeasurement if row.expression_support.yes.as_ref().is_some_and(|w|w.grade>=Grade::Measurement)=>"exact-source-measurement-supported",
  Qualification::ObservedSourceMeasurement if row.expression_support.yes.is_some()=>"conditional-source-dependency-interpretation",
  Qualification::CompetingInterpretation=>"competing-source-interpretation",
  Qualification::SourceAttributed if row.expression_support.yes.is_some()=>"source-attributed",
  Qualification::Hypothetical=>"conditional-source-interpretation",
  _=>"source-meaning-not-established-as-observation",
 }};
 Some(json!({"actualNativeMeaningExpression":root,"actualQualification":node.qualification,"status":status,
 "actualSourcePinIds":node.source_pins,"actualSourceSupportExpressionIds":row.supporting,"actualSourceContraryExpressionIds":row.contrary,
 "actualSourceDependencyExpressionIds":direct,"actualTransitiveSourceDependencyExpressionIds":row.dependencies,
 "actualUnresolvedSourceDependencyExpressionIds":row.unresolved,"actualContestedSourceDependencyExpressionIds":row.contested,
 "actualConditionalSourceDependencyExpressionIds":row.conditional,"actualSupersedingCorrectionExpressionIds":row.superseded,
 "actualExactSourceReadingWitness":row.reading.as_ref().map(Witness::value),"actualComposedSourceEvidence":row.evidence.value(),
 "actualQualifiedSourceExpressionSupport":row.expression_support.value(),
 "actualSourceCompositionClosureComplete":row.unresolved.is_empty()&&row.superseded.is_empty()&&row.contested.is_empty()&&row.reading.is_some(),
 "sourcePermissionNotInferredFromHistory":true,"physicalIdentityEstablished":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false}))
}


pub(super) fn evaluate(graph:&MeaningGraph,root:&str,current:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>)->Option<Value>{
 let mut evaluation=Evaluation::new(graph,current,knowledge,time);
 evaluation.evaluate(root);
 render(&evaluation,root)
}
pub(super) fn evaluate_many(graph:&MeaningGraph,roots:&BTreeSet<String>,current:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>)->BTreeMap<String,Value>{
 let mut evaluation=Evaluation::new(graph,current,knowledge,time);
 for root in roots{evaluation.evaluate(root);}
 roots.iter().filter_map(|root|render(&evaluation,root).map(|p|(root.clone(),p))).collect()
}
