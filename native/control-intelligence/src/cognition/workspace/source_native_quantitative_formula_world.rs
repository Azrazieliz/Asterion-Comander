//! Productive quantitative source interpretation from exact symbolic source
//! formulas and actual current source-bound measurements. Equations are
//! derived from original evidence, not predefined domain formulas. Exact
//! rational intervals use the existing quantity dimension/unit authority,
//! retain all compatible variable bindings and never invent scale or units.
use super::*;
use crate::cognition::workspace::calculation::{self,SourceFormulaDimension,SourceFormulaUnitRegistry};
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{One,Signed,ToPrimitive,Zero};
const VERSION:&str="asterion.control.native-original-source-quantitative-formula-world/1";
type Namespace=(String,String);

fn charge(work:&mut u64,n:u64)->bool{if *work<n{*work=0;false}else{*work-=n;true}}
fn source_symbol(s:&str)->bool{
 let mut c=s.chars();c.next().is_some_and(|x|x.is_alphabetic()||x=='_')&&c.all(|x|x.is_alphanumeric()||x=='_')
}
pub(super) fn decimal(raw:&str,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Q>,String>{
 let raw=raw.trim();if raw.is_empty()||!charge(work,raw.len()as u64+1){return Ok(None);}
 let (mantissa,exponent)=if let Some(i)=raw.find(['e','E']){let Some(e)=raw[i+1..].parse::<i32>().ok()else{return Ok(None);};(&raw[..i],e)}else{(raw,0)};
 let mantissa=mantissa.strip_prefix('+').unwrap_or(mantissa);let evaluated=match calculation::evaluate(mantissa,c,(mantissa.len()as u64).saturating_mul(2).max(16),memory){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(None)};
 let(Some(n),Some(d))=(evaluated["receipt"]["numerator"].as_str().and_then(|v|v.parse::<BigInt>().ok()),evaluated["receipt"]["denominator"].as_str().and_then(|v|v.parse::<BigInt>().ok()))else{return Ok(None);};if d.is_zero(){return Ok(None);}
 if (exponent.unsigned_abs()as u64).saturating_mul(16)>memory||!charge(work,exponent.unsigned_abs()as u64){return Ok(None);}
 let q=Q::new(n,d);if exponent==0{return Ok(Some(q));}let p=BigInt::from(10).pow(exponent.unsigned_abs());
 Ok(Some(if exponent>0{q*Q::from_integer(p)}else{q/Q::from_integer(p)}))
}
fn rational(v:&Q)->Value{json!({"numerator":v.numer().to_string(),"denominator":v.denom().to_string()})}
fn interval_value(lo:&Q,hi:&Q)->Value{json!([rational(lo),rational(hi)])}
fn magnitude(lo:&Q,hi:&Q)->u64{lo.numer().bits().saturating_add(lo.denom().bits()).saturating_add(hi.numer().bits()).saturating_add(hi.denom().bits())}
fn refs(mut v:Vec<SourceRef>)->Vec<SourceRef>{v.sort();v.dedup();v}
#[derive(Clone,Debug,Serialize)]enum Node{Number(String),Symbol(String),Neg(usize),Binary{op:char,a:usize,b:usize}}
#[derive(Clone,Debug,Serialize)]struct Formula{nodes:Vec<Node>,root:usize,variables:BTreeSet<String>}
#[derive(Clone,Debug)]enum Token{Number(String),Symbol(String),Op(char),Open,Close}
fn tokens(body:&str,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Vec<Token>>,String>{
 if (body.len()as u64).saturating_mul(48)>memory{return Ok(None);}
 let mut out=vec![];let mut it=body.char_indices().peekable();
 while let Some((at,ch))=it.next(){stop(c)?;if !charge(work,1){return Ok(None);}if ch.is_whitespace(){continue;}
  let token=match ch{
   '+'|'-'|'−'|'*'|'×'|'·'|'/'|'÷'|'^'=>Token::Op(match ch{'−'=>'-','×'|'·'=>'*','÷'=>'/',v=>v}),
   '('=>Token::Open,')'=>Token::Close,
   n if n.is_ascii_digit()||n=='.'=>{let mut end=at+ch.len_utf8();let mut point=ch=='.';
    while let Some(&(i,q))=it.peek(){if q.is_ascii_digit()||q=='.'&&!point{point|=q=='.';end=i+q.len_utf8();it.next();}else{break;}}
    if let Some(&(i,q))=it.peek(){if matches!(q,'e'|'E'){
        let mut probe=it.clone();probe.next();if probe.peek().is_some_and(|(_,v)|matches!(v,'+'|'-')){probe.next();}
        if probe.peek().is_some_and(|(_,v)|v.is_ascii_digit()){end=i+q.len_utf8();it.next();if let Some(&(i,v))=it.peek(){if matches!(v,'+'|'-'){end=i+v.len_utf8();it.next();}}while let Some(&(i,v))=it.peek(){if !v.is_ascii_digit(){break;}end=i+v.len_utf8();it.next();}}
    }}
    let Some(n)=body.get(at..end)else{return Ok(None);};Token::Number(n.to_owned())},
   q if q.is_alphabetic()||q=='_'=>{let mut end=at+ch.len_utf8();while let Some(&(i,n))=it.peek(){if n.is_alphanumeric()||n=='_'{end=i+n.len_utf8();it.next();}else{break;}}Token::Symbol(body[at..end].to_owned())},
   _=>return Ok(None),
  };
  out.push(token);
 }
 Ok(Some(out))
}
fn precedence(op:char)->u8{match op{'+'|'-'=>1,'*'|'/'=>2,'~'=>3,'^'=>4,_=>0}}
fn apply(nodes:&mut Vec<Node>,values:&mut Vec<usize>,op:char)->Option<()>{
 let b=values.pop()?;let node=if op=='~'{Node::Neg(b)}else{Node::Binary{op,a:values.pop()?,b}};let i=nodes.len();nodes.push(node);values.push(i);Some(())
}
// Iterative precedence reduction. Only exact complete symbolic expressions
// are consumed. There is no domain formula table or external evaluator.
fn formula(body:&str,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Formula>,String>{
 let Some(raw)=tokens(body,work,memory,c)?else{return Ok(None);};let mut nodes=vec![];let mut values=vec![];let mut ops=vec![];let mut variables=BTreeSet::new();let mut expect=true;
 for t in raw{stop(c)?;if !charge(work,1){return Ok(None);}match t{
    Token::Number(v)if expect=>{values.push(nodes.len());nodes.push(Node::Number(v));expect=false;},
    Token::Symbol(v)if expect=>{variables.insert(v.clone());values.push(nodes.len());nodes.push(Node::Symbol(v));expect=false;},
    Token::Open if expect=>ops.push('('),
    Token::Close if !expect=>{let mut closed=false;while let Some(o)=ops.pop(){if o=='('{closed=true;break;}if apply(&mut nodes,&mut values,o).is_none(){return Ok(None);}}if !closed{return Ok(None);}},
    Token::Op('-')if expect=>ops.push('~'),Token::Op('+')if expect=>{},
    Token::Op(op)if !expect=>{while ops.last().is_some_and(|o|*o!='('&&(precedence(*o)>precedence(op)||precedence(*o)==precedence(op)&&op!='^')){if apply(&mut nodes,&mut values,ops.pop().unwrap()).is_none(){return Ok(None);}}ops.push(op);expect=true;},
    _=>return Ok(None),
 }}
 if expect{return Ok(None);}while let Some(op)=ops.pop(){if op=='('||apply(&mut nodes,&mut values,op).is_none(){return Ok(None);}}
 if values.len()!=1{return Ok(None);}Ok(Some(Formula{nodes,root:values[0],variables}))
}
#[derive(Clone)]struct Anchor{ns:Namespace,source_refs:Vec<SourceRef>,occurrences:BTreeSet<String>,witness:Value,conditional:bool}
#[derive(Clone)]struct Binding{symbol:String,anchor:Anchor,lo:Q,hi:Q,unit:String}
#[derive(Clone)]struct Equation{lhs:String,formula:Formula,anchor:Anchor,id:String}
#[derive(Default)]struct Inventory{equations:Vec<Equation>,bindings:Vec<Binding>,complete:bool}

fn namespace(o:&Occurrence)->Option<Namespace>{
    match &o.scope{
        Scope::Artifact{root,pin,..} if root==&o.source_root&&valid_pin(pin)=>Some((root.clone(),pin.clone())),
        Scope::Raster{pin,..} if valid_pin(pin)=>{
            let docs=o.source_attributes.iter().filter_map(|a|a["actualOriginalDocumentSha256"].as_str().filter(|v|valid_pin(v))).collect::<BTreeSet<_>>();
            Some((o.source_root.clone(),if docs.len()==1{docs.first()?.to_string()}else{pin.clone()}))
        },_=>None
    }
}
fn source_assignment(raw:&str,registry:&SourceFormulaUnitRegistry,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<(Q,Q,String)>,String>{
 let raw=raw.trim();let mut end=0;
 for(i,x)in raw.char_indices(){if x.is_ascii_digit()||matches!(x,'.'|'+'|'-'|'e'|'E'){end=i+x.len_utf8();}else{break;}}
 if end==0{return Ok(None);}let number=raw[..end].trim();let rest=raw[end..].trim();let Some(value)=decimal(number,work,memory,c)?else{return Ok(None);};
 let mut error=Q::zero();let mut units=rest;
 if let Some(uncertain)=rest.strip_prefix('±').or_else(||rest.strip_prefix("+/-")){let u=uncertain.trim_start();let n=u.char_indices().take_while(|(_,x)|x.is_ascii_digit()||matches!(x,'.'|'+'|'-'|'e'|'E')).map(|(i,x)|i+x.len_utf8()).last().unwrap_or(0);
    if n==0{return Ok(None);}let Some(e)=decimal(&u[..n],work,memory,c)?else{return Ok(None);};if e.is_negative(){return Ok(None);}error=e;units=u[n..].trim();}
 let unit=if units.is_empty(){"1".into()}else{units.split_whitespace().collect::<Vec<_>>().join("")};
 let available=(*work).min(256);if available==0{return Ok(None);}let u=match registry.resolve(&unit,available,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};if !charge(work,(unit.len()as u64).saturating_add(1))||u.is_none(){return Ok(None);}
 Ok(Some((&value-&error,&value+&error,unit)))
}
fn projection_anchors(scene:&Scene,root:&str,sha:&str,digest:&str,span:[u64;2])->BTreeSet<String>{
 scene.occurrences.values().filter(|o|o.source_root==root&&o.source_facts.iter().any(|r|matches!(r,SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span,source_selected_scope_digest,..}if source_root==root&&source_artifact_sha256==sha&&source_selected_scope_digest==digest&&source_byte_span[0]<=span[0]&&source_byte_span[1]>=span[1]))).map(|o|o.id.clone()).collect()
}
fn admit_line(text:&str,anchor:Anchor,inventory:&mut Inventory,registry:&SourceFormulaUnitRegistry,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(),String>{
 let Some((left,right))=text.split_once('=')else{return Ok(());};
 if right.contains('=')||!source_symbol(left.trim())||right.trim().is_empty(){return Ok(());}
 let lhs=left.trim().to_owned();
 if let Some((lo,hi,unit))=source_assignment(right,registry,work,memory,c)?{
    if let Some(b)=inventory.bindings.iter_mut().find(|b|b.anchor.ns==anchor.ns&&b.symbol==lhs&&b.lo==lo&&b.hi==hi&&b.unit==unit&&b.anchor.source_refs.iter().any(|r|anchor.source_refs.contains(r))){
        b.anchor.source_refs=refs(b.anchor.source_refs.iter().chain(&anchor.source_refs).cloned().collect());b.anchor.occurrences.extend(anchor.occurrences);b.anchor.conditional&=anchor.conditional;
    }else{inventory.bindings.push(Binding{symbol:lhs,anchor,lo,hi,unit});}return Ok(());}
 let Some(expression)=formula(right.trim(),work,memory,c)?else{return Ok(());};
 let id=fingerprint(&(&lhs,&expression,&anchor.ns,&anchor.source_refs));
 if let Some(e)=inventory.equations.iter_mut().find(|e|e.lhs==lhs&&e.anchor.ns==anchor.ns&&fingerprint(&e.formula)==fingerprint(&expression)&&e.anchor.source_refs.iter().any(|r|anchor.source_refs.contains(r))){
    e.anchor.source_refs=refs(e.anchor.source_refs.iter().chain(&anchor.source_refs).cloned().collect());e.anchor.occurrences.extend(anchor.occurrences);e.anchor.conditional&=anchor.conditional;
 }else{inventory.equations.push(Equation{lhs,formula:expression,anchor,id});}Ok(())
}
fn exact_original_cue(o:&Occurrence,c:&Cue)->bool{
    !c.source_facts.is_empty()&&c.source_facts.iter().all(|r|o.source_facts.contains(r))&&
        matches!(c.authority.as_str(),"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry"|"exact-original-prose-statement-context")
}
fn collect(scene:&Scene,s:&Interaction,registry:&SourceFormulaUnitRegistry,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Inventory,String>{
 let mut out=Inventory{complete:true,..Inventory::default()};let mut seen=BTreeSet::new();let mut retained=0u64;let docs=s.evidence.explanatory_prose_document_refs()?;
 'docs:for(root,sha,digest,text)in docs{
    let mut offset=0usize;for raw in text.split_inclusive([';','\n']){
        stop(c)?;let start=offset;offset+=raw.len();
        if !raw.contains('='){continue;}if !charge(work,((raw.len()as u64)/8).max(1)){out.complete=false;break 'docs;}
        let clean=raw.trim_end_matches([';','\n','\r']).trim();let mut body=clean;
        if let Some((_,tail))=clean.split_once(':'){if tail.split_once('=').is_some_and(|(x,_)|source_symbol(x.trim())){body=tail.trim();}}
        let body=body.strip_prefix('$').and_then(|x|x.strip_suffix('$')).unwrap_or(body).trim();
        if body.is_empty(){continue;}let Some(relative)=raw.find(body)else{continue;};let a=start+relative;let b=a+body.len();
        if text.get(a..b)!=Some(body){continue;}
        let span=[a as u64,b as u64];let rs=SourceRef::SelectedArtifactSpan{source_root:root.into(),source_artifact_sha256:sha.into(),source_byte_span_digest:asterion_store::persistence::hash(body.as_bytes()),source_byte_span:span,source_selected_scope_digest:digest.clone()};
        let ident=fingerprint(&rs);if !seen.insert(ident){continue;}
        let size=(body.len()as u64).saturating_mul(32).saturating_add(512);if retained.saturating_add(size)>memory/4{out.complete=false;continue;}retained+=size;
        let anchor=Anchor{ns:(root.into(),sha.into()),source_refs:vec![rs],occurrences:projection_anchors(scene,root,sha,&digest,span),conditional:false,witness:json!({"actualOriginalFormulaOrBindingText":body,"actualOriginalSourceByteSpan":span,"actualOriginalSourceRoot":root,"actualOriginalSourceSha256":sha,"actualOriginalSourceFragmentSha256":asterion_store::persistence::hash(body.as_bytes())})};
        admit_line(body,anchor,&mut out,registry,work,memory/4,c)?;
    }
 }
 // Exact vector/text geometry may bear formulas even when no prose text
 // source exists. Current original textual evidence remains separate from
 // conditional learned or OCR labels; no unqualified recognition is a
 // numeric source authority.
 'scene:for o in scene.occurrences.values(){stop(c)?;let Some(ns)=namespace(o)else{continue;};
    for cue in o.source_cues.iter().filter(|q|q.text.contains('=')&&exact_original_cue(o,q)){
        if !charge(work,1){out.complete=false;break 'scene;}
        let text=cue.text.trim();let key=fingerprint(&(&ns,text,&cue.source_facts));if !seen.insert(key){continue;}
        let size=(text.len()as u64).saturating_mul(32).saturating_add(512);if retained.saturating_add(size)>memory/3{out.complete=false;continue;}retained+=size;
        let a=Anchor{ns:ns.clone(),source_refs:cue.source_facts.clone(),occurrences:BTreeSet::from([o.id.clone()]),conditional:false,witness:json!({"actualOriginalFormulaOrBindingText":text,"actualOriginalSourceTextOccurrence":o.id,"actualOriginalTextAuthority":cue.authority,"actualExactSourceTextCueReferences":cue.source_facts})};
        admit_line(text,a,&mut out,registry,work,memory/4,c)?;
    }
 }
 for r in scene.relations.values(){stop(c)?;let Some((cue,proof))=super::super::source_symbol_reference::qualified_projected_reference(scene,r)else{continue;};
    if !cue.text.contains('='){continue;}if !charge(work,1){out.complete=false;break;}let Some(o)=scene.occurrences.get(&r.to)else{continue;};let Some(ns)=namespace(o)else{continue;};
    let text=cue.text.trim();let key=fingerprint(&(&ns,text,&proof,&r.id));if !seen.insert(key){continue;}let size=(text.len()as u64).saturating_mul(32).saturating_add(512);
    if retained.saturating_add(size)>memory/3{out.complete=false;continue;}retained+=size;
    let a=Anchor{ns,source_refs:proof,occurrences:BTreeSet::from([r.from.clone(),r.to.clone()]),conditional:true,witness:json!({"actualOriginalFormulaOrBindingText":text,"actualOriginalProjectedFormulaLabelRelationId":r.id,"actualOriginalGlyphOrTextReadingAuthority":cue.authority})};
    admit_line(text,a,&mut out,registry,work,memory/4,c)?;
 }
 // Native original source-attributed equality between separately grounded
 // source operands. Numeric language is admitted only when the actual
 // parsed native relation identifies a value, not just cooccurring words.
 for r in scene.relations.values().filter(|r|r.status==Status::Attributed&&r.source_relation=="source-attributed-native-prose-relation"){
    stop(c)?;let Some(w)=r.source_attributes.iter().find(|a|a["actualNativeRoleExtractionSharedAcrossRetainedInterpretations"]==true&&a["actualSourceStatementConditionalOrModal"]==false&&a["actualNativeSourceNegativePolarity"]==false&&a["actualNativeSourcePredicate"].as_str().is_some_and(|p|matches!(p,"equals"|"equal"|"equal_to"|"has_value"|"has_magnitude"|"measures")))else{continue;};
    let (Some(a),Some(b))=(scene.occurrences.get(&r.from),scene.occurrences.get(&r.to))else{continue;};let Some(ns)=namespace(a)else{continue;};if namespace(b).as_ref()!=Some(&ns){continue;}
    for x in a.source_cues.iter().filter(|q|exact_original_cue(a,q)&&source_symbol(q.text.trim())){
        for y in b.source_cues.iter().filter(|q|exact_original_cue(b,q)){
            if !charge(work,1){out.complete=false;break;}let Some((lo,hi,unit))=source_assignment(&y.text,registry,work,memory/4,c)?else{continue;};
            let source_refs=refs(r.source_facts.iter().chain(&x.source_facts).chain(&y.source_facts).cloned().collect());
            let anchor=Anchor{ns:ns.clone(),source_refs,occurrences:BTreeSet::from([a.id.clone(),b.id.clone()]),conditional:false,witness:json!({"actualOriginalAttributedQuantityRelationId":r.id,"actualOriginalNativeSourceValueClaim":w,"actualOriginalSymbol":x.text,"actualOriginalQuantityText":y.text})};
            out.bindings.push(Binding{symbol:x.text.trim().into(),anchor,lo,hi,unit});
        }
    }
 }
 collect_measured_bindings(scene,registry,&mut out,work,memory/4,c)?;
 Ok(out)
}

#[derive(Clone)]struct Calc{lo:Q,hi:Q,dim:SourceFormulaDimension,expression:String,owner_input:bool,bindings:BTreeMap<String,String>,formulas:BTreeSet<String>,source_refs:Vec<SourceRef>,subjects:BTreeSet<String>,units:Vec<Value>,witnesses:Vec<Value>,conditional:bool}
fn safe(lo:&Q,hi:&Q,memory:u64)->bool{lo<=hi&&magnitude(lo,hi).saturating_mul(32)<=memory}
fn scalar(n:Q)->Calc{Calc{lo:n.clone(),hi:n.clone(),dim:SourceFormulaDimension::scalar(),expression:fingerprint(&rational(&n)),owner_input:false,bindings:BTreeMap::new(),formulas:BTreeSet::new(),source_refs:vec![],subjects:BTreeSet::new(),units:vec![],witnesses:vec![],conditional:false}}
fn binding_value(b:&Binding,registry:&SourceFormulaUnitRegistry,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<Calc>,String>{
 if !charge(work,b.symbol.len()as u64+1){return Ok(None);}
 let u=match registry.resolve(&b.unit,(*work).min(512),memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};let Some(u)=u else{return Ok(None);};
 let lo=&b.lo*&u.scale;let hi=&b.hi*&u.scale;if !safe(&lo,&hi,memory){return Ok(None);}
 let identity=fingerprint(&(&b.anchor.ns,&b.symbol,rational(&lo),rational(&hi),u.dimension.wire(),&b.anchor.source_refs,&b.anchor.occurrences));
 Ok(Some(Calc{lo,hi,dim:u.dimension.clone(),expression:identity.clone(),owner_input:b.anchor.witness["actualOwnerSuppliedCurrentQuantityScenario"]==true,bindings:BTreeMap::from([(b.symbol.clone(),identity)]),formulas:BTreeSet::new(),source_refs:b.anchor.source_refs.clone(),subjects:b.anchor.occurrences.clone(),units:u.witnesses.clone(),conditional:b.anchor.conditional,witnesses:vec![json!({"actualExactOriginalSourceSymbol":b.symbol,"actualOriginalSourceQuantityWitness":b.anchor.witness,"actualOriginalSourceQuantityInterval":interval_value(&b.lo,&b.hi),"actualOriginalPrintedOrAttributedUnit":b.unit,"actualExistingNativeQuantityUnitResolution":u.label,"actualExactScaleToSharedBaseUnit":rational(&u.scale),"actualNativeUnitDimension":u.dimension.wire(),"actualOriginalSourceFactReferences":b.anchor.source_refs,"actualOriginalSourceOccurrenceIds":b.anchor.occurrences,"actualIndependentSourceUnitDefinitionWitnesses":u.witnesses})]}))
}
fn merge(a:&Calc,b:&Calc)->Option<Calc>{
 let mut n=a.clone();for(k,v)in &b.bindings{if n.bindings.get(k).is_some_and(|x|x!=v){return None;}n.bindings.insert(k.clone(),v.clone());}
 n.formulas.extend(b.formulas.clone());n.source_refs=refs(n.source_refs.iter().chain(&b.source_refs).cloned().collect());n.subjects.extend(b.subjects.clone());
 n.units.extend(b.units.clone());n.witnesses.extend(b.witnesses.clone());n.conditional|=b.conditional;n.owner_input|=b.owner_input;
 // Coherent variable binding and independent provenance survive every
 // compound expression; repeated symbols cannot choose two incompatible
 // source bindings within the same result.
 n.units.sort_by_key(|v|fingerprint(v));n.units.dedup();n.witnesses.sort_by_key(|v|fingerprint(v));n.witnesses.dedup();Some(n)
}
fn binary(a:&Calc,b:&Calc,op:char,work:&mut u64,memory:u64)->Option<Calc>{
 let bits=magnitude(&a.lo,&a.hi).saturating_add(magnitude(&b.lo,&b.hi));if bits.saturating_mul(64)>memory||!charge(work,1+bits/128){return None;}
 let mut n=merge(a,b)?;n.expression=fingerprint(&(op,&a.expression,&b.expression));
 let same=a.expression==b.expression;
 let (lo,hi,dim)=match op{
    '+'|'-'=>{if a.dim!=b.dim{return None;}if same&&op=='-'{(Q::zero(),Q::zero(),a.dim.clone())}else if op=='+'{(&a.lo+&b.lo,&a.hi+&b.hi,a.dim.clone())}else{(&a.lo-&b.hi,&a.hi-&b.lo,a.dim.clone())}},
    '*'|'/'=>{if op=='/'&&b.lo<=Q::zero()&&b.hi>=Q::zero(){return None;}
        if same&&op=='/'{(Q::one(),Q::one(),a.dim.divide(&b.dim)?)}else if same&&op=='*'{let x=&a.lo*&a.lo;let y=&a.hi*&a.hi;let lo=if a.lo<=Q::zero()&&a.hi>=Q::zero(){Q::zero()}else{x.clone().min(y.clone())};(lo,x.max(y),a.dim.multiply(&b.dim)?)}else{let values=if op=='*'{[&a.lo*&b.lo,&a.lo*&b.hi,&a.hi*&b.lo,&a.hi*&b.hi]}else{[&a.lo/&b.lo,&a.lo/&b.hi,&a.hi/&b.lo,&a.hi/&b.hi]};
        let dim=if op=='*'{a.dim.multiply(&b.dim)?}else{a.dim.divide(&b.dim)?};(values.iter().min()?.clone(),values.iter().max()?.clone(),dim)}},
    '^'=>{if b.dim!=SourceFormulaDimension::scalar()||b.lo!=b.hi||!b.lo.is_integer(){return None;}
        let ex=b.lo.numer().to_i32()?;if bits.saturating_mul(ex.unsigned_abs()as u64).saturating_mul(64)>memory||!charge(work,ex.unsigned_abs()as u64){return None;}
        if ex<=0&&a.lo<=Q::zero()&&a.hi>=Q::zero(){return None;}
        let x=a.lo.pow(ex);let y=a.hi.pow(ex);
        let lo=if ex>0&&ex%2==0&&a.lo<=Q::zero()&&a.hi>=Q::zero(){Q::zero()}else{x.clone().min(y.clone())};
        (lo,x.max(y),a.dim.power(ex)?)},_=>return None};
 if !safe(&lo,&hi,memory){return None;}n.lo=lo;n.hi=hi;n.dim=dim;Some(n)
}
fn evaluate_formula(e:&Equation,known:&BTreeMap<String,Vec<Calc>>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Calc>,bool),String>{
 let mut arena=Vec::<Vec<Calc>>::new();let mut complete=true;let mut used=0u64;
 for node in &e.formula.nodes{stop(c)?;if !charge(work,1){return Ok((vec![],false));}let mut rows=vec![];
    match node{
        Node::Number(v)=>{if let Some(n)=decimal(v,work,memory,c)?{rows.push(scalar(n));}},
        Node::Symbol(v)=>{rows.extend(known.get(v).into_iter().flatten().filter(|n|!n.formulas.contains(&e.id)).cloned());},
        Node::Neg(a)=>{for n in &arena[*a]{let mut n=n.clone();n.expression=fingerprint(&("neg",&n.expression));let lo=-n.hi.clone();n.hi=-n.lo;n.lo=lo;rows.push(n);}},
        Node::Binary{op,a,b}=>{let mut seen=BTreeSet::new();'pairs:for x in &arena[*a]{for y in &arena[*b]{stop(c)?;if *work==0{complete=false;break 'pairs;}if let Some(n)=binary(x,y,*op,work,memory){let id=fingerprint(&(&n.bindings,&n.formulas,&n.expression,interval_value(&n.lo,&n.hi),n.dim.wire()));if seen.insert(id){rows.push(n);}}}}}
    }
    let mut kept=vec![];for n in rows{let size=magnitude(&n.lo,&n.hi).saturating_mul(16).saturating_add(crate::cognition::engineering::resident_bytes(&json!([&n.bindings,&n.formulas,&n.source_refs,&n.witnesses,&n.units]))?.saturating_mul(2));
        if used.saturating_add(size)>memory/2{complete=false;continue;}used+=size;kept.push(n);}
    arena.push(kept);
 }
 let mut out=arena.get(e.formula.root).cloned().unwrap_or_default();
 for n in &mut out{n.formulas.insert(e.id.clone());n.source_refs=refs(n.source_refs.iter().chain(&e.anchor.source_refs).cloned().collect());n.subjects.extend(e.anchor.occurrences.clone());n.conditional|=e.anchor.conditional;n.witnesses.push(json!({"actualOriginalSourceFormulaId":e.id,"actualOriginalSourceFormula":e.anchor.witness,"actualOriginalSourceFormulaExactExpression":e.formula,"actualFormulaResultSymbol":e.lhs,"actualDerivedExactBaseQuantityInterval":interval_value(&n.lo,&n.hi),"actualDerivedQuantityDimension":n.dim.wire(),"actualOriginalSourceFactReferences":e.anchor.source_refs}));}
 Ok((out,complete))
}

fn exact_symbol_cues(o:&Occurrence)->BTreeSet<String>{o.source_cues.iter().filter(|q|exact_original_cue(o,q)&&source_symbol(q.text.trim())).map(|q|q.text.trim().to_owned()).collect()}
fn actual_axis_ticks(scene:&Scene,axis:&Occurrence,cal:&Value,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<(f64,Vec<SourceRef>)>,String>{
 let(Some(dim),Some(slope),Some(intercept),Some(residual),Some(unit),Some(ticks))=(cal["actualOriginalAxisDimension"].as_u64().filter(|x|*x<2),cal["conditionalSourceAxisSlope"].as_f64().filter(|v|v.is_finite()&&*v!=0.),cal["conditionalSourceAxisIntercept"].as_f64().filter(|v|v.is_finite()),cal["actualOriginalTickFitResidual"].as_f64().filter(|v|v.is_finite()&&*v>=0.),cal["actualOriginalPrintedUnit"].as_str().filter(|v|!v.is_empty()),cal["actualOriginalTickSourceWitnesses"].as_array().filter(|r|r.len()>=3))else{return Ok(None);};
 let mut proofs=axis.source_facts.clone();let mut coordinates=BTreeSet::new();let mut fitted=Vec::<f64>::new();
 for t in ticks{stop(c)?;if !charge(work,1){return Ok(None);}
    let Some(text)=t["actualDecodedSourceText"].as_str()else{return Ok(None);};
    let raw=text.trim().strip_suffix(unit).unwrap_or(text.trim()).trim();let Some(value)=decimal(raw,work,memory,c)?.and_then(|v|v.to_f64())else{return Ok(None);};let Some(pos)=t["actualSourceTextAnchor"][dim as usize].as_f64().filter(|v|v.is_finite())else{return Ok(None);};
    if !coordinates.insert(pos.to_bits()){return Ok(None);}
    let Some(r)=scene.relations.values().find(|r|r.to==axis.id&&r.source_relation=="source-conditional-axis-calibration-tick"&&r.status==Status::Conditional&&!r.source_facts.is_empty()&&r.source_attributes.iter().any(|a|a["actualOriginalPrintedTickWitness"]==*t)&&scene.occurrences.get(&r.from).is_some_and(|o|o.scope==axis.scope&&o.source_root==axis.source_root&&o.source_cues.iter().any(|q|q.text==text&&exact_original_cue(o,q))))else{return Ok(None);};
    proofs.extend(r.source_facts.clone());let error=(slope*pos+intercept-value).abs();if !error.is_finite(){return Ok(None);}fitted.push(error);
 }
 if fitted.into_iter().any(|v|v>residual+(residual.abs()*1e-8).max(1e-8)){return Ok(None);}Ok(Some((slope,refs(proofs))))
}
fn collect_measured_bindings(scene:&Scene,registry:&SourceFormulaUnitRegistry,out:&mut Inventory,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(),String>{
 // Exact original calibrated marker quantity, not a model's visual class
 // confidence. A category/series label must have an actual source
 // membership link; multiple marks become competing source value readings.
 let mut memberships=BTreeMap::<String,Vec<&Relation>>::new();
 for r in scene.relations.values().filter(|r|r.status==Status::Conditional&&matches!(r.source_relation.as_str(),"source-conditional-chart-category-segment-membership"|"source-conditional-chart-series-segment-membership")&&!r.source_facts.is_empty()){
    memberships.entry(r.to.clone()).or_default().push(r);
 }
 let mut counts=BTreeMap::<String,BTreeSet<String>>::new();
 for r in scene.relations.values().filter(|r|r.status==Status::Conditional&&r.source_relation=="source-conditional-segment-calibrated-magnitude"&&!r.source_facts.is_empty()){
  for edge in memberships.get(&r.from).into_iter().flatten(){counts.entry(edge.from.clone()).or_default().insert(r.from.clone());}
 }
 let mut ticks=BTreeMap::<String,Option<(f64,Vec<SourceRef>)>>::new();let mut bytes=0u64;
 'charts:for r in scene.relations.values().filter(|r|r.status==Status::Conditional&&r.source_relation=="source-conditional-segment-calibrated-magnitude"&&!r.source_facts.is_empty()){
    stop(c)?;if !charge(work,1){out.complete=false;break;}let(Some(mark),Some(axis))=(scene.occurrences.get(&r.from),scene.occurrences.get(&r.to))else{continue;};if mark.scope!=axis.scope||mark.source_root!=axis.source_root{continue;}
    let Some(ns)=namespace(mark)else{continue;};let Some(cal)=axis.source_attributes.iter().find_map(|a|a.get("actualOriginalAxisCalibration").filter(|v|v.is_object()))else{continue;};
    if !ticks.contains_key(&axis.id){ticks.insert(axis.id.clone(),actual_axis_ticks(scene,axis,cal,work,memory,c)?);}
    let Some(Some((slope,axis_refs)))=ticks.get(&axis.id)else{continue;};
    let Some(unit)=cal["actualOriginalPrintedUnit"].as_str().filter(|v|!v.is_empty())else{continue;};
    let Some(measure)=r.source_attributes.iter().find(|a|a["conditionalMeasuredSegmentMagnitude"].is_number()&&a["conditionalMeasurementError"].is_number())else{continue;};
    let(Some(v),Some(e),Some(width))=(measure["conditionalMeasuredSegmentMagnitude"].as_f64().filter(|x|x.is_finite()),measure["conditionalMeasurementError"].as_f64().filter(|x|x.is_finite()&&*x>=0.),measure["actualOriginalSegmentWidth"].as_f64().filter(|x|x.is_finite()&&*x>=0.))else{continue;};
    if (v-(slope*width).abs()).abs()>(v.abs()*1e-8).max(1e-9)||measure["actualIndependentPrintedNumericValueWitness"]["conditionalPrintedValueGeometryAgreement"]==false{continue;}
    let(Some(value),Some(error))=(Q::from_float(v),Q::from_float(e))else{continue;};let mut labels=exact_symbol_cues(mark).into_iter().map(|symbol|(symbol,None::<&Relation>,mark)).collect::<Vec<_>>();
    for edge in memberships.get(&mark.id).into_iter().flatten(){let Some(owner)=scene.occurrences.get(&edge.from)else{continue;};if owner.scope!=mark.scope||owner.source_root!=mark.source_root{continue;}
       // A category with several separately measured segments is not
       // automatically their total or one selected series.

       for sym in exact_symbol_cues(owner){labels.push((sym,Some(*edge),owner));}
    }
    for(symbol,member,owner)in labels{if !charge(work,1){out.complete=false;break 'charts;}
        let mut source_refs=r.source_facts.clone();source_refs.extend(axis_refs.clone());source_refs.extend(mark.source_facts.clone());source_refs.extend(owner.source_facts.clone());let mut subjects=BTreeSet::from([mark.id.clone(),axis.id.clone(),owner.id.clone()]);
        if let Some(m)=member{source_refs.extend(m.source_facts.clone());subjects.extend([m.from.clone(),m.to.clone()]);}
        let source_refs=refs(source_refs);let anchor=Anchor{ns:ns.clone(),source_refs,occurrences:subjects,conditional:true,witness:json!({"actualOriginalCalibratedSourceMeasurementRelationId":r.id,"actualOriginalMeasurementOccurrence":mark.id,"actualOriginalMeasurementAxisOccurrence":axis.id,"actualOriginalSourceQuantitySymbolOccurrence":owner.id,"actualOriginalQuantityMembershipRelation":member.map(|r|&r.id),"actualAdmittedMeasuredMarksSharingLabel":counts.get(&owner.id).map_or(1,BTreeSet::len),"actualMeasuredSegmentNotUnobservedCategoryTotal":true,"actualOriginalMeasurementAttribute":measure,"actualExactPrintedAxisCalibration":cal,"actualOriginalCalibratedSourceMagnitudeNotPhysicalTruth":true})};
        let cost=crate::cognition::engineering::resident_bytes(&anchor.witness)?.saturating_mul(2).saturating_add(512);if bytes.saturating_add(cost)>memory{out.complete=false;continue;}bytes+=cost;
        out.bindings.push(Binding{symbol,anchor,lo:&value-&error,hi:&value+&error,unit:unit.into()});
    }
 }
 // The actual original document table row/column field membership gives
 // a reusable symbol-value binding without searching text by proximity.
 let mut column_edges=BTreeMap::<String,Vec<&Relation>>::new();for r in scene.relations.values().filter(|r|r.source_relation=="source-conditional-table-column-field-membership"&&r.status==Status::Conditional&&!r.source_facts.is_empty()){column_edges.entry(r.to.clone()).or_default().push(r);}
 for relation in scene.relations.values().filter(|r|r.source_relation=="source-conditional-table-row-field-membership"&&r.status==Status::Conditional&&!r.source_facts.is_empty()){
    stop(c)?;if !charge(work,1){out.complete=false;break;}
    let(Some(row),Some(cell))=(scene.occurrences.get(&relation.from),scene.occurrences.get(&relation.to))else{continue;};if row.scope!=cell.scope||row.source_root!=cell.source_root{continue;}let Some(ns)=namespace(cell)else{continue;};
    let Some(w)=relation.source_attributes.iter().find(|w|w["actualOriginalTableId"].is_string()&&w["actualOriginalTableCellWitness"].is_object()&&w["actualOriginalTableRowLabelWitness"].is_object()&&w["actualOriginalTableColumnHeaderWitness"].is_object())else{continue;};
    let (Some(row_text),Some(value_text))=(w["actualOriginalTableRowLabelWitness"]["text"].as_str(),w["actualOriginalTableCellWitness"]["text"].as_str())else{continue;};
    let same_line=|o:&Occurrence,ordinal:u64|o.source_attributes.iter().any(|x|x["actualOriginalTableId"]==w["actualOriginalTableId"]&&x["actualOriginalTableRowOrdinal"]==w["actualOriginalTableRowOrdinal"]&&x["actualOriginalTableColumnOrdinal"]==ordinal);
    let Some(column)=w["actualOriginalTableColumnOrdinal"].as_u64().filter(|x|*x>0)else{continue;};
    if !same_line(row,0)||!same_line(cell,column)||!row.source_cues.iter().any(|q|q.text==row_text&&exact_original_cue(row,q))||!cell.source_cues.iter().any(|q|q.text==value_text&&exact_original_cue(cell,q)){continue;}
    let Some((lo,hi,mut unit))=source_assignment(value_text,registry,work,memory,c)?else{continue;};
    let Some(header_edge)=column_edges.get(&cell.id).filter(|e|e.len()==1).map(|e|e[0])else{continue;};let Some(header)=scene.occurrences.get(&header_edge.from)else{continue;};
    if header.scope!=cell.scope||header.source_root!=cell.source_root{continue;}
    let Some(header_text)=w["actualOriginalTableColumnHeaderWitness"]["text"].as_str()else{continue;};
    if !header.source_cues.iter().any(|q|q.text==header_text&&exact_original_cue(header,q)){continue;}
    let (header_label,header_unit)=if let Some((name,u))=header_text.trim().rsplit_once('('){(name.trim(),u.strip_suffix(')').map(str::trim))}else{(header_text.trim(),None)};
    if let Some(u)=header_unit.filter(|u|!u.is_empty()){let u=u.split_whitespace().collect::<Vec<_>>().join("");if !charge(work,(u.len()as u64).max(1)){out.complete=false;break;}let heading=match registry.resolve(&u,(*work).min(256),memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};if unit=="1"{if heading.is_none(){continue;}unit=u;}else if let Some(h)=heading{let actual=match registry.resolve(&unit,(*work).min(256),memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None};if actual.is_none_or(|a|a.dimension!=h.dimension){continue;}}}
    let mut names=BTreeSet::new();if source_symbol(row_text.trim()){names.insert(row_text.trim().to_owned());}if source_symbol(header_label){names.insert(header_label.to_owned());}
    for symbol in names{
      let mut source_refs=relation.source_facts.clone();source_refs.extend(header_edge.source_facts.clone());source_refs.extend(row.source_facts.clone());source_refs.extend(cell.source_facts.clone());source_refs.extend(header.source_facts.clone());
      let anchor=Anchor{ns:ns.clone(),source_refs:refs(source_refs),occurrences:BTreeSet::from([row.id.clone(),cell.id.clone(),header.id.clone()]),conditional:true,witness:json!({"actualOriginalSourceTableQuantityRowRelationId":relation.id,"actualOriginalSourceTableQuantityColumnRelationId":header_edge.id,"actualOriginalTableCellOccurrence":cell.id,"actualOriginalTableRowLabelOccurrence":row.id,"actualOriginalTableColumnHeaderOccurrence":header.id,"actualOriginalTableQuantityCellWitness":w,"actualOriginalExplicitColumnUnit":header_unit,"actualBareNumericalSourceValueNotPhysicalUnitEvidence":unit=="1","actualOriginalSourceCellNotExternalWorldTruth":true})};
      let cost=crate::cognition::engineering::resident_bytes(&anchor.witness)?.saturating_mul(2).saturating_add(512);if bytes.saturating_add(cost)>memory{out.complete=false;continue;}bytes+=cost;
      out.bindings.push(Binding{symbol,anchor,lo:lo.clone(),hi:hi.clone(),unit:unit.clone()});
    }
 }
 Ok(())
}

#[derive(Clone)]struct SymbolRole{ns:Namespace,id:String,refs:Vec<SourceRef>}
fn symbol_roles(scene:&Scene)->BTreeMap<String,Vec<SymbolRole>>{
 let mut out=BTreeMap::<String,Vec<SymbolRole>>::new();
 for o in scene.occurrences.values(){let Some(ns)=namespace(o)else{continue;};for name in exact_symbol_cues(o){out.entry(name).or_default().push(SymbolRole{ns:ns.clone(),id:o.id.clone(),refs:o.source_facts.clone()});}}
 for r in scene.relations.values(){let Some((cue,proof))=super::super::source_symbol_reference::qualified_projected_reference(scene,r)else{continue;};if !source_symbol(cue.text.trim()){continue;}let Some(ns)=scene.occurrences.get(&r.to).and_then(namespace)else{continue;};out.entry(cue.text.trim().into()).or_default().push(SymbolRole{ns,id:r.to.clone(),refs:proof});}
 out
}
fn bridge(scene:&Scene,world:&Value,symbol:&str,target:&Namespace,source:&Namespace,roles:&BTreeMap<String,Vec<SymbolRole>>,work:&mut u64,c:&AtomicBool)->Result<Option<(Vec<SourceRef>,BTreeSet<String>,Value)>,String>{
 if target==source{return Ok(None);}let Some(rows)=roles.get(symbol)else{return Ok(None);};
 let first=rows.iter().filter(|r|&r.ns==target).collect::<Vec<_>>();let second=rows.iter().filter(|r|&r.ns==source).collect::<Vec<_>>();
 let selected=world["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().filter(|a|a["conditionalSharedSourceRecurrenceSelected"]==true).filter_map(|a|a["actualSourceRelationId"].as_str()).filter_map(|id|scene.relations.get(id)).collect::<Vec<_>>();let mut candidates=vec![];
 for x in &first{for y in &second{
    stop(c)?;if !charge(work,1){return Ok(None);}for r in selected.iter().copied().filter(|r|r.relation==RelationKind::RoleRecurrence&&r.status==Status::Conditional&&(r.from==x.id&&r.to==y.id||r.from==y.id&&r.to==x.id)){
        if !world["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().any(|a|a["actualSourceRelationId"]==r.id&&a["conditionalSharedSourceRecurrenceSelected"]==true){continue;}
        let Some(w)=r.source_attributes.iter().find(|w|w["conditionalMutuallyLeadingNameReference"]==true&&w["actualCompleteCandidateScopeComparison"]==true&&w["conditionalHierarchicallyCorroboratedCrossSourceReference"]==true&&w["actualConflictingLocalRelationPairs"].as_array().is_some_and(Vec::is_empty))else{continue;};
        if w["actualOpaqueOriginalRoleIdentifierReference"]==true&&!super::super::source_cross_media_structure::current_identifier_reference(scene,r,w){continue;}
        if !w["actualIndependentOriginalHierarchicalContextPathAlignments"].as_array().is_some_and(|p|!p.is_empty()&&p.iter().all(|p|p["actualOriginalContextPathAgreement"]==true&&super::super::source_cross_media_structure::current_context_relation_comparison(scene,r,p))){continue;}
        let proof=refs(x.refs.iter().chain(&y.refs).chain(&r.source_facts).cloned().collect());if proof.is_empty(){continue;}
        candidates.push((r.id.clone(),proof,BTreeSet::from([x.id.clone(),y.id.clone()]),json!({"actualOriginalSourceQuantitySymbol":symbol,"actualOriginalCrossSourceQuantityRoleMappingRelationId":r.id,"actualConditionalSameSceneSourceRoleReferences":[x.id,y.id],"actualOriginalSourceRoleMappingNotPhysicalQuantityIdentity":true})));
    }
 }}
 candidates.sort_by(|a,b|a.0.cmp(&b.0));candidates.dedup_by(|a,b|a.0==b.0);
 if candidates.len()!=1{return Ok(None);}let(_,proof,subjects,w)=candidates.pop().unwrap();Ok(Some((proof,subjects,w)))
}
fn outcome_key(n:&Calc)->String{fingerprint(&(&n.bindings,&n.formulas,&n.expression,interval_value(&n.lo,&n.hi),n.dim.wire(),&n.source_refs))}
fn solve_context(scene:&Scene,world:&Value,ns:&Namespace,inventory:&Inventory,owner:&BTreeMap<String,Vec<Binding>>,roles:&BTreeMap<String,Vec<SymbolRole>>,registry:&SourceFormulaUnitRegistry,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(BTreeMap<String,Vec<Calc>>,bool),String>{
 let equations=inventory.equations.iter().filter(|e|&e.anchor.ns==ns).collect::<Vec<_>>();
 let dependencies=equations.iter().flat_map(|e|e.formula.variables.iter().chain(std::iter::once(&e.lhs))).cloned().collect::<BTreeSet<_>>();
 let mut known=BTreeMap::<String,Vec<Calc>>::new();let mut keys=BTreeMap::<String,BTreeSet<String>>::new();let mut bytes=0u64;let mut complete=true;
 for b in inventory.bindings.iter().filter(|b|dependencies.contains(&b.symbol)&&!owner.contains_key(&b.symbol)).chain(owner.values().flatten().filter(|b|dependencies.contains(&b.symbol))){
    stop(c)?;if !charge(work,1){complete=false;break;}
    let mapping=if b.anchor.witness["actualOwnerSuppliedCurrentQuantityScenario"]==true||&b.anchor.ns==ns{None}else{let Some(v)=bridge(scene,world,&b.symbol,ns,&b.anchor.ns,roles,work,c)?else{continue;};Some(v)};
    let Some(mut n)=binding_value(b,registry,work,memory/4,c)?else{continue;};
    if let Some((proof,subject,w))=mapping{n.source_refs=refs(n.source_refs.iter().chain(&proof).cloned().collect());n.subjects.extend(subject);n.witnesses.push(w);n.conditional=true;}
    let key=outcome_key(&n);if !keys.entry(b.symbol.clone()).or_default().insert(key){continue;}
    let cost=magnitude(&n.lo,&n.hi).saturating_mul(16).saturating_add(crate::cognition::engineering::resident_bytes(&json!([&n.source_refs,&n.witnesses,&n.units]))?.saturating_mul(2));
    if bytes.saturating_add(cost)>memory/2{complete=false;continue;}bytes+=cost;known.entry(b.symbol.clone()).or_default().push(n);
 }
 // Monotonic dependency worklist: productive formulas add exact new
 // symbolic source values; cyclic premises cannot re-prove themselves.
 // The selected expression does not have to be a predefined domain rule.
 let mut dependency_inputs=BTreeMap::<String,String>::new();
 loop{
    let mut advanced=false;for e in &equations{stop(c)?;if !charge(work,1){return Ok((known,false));}
        if e.formula.variables.iter().any(|v|!known.get(v).is_some_and(|r|!r.is_empty())){continue;}
        let input=fingerprint(&e.formula.variables.iter().map(|v|(v,keys.get(v))).collect::<Vec<_>>());
        if dependency_inputs.get(&e.id)==Some(&input){continue;}dependency_inputs.insert(e.id.clone(),input);
        let(rows,done)=evaluate_formula(e,&known,work,memory.saturating_sub(bytes)/2,c)?;complete&=done;
        for mut n in rows{if n.bindings.contains_key(&e.lhs){
            // A formula using its own output is a constraint on an
            // existing value, not an ordinary forward definition.
            continue;}
            let key=outcome_key(&n);if !keys.entry(e.lhs.clone()).or_default().insert(key.clone()){continue;}
            n.bindings.insert(e.lhs.clone(),key);
            let cost=magnitude(&n.lo,&n.hi).saturating_mul(16).saturating_add(crate::cognition::engineering::resident_bytes(&json!([&n.bindings,&n.formulas,&n.source_refs,&n.witnesses,&n.units]))?.saturating_mul(2));
            if bytes.saturating_add(cost)>memory/2{complete=false;continue;}bytes+=cost;known.entry(e.lhs.clone()).or_default().push(n);advanced=true;
        }
    }
    if !advanced{break;}
 }
 Ok((known,complete))
}

fn requested_symbols(s:&Interaction,prepared:&Value,objective:&str,goals:&[Atom],symbols:&BTreeSet<String>)->BTreeMap<String,Vec<Value>>{
 let mut out=BTreeMap::<String,Vec<Value>>::new();
 fn collect(v:&Value,w:&Value,symbols:&BTreeSet<String>,out:&mut BTreeMap<String,Vec<Value>>){let mut pending=vec![v];while let Some(v)=pending.pop(){match v{Value::String(name)if symbols.contains(name)=>{out.entry(name.clone()).or_default().push(w.clone());},Value::Array(a)=>pending.extend(a.iter()),Value::Object(o)=>pending.extend(o.values()),_=>{}}}}
 for a in goals{let v=json!(a);collect(&v["arguments"],&json!({"actualRequestedNativeSourceQuantitativeGoal":a}),symbols,&mut out);if symbols.contains(&a.predicate){out.entry(a.predicate.clone()).or_default().push(json!({"actualRequestedNativeSourceQuantitativeGoal":a}));}}
 if prepared["schema"]!="asterion.control.prepared-original-native-source-goal-scopes/1"||prepared["actualOriginalObjectiveSource"]!=s.source||prepared["actualOriginalObjectiveSha256"]!=asterion_store::persistence::hash(objective.as_bytes()){return out;}
 for cl in prepared["actualOriginalSourceNativeClauseScopes"].as_array().into_iter().flatten(){
    let span=&cl["actualOriginalObjectiveSpan"];let(Some(a),Some(b),Some(text))=(span[0].as_u64().and_then(|v|usize::try_from(v).ok()),span[1].as_u64().and_then(|v|usize::try_from(v).ok()),cl["actualOriginalObjectiveClause"].as_str())else{continue;};
    if objective.get(a..b)!=Some(text)||cl["actualOriginalObjectiveClauseSha256"]!=asterion_store::persistence::hash(text.as_bytes()){continue;}
    let qualified=cl["actualNativeOperationCandidateWitnesses"].as_array().into_iter().flatten().any(|w|matches!(w["operationId"].as_str(),Some("source-dimensional-measurement"|"source-topological-consequence"|"source-group-comparison")));
    if !qualified{continue;}
    // Retain original exact symbol boundaries from the acquired numerical
    // goal rather than matching a substring or case-folded variable.
    let mut start=None;for(i,x)in text.char_indices().chain(std::iter::once((text.len(),' '))){if x.is_alphanumeric()||x=='_'{if start.is_none(){start=Some(i);}}else if let Some(st)=start.take(){let word=&text[st..i];if symbols.contains(word){out.entry(word.into()).or_default().push(json!({"actualOriginalGoalClauseSpan":span,"actualExactOriginalRequestedSymbolSpan":[a+st,a+i],"actualNativeAcquiredSourceOperationWitnesses":cl["actualNativeOperationCandidateWitnesses"]}));}}}
 }
 out
}
fn unit_source_refs(s:&Interaction,units:&[Value])->Result<Option<(Vec<SourceRef>,bool)>,String>{
 let docs=s.evidence.explanatory_document_refs()?;let mut refs=vec![];let mut owner=false;
 for w in units{
    if w["digest"]!=fingerprint(&w["body"]){return Ok(None);}
    let b=&w["body"];let(Some(root),Some(sha),Some(scope),Some(text),Some(a),Some(z))=(b["sourceRoot"].as_str(),b["sourceSha256"].as_str(),b["sourceScopeDigest"].as_str(),b["originalDefinitionText"].as_str(),b["originalDefinitionSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),b["originalDefinitionSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()))else{return Ok(None);};
    if b["definitionTextSha256"]!=asterion_store::persistence::hash(text.as_bytes()){return Ok(None);}
    if b["origin"]=="owner-current-exact"{if root!=s.source||s.text.get(a..z)!=Some(text)||sha!=asterion_store::persistence::hash(s.text.as_bytes()){return Ok(None);}owner=true;continue;}
    if !docs.iter().any(|(r,p,k,t)|*r==root&&*p==sha&&k==scope&&t.get(a..z)==Some(text)){return Ok(None);}
    refs.push(SourceRef::SelectedArtifactSpan{source_root:root.into(),source_artifact_sha256:sha.into(),source_byte_span_digest:asterion_store::persistence::hash(text.as_bytes()),source_byte_span:[a as u64,z as u64],source_selected_scope_digest:scope.into()});
 }
 Ok(Some((self::refs(refs),owner)))
}
fn owner_scenario(s:&Interaction,prepared:&Value,objective:&str,inventory:&Inventory,registry:&SourceFormulaUnitRegistry,work:&mut u64,memory:u64,c:&AtomicBool)->Result<BTreeMap<String,Vec<Binding>>,String>{
 let mut out=BTreeMap::new();if prepared["schema"]!="asterion.control.prepared-original-native-source-goal-scopes/1"||prepared["actualOriginalObjectiveSource"]!=s.source||prepared["actualOriginalObjectiveSha256"]!=asterion_store::persistence::hash(objective.as_bytes()){return Ok(out);}
 let symbols=inventory.equations.iter().flat_map(|f|f.formula.variables.iter()).collect::<BTreeSet<_>>();
 let mut seen=BTreeSet::new();
 for cl in prepared["actualOriginalSourceNativeClauseScopes"].as_array().into_iter().flatten(){
    let span=&cl["actualOriginalObjectiveSpan"];let(Some(a),Some(b),Some(text))=(span[0].as_u64().and_then(|v|usize::try_from(v).ok()),span[1].as_u64().and_then(|v|usize::try_from(v).ok()),cl["actualOriginalObjectiveClause"].as_str())else{continue;};
    if objective.get(a..b)!=Some(text)||cl["actualOriginalObjectiveClauseSha256"]!=asterion_store::persistence::hash(text.as_bytes()){continue;}
    for part in text.split([';','\n']){
        stop(c)?;if !charge(work,1){return Ok(out);}let mut body=part.trim().trim_end_matches(['.','?','!']).trim();
        if let Some((prefix,tail))=body.split_once([':',',']){if !prefix.contains('=')&&tail.split_once('=').is_some_and(|(x,_)|source_symbol(x.trim())){body=tail.trim();}}
        let Some((lhs,rhs))=body.split_once('=')else{continue;};let symbol=lhs.trim();
        if !source_symbol(symbol)||!symbols.iter().any(|v|v.as_str()==symbol)||rhs.contains('='){continue;}
        let Some(local)=text.find(body)else{continue;};let exact=[(a+local)as u64,(a+local+body.len())as u64];if !seen.insert(exact){continue;}
        // Decimal comma is only interpreted when the current language
        // witness is French and the spelling is one numeric literal, not
        // as a universal thousands/decimal guess.
        let normalized=if s.language=="fr"&&rhs.bytes().filter(|x|*x==b',').count()==1&&rhs.split_once(',').is_some_and(|(l,r)|l.trim_end().ends_with(|c:char|c.is_ascii_digit())&&r.chars().next().is_some_and(|c|c.is_ascii_digit())){rhs.replace(',',".")}else{rhs.to_owned()};
        let Some((lo,hi,unit))=source_assignment(&normalized,registry,work,memory,c)?else{continue;};
        let anchor=Anchor{ns:(s.source.clone(),asterion_store::persistence::hash(objective.as_bytes())),source_refs:vec![],occurrences:BTreeSet::new(),conditional:true,witness:json!({"actualOwnerSuppliedCurrentQuantityScenario":true,"actualOriginalOwnerQuantityScenarioSource":s.source,"actualOriginalOwnerQuantityScenarioSpan":exact,"actualOriginalOwnerSymbolicQuantityScenarioText":body,"actualOriginalOwnerQuantityScenarioTextSha256":asterion_store::persistence::hash(body.as_bytes()),"actualOriginalOwnerLanguage":s.language,"actualScenarioInputNotOriginalSourceMeasurement":true})};
        out.entry(symbol.to_owned()).or_insert_with(Vec::new).push(Binding{symbol:symbol.into(),anchor,lo,hi,unit});
    }
 }
 Ok(out)
}
fn retained_formula_goals(s:&Interaction,inventory:&Inventory)->BTreeMap<String,Vec<Value>>{
 let prior=&s.discourse["nativeOriginalSourceFormulaGoalContinuity"];
 if prior["schema"]!="asterion.control.native-original-source-formula-goal-continuity/1"||prior["actualCurrentGoalContinuityDigest"]!=fingerprint(&prior["actualOriginalSourceFormulaGoals"]){return BTreeMap::new();}
 let mut out=BTreeMap::new();
 for r in prior["actualOriginalSourceFormulaGoals"].as_array().into_iter().flatten(){
    let(Some(symbol),Some(id))=(r["symbol"].as_str(),r["formulaId"].as_str())else{continue;};
    if inventory.equations.iter().any(|e|e.lhs==symbol&&e.id==id){out.entry(symbol.to_owned()).or_insert_with(Vec::new).push(json!({"actualRetainedOriginalSourceFormulaGoalRevalidated":r,"actualExactCurrentOriginalFormulaEvidenceReopened":true}));}
 }
 out
}
pub(super) fn analyze(scene:&Scene,s:&Interaction,joint:&Value,prepared:&Value,objective:&str,goals:&[Atom],grant:&Value,c:&AtomicBool)->Result<(Value,Vec<(String,super::source_native_spatiotemporal_mechanism::Premise)>),String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let mut work=grant["work"].as_u64().unwrap_or(10000)/6;
 if memory<8192||work==0{return Ok((Value::Null,vec![]));}
 let looks=|t:&str|t.split([';','\n']).any(|s|s.split_once('=').is_some_and(|(a,b)|!b.contains('=')&&source_symbol(a.rsplit_once(':').map_or(a,|(_,w)|w).trim().trim_start_matches('$').trim())));
 let has_scene_formula=scene.occurrences.values().any(|o|o.source_cues.iter().any(|q|looks(&q.text)));
 if !has_scene_formula&&!s.evidence.explanatory_prose_document_refs()?.iter().any(|(_,_,_,t)|looks(t)){return Ok((Value::Null,vec![]));}
 let Some(registry)=SourceFormulaUnitRegistry::acquire(s,c)else{return Ok((Value::Null,vec![]));};
 let mut collect_work=work/2;work=work.saturating_sub(collect_work);let inventory=collect(scene,s,&registry,&mut collect_work,memory/2,c)?;work=work.saturating_add(collect_work);
 if inventory.equations.is_empty(){return Ok((Value::Null,vec![]));}let formulas=inventory.equations.iter().map(|e|e.lhs.clone()).collect::<BTreeSet<_>>();
 let mut requested=requested_symbols(s,prepared,objective,goals,&formulas);let scenario=owner_scenario(s,prepared,objective,&inventory,&registry,&mut work,memory/4,c)?;if !scenario.is_empty()&&(requested.is_empty()||requested.keys().all(|k|scenario.contains_key(k))){let prior=retained_formula_goals(s,&inventory);if !prior.is_empty(){requested=prior;}}if requested.is_empty(){return Ok((Value::Null,vec![]));}
 let namespaces=inventory.equations.iter().filter(|e|requested.contains_key(&e.lhs)).map(|e|e.anchor.ns.clone()).collect::<BTreeSet<_>>();let roles=symbol_roles(scene);
 let source_complete=scene.admission["actualResourceDeferredOriginalGraphProjectionCount"].as_u64().unwrap_or(0)==0&&scene.admission["actualAdaptiveOriginalArtifactProjection"]["actualRemainingObservations"].as_u64().unwrap_or(0)==0;
 let mut rows=vec![];let mut premises=vec![];let mut complete=inventory.complete&&source_complete;let mut bytes=0u64;let mut premise_bytes=0u64;
 for world in scene_worlds(joint){stop(c)?;if work==0{complete=false;break;}let Some(wid)=world["conditionalSceneInterpretationId"].as_str()else{continue;};
    for ns in &namespaces{
      let empty=BTreeMap::new();let variants=if scenario.is_empty(){vec![(false,&empty)]}else{vec![(true,&scenario),(false,&empty)]};
      for (owner_case,inputs)in variants{
        if work==0{complete=false;break;}let mut active_work=if !scenario.is_empty()&&owner_case{work/2}else{work};work=work.saturating_sub(active_work);
        let(known,done)=solve_context(scene,&world,ns,&inventory,inputs,&roles,&registry,&mut active_work,memory/2,c)?;work=work.saturating_add(active_work);complete&=done;
        for (symbol,goal) in &requested{if !inventory.equations.iter().any(|e|&e.anchor.ns==ns&&&e.lhs==symbol){continue;}
            let mut scenario_inputs=vec![];
            if owner_case{
                let mut pending_symbols=vec![symbol.clone()];let mut visited=BTreeSet::new();
                while let Some(x)=pending_symbols.pop(){if !visited.insert(x.clone()){continue;}if !charge(&mut work,1){complete=false;break;}
                    if let Some(inputs)=scenario.get(&x){scenario_inputs.extend(inputs.iter().map(|b|b.anchor.witness.clone()));continue;}
                    for e in inventory.equations.iter().filter(|e|&e.anchor.ns==ns&&e.lhs==x){pending_symbols.extend(e.formula.variables.iter().cloned());}
                }
                if scenario_inputs.is_empty(){continue;}
            }
            let mut candidates=vec![];let mut results=BTreeSet::new();let mut pending=vec![];
            for n in known.get(symbol).into_iter().flatten().filter(|n|!n.formulas.is_empty()&&(!owner_case||n.owner_input)){
                stop(c)?;if !charge(&mut work,1){complete=false;break;}
                let Some((unit,label_proofs))=registry.base_label(&n.dim)else{continue;};
                let mut units=n.units.clone();units.extend(label_proofs);units.sort_by_key(|v|fingerprint(v));units.dedup();
                let Some((unit_refs,owner_context))=unit_source_refs(s,&units)?else{continue;};
                let source_refs=refs(n.source_refs.iter().chain(&unit_refs).cloned().collect());if source_refs.is_empty(){continue;}
                let interval=interval_value(&n.lo,&n.hi);let display=if n.lo==n.hi&&n.lo.numer().bits()+n.lo.denom().bits()<72{format!("{} {}",n.lo,unit)}else if let(Some(lo),Some(hi))=(n.lo.to_f64(),n.hi.to_f64()){format!("approximately [{lo:.8e}, {hi:.8e}] {unit}")}else{format!("[{}, {}] {}",n.lo,n.hi,unit)};
                let key=fingerprint(&(wid,symbol,&n.bindings,&n.formulas,&interval,n.dim.wire(),&source_refs));
                let row=json!({"actualConditionalOriginalSourceFormulaResultId":key,"actualConditionalSceneInterpretationId":wid,"actualOriginalRequestedQuantitySymbol":symbol,
                    "actualOriginalNativeGoalAndSymbolWitnesses":goal,"actualOriginalFormulaDefinitionIds":n.formulas,"actualCoherentOriginalVariableBindingIdentities":n.bindings,
                    "actualDerivedExactSourceQuantityInterval":interval,"actualExistingNativeQuantityBaseUnit":unit,"actualDerivedNativeQuantityDimension":n.dim.wire(),
                    "actualOriginalSourceFormulaAndQuantityWitnesses":n.witnesses,"actualOriginalSourceUnitDefinitionWitnesses":units,
                    "actualOriginalSourceFactReferences":source_refs,"actualOriginalSourceOccurrenceIds":n.subjects,"actualOwnerCurrentUnitDefinitionCondition":owner_context,"actualOwnerSuppliedQuantityScenario":n.owner_input,
                    "actualConditionalOriginalSourceQuantityBindings":n.conditional,"actualOriginalSourceResultPresentation":display,
                    "physicalWorldQuantityOrExternalEffectEstablished":false});
                let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if bytes.saturating_add(cost)>memory/2{complete=false;continue;}bytes+=cost;
                results.insert(fingerprint(&(&interval,n.dim.wire())));
                candidates.push((row,source_refs,n.subjects.clone(),owner_context));
            }
            // Directly supplied original values are independent comparison
            // witnesses, not a replacement for the derived formula answer.
            for n in known.get(symbol).into_iter().flatten().filter(|n|n.formulas.is_empty()&&(!owner_case||n.owner_input)){
                let direct=json!({"actualIndependentlySuppliedOriginalSourceValue":interval_value(&n.lo,&n.hi),"actualOriginalSourceQuantityDimension":n.dim.wire(),"actualOriginalSourceQuantityFactReferences":n.source_refs,"actualOriginalSourceQuantityWitnesses":n.witnesses});let cost=crate::cognition::engineering::resident_bytes(&direct)?.saturating_mul(2);if bytes.saturating_add(cost)>memory/2{complete=false;continue;}bytes+=cost;pending.push(direct);
            }
            let mut opposed=false;for(row,_,_,_)in &candidates{let r=&row["actualDerivedExactSourceQuantityInterval"];let dim=&row["actualDerivedNativeQuantityDimension"];
                let q=|x:&Value|->Option<Q>{let n=x["numerator"].as_str()?.parse::<BigInt>().ok()?;let d=x["denominator"].as_str()?.parse::<BigInt>().ok()?;(!d.is_zero()).then(||Q::new(n,d))};
                for p in &pending{let other=&p["actualIndependentlySuppliedOriginalSourceValue"];if p["actualOriginalSourceQuantityDimension"]!=*dim||q(&r[1]).zip(q(&other[0])).is_some_and(|(x,y)|x<y)||q(&other[1]).zip(q(&r[0])).is_some_and(|(x,y)|x<y){opposed=true;}}
            }
            let unique=results.len()==1&&!opposed&&done&&complete&&inventory.complete&&source_complete;
            for(row,proof,subjects,owner_context)in &candidates{
                if subjects.is_empty()||*owner_context||owner_case||!unique{continue;}let a=atom("source_original_derived_quantity_formula_interval",vec![json!(symbol),row["actualDerivedExactSourceQuantityInterval"].clone(),row["actualDerivedNativeQuantityDimension"].clone(),json!(subjects)],false);
                if a.validate(true).is_err(){continue;}
                let witness=json!({"actualOriginalSourceQuantityFormulaResultId":row["actualConditionalOriginalSourceFormulaResultId"],"actualExactSourceFormulaResultReceiptDigest":fingerprint(row),"actualCompetingResultsOrOpposingSourceValue":!unique,"actualSourceFormulaArithmeticNotWorldTruth":true});
                let cost=crate::cognition::engineering::resident_bytes(&json!([&witness,&proof]))?.saturating_mul(2).saturating_add(512);
                if premise_bytes.saturating_add(cost)>memory/4{complete=false;continue;}premise_bytes+=cost;
                premises.push((wid.into(),super::source_native_spatiotemporal_mechanism::Premise{atom:a,subjects:subjects.iter().cloned().collect(),refs:proof.clone(),witness}));
            }
            rows.push(json!({"actualConditionalSourceFormulaWorld":wid,"actualOriginalFormulaSourceNamespace":ns,"actualOwnerSuppliedQuantityScenario":owner_case,"actualRequestedSourceQuantitySymbol":symbol,
                "actualOriginalNativeGoalBindingWitnesses":goal,"actualCurrentOwnerDependentFormulaScenarioInputs":scenario_inputs,"actualOriginalSourceFormulaResultAlternatives":candidates.into_iter().map(|x|x.0).collect::<Vec<_>>(),
                "actualIndependentOriginalSourceValueAlternatives":pending,"actualDistinctDerivedQuantityResults":results.len(),
                "actualSourceValueAndCalculatedConsequenceOpposition":opposed,"actualUniqueFormulaResultWithinCurrentAdmittedWorld":unique,"actualMathematicalAgreementNotPhysicalReferentIdentity":true,
                "actualUnresolvedFormulaOrVariableBinding":results.is_empty(),"actualMissingSourceValueNotZeroOrFalse":true}));
        }
      }
    }
 }
 let mut alternatives=BTreeMap::<String,BTreeSet<String>>::new();for row in &rows{let key=fingerprint(&(&row["actualOriginalFormulaSourceNamespace"],&row["actualRequestedSourceQuantitySymbol"],&row["actualOwnerSuppliedQuantityScenario"]));let values=row["actualOriginalSourceFormulaResultAlternatives"].as_array().into_iter().flatten().map(|r|fingerprint(&(&r["actualDerivedExactSourceQuantityInterval"],&r["actualDerivedNativeQuantityDimension"]))).collect::<BTreeSet<_>>();alternatives.entry(key).or_default().insert(fingerprint(&values));}
 for row in &mut rows{let key=fingerprint(&(&row["actualOriginalFormulaSourceNamespace"],&row["actualRequestedSourceQuantitySymbol"],&row["actualOwnerSuppliedQuantityScenario"]));row["actualCompetingRetainedSourceWorldFormulaResults"]=json!(alternatives.get(&key).is_some_and(|r|r.len()>1));}
 if !complete{premises.clear();}
 Ok((json!({"schema":VERSION,"actualOriginalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"actualOriginalSourceFormulaQuantityWorlds":rows,
    "actualOriginalFormulaDependencySearchCompleteWithinGrant":complete,"actualOriginalFormulaCount":inventory.equations.len(),"actualOriginalMeasuredOrAttributedSourceQuantityBindingCount":inventory.bindings.len(),
    "actualOriginalSourceScopeAndDimensionalConstraintsPreserved":true,"physicalWorldTruthOrExecutionAuthorized":false}),premises))
}

pub(super) fn statements(v:&Value)->Vec<String>{
 if v["schema"]!=VERSION{return vec![];}let mut out=vec![];
 for row in v["actualOriginalSourceFormulaQuantityWorlds"].as_array().into_iter().flatten(){
    let Some(symbol)=row["actualRequestedSourceQuantitySymbol"].as_str()else{continue;};let results=row["actualOriginalSourceFormulaResultAlternatives"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if results.is_empty(){out.push(format!("The original source defines ‘{symbol}’, but a source-supported variable binding or compatible dimensional calculation is still unresolved."));continue;}
    let scenario=row["actualOwnerSuppliedQuantityScenario"]==true;let values=results.iter().filter_map(|r|r["actualOriginalSourceResultPresentation"].as_str()).collect::<BTreeSet<_>>();
    let text=values.into_iter().collect::<Vec<_>>().join(" or ");
    if v["actualOriginalFormulaDependencySearchCompleteWithinGrant"]==true&&row["actualUniqueFormulaResultWithinCurrentAdmittedWorld"]==true&&row["actualCompetingRetainedSourceWorldFormulaResults"]!=true{out.push(format!("{} applying the original formula gives ‘{symbol}’ = {text}. The interval retains original measurement uncertainty.",if scenario{"Using your currently supplied quantity scenario rather than changing the original source,"}else{"Under the original source quantities,"}));}
    else{out.push(format!("{} gives conditional alternatives for ‘{symbol}’: {text}. Competing source bindings, source worlds, dimensional evidence or unfinished comparison prevent a unique conclusion.",if scenario{"Your supplied quantity scenario"}else{"The original formula"}));}
    if row["actualSourceValueAndCalculatedConsequenceOpposition"]==true{out.push(format!("The original source also supplies a value for ‘{symbol}’ that conflicts with at least one calculated interval; the opposing evidence remains separate."));}
 }
 out
}

/// Retain only exact source formula IDs and target symbols, never a
/// hypothetical quantity as a source observation. The next current owner
/// correction can reuse these targets only after actual original formula
/// text and source identities have been recovered anew.
pub(super) fn remember(s:&mut Interaction,state:&Value){
 if state["schema"]!=VERSION{return;}
 let mut goals=BTreeSet::<(String,String)>::new();
 for r in state["actualOriginalSourceFormulaQuantityWorlds"].as_array().into_iter().flatten(){let Some(symbol)=r["actualRequestedSourceQuantitySymbol"].as_str()else{continue;};for f in r["actualOriginalSourceFormulaResultAlternatives"].as_array().into_iter().flatten().flat_map(|v|v["actualOriginalSourceFormulaDefinitionIds"].as_array().into_iter().flatten()).filter_map(Value::as_str){goals.insert((symbol.to_owned(),f.to_owned()));}}
 if goals.is_empty(){return;}let rows=goals.into_iter().map(|(symbol,id)|json!({"symbol":symbol,"formulaId":id})).collect::<Vec<_>>();
 if s.discourse.is_null(){s.discourse=json!({});}s.discourse["nativeOriginalSourceFormulaGoalContinuity"]=json!({"schema":"asterion.control.native-original-source-formula-goal-continuity/1","actualCurrentGoalContinuityDigest":fingerprint(&rows),"actualOriginalSourceFormulaGoals":rows});
}
