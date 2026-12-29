//! Measured semantic-scope realization. Render each distinct native leaf
//! using the existing source grammar once, then construct the whole
//! original operator tree with acquired connectives when grammar replay
//! establishes it. Otherwise retain all source scopes using an expressly
//! logical description, not a purported complete natural translation.
use super::*;
use super::super::meaning_response::surface_cache;
use super::super::multilingual_discourse::{self,Relation,TreeNode};

enum Node<'a>{
 Leaf{atom:Atom,evidence:&'a Value,negated_origin:bool},
 Original{surface:&'a str,kind:&'static str},
 All(Vec<usize>),Any(Vec<usize>),Given{guard:usize,then:usize},Not(usize),
 Unresolved{children:Vec<usize>,operator:&'a Value}
}
struct Plan<'a>{nodes:Vec<Node<'a>>,root:usize,work:u64}
enum Task<'a>{Enter(&'a Expr),Finish(&'a Expr,usize)}
pub(super) struct Rendered{pub text:Option<String>,pub work:u64,pub proof:Value,pub complete:bool}
fn push<'a>(nodes:&mut Vec<Node<'a>>,finished:&mut Vec<usize>,node:Node<'a>){finished.push(nodes.len());nodes.push(node);}
fn plan<'a>(expr:&'a Expr,limit:u64,memory:u64,c:&AtomicBool,consumed:&mut u64)->Result<Option<Plan<'a>>,String>{
 let mut agenda=vec![Task::Enter(expr)];let mut nodes=vec![];let mut finished=vec![];let mut used=0u64;let mut extent=0u64;
 while let Some(task)=agenda.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source-scope realization plan".into());}if used>=limit||extent>memory/8{return Ok(None);}used+=1;*consumed=used;extent=extent.saturating_add(160);
  match task{
   Task::Enter(e)=>match e{
    Expr::Ground{atoms,evidence}=>{
     if atoms.is_empty(){return Ok(None);}let mut group=vec![];
     for atom in atoms{used=used.saturating_add(1);*consumed=used.min(limit);extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(atom)?.saturating_mul(4));if used>limit||extent>memory/8{return Ok(None);}group.push(nodes.len());nodes.push(Node::Leaf{atom:atom.clone(),evidence,negated_origin:false});}
     if group.len()==1{finished.push(group[0]);}else{push(&mut nodes,&mut finished,Node::All(group));}
    },
    Expr::Quantified{source_surface,..}=>push(&mut nodes,&mut finished,Node::Original{surface:source_surface,kind:"original-native-quantified-source"}),
    Expr::Event{source_surface,..}=>push(&mut nodes,&mut finished,Node::Original{surface:source_surface,kind:"original-native-event-source"}),
    Expr::BindingQuery{source_surface,..}=>push(&mut nodes,&mut finished,Node::Original{surface:source_surface,kind:"original-native-binding-query-source"}),
    Expr::All{children,..}|Expr::Any{children,..}|Expr::Unresolved{children,..}=>{
     if children.is_empty(){return Ok(None);}extent=extent.saturating_add(children.len()as u64*40);if extent>memory/8{return Ok(None);}
     agenda.push(Task::Finish(e,children.len()));agenda.extend(children.iter().rev().map(Task::Enter));
    },
    Expr::Given{guard,then,..}=>{agenda.push(Task::Finish(e,2));agenda.push(Task::Enter(then));agenda.push(Task::Enter(guard));},
    Expr::Not{child,..}=>{
     // Negating one native ground atom is its explicit opposite, not
     // a world observation or a closed-world inference. Multi-clause
     // negation retains its complete original operator boundary.
     if let Expr::Ground{atoms,evidence}=child.as_ref(){if let [atom]=atoms.as_slice(){extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(atom)?.saturating_mul(4));if extent>memory/8{return Ok(None);}push(&mut nodes,&mut finished,Node::Leaf{atom:atom.opposite(),evidence,negated_origin:true});continue;}}
     agenda.push(Task::Finish(e,1));agenda.push(Task::Enter(child));
    }
   },
   Task::Finish(e,count)=>{
    if finished.len()<count{return Err("E_INTEGRITY: original semantic scope realization order".into());}
    let children=finished.split_off(finished.len()-count);let node=match e{
     Expr::All{..}=>Node::All(children),Expr::Any{..}=>Node::Any(children),Expr::Given{..} if count==2=>Node::Given{guard:children[0],then:children[1]},
     Expr::Not{..} if count==1=>Node::Not(children[0]),Expr::Unresolved{source_operator,..}=>Node::Unresolved{children,operator:source_operator},
     _=>return Err("E_INTEGRITY: original semantic scope realization node".into()),
    };push(&mut nodes,&mut finished,node);
   }
  }
 }
 if finished.len()!=1||nodes.is_empty(){return Ok(None);}Ok(Some(Plan{nodes,root:finished[0],work:used}))
}
struct Leaf{native:Option<Value>,text:String,proof:Value,complete:bool}
fn trim(text:&str)->String{text.trim().trim_end_matches(['.','!','?','。','！','？']).to_owned()}
fn leaves(s:&Interaction,p:&Plan<'_>,grant:&Value,c:&AtomicBool,work:u64)->Result<(BTreeMap<usize,Leaf>,u64),String>{
 let distinct=p.nodes.iter().filter_map(|n|if let Node::Leaf{atom,..}=n{Some(atom.key())}else{None}).collect::<BTreeSet<_>>().len();let mut cache=surface_cache::Cache::new(grant,work,distinct);let mut out=BTreeMap::new();
 for(index,node)in p.nodes.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original scope leaf surfaces".into());}
  match node{
   Node::Leaf{atom,evidence,negated_origin}=>{
    let result=cache.exact(s,atom,c)?;let mut text=trim(&result.text);let mut original=Value::Null;
    let mut native=result.native;
    // A native replay used under a logical or hypothetical operator must
    // describe the exact operand, not substitute a different proposition.
    if native.as_ref().is_some_and(|row|row["meaning"]["atoms"]!=json!([atom])||row["actualSourceLanguageFallback"]==true||row["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true){native=None;text=surface_cache::structural(s,atom);}
    if native.is_none()&&atom.predicate=="source_scoped_predication"&&!*negated_origin&&evidence["actualOriginalScopedClauseLanguage"]==s.language{
     if let Some(raw)=evidence["actualOriginalScopedClauseSurface"].as_str().filter(|v|!v.trim().is_empty()){text=trim(raw);original=json!({"actualExactOriginalSourceScopeSurface":raw,"actualOriginalScopeLanguage":s.language,"actualSourceAttributedSurfaceNotGeneratedGrammar":true});}
    }
    let complete=!text.is_empty();out.insert(index,Leaf{native:native.clone(),text:text.clone(),proof:json!({"actualOriginalScopeLeafIndex":index,"actualExactSemanticOperand":atom,"actualOriginalLogicalNegationOfSingleOperand":negated_origin,"actualNativeSurface":native,"actualOriginalSourceScopeSurface":original,"actualAttributedLanguageSurface":result.attributed_source,"actualNativeGrammarDeferred":result.deferred,"actualExplicitSemanticFallback":native.is_none()&&original.is_null()&&result.attributed_source.is_none(),"actualLeafText":text,"actualCompleteLeafPresentation":complete,"worldFactsAsserted":false}),complete});
   },
   Node::Original{surface,kind}=>{let text=trim(surface);let complete=!text.is_empty();out.insert(index,Leaf{native:None,text:text.clone(),proof:json!({"actualOriginalScopeLeafIndex":index,"actualOriginalTypedSourceScope":kind,"actualExactOriginalSourceScopeSurface":surface,"actualLeafText":text,"actualSourceAttributedSurfaceNotGeneratedGrammar":true,"actualCompleteLeafPresentation":complete}),complete});},
   _=>{}
  }
 }Ok((out,cache.work_used()))
}
/// Project the actual admitted logical tree, not a flattened atom list.
/// Each leaf occurrence has a separate index even if its native
/// surface was reused from the same semantic proof cache.
fn native_tree<'a>(p:&Plan<'_>,leaf:&'a BTreeMap<usize,Leaf>)->Option<(Vec<&'a Value>,Vec<TreeNode>)>{
 let mut rows=vec![];let mut tree=vec![];let mut roots=BTreeMap::<usize,usize>::new();
 for(index,node)in p.nodes.iter().enumerate(){
  let candidate=match node{
   Node::Leaf{..}=>{let native=leaf.get(&index)?.native.as_ref()?;let claim=rows.len();rows.push(native);let slot=tree.len();tree.push(TreeNode::Leaf(claim));slot},
   Node::All(children)|Node::Any(children)=>{
    let mut child=children.iter().map(|id|roots.get(id).copied()).collect::<Option<Vec<_>>>()?.into_iter();let mut root=child.next()?;let relation=if matches!(node,Node::All(_)){Relation::All}else{Relation::Any};
    for dependent in child{let slot=tree.len();tree.push(TreeNode::Link{root,dependent,relation});root=slot;}root
   },
   Node::Given{guard,then}=>{let slot=tree.len();tree.push(TreeNode::Link{root:*roots.get(then)?,dependent:*roots.get(guard)?,relation:Relation::Conditional});slot},
   _=>return None,
  };roots.insert(index,candidate);
 }
 (roots.get(&p.root).copied()==tree.len().checked_sub(1)).then_some((rows,tree))
}
enum Emit{Node(usize),Text(String)}
fn qualified_fallback(s:&Interaction,p:&Plan<'_>,leaf:&BTreeMap<usize,Leaf>,memory:u64,c:&AtomicBool)->Result<(Option<String>,bool),String>{
 let mut out=String::new();let mut pending=vec![Emit::Node(p.root)];let mut complete=true;let budget=memory/8;
 while let Some(event)=pending.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: explicit original scope surface".into());}
  match event{
   Emit::Text(text)=>out.push_str(&text),
   Emit::Node(id)=>{
    if let Some(row)=leaf.get(&id){if !row.complete{complete=false;out.push_str(match s.language.as_str(){"fr"=>"[proposition non encore exprimée]","de"=>"[Aussage noch nicht vollständig formuliert]","ja"=>"［未表現の命題］",_=>"[original clause not yet expressed]"});}else{out.push_str(&row.text);}if out.len()as u64+pending.len()as u64*64>budget{return Ok((None,false));}continue;}
    let mut events=vec![];
    match &p.nodes[id]{
     Node::All(children)|Node::Any(children)=>{
      let join=operator(&s.language,if matches!(&p.nodes[id],Node::All(_)){"all"}else{"any"});
      for(index,child)in children.iter().enumerate(){if index>0{events.push(Emit::Text(join.into()));}events.extend([Emit::Text("(".into()),Emit::Node(*child),Emit::Text(")".into())]);}
     },
     Node::Given{guard,then}=>events.extend([Emit::Text(operator(&s.language,"given").into()),Emit::Text("(".into()),Emit::Node(*guard),Emit::Text(")".into()),Emit::Text(operator(&s.language,"then").into()),Emit::Text("(".into()),Emit::Node(*then),Emit::Text(")".into())]),
     Node::Not(child)=>events.extend([Emit::Text(operator(&s.language,"not").into()),Emit::Text("(".into()),Emit::Node(*child),Emit::Text(")".into())]),
     Node::Unresolved{children,operator:observed}=>{
      complete=false;let marker=observed["actualCompleteOperatorTokenScope"]["actualOriginalOperatorSurface"].as_str().unwrap_or("");
      let intro=match s.language.as_str(){"fr"=>"Lien entre propositions à préciser","de"=>"Verbindung zwischen den Aussagen noch zu klären","ja"=>"命題間の関係は未確定",_=>"Relationship between clauses still needs clarification"};
      events.push(Emit::Text(format!("{intro}{}: ",if marker.is_empty(){String::new()}else{format!(" ({marker})")})));
      for(index,child)in children.iter().enumerate(){if index>0{events.push(Emit::Text("; ".into()));}events.extend([Emit::Text("(".into()),Emit::Node(*child),Emit::Text(")".into())]);}
     },
     _=>return Err("E_INTEGRITY: missing original semantic scope leaf".into()),
    }
    pending.extend(events.into_iter().rev());
   }
  }
  if out.len()as u64+pending.len()as u64*64>budget{return Ok((None,false));}
 }
 Ok(((!out.trim().is_empty()).then_some(out),complete))
}
pub(super) fn render(s:&Interaction,expr:&Expr,grant:&Value,c:&AtomicBool)->Result<Rendered,String>{
 let available=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut consumed=0;let Some(p)=plan(expr,available,memory,c,&mut consumed)?else{return Ok(Rendered{text:None,work:consumed,proof:json!({"actualOriginalScopeSurfaceDeferred":true,"actualNativeGrammarComplete":false}),complete:false});};
 let remaining=available.saturating_sub(p.work);
 let branch=p.nodes.iter().any(|n|matches!(n,Node::All(_)|Node::Any(_)|Node::Given{..}));let grammar_reserved=if branch{remaining/3}else{0};
 let (leaf,leaf_work)=leaves(s,&p,grant,c,remaining.saturating_sub(grammar_reserved))?;
 let mut work=p.work.saturating_add(leaf_work);let mut composition=Value::Null;
 if let Some((rows,tree))=native_tree(&p,&leaf){if rows.len()>1{
  let mut local=grant.clone();local["work"]=json!(available.saturating_sub(work));
  let witness=json!({"actualOriginalLogicalScope":expr.semantic_key(),"actualOriginalExpressionTreeNotReorderedByProofOutcome":true,"actualHypotheticalOrLogicalExpressionOnly":true,"worldFactsAsserted":false});
  let result=multilingual_discourse::compose_tree(s,&rows,&tree,&witness,&local,c)?;work=work.saturating_add(result.work);if let Some(row)=result.surface{composition=row;}
 }}
 let (text,complete,native)=if let Some(text)=composition["text"].as_str(){(Some(trim(text)),true,true)}
 else if let Some(row)=leaf.get(&p.root).filter(|r|r.complete&&r.native.is_some()){(Some(row.text.clone()),true,true)}
 else{let(text,complete)=qualified_fallback(s,&p,&leaf,memory,c)?;let label=match s.language.as_str(){"fr"=>"Portée logique : ","de"=>"Logischer Geltungsbereich: ","ja"=>"論理的範囲：",_=>"Logical scope: "};(text.map(|t|format!("{label}{t}")),complete,false)};
 let receipts=leaf.values().map(|row|&row.proof).collect::<Vec<_>>();
 let mut proof=json!({"schema":"asterion.control.original-logical-scope-surface/1","actualOriginalLogicalScope":expr.semantic_key(),"actualOriginalLeafRealizations":receipts,"actualNativeOperatorTreeComposition":composition,"actualExactScopeSurfaceText":text,"actualNativeGrammarComplete":native,"actualExplicitLogicalDescriptionFallback":!native,"actualCompleteOriginalScopePresented":complete,"actualMeasuredLeafAndTreeWork":work,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 if crate::cognition::workspace::serialized_extent(&proof)?.saturating_mul(4)>memory/4{
  // Preserve a text presentation if materialized, but not a claim that
  // a complete proof-backed grammar program was retained when it was not.
  proof=json!({"actualOriginalLogicalScopeDigest":digest("control.exact-original-scope-surface-meaning",&expr.semantic_key())?,"actualNativeScopeSurfaceProofResourceDeferred":true,"actualNativeGrammarComplete":false,"actualCompleteOriginalScopePresented":complete,"actualMeasuredLeafAndTreeWork":work,"actualExactScopeSurfaceSha256":text.as_ref().map(|t|asterion_store::persistence::hash(t.as_bytes())),"worldFactsAsserted":false});
 }
 Ok(Rendered{text,work,proof,complete})
}
