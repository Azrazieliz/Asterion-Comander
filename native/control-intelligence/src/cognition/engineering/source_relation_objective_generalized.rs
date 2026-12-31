//! Derive a relational program from typed source identities and ordinary
//! quantified predicates. Output names are source-bound variables, not
//! application selectors. Unsupported clauses remain explicit obligations.
use super::*;
use super::requirement_original_data_model::Model;
use super::application_computation_project::HostPlan;
use control_language_structure::lexical_knowledge::Bank;

fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|s|!s.is_empty()).map(str::to_lowercase).collect()}
fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn cn(x:Value)->Value{json!({"op":"const","value":x})}
fn g(x:Value,key:&str)->Value{json!({"op":"get","value":x,"path":format!("/{}",esc(key))})}
fn rec(fields:impl IntoIterator<Item=(String,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn map(x:Value,n:&str,body:Value)->Value{json!({"op":"map","value":x,"itemName":n,"indexName":format!("index_{n}"),"body":body})}
fn filter(x:Value,n:&str,body:Value)->Value{json!({"op":"filter","value":x,"itemName":n,"indexName":format!("index_{n}"),"body":body})}
fn cmp(operator:&str,a:Value,z:Value)->Value{json!({"op":"compare","operator":operator,"args":[a,z]})}
fn len(x:Value)->Value{json!({"op":"length","value":x})}
fn atom(relation:&str,args:&[&str])->Value{json!({"relation":relation,"args":args})}
fn rule(head:Value,positive:Vec<Value>,negative:Vec<Value>,source:usize)->Value{json!({"head":head,"positive":positive,"negative":negative,"comparisons":[],"joinOrder":[],"sourceClause":source})}
fn port(kind:&str,arity:usize,input:bool)->Value{json!({"fields":if arity==1{vec![("entity",kind)]}else{vec![("entity",kind),("related",kind)]},"input":input})}
fn pred_name(field:&str,truth:bool)->String{format!("source_predicate_{}_{}",&hash(field)[..16],if truth{"true"}else{"false"})}
fn singular(s:&str)->String{if s.ends_with("ies")&&s.len()>3{format!("{}y",&s[..s.len()-3])}else if s.ends_with('s')&&s.len()>2{s[..s.len()-1].into()}else{s.into()}}
fn contains_role(w:&[String],role:&str)->bool{w.iter().any(|a|singular(a)==singular(role))}
fn lexical_ids(value:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for row in value["senses"].as_array().into_iter().flatten(){if let Some(id)=row["lexicalSense"]["synset"].as_str(){out.insert(id.into());}for id in row["originalSynset"]["similar"].as_array().into_iter().flatten().filter_map(Value::as_str){out.insert(id.into());}}out}
/// Exact source field binding or a source-lexical relation with negative
/// morphology independently supported by the actual adjective definition.
fn predicate(w:&[String],fields:&[String],bank:&mut Bank,c:&AtomicBool,b:&mut Budget)->Result<Option<(String,bool,Value)>,String>{
 let mut candidates=BTreeMap::new();
 for (i,t) in w.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source relational predicate".into());}let neg=i>0&&matches!(w[i-1].as_str(),"not"|"never"|"non");
  for f in fields{if t==f{candidates.insert((f.clone(),!neg),json!({"actualSourcePredicate":t,"actualField":f,"actualExplicitNegation":neg}));}}
 }
 if candidates.is_empty(){
  let mut source_fields=vec![];for f in fields{b.spend(1,1)?;let lexical=bank.lookup(f,Some("a"),"",c)?;let ids=lexical_ids(&lexical);if !ids.is_empty(){source_fields.push((f,lexical,ids));}}
  for (i,t) in w.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source relational concept association".into());}b.spend(1,1)?;let actual=bank.lookup(t,Some("a"),"",c)?;let direct_ids=lexical_ids(&actual);let explicit_neg=i>0&&matches!(w[i-1].as_str(),"not"|"never"|"non");
   for(f,source,ids)in &source_fields{let shared=ids.intersection(&direct_ids).cloned().collect::<Vec<_>>();if !shared.is_empty(){candidates.insert(((*f).clone(),!explicit_neg),json!({"actualSourcePredicate":t,"actualField":f,"actualExplicitNegation":explicit_neg,"actualSharedSourceConceptIds":shared,"actualOriginalPredicateConcept":actual,"actualOriginalFieldConcept":source}));}}
   let negative_definition=actual["senses"].as_array().into_iter().flatten().any(|s|s["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|words(s).iter().any(|x|matches!(x.as_str(),"not"|"without"|"lacking"))));if !negative_definition{continue;}
   for base in ["un","in","im","non"].into_iter().filter_map(|p|t.strip_prefix(p)).filter(|s|s.len()>2){b.spend(1,1)?;let positive=bank.lookup(base,Some("a"),"",c)?;let positive_ids=lexical_ids(&positive);if positive_ids.is_empty(){continue;}for(f,source,ids)in &source_fields{let shared=positive_ids.intersection(ids).cloned().collect::<Vec<_>>();if !shared.is_empty(){candidates.insert(((*f).clone(),explicit_neg),json!({"actualSourcePredicate":t,"actualField":f,"actualNegativeMorphologyBase":base,"actualSharedSourceConceptIds":shared,"actualOriginalNegativeDefinitionEvidence":actual,"actualOriginalPositiveConcept":positive,"actualOriginalFieldConcept":source}));}}}
  }
 }
 if candidates.len()!=1{return Ok(None);}let ((field,truth),proof)=candidates.into_iter().next().unwrap();b.memory(&proof)?;Ok(Some((field,truth,proof)))
}
/// A finite source-bound Boolean expression is a DAG rather than a
/// truth-table or a DNF expansion. New nested combinations are compiled
/// from the same primitives; no pre-enumerated rule shape or exponential
/// distribution of conjunction over disjunction is required.
#[derive(Clone)] enum BooleanNode{Field(String,bool),All(Vec<usize>),Any(Vec<usize>),Not(usize)}
struct BooleanFormula{nodes:Vec<BooleanNode>,root:usize}
#[derive(Default)]struct BooleanFrame{children:Vec<usize>,operator:Option<String>,leaf:Vec<String>,negated:bool,expect_operand:bool}
fn boolean_words(s:&str)->Vec<String>{let mut out=vec![];let mut pending=String::new();for c in s.chars(){if c.is_alphanumeric()||c=='_'{pending.extend(c.to_lowercase());}else{if !pending.is_empty(){out.push(std::mem::take(&mut pending));}if matches!(c,'('|')'){out.push(c.to_string());}}}if !pending.is_empty(){out.push(pending);}out}
fn push_leaf(frame:&mut BooleanFrame,nodes:&mut Vec<BooleanNode>,proofs:&mut Vec<Value>,fields:&[String],bank:&mut Bank,c:&AtomicBool,b:&mut Budget,strict:bool)->Result<bool,String>{
 if frame.leaf.is_empty(){return Ok(!frame.expect_operand&&!frame.children.is_empty());}if !frame.expect_operand&&!frame.children.is_empty(){return Ok(false);}
 let Some((field,truth,proof))=predicate(&frame.leaf,fields,bank,c,b)?else{return Ok(false);};let bound=proof["actualSourcePredicate"].as_str().unwrap_or("");
 let covered=frame.leaf.iter().all(|t|t==bound||matches!(t.as_str(),"the"|"a"|"an"|"all"|"both"|"either"|"not"|"never"|"non"));if strict&&!covered{return Ok(false);}
 b.spend(1,1)?;frame.children.push(nodes.len());nodes.push(BooleanNode::Field(field,truth));proofs.push(json!({"actualOriginalBooleanLeafTokens":frame.leaf,"actualOriginalFieldBinding":proof,"actualAllOriginalLeafTokensBound":covered}));frame.leaf.clear();frame.expect_operand=false;Ok(true)
}
fn close_boolean_frame(frame:BooleanFrame,nodes:&mut Vec<BooleanNode>,b:&mut Budget)->Result<Option<usize>,String>{
 if frame.expect_operand||frame.children.is_empty(){return Ok(None);}let mut root=if frame.children.len()==1{frame.children[0]}else{let op=frame.operator.as_deref();let node=match op{Some("and")=>BooleanNode::All(frame.children),Some("or")=>BooleanNode::Any(frame.children),_=>return Ok(None)};b.spend(1,1)?;let id=nodes.len();nodes.push(node);id};if frame.negated{b.spend(1,1)?;let id=nodes.len();nodes.push(BooleanNode::Not(root));root=id;}Ok(Some(root))
}
/// Original grouping establishes precedence. Mixed ungrouped conjunction
/// and disjunction remain an ambiguous source obligation rather than a
/// guessed conventional precedence for ordinary natural language.
fn predicate_formula(w:&[String],fields:&[String],bank:&mut Bank,c:&AtomicBool,b:&mut Budget)->Result<Option<(BooleanFormula,Value)>,String>{
 let strict=w.iter().any(|t|matches!(t.as_str(),"and"|"or"|"("| ")"));let mut frames=vec![BooleanFrame{expect_operand:true,..Default::default()}];let mut nodes=vec![];let mut proofs=vec![];
 for token in w{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source Boolean domain composition".into());}b.spend(1,1)?;let frame=frames.last_mut().unwrap();match token.as_str(){
  "("=>{if !frame.expect_operand{return Ok(None);}let negated=if frame.leaf.is_empty(){false}else if frame.leaf.last().is_some_and(|v|v=="not")&&frame.leaf[..frame.leaf.len()-1].iter().all(|v|matches!(v.as_str(),"the"|"all"|"both"|"either")){frame.leaf.clear();true}else if frame.leaf.iter().all(|v|matches!(v.as_str(),"the"|"all"|"both"|"either")){frame.leaf.clear();false}else{return Ok(None);};frames.push(BooleanFrame{negated,expect_operand:true,..Default::default()});},
  ")"=>{if frames.len()==1{return Ok(None);}if !push_leaf(frames.last_mut().unwrap(),&mut nodes,&mut proofs,fields,bank,c,b,true)?{return Ok(None);}let Some(root)=close_boolean_frame(frames.pop().unwrap(),&mut nodes,b)?else{return Ok(None);};let parent=frames.last_mut().unwrap();if !parent.expect_operand{return Ok(None);}parent.children.push(root);parent.expect_operand=false;},
  "and"|"or"=>{if !push_leaf(frame,&mut nodes,&mut proofs,fields,bank,c,b,true)?{return Ok(None);}if frame.operator.as_ref().is_some_and(|op|op!=token){return Ok(None);}frame.operator=Some(token.clone());frame.expect_operand=true;},
  _=>{if !frame.expect_operand{return Ok(None);}frame.leaf.push(token.clone());}
 }}
 if frames.len()!=1||!push_leaf(frames.last_mut().unwrap(),&mut nodes,&mut proofs,fields,bank,c,b,strict)?{return Ok(None);}let Some(root)=close_boolean_frame(frames.pop().unwrap(),&mut nodes,b)?else{return Ok(None);};
 // In the legacy ungrouped phrase, leading negation plus a disjunction
 // is genuinely ambiguous: only an explicit group qualifies its scope.
 if w.first().is_some_and(|v|matches!(v.as_str(),"not"|"never"|"non"))&&matches!(nodes.get(root),Some(BooleanNode::Any(_)))&&!w.iter().any(|v|v=="("){return Ok(None);}
 let shape=nodes.iter().map(|n|match n{BooleanNode::Field(f,t)=>json!({"field":f,"truth":t}),BooleanNode::All(x)=>json!({"all":x}),BooleanNode::Any(x)=>json!({"any":x}),BooleanNode::Not(x)=>json!({"not":x})}).collect::<Vec<_>>();let proof=json!({"actualOriginalBooleanPredicateClauses":proofs,"actualOriginalBooleanExpressionDag":shape,"actualOriginalBooleanRoot":root,"actualOriginalGroupedSourceTokens":w,"actualAllOriginalDomainModifierTokensBound":proofs.iter().all(|p|p["actualAllOriginalLeafTokensBound"]==true),"actualNoDistributiveExpansionRequired":true});b.memory(&proof)?;Ok(Some((BooleanFormula{nodes,root},proof)))
}
fn formula_relation(role:&str,kind:&str,formula:&BooleanFormula,relations:&BTreeMap<String,Value>,declared:&mut BTreeMap<String,Value>,rules:&mut Vec<Value>,source:usize)->String{
 let field_relation=|field:&str,truth:bool|pred_name(&format!("{role}:{field}"),truth);let mut names:Vec<String>=Vec::new();
 for node in &formula.nodes{let (operator,children)=match node{BooleanNode::Field(field,truth)=>{names.push(field_relation(field,*truth));continue;},BooleanNode::All(ids)=>("all",ids.iter().map(|i|names[*i].clone()).collect::<Vec<_>>()),BooleanNode::Any(ids)=>("any",ids.iter().map(|i|names[*i].clone()).collect::<Vec<_>>()),BooleanNode::Not(id)=>("not",vec![names[*id].clone()])};
  let mut children=children;children.sort();children.dedup();let d=format!("source_domain_formula_{}",&hash(&json!([role,operator,children]).to_string())[..16]);
  if !relations.contains_key(&d)&&!declared.contains_key(&d){declared.insert(d.clone(),port(kind,1,false));match operator{
   "all"=>rules.push(rule(atom(&d,&["x"]),children.iter().map(|child|atom(child,&["x"])).collect(),vec![],source)),
   "any"=>for child in &children{rules.push(rule(atom(&d,&["x"]),vec![atom(child,&["x"])],vec![],source));},
   _=>{let identity=format!("source_identity_{}",&hash(role)[..16]);rules.push(rule(atom(&d,&["x"]),vec![atom(&identity,&["x"])],vec![atom(&children[0],&["x"])],source));}
  }}names.push(d);
 }names[formula.root].clone()
}
#[derive(Clone,Copy,PartialEq,Eq)]enum RelationQuantifier{All,Some,None,NotAll}
impl RelationQuantifier{fn name(self)->&'static str{match self{Self::All=>"all",Self::Some=>"some",Self::None=>"none",Self::NotAll=>"not-all"}}}
/// Compile the same four quantified relation meanings through a single
/// existential witness/counterexample synthesis. No requested result names,
/// entity labels, expected values, or application family select the rule.
fn relation_quantifier(words:&[String])->Option<(RelationQuantifier,Value)>{
 let mut readings=Vec::new();let mut i=0;
 while i<words.len(){let t=words[i].as_str();let next=words.get(i+1).map(String::as_str);
  let (q,n)=match(t,next){
   ("not",Some("all"|"every"|"each"))=>(Some(RelationQuantifier::NotAll),2),
   ("not",Some("any"))=>(Some(RelationQuantifier::None),2),
   ("not",Some("some"|"no"|"none"))=>return None,
   ("all"|"every"|"each",_)=>(Some(RelationQuantifier::All),1),
   ("some"|"any",_)=>(Some(RelationQuantifier::Some),1),
   ("no"|"none",_)=>(Some(RelationQuantifier::None),1),
   ("at",Some("least"))if words.get(i+2).is_some_and(|s|s=="one")=>(Some(RelationQuantifier::Some),3),
   _=>(None,1)
  };if let Some(q)=q{readings.push((q,i,i+n));}i+=n;
 }
 let [(meaning,a,z)]=readings.as_slice()else{return None;};
 Some((*meaning,json!({"actualOriginalQuantifierTokens":&words[*a..*z],"actualOriginalQuantifierTokenRange":[a,z],"actualScopedQuantifierNormalForm":meaning.name(),"actualOriginalQuantifierNotDerivedFromExpectedOutput":true})))
}
#[derive(Clone)]struct ReferencePort{field:String,relation:String,source_terms:Vec<String>,target:String,target_element:String,proof:Value}
fn reference_for<'a>(w:&[String],ports:&'a[ReferencePort])->Option<&'a ReferencePort>{
 let exact=ports.iter().filter(|p|contains_role(w,&p.field)).collect::<Vec<_>>();if exact.len()==1{return Some(exact[0]);}if !exact.is_empty(){return None;}
 let candidate=ports.iter().filter(|p|p.source_terms.iter().any(|t|contains_role(w,t))).collect::<Vec<_>>();if candidate.len()==1{return Some(candidate[0]);}if !candidate.is_empty(){return None;}let target=ports.iter().filter(|p|contains_role(w,&p.target)||contains_role(w,&p.target_element)).collect::<Vec<_>>();if target.len()==1{Some(target[0])}else{None}
}
#[derive(Clone,Copy)]enum AggregateOperator{Count,Sum}
impl AggregateOperator{fn name(self)->&'static str{match self{Self::Count=>"count",Self::Sum=>"sum"}}}
fn aggregate_operator(w:&[String])->Option<AggregateOperator>{
 let body=w.iter().skip(while_copula(w)?+1).collect::<Vec<_>>();
 let mut words=body.iter().map(|s|s.as_str()).filter(|w|*w!="the");
 match (words.next()?,words.next()){
  ("sum",Some("of"))|("total",Some("of"))=>Some(AggregateOperator::Sum),
  ("number",Some("of"))|("count",Some("of"))=>Some(AggregateOperator::Count),
  _=>None
 }
}
fn while_copula(w:&[String])->Option<usize>{w.iter().position(|v|matches!(v.as_str(),"is"|"are"))}
fn unique_values(values:Value,tag:&str)->Value{
 let item=format!("unique_item_{tag}");let acc=format!("unique_acc_{tag}");
 json!({"op":"fold","value":values,"initial":cn(json!([])),"itemName":item,"indexName":format!("unique_index_{tag}"),"accumulatorName":acc,
 "body":{"op":"if","condition":cmp("in",v(&item),v(&acc)),"then":v(&acc),"else":{"op":"concat","args":[v(&acc),{"op":"array","items":[v(&item)]}]}}})
}
fn membership_negation(w:&[String],named:&str)->Option<bool>{
 let i=w.iter().position(|x|x==named)?;
 if i==0{return None;}
 let bound=&w[i.saturating_sub(4)..i];
 // A selected original output relation can be reused as a predicate only
 // when the owner's clause actually connects membership to that relation.
 if !bound.iter().any(|t|matches!(t.as_str(),"member"|"members"|"belong"|"belongs"|"in"|"contained")){return None;}
 Some(bound.windows(2).any(|p|p[0]=="not"&&matches!(p[1].as_str(),"member"|"members"|"in"|"belong"|"belongs"|"contained")))
}
fn file(path:&str,source:String)->Value{json!({"path":path,"sha256":hash(&source),"source":source})}
fn json_file_cli(objective:&str)->Option<(String,String,Value)>{let toks=objective.split_whitespace().map(|x|x.trim_matches(|c|matches!(c,'`'|'"'|'\''|'.'|','|';'|':'))).collect::<Vec<_>>();for t in toks.windows(4){if t[0]!="python"&&t[0]!="python3"{continue;}if !t[1].ends_with(".py")||!t[2].ends_with(".json")||!t[3].ends_with(".json"){continue;}if t[1].contains('/')||t[1].contains('\\')||t[1].contains("..")||!t[1].chars().all(|c|c.is_ascii_alphanumeric()||matches!(c,'_'|'-'|'.')){continue;}let source=r#"import argparse, json, os, sys, tempfile
from system import run

def object_from_pairs(pairs):
    value={}
    for key,item in pairs:
        if key in value: raise ValueError('duplicate JSON object field: '+key)
        value[key]=item
    return value

def invalid_number(token):
    raise ValueError('nonfinite JSON value: '+token)

def main():
    p=argparse.ArgumentParser(); p.add_argument('input'); p.add_argument('output'); a=p.parse_args()
    temporary=None
    try:
        with open(a.input,encoding='utf-8') as f: data=json.load(f,object_pairs_hook=object_from_pairs,parse_constant=invalid_number)
        result=run(data)
        with tempfile.NamedTemporaryFile(mode='w',encoding='utf-8',dir=os.path.dirname(os.path.abspath(a.output)),delete=False) as f:
            temporary=f.name; json.dump(result,f,ensure_ascii=False,allow_nan=False); f.flush(); os.fsync(f.fileno())
        os.replace(temporary,a.output); temporary=None
        return 0
    except Exception as e:
        print(str(e),file=sys.stderr); return 1
    finally:
        if temporary is not None:
            try: os.unlink(temporary)
            except FileNotFoundError: pass
if __name__=='__main__': sys.exit(main())
"#;return Some((t[1].into(),source.into(),json!({"actualOriginalCommandTokens":t,"actualAtomicOutputPublicationAfterSuccessfulComputation":true})));}None}
/// The original collection gives each relation its identity and argument
/// types. Quantifier scope is compiled to rule conjunction/negation, and a
/// recursive relationship is compiled to a finite least fixed point.
/// No result label or instance-specific expected answer selects these rules.
pub(super) fn acquire(q:&Value,host:&HostPlan,objective:&str,root:&str,model:&Model,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let collections=model.proof["actualOriginalCollectionStructureHypotheses"].as_array().map(Vec::as_slice).unwrap_or(&[]);if collections.is_empty(){return Ok(None);}
 #[derive(Clone)]struct EntityDomain{role:String,element:String,id:String,id_shape:Value,kind:String,booleans:Vec<String>,fields:Value,evidence:Value}
 let mut domains=BTreeMap::<String,EntityDomain>::new();
 for collection in collections{
  let Some(role)=collection["actualOriginalCollectionRole"].as_str()else{return Ok(None);};let Some(shape)=model.public.get(role)else{return Ok(None);};let Some(fields)=shape["items"]["fields"].as_object()else{return Ok(None);};let evidence=&collection["actualTypeConstraintsFromOriginalComputation"];
  let identities=fields.iter().filter(|(k,_)|evidence[*k].as_array().into_iter().flatten().any(|e|e["actualOriginalUniqueIdentityQualifier"]==true)).collect::<Vec<_>>();let [(id,id_shape)]=identities.as_slice()else{return Ok(None);};let Some(kind)=id_shape["kind"].as_str().filter(|k|matches!(*k,"string"|"integer"))else{return Ok(None);};
  let booleans=fields.iter().filter(|(_,v)|v["kind"]=="boolean").map(|(k,_)|k.clone()).collect::<Vec<_>>();let entity=EntityDomain{role:role.to_owned(),element:collection["actualOriginalElementRole"].as_str().unwrap_or(role).to_owned(),id:(**id).clone(),id_shape:(**id_shape).clone(),kind:kind.to_owned(),booleans,fields:json!(fields),evidence:evidence.clone()};if domains.insert(role.to_owned(),entity).is_some(){return Ok(None);}
 }
 let mut ports_by_domain=BTreeMap::<String,Vec<ReferencePort>>::new();
 for domain in domains.values(){let mut ports=Vec::new();for (field,shape) in domain.fields.as_object().unwrap(){
  let proofs=domain.evidence[field].as_array().into_iter().flatten().filter(|e|e["actualReferenceTargetTypeDerivedFromOriginalDeclaration"]==true).collect::<Vec<_>>();
  if proofs.is_empty(){continue;}let identities=proofs.iter().map(|p|(p["actualOriginalReferenceTargetCollectionRole"].as_str().unwrap_or(&domain.role),p["actualOriginalReferencedUniqueIdentityRole"].as_str().unwrap_or(""))).collect::<BTreeSet<_>>();
  let identities=identities.into_iter().collect::<Vec<_>>();let [(target_role,target_id)]=identities.as_slice()else{return Ok(None);};let Some(target)=domains.get(*target_role)else{return Ok(None);};if target.id!=*target_id||shape["kind"]!="array"||shape["items"]!=target.id_shape{return Ok(None);}
  let proof=proofs[0];let source_terms=proof["actualOriginalReferenceMemberTokens"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|token|![&domain.role,&domain.element,&domain.id,&target.role,&target.element,&target.id].iter().any(|name|singular(token)==singular(name))).map(str::to_owned).collect();
  ports.push(ReferencePort{field:field.clone(),relation:format!("source_reference_{}",&hash(&format!("{}:{}",domain.role,field))[..16]),source_terms,target:target.role.clone(),target_element:target.element.clone(),proof:proof.clone()});
 }ports_by_domain.insert(domain.role.clone(),ports);}
 let relationship_count=ports_by_domain.values().map(Vec::len).sum::<usize>();if relationship_count==0{return Ok(None);}
 let domain_predicate=|table:&EntityDomain,field:&str,truth:bool|pred_name(&format!("{}:{}",table.role,field),truth);
 let clauses=super::super::repository_probe_objective::clause_spans(&host.core);let mut output_names=vec![];let mut output_span=None;
 for &(a,z) in &clauses{let text=host.core[a..z].trim();let low=text.to_lowercase();if !matches!(words(&low).first().map(String::as_str),Some("return"|"output"|"produce"|"emit")){continue;}let Some((_,tail))=low.split_once(" containing ").or_else(||low.split_once(" with "))else{continue;};let names=words(tail).into_iter().filter(|w|w!="and").collect::<Vec<_>>();if names.is_empty()||names.iter().any(|n|!n.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'))||names.iter().collect::<BTreeSet<_>>().len()!=names.len(){continue;}if output_span.is_some(){return Ok(None);}output_names=names;output_span=Some((a,z));}
 if output_names.is_empty(){return Ok(None);}
 let rows=|domain:&EntityDomain|json!({"op":"input","path":format!("/{}",esc(&domain.role))});
 let source_ids=|domain:&EntityDomain|map(rows(domain),"source_row",g(v("source_row"),&domain.id));
 let mut adapters=BTreeMap::new();let mut relations=BTreeMap::new();
 for domain in domains.values(){
  let ids=source_ids(domain);let unique_ids=json!({"op":"fold","value":ids.clone(),"initial":cn(json!([])),"itemName":"identity","indexName":"identity_index","accumulatorName":"identities","body":{"op":"if","condition":cmp("in",v("identity"),v("identities")),"then":v("identities"),"else":{"op":"concat","args":[v("identities"),{"op":"array","items":[v("identity")]}]}}});let valid_id=cmp("eq",len(ids.clone()),len(unique_ids));
  let identity_relation=format!("source_identity_{}",&hash(&domain.role)[..16]);if relations.insert(identity_relation.clone(),port(&domain.kind,1,true)).is_some(){return Ok(None);}adapters.insert(identity_relation,json!({"op":"assert","condition":valid_id,"code":"E_ORIGINAL_SOURCE_IDENTITY_OR_REFERENCE_INVALID","value":map(rows(domain),"source_row",rec([("entity".into(),g(v("source_row"),&domain.id))]))}));
  for source in &ports_by_domain[&domain.role]{let target=&domains[&source.target];let target_ids=source_ids(target);
   let edges=json!({"op":"fold","value":rows(domain),"initial":cn(json!([])),"itemName":"source_row","indexName":"source_row_index","accumulatorName":"edges","body":{"op":"concat","args":[v("edges"),map(g(v("source_row"),&source.field),"source_ref",rec([("entity".into(),g(v("source_row"),&domain.id)),("related".into(),v("source_ref"))]))]}});
   let bad_ref=filter(edges.clone(),"edge",json!({"op":"not","value":cmp("in",g(v("edge"),"related"),target_ids)}));let edge_checked=json!({"op":"assert","condition":cmp("eq",len(bad_ref),cn(json!(0))),"code":"E_ORIGINAL_SOURCE_IDENTITY_OR_REFERENCE_INVALID","value":edges});adapters.insert(source.relation.clone(),edge_checked);if relations.insert(source.relation.clone(),json!({"fields":[["entity",domain.kind],["related",target.kind]],"input":true})).is_some(){return Ok(None);}
  }
  for field in &domain.booleans{for truth in [false,true]{let n=domain_predicate(domain,field,truth);if relations.insert(n.clone(),port(&domain.kind,1,true)).is_some(){return Ok(None);}adapters.insert(n,map(filter(rows(domain),"source_row",cmp("eq",g(v("source_row"),field),cn(json!(truth)))),"source_row",rec([("entity".into(),g(v("source_row"),&domain.id))])));}}
 }
 let mut rules=vec![];let mut domain_by_output=BTreeMap::<String,String>::new();let mut entity_by_output=BTreeMap::<String,String>::new();let mut output_identity_shapes=BTreeMap::<String,Value>::new();let mut derivations=vec![];let mut bank=Bank::new(b.memory_limit()/4);let mut consumed=BTreeSet::new();
 // Named clauses are collected from source, then resolved as a dependency
 // graph. An earlier declaration need not appear before its consumer.
 let mut pending=Vec::<(String,usize,usize,String)>::new();
 let mut aggregate_pending=BTreeMap::<String,(usize,usize,String,AggregateOperator)>::new();
 let mut declared=BTreeSet::new();
 for &(a,z) in &clauses{
  let text=host.core[a..z].trim().to_lowercase();
  for (i,name) in output_names.iter().enumerate(){
   if !text.starts_with(&format!("{name} ")){continue;}
   let rest=&text[name.len()..];
   if !rest.contains(" are ")&&!rest.starts_with(" is "){continue;}
   let derived=format!("derived_{i}");if !declared.insert(derived.clone()){return Ok(None);}
   if let Some(op)=aggregate_operator(&words(&text)){aggregate_pending.insert(derived,(a,z,text.clone(),op));}
   else{pending.push((derived,a,z,text.clone()));}
   break;
  }
 }
 if declared.len()!=output_names.len()||pending.is_empty(){return Ok(None);}
 while !pending.is_empty(){let mut next=vec![];let mut progress=false;for (name,a,z,text) in pending{let w=boolean_words(&text);let Some(copula)=w.iter().position(|v|matches!(v.as_str(),"is"|"are"))else{next.push((name,a,z,text));continue;};let stop=w.iter().skip(copula+1).position(|v|matches!(v.as_str(),"whose"|"that")).map(|i|copula+1+i).unwrap_or(w.len());let domain_words=&w[copula+1..stop];let selected=domains.values().filter(|e|contains_role(domain_words,&e.role)||contains_role(domain_words,&e.element)).collect::<Vec<_>>();let entity=match selected.as_slice(){[one]=>*one,[] if domains.len()==1=>domains.values().next().unwrap(),_=>{next.push((name,a,z,text));continue;}};let ports=&ports_by_domain[&entity.role];let kind=entity.kind.as_str();let near_identity=domain_words.iter().position(|v|singular(v)==singular(&entity.role)||singular(v)==singular(&entity.element)).filter(|i|*i>0).map(|i|&domain_words[..i]);let Some((formula,grounding))=predicate_formula(near_identity.unwrap_or(domain_words),&entity.booleans,&mut bank,c,b)?else{next.push((name,a,z,text));continue;};let mut additions=vec![];let mut new_relations=BTreeMap::new();
 let domain=formula_relation(&entity.role,kind,&formula,&relations,&mut new_relations,&mut additions,a);let referenced=reference_for(&w,ports);
 if let Some(i)=w.iter().position(|v|v=="whose") {let rest=&w[i+1..];let Some(source)=reference_for(rest,ports)else{next.push((name,a,z,text));continue;};let Some((quantifier,quantifier_proof))=relation_quantifier(rest)else{next.push((name,a,z,text));continue;};let target_entity=&domains[&source.target];
    let named=output_names.iter().enumerate().filter(|(_,out)|rest.iter().any(|token|token==*out)).collect::<Vec<_>>();
    let (other,condition_negated,other_grounding)=match named.as_slice(){
     [(i,out)]=>{
       let derived=format!("derived_{i}");let Some(domain)=entity_by_output.get(&derived)else{next.push((name,a,z,text));continue;};
       if domain!=&source.target{next.push((name,a,z,text));continue;}
       let Some(negative)=membership_negation(rest,out)else{next.push((name,a,z,text));continue;};
       (derived,negative,json!({"actualOriginalNamedPredicateOutput":out,"actualOriginalDerivedPredicateDomain":domain,"actualMembershipNegation":negative,"actualSourceOriginalMembershipClause":text}))
     }
     []=>{
       let Some((target_formula,grounding))=predicate_formula(rest.iter().position(|v|matches!(v.as_str(),"is"|"are")).map(|i|&rest[i+1..]).unwrap_or(rest),&target_entity.booleans,&mut bank,c,b)?else{next.push((name,a,z,text));continue;};
       (formula_relation(&target_entity.role,&target_entity.kind,&target_formula,&relations,&mut new_relations,&mut additions,a),false,grounding)
     }
     _=>{next.push((name,a,z,text));continue;}
    };
    let witness=format!("{name}_quantified_witness");new_relations.insert(witness.clone(),port(kind,1,false));let edge=atom(&source.relation,&["x","y"]);let target=atom(&other,&["y"]);let counterexample=matches!(quantifier,RelationQuantifier::All|RelationQuantifier::NotAll);let requires_witness=matches!(quantifier,RelationQuantifier::Some|RelationQuantifier::NotAll);
    let negative_witness=condition_negated^counterexample;
    additions.push(rule(atom(&witness,&["x"]),if negative_witness{vec![edge.clone()]}else{vec![edge,target.clone()]},if negative_witness{vec![target]}else{vec![]},a));let domain_atom=atom(&domain,&["x"]);let witness_atom=atom(&witness,&["x"]);additions.push(rule(atom(&name,&["x"]),if requires_witness{vec![domain_atom,witness_atom.clone()]}else{vec![domain_atom]},if requires_witness{vec![]}else{vec![witness_atom]},a));
    derivations.push(json!({"actualQuantifier":quantifier.name(),"actualOriginalQuantifierProof":quantifier_proof,"actualSourcePredicateGrounding":other_grounding,"actualOriginalReferenceField":source.field,"actualOriginalReferenceDeclaration":source.proof,"actualNativeQuantifiedWitnessRelation":witness,"actualCounterexampleRatherThanSatisfyingWitness":counterexample,"actualEmptyReferenceSemantics":if requires_witness{"false"}else{"true"}}));
 }else if w.windows(2).any(|p|p[0]=="every"&&p[1]=="other"){let alternatives=domain_by_output.iter().filter(|(_,d)|*d==&domain).map(|(n,_)|n.clone()).collect::<Vec<_>>();if alternatives.len()!=1{next.push((name,a,z,text));continue;}additions.push(rule(atom(&name,&["x"]),vec![atom(&domain,&["x"])],vec![atom(&alternatives[0],&["x"])],a));
 }else if referenced.is_some()&&w.iter().any(|v|v=="cycle"||v=="cycles")&&w.iter().any(|v|v=="belongs"||v=="member"){let source=referenced.unwrap();if source.target!=entity.role{next.push((name,a,z,text));continue;}let restricted=format!("{name}_eligible_edges");let reach=format!("{name}_reachability");new_relations.insert(restricted.clone(),port(kind,2,false));new_relations.insert(reach.clone(),port(kind,2,false));additions.push(rule(atom(&restricted,&["x","y"]),vec![atom(&source.relation,&["x","y"]),atom(&domain,&["x"]),atom(&domain,&["y"])],vec![],a));additions.push(rule(atom(&reach,&["x","y"]),vec![atom(&restricted,&["x","y"])],vec![],a));additions.push(rule(atom(&reach,&["x","z"]),vec![atom(&reach,&["x","y"]),atom(&restricted,&["y","z"])],vec![],a));additions.push(rule(atom(&name,&["x"]),vec![atom(&reach,&["x","x"])],vec![],a));
 }else if grounding["actualAllOriginalDomainModifierTokensBound"]==true&&stop==w.len()&&referenced.is_none()&&w.iter().filter(|v|singular(v)==singular(&entity.role)||singular(v)==singular(&entity.element)).count()==1{
  // Restrict this direct projection to the explicitly bound nominal
  // description: an unsupported post-nominal clause must remain unresolved.
  let Some(noun)=w.iter().rposition(|v|singular(v)==singular(&entity.role)||singular(v)==singular(&entity.element))else{next.push((name,a,z,text));continue;};
  if noun+1!=w.len(){next.push((name,a,z,text));continue;}
  additions.push(rule(atom(&name,&["x"]),vec![atom(&domain,&["x"])],vec![],a));
 }else{next.push((name,a,z,text));continue;}
 new_relations.insert(name.clone(),port(kind,1,false));relations.extend(new_relations);rules.extend(additions);domain_by_output.insert(name.clone(),domain);entity_by_output.insert(name.clone(),entity.role.clone());output_identity_shapes.insert(name.clone(),entity.id_shape.clone());derivations.push(json!({"actualOriginalOutputRelation":name,"actualSourceClauseSpan":host.span((a,z)),"actualSourceClause":text,"actualPredicateGrounding":grounding}));consumed.insert((a,z));progress=true;}
 if !progress{return Ok(None);}pending=next;}
 derivations.push(json!({"actualOriginalDistinctReferenceRelations":ports_by_domain.iter().flat_map(|(domain,ports)|ports.iter().map(move |p|json!({"sourceEntityCollection":domain,"targetEntityCollection":p.target,"field":p.field,"relation":p.relation,"originalDeclaration":p.proof}))).collect::<Vec<_>>(),"actualOriginalRelationshipIdentityNotCollapsedByValueType":true}));
 // The relation solver returns named identity sets. A second native
 // typed computation may consume those sets and actual source values.
 // It is compiled into the same original program, not a host template.
 let returns=(0..output_names.len()).map(|i|format!("derived_{i}")).filter(|n|entity_by_output.contains_key(n)).collect::<Vec<_>>();
 let semantics=json!({"relations":relations,"rules":rules,"strata":{},"returns":returns});
 let relation_ids=|name:&str|map(g(v("original_source_relation_results"),name),"result_row",g(v("result_row"),"entity"));
 let mut projections=BTreeMap::<String,Value>::new();let mut shapes=BTreeMap::<String,Value>::new();let mut public_derivations=Vec::new();
 for(i,label)in output_names.iter().enumerate(){
  let derived=format!("derived_{i}");
  if let Some(shape)=output_identity_shapes.get(&derived){
   projections.insert(label.clone(),relation_ids(&derived));shapes.insert(label.clone(),json!({"kind":"array","items":shape}));
   public_derivations.push(json!({"name":label,"actualNativeDerivedRelation":derived,"actualRelationalRulesFromOriginalObjective":true}));continue;
  }
  let Some((a,z,text,operator))=aggregate_pending.get(&derived)else{return Ok(None);};let w=words(text);let start=while_copula(&w).unwrap_or(0)+1;let body=&w[start..];
  let referenced=output_names.iter().enumerate().filter(|(ix,n)|*ix!=i&&body.iter().any(|t|t==*n)).collect::<Vec<_>>();
  let (mut current,mut ids,start_evidence)=match referenced.as_slice(){
   [(ix,original)]=>{let set=format!("derived_{ix}");let Some(domain)=entity_by_output.get(&set)else{return Ok(None);};(domain.clone(),relation_ids(&set),json!({"actualStartingNamedRelation":original,"actualNativeRelation":set}))}
   []=>{let candidates=domains.values().filter(|d|contains_role(body,&d.role)||contains_role(body,&d.element)).collect::<Vec<_>>();let [d]=candidates.as_slice()else{return Ok(None);};(d.role.clone(),source_ids(d),json!({"actualStartingOriginalCollection":d.role}))}
   _=>return Ok(None)
  };
  let mut distinct=body.iter().any(|w|matches!(w.as_str(),"distinct"|"unique"));
  let mut chain=Vec::new();let mut inferred_direction=Value::Null;let mut qualifier=Value::Null;
  let mut path:Vec<String>=if let Some(at)=body.iter().position(|v|v=="through"){
   let explicit=body[at+1..].iter().filter(|x|!matches!(x.as_str(),"and"|"then"|"through")).cloned().collect::<Vec<_>>();if explicit.is_empty(){return Ok(None);}explicit
  }else{Vec::new()};
  // Ordinary inverse surface wording names a target collection and the
  // source relation's agent rather than its implementation field. The
  // exact unique declared reference determines the directed field path.
  if path.is_empty(){if let Some(at)=body.windows(2).position(|w|matches!(w[0].as_str(),"referenced"|"linked"|"selected")&&w[1]=="by"){
   let target_terms=&body[..at];let agent_terms=&body[at+2..];
   let source_named=referenced.as_slice().first().is_some_and(|(_,label)|agent_terms.iter().any(|w|w==*label));
   if source_named{let candidates=ports_by_domain[&current].iter().filter(|p|domains.get(&p.target).is_some_and(|d|contains_role(target_terms,&d.role)||contains_role(target_terms,&d.element))).collect::<Vec<_>>();
    let [port]=candidates.as_slice()else{return Ok(None);};path.push(port.field.clone());inferred_direction=json!({"actualOriginalInverseReferenceRoleWording":body[at..].join(" "),"actualDeclaredReferenceDirectionFrom":current,"actualDeclaredReferenceDirectionTo":port.target,"actualUniqueOriginalReferenceField":port.field,"actualNoNewReferenceRelationInvented":true});
   }else{return Ok(None);}
  }}
  if !path.is_empty()&&!distinct{
   // A following separately delimited uniqueness clause can modify the
   // immediately preceding aggregate. Bind it only to the uniquely
   // determined terminal entity and retain its exact source span.
   let mut terminal=current.clone();let mut valid=true;for field in &path{let candidates=ports_by_domain.get(&terminal).into_iter().flatten().filter(|p|singular(&p.field)==singular(field)).collect::<Vec<_>>();if let [p]=candidates.as_slice(){terminal=p.target.clone();}else{valid=false;break;}}
   if valid{if let Some((qa,qz))=clauses.iter().find(|(qa,_)|*qa>=*z).copied(){let source=&host.core[qa..qz];let qwords=words(source);let domain=&domains[&terminal];let dedicated=qwords.first().is_some_and(|v|matches!(v.as_str(),"count"|"include"|"sum"|"use"|"consider"))&&qwords.iter().any(|v|matches!(v.as_str(),"once"|"distinct"|"unique"))&&qwords.iter().any(|v|matches!(v.as_str(),"each"|"every"))&&qwords.iter().any(|v|matches!(v.as_str(),"once"|"only"))&&(contains_role(&qwords,&domain.role)||contains_role(&qwords,&domain.element))&&output_names.iter().all(|n|!qwords.contains(n));
    if dedicated{distinct=true;qualifier=json!({"actualOriginalAggregateIdentityQualifierSpan":host.span((qa,qz)),"actualOriginalAggregateIdentityQualifierText":source,"actualBoundTerminalIdentityDomain":terminal,"actualAdjacentAggregateBinding":true});consumed.insert((qa,qz));}
   }}
  }
  if !path.is_empty(){
   // The independently expressed distinct identity requirement determines
   // the set semantics; a reference join cannot silently multiply values.
   if !distinct{return Ok(None);}
   for (depth,role) in path.iter().enumerate(){
    let Some(domain)=domains.get(&current)else{return Ok(None);};let candidates=ports_by_domain[&current].iter().filter(|p|singular(&p.field)==singular(role)).collect::<Vec<_>>();
    let [port]=candidates.as_slice()else{return Ok(None);};
    let item=format!("aggregate_source_{i}_{depth}");let member=format!("aggregate_member_{i}_{depth}");let acc=format!("aggregate_edges_{i}_{depth}");
    let selected=filter(rows(domain),&item,cmp("in",g(v(&item),&domain.id),ids));
    let edges=json!({"op":"fold","value":selected,"initial":cn(json!([])),"itemName":member,"indexName":format!("aggregate_edge_index_{i}_{depth}"),"accumulatorName":acc,"body":{"op":"concat","args":[v(&acc),g(v(&member),&port.field)]}});
    ids=unique_values(edges,&format!("{i}_{depth}"));chain.push(json!({"actualSourceDomain":current,"actualOriginalReferenceField":port.field,"actualTargetDomain":port.target,"actualOriginalReferenceDeclaration":port.proof}));current=port.target.clone();
   }
  }
  let (projection,shape,value_evidence)=match operator{
   AggregateOperator::Count=>(len(ids),json!({"kind":"integer"}),json!({"actualOperation":"native-identity-set-cardinality"})),
   AggregateOperator::Sum=>{
    let Some(domain)=domains.get(&current)else{return Ok(None);};
    let fields=domain.fields.as_object().unwrap().iter().filter(|(name,shape)|matches!(shape["kind"].as_str(),Some("integer"|"number"|"real"))&&contains_role(body,name)).collect::<Vec<_>>();
    let [(field,shape)]=fields.as_slice()else{return Ok(None);};let integer=shape["kind"]=="integer";
    let item=format!("aggregate_value_record_{i}");let sum=format!("aggregate_sum_{i}");let selected=filter(rows(domain),&item,cmp("in",g(v(&item),&domain.id),ids));
    let value=json!({"op":"fold","value":selected,"initial":cn(if integer{json!(0)}else{json!(0.0)}),"itemName":item,"indexName":format!("aggregate_value_index_{i}"),"accumulatorName":sum,"body":{"op":if integer{"integer"}else{"arithmetic"},"operator":"add","args":[v(&sum),g(v(&item),field)]}});
    (value,json!({"kind":if integer{"integer"}else{"number"}}),json!({"actualOperation":"native-additive-reduction","actualOriginalNumericValueField":field,"actualOriginalNumericFieldShape":shape}))
   }
  };
  let evidence=json!({"actualOriginalAggregateOperator":operator.name(),"actualOriginalClauseSpan":host.span((*a,*z)),"actualOriginalClause":text,"actualOriginalStartingIdentitySource":start_evidence,"actualOriginalDirectedReferenceComposition":chain,"actualOriginalDirectedReferenceInference":inferred_direction,"actualOriginalSeparateAggregateIdentityQualifier":qualifier,"actualDistinctTerminalIdentityPreserved":distinct,"actualFinalEntityDomain":current,"actualOriginalAggregateValueBinding":value_evidence,"actualNativeComputedExpression":projection,"actualNoExpectedOutputValueSupplied":true});
  public_derivations.push(json!({"name":label,"actualNativeDerivedAggregate":evidence}));derivations.push(evidence);projections.insert(label.clone(),projection);shapes.insert(label.clone(),shape);consumed.insert((*a,*z));
 }
 let output=rec(projections);
 let constructed=super::super::relational_fixed_point_invention::compile_source_bound_rules(&semantics,&adapters,&output,b,c)?;
 let p=&constructed["program"];let input_shape=json!({"kind":"record","fields":model.public,"additional":false});let output_shape=json!({"kind":"record","fields":shapes,"additional":false});
 let local_file_cli=json_file_cli(objective);let sort_requested=words(objective).iter().any(|w|w=="sorted");let explicit_target=q["targetLanguage"].as_str().and_then(super::super::source_backends::canonical);if q["targetLanguage"].is_string()&&explicit_target.is_none(){return Ok(None);}
 let (mut files,target,backend_complete)=if local_file_cli.is_some(){if explicit_target.is_some_and(|s|s!="python"){return Ok(None);}let files=super::super::repository_system_invention::package_ordinary_python_project("from source_program import solve\n",&input_shape,&output_shape,objective)?;(files,json!({"selectedLanguage":"python","actualOriginalFileCommandTarget":true}),true)}else{
   super::super::repository_system_invention::package_invented_algorithm(p,&input_shape,&output_shape,objective,&[])?
 };
 if files.is_empty(){return Ok(None);}if explicit_target.is_some_and(|language|target["selectedLanguage"]!=language){return Ok(None);}
 // The inferred native relation graph is independent of the host. A file
 // command is merely one optional presentation of its typed results. For
 // Python, every authorized host entry (CLI or local application) uses
 // the same actual source program and requested ordering, not two solvers.
 let mut ordering_supported=!sort_requested;let mut cli_evidence=Value::Null;
 if target["selectedLanguage"]=="python"{
   let emitted=super::super::source_backends::emit(&json!({"program":p,"language":"python"}))?;if emitted["pythonInputAbi"]!="exact complete native input value"{return Ok(None);}let mut source=nonempty(&emitted["generatedFiles"][0],"source")?.to_owned();
   if sort_requested{if !source.contains("def solve(argument):"){return Ok(None);}source=source.replacen("def solve(argument):","def _relation_result(argument):",1);source.push_str("\n\ndef solve(argument):\n    result=_relation_result(argument)\n    return {name: sorted(values) if isinstance(values, list) else values for name, values in result.items()}\n");ordering_supported=true;}
   for (path,text) in [("source_program.py",source),("engine.py","from source_program import solve\n".to_owned())]{let replacement=file(path,text);if let Some(row)=files.iter_mut().find(|r|r["path"]==path){*row=replacement}else{files.push(replacement);}}
   if let Some((path,source,evidence))=local_file_cli{if files.iter().any(|r|r["path"]==path){return Ok(None);}files.push(file(&path,source));cli_evidence=evidence; if let Some(row)=files.iter_mut().find(|r|r["path"]=="README.md"){if let Some(usage)=cli_evidence["actualOriginalCommandTokens"].as_array(){let command=usage.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");let readme=format!("{}\n\nRequested file invocation: `{}`\nThe output path is replaced only after successful validation and computation.\n",row["source"].as_str().unwrap_or(""),command);*row=file("README.md",readme);}}}
 }
 let graph=public_derivations;let host_candidate=super::application_computation_project::integrate(host,objective,&mut files,&target,&input_shape,&output_shape,p,&json!(graph))?;
 let unreviewed=clauses.iter().filter(|s|!consumed.contains(s)&&Some(**s)!=output_span&&!model.consumed.iter().any(|(a,z)|*a<=s.0&&s.1<=*z)).map(|(a,z)|json!({"actualOriginalSpan":host.span((*a,*z)),"actualOriginalUnreviewedClause":&host.core[*a..*z]})).collect::<Vec<_>>();
 let out=json!({"schema":"asterion.control.original-invented-typed-project/1","state":"native-original-relational-source-candidate","originalObjective":objective,"sourceRoot":root,"actualOriginalDataModel":model.proof,"actualOriginalRelationalConstruction":constructed,"actualOriginalSourceRuleDerivations":derivations,"actualOriginalPackageBoundary":cli_evidence,"actualOriginalSourceComputationApplication":host_candidate,"targetLanguageSelection":target,"actualTargetBackendPackageGenerated":backend_complete,"actualOriginalOrderingRequested":sort_requested,"actualRequestedBackendOrderingConstructed":ordering_supported,"derivedPublicInputInterface":input_shape,"derivedPublicOutputInterface":output_shape,"program":p,"generatedFiles":files,"actualRemainingOriginalUnreviewedObligations":unreviewed,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"completeTargetSourcePackage":false,"actualHostCompilationEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"receipt":b.receipt()});b.memory(&out)?;Ok(Some(out))
}

pub(super) fn requires_generalized(host:&HostPlan,model:&Model)->bool{
 let spans=super::super::repository_probe_objective::clause_spans(&host.core);
 let names=spans.iter().filter_map(|(a,z)|{let original=host.core[*a..*z].trim().to_lowercase();let first=words(&original).first()?.clone();if !matches!(first.as_str(),"return"|"output"|"produce"|"emit"){return None;}original.split_once(" containing ").or_else(||original.split_once(" with ")).map(|(_,tail)|words(tail))}).flatten().filter(|v|v!="and").collect::<BTreeSet<_>>();
 if spans.iter().any(|(a,z)|{
  let w=boolean_words(&host.core[*a..*z]);if !w.first().is_some_and(|v|names.contains(v)){return false;}if aggregate_operator(&w).is_some(){return true;}
  if let Some(i)=while_copula(&w){let description=&w[i+1..];if description.iter().any(|x|matches!(x.as_str(),"and"|"or"|"("| ")"))||description.windows(2).any(|p|matches!(p[0].as_str(),"member"|"members")&&p[1]=="of"){return true;}}
  false
 }){return true;}
 let rows=model.proof["actualOriginalCollectionStructureHypotheses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 if rows.len()!=1{return true;}
 let refs=rows[0]["actualTypeConstraintsFromOriginalComputation"].as_object().into_iter().flatten().filter(|(_,r)|r.as_array().into_iter().flatten().any(|e|e["actualReferenceTargetTypeDerivedFromOriginalDeclaration"]==true)).count();
 if refs!=1{return true;}
 super::super::repository_probe_objective::clause_spans(&host.core).into_iter().any(|(a,z)|{let w=words(&host.core[a..z]);w.iter().position(|v|v=="whose").is_some_and(|i|relation_quantifier(&w[i+1..]).is_none_or(|(q,_)|q!=RelationQuantifier::All))})
}
