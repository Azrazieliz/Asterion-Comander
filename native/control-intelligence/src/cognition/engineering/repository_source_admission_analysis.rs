//! Cross-representation admission witnesses. Reopen exact predicates from
//! the investigated implementation and compare their structural prerequisites
//! against source material supplied with the *current* objective. Such an
//! exclusion is an observed representation mismatch, not itself proof of a
//! defective guard, or permission to weaken an effect or authority boundary.
use super::*;
use syn::{
    parse::{Parse, ParseStream},
    spanned::Spanned,
    visit::{self, Visit},
    Expr, Item, ItemFn, Pat,
};
type R<T> = Result<T, String>;
fn path(e: &Expr) -> Option<String> {
    match e {
        Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
            Some(p.path.segments[0].ident.to_string())
        }
        Expr::Reference(v) => path(&v.expr),
        Expr::Paren(v) => path(&v.expr),
        _ => None,
    }
}
fn string(e: &Expr) -> Option<String> {
    if let Expr::Lit(l) = e {
        if let syn::Lit::Str(t) = &l.lit {
            return Some(t.value());
        }
    }
    None
}
fn tail(f: &ItemFn) -> Option<&Expr> {
    match f.block.stmts.as_slice() {
        [syn::Stmt::Expr(e, None)] => Some(e),
        _ => None,
    }
}
fn params(f: &ItemFn) -> Option<Vec<String>> {
    f.sig
        .inputs
        .iter()
        .map(|p| {
            let syn::FnArg::Typed(p) = p else { return None };
            let Pat::Ident(i) = p.pat.as_ref() else {
                return None;
            };
            Some(i.ident.to_string())
        })
        .collect()
}
fn selector(e: &Expr, root: &str) -> Option<Vec<String>> {
    match e {
        Expr::Reference(x) => selector(&x.expr, root),
        Expr::Paren(x) => selector(&x.expr, root),
        Expr::Path(_) if path(e).as_deref() == Some(root) => Some(vec![]),
        Expr::Index(x) => {
            let mut p = selector(&x.expr, root)?;
            p.push(string(&x.index)?);
            Some(p)
        }
        _ => None,
    }
}
#[derive(Clone)]
struct Discriminator {
    field: Vec<String>,
    function: String,
    span: [usize; 2],
}
fn discriminators(items: &[Item]) -> BTreeMap<String, Discriminator> {
    let mut out = BTreeMap::new();
    for item in items {
        let Item::Fn(f) = item else { continue };
        let Some(args) = params(f).filter(|a| a.len() == 1) else {
            continue;
        };
        let Some(Expr::MethodCall(default)) = tail(f) else {
            continue;
        };
        if default.method != "unwrap_or"
            || default.args.len() != 1
            || string(&default.args[0]).is_none()
        {
            continue;
        }
        let Expr::MethodCall(convert) = default.receiver.as_ref() else {
            continue;
        };
        if convert.method != "as_str" || !convert.args.is_empty() {
            continue;
        }
        let Some(field) = selector(&convert.receiver, &args[0]).filter(|p| !p.is_empty()) else {
            continue;
        };
        let sp = f.span().byte_range();
        let name = f.sig.ident.to_string();
        out.insert(
            name.clone(),
            Discriminator {
                field,
                function: name,
                span: [sp.start, sp.end],
            },
        );
    }
    out
}
fn array_helpers(items: &[Item]) -> BTreeMap<String, [usize; 2]> {
    let mut out = BTreeMap::new();
    for item in items {
        let Item::Fn(f) = item else { continue };
        let Some(args) = params(f).filter(|a| a.len() == 2) else {
            continue;
        };
        let Some(Expr::MethodCall(default)) = tail(f) else {
            continue;
        };
        if default.method != "unwrap_or"
            || default.args.len() != 1
            || !matches!(&default.args[0],Expr::Reference(a)if matches!(a.expr.as_ref(),Expr::Array(v)if v.elems.is_empty()))
        {
            continue;
        }
        let Expr::MethodCall(map) = default.receiver.as_ref() else {
            continue;
        };
        if map.method != "map"
            || map.args.len() != 1
            || !matches!(&map.args[0],Expr::Path(p)if p.path.segments.last().is_some_and(|s|s.ident=="as_slice"))
        {
            continue;
        }
        let Expr::MethodCall(array) = map.receiver.as_ref() else {
            continue;
        };
        if array.method != "as_array" || !array.args.is_empty() {
            continue;
        }
        let Expr::Index(index) = array.receiver.as_ref() else {
            continue;
        };
        if path(&index.expr).as_deref() != Some(&args[0])
            || path(&index.index).as_deref() != Some(&args[1])
        {
            continue;
        }
        let span = f.span().byte_range();
        out.insert(f.sig.ident.to_string(), [span.start, span.end]);
    }
    out
}
fn discriminator_call<'a, 'b>(
    e: &'b Expr,
    helpers: &'a BTreeMap<String, Discriminator>,
) -> Option<(&'a Discriminator, &'b Expr)> {
    let Expr::Call(call) = e else { return None };
    if call.args.len() != 1 {
        return None;
    }
    Some((helpers.get(&path(&call.func)?)?, call.args.first()?))
}
fn literal_pat(p: &Pat) -> Option<BTreeSet<String>> {
    match p {
        Pat::Lit(l) => match &l.lit {
            syn::Lit::Str(s) => Some(BTreeSet::from([s.value()])),
            _ => None,
        },
        Pat::Or(o) => {
            let mut out = BTreeSet::new();
            for p in &o.cases {
                out.extend(literal_pat(p)?);
            }
            Some(out)
        }
        _ => None,
    }
}
/// Discover an actual typed role accessor from the investigated source.
//// A matching source discriminant and string field are extracted from its
/// implementation, not a predeclared language role inventory.
#[derive(Clone)]
struct RoleAccessor {
    function: String,
    span: [usize; 2],
    discriminator: Discriminator,
    discriminant: String,
    field: Vec<String>,
}
fn unparen(e:&Expr)->&Expr{if let Expr::Paren(p)=e{unparen(&p.expr)}else{e}}
fn accessor_condition<'a>(e:&Expr,root:&str,helpers:&'a BTreeMap<String,Discriminator>)->Option<(&'a Discriminator,String)>{
 let Expr::Binary(b)=unparen(e)else{return None;};if !matches!(b.op,syn::BinOp::Eq(_)){return None;}
 let ((d,operand),lit)=discriminator_call(&b.left,helpers).zip(string(&b.right)).or_else(||discriminator_call(&b.right,helpers).zip(string(&b.left)))?;
 (path(operand).as_deref()==Some(root)).then_some((d,lit))
}
fn role_accessors(items:&[Item],helpers:&BTreeMap<String,Discriminator>)->Vec<RoleAccessor>{
 let mut out=vec![];for item in items{
  let Item::Fn(f)=item else{continue};let Some(args)=params(f).filter(|a|a.len()==1)else{continue;};let Some(Expr::MethodCall(flatten))=tail(f)else{continue;};
  if flatten.method!="flatten"||!flatten.args.is_empty(){continue;}
  let Expr::MethodCall(then)=flatten.receiver.as_ref()else{continue;};if then.method!="then"||then.args.len()!=1{continue;}
  let Some((discriminator,discriminant))=accessor_condition(&then.receiver,&args[0],helpers)else{continue;};
  let Expr::Closure(cl)=&then.args[0]else{continue;};if !cl.inputs.is_empty(){continue;}
  let Expr::MethodCall(read)=cl.body.as_ref()else{continue;};if read.method!="as_str"||!read.args.is_empty(){continue;}
  let Some(field)=selector(&read.receiver,&args[0]).filter(|p|!p.is_empty())else{continue;};let span=f.span().byte_range();
  out.push(RoleAccessor{function:f.sig.ident.to_string(),span:[span.start,span.end],discriminator:discriminator.clone(),discriminant,field});
 }out
}
/// Construct a new reusable, read-only tree observation procedure from the
/// actual role accessors and original discriminant identities. It never
/// interprets/executes the inspected source or equates an observed reference
/// with an effect-free operand. Distinct equal labels retain their paths.
fn observation_program(source:&str,roles:&[RoleAccessor],input:&Value)->Option<Value>{
 if roles.is_empty(){return None;}let mut helpers=BTreeMap::<String,String>::new();let mut arms=String::new();let mut portable_arms=String::new();let mut witnesses=vec![];
 for r in roles{
  helpers.entry(r.discriminator.function.clone()).or_insert(source.get(r.discriminator.span[0]..r.discriminator.span[1])?.to_owned());
  if helpers.insert(r.function.clone(),source.get(r.span[0]..r.span[1])?.to_owned()).is_some(){return None;}
  let kind=serde_json::to_string(&r.discriminant).ok()?;let field=serde_json::to_string(&r.field).ok()?;
  arms.push_str(&format!("if let Some(role) = {}(node) {{ references.push(json!({{\"actualSourceDiscriminant\":{kind},\"actualObservedRole\":role,\"actualSourceNodePath\":path,\"actualObservedRoleFieldPath\":{field}}})); }}\n",r.function));
    let discriminator_path=serde_json::to_string(&r.discriminator.field).ok()?;
  portable_arms.push_str(&format!("            if read_path(node, {discriminator_path}) == {kind}:\n                role = read_path(node, {field})\n                if isinstance(role, str):\n                    references.append({{\"actualSourceDiscriminant\": {kind}, \"actualObservedRole\": role, \"actualSourceNodePath\": path, \"actualObservedRoleFieldPath\": {field}}})\n"));
witnesses.push(json!({"actualOriginalAccessor":r.function,"actualOriginalAccessorSpan":r.span,"actualOriginalDiscriminator":r.discriminator.function,"actualOriginalDiscriminatorSpan":r.discriminator.span,"actualOriginalDiscriminatorFieldPath":r.discriminator.field,"actualOriginalDiscriminant":r.discriminant,"actualOriginalRoleFieldPath":r.field}));
 }
 // A new algorithm closes the structural traversal. Every accessor body
 // remains byte-for-byte original, while the independent traversal is
 // generated from the discovered accessor interfaces.
 let definitions=helpers.values().cloned().collect::<Vec<_>>().join("\n");
 let program=format!(r#"use serde_json::{{json,Value}};
{definitions}
fn main() {{
 let input:Value=serde_json::from_reader(std::io::stdin()).expect("original structural observation input");
 let mut stack=vec![(&input,Vec::<Value>::new())];
 let mut references=Vec::<Value>::new();let mut visited=0u64;
 while let Some((node,path))=stack.pop() {{
  visited+=1;
  {arms}
  match node {{
   Value::Object(object)=>{{for (key,child) in object.iter().rev(){{if child.is_object()||child.is_array(){{let mut p=path.clone();p.push(json!(key));stack.push((child,p));}}}}}},
   Value::Array(array)=>{{for (i,child) in array.iter().enumerate().rev(){{if child.is_object()||child.is_array(){{let mut p=path.clone();p.push(json!(i));stack.push((child,p));}}}}}},
   _=>{{}}
  }}
 }}
 println!("{{}}",json!({{"actualSourceRoleOccurrences":references,"actualVisitedStructuralNodes":visited,"actualRuntimeEffectsOrAliasSafetyEstablished":false}}));
}}
"#);
  // Lower the same discovered role contracts to an independently
 // executable source-only portable computation. This representation uses
 // value operations only and can enter the existing native acquisition
 // pipeline; it is not qualified until that pipeline actually executes it.
 let portable=format!(r#"def read_path(node, keys):
    value = node
    for key in keys:
        if not isinstance(value, dict):
            return None
        value = value.get(key)
    return value

def observe_source_roles(original):
    stack = [{{"node": original, "path": []}}]
    references = []
    visited = 0
    while len(stack) > 0:
        item = stack.pop()
        node = item["node"]
        path = item["path"]
        visited = visited + 1
        if isinstance(node, dict):
{portable_arms}            for key, child in node.items():
                if isinstance(child, dict) or isinstance(child, list):
                    stack.append({{"node": child, "path": path + [key]}})
        elif isinstance(node, list):
            for index, child in enumerate(node):
                if isinstance(child, dict) or isinstance(child, list):
                    stack.append({{"node": child, "path": path + [index]}})
    return {{"actualSourceRoleOccurrences": references, "actualVisitedStructuralNodes": visited, "actualRuntimeEffectsOrAliasSafetyEstablished": False}}
"#);
 let portable_candidate=json!({"language":"python","source":portable,"sourceSha256":asterion_store::persistence::hash(portable.as_bytes()),"entry":{"language":"python","module":"derived_structural_observation","symbol":"observe_source_roles"},"actualAcquiredSourceRoleContractsProjectedFromOriginalImplementation":true,"actualNativeImportOrExecutionEstablished":false,"actualIndependentTransferStillRequired":true,"externalEffectsAuthorized":false});
Some(json!({"schema":"asterion.control.derived-native-structural-observation-program/1","language":"rust","source":program,"sourceSha256":asterion_store::persistence::hash(program.as_bytes()),"actualOriginalAcquiredAccessorContracts":witnesses,"stdinOriginalSourceNode":input,"actualNovelRoleTraversalSourceConstructed":true,"actualPortableObservationSourceCandidate":portable_candidate,"actualOriginalAccessorsPreserved":true,"actualCompilationAndExecutionPerformed":false,"actualIndependentTransferStillRequired":true,"actualObservedRoleNotEffectFreeExecutionProof":true,"externalEffectsAuthorized":false}))
}
struct Matches {
    expr: Expr,
    pattern: Pat,
}
impl Parse for Matches {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let expr = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let pattern = Pat::parse_multi_with_leading_vert(input)?;
        if !input.is_empty() {
            return Err(input.error("only source literal alternatives"));
        }
        Ok(Self { expr, pattern })
    }
}
#[derive(Clone)]
struct Guard {
    source_function: String,
    source_span: [usize; 2],
    discriminator: Discriminator,
    root_values: Option<BTreeSet<String>>,
    path: Vec<String>,
    allowed: BTreeSet<String>,
    root_binding: String,
    array_helper: Option<[usize; 2]>,
}
fn equality_guards(
    e: &Expr,
    root: &str,
    values: &BTreeSet<String>,
    helpers: &BTreeMap<String, Discriminator>,
    fn_name: &str,
    out: &mut Vec<Guard>,
) {
    match e {
        Expr::Paren(p) => equality_guards(&p.expr, root, values, helpers, fn_name, out),
        Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_)) => {
            equality_guards(&b.left, root, values, helpers, fn_name, out);
            equality_guards(&b.right, root, values, helpers, fn_name, out);
        }
        Expr::Binary(b) if matches!(b.op, syn::BinOp::Eq(_)) => {
            let candidate = discriminator_call(&b.left, helpers)
                .zip(string(&b.right))
                .or_else(|| discriminator_call(&b.right, helpers).zip(string(&b.left)));
            let Some(((d, operand), allowed)) = candidate else {
                return;
            };
            let Some(p) = selector(operand, root) else {
                return;
            };
            if p.is_empty() {
                return;
            }
            let s = e.span().byte_range();
            out.push(Guard {
                source_function: fn_name.into(),
                source_span: [s.start, s.end],
                discriminator: d.clone(),
                root_values: Some(values.clone()),
                path: p,
                allowed: BTreeSet::from([allowed]),
                root_binding: root.into(),
                array_helper: None,
            });
        }
        _ => {}
    }
}
struct Guards<'a> {
    helpers: &'a BTreeMap<String, Discriminator>,
    arrays: &'a BTreeMap<String, [usize; 2]>,
    fn_name: String,
    rows: Vec<Guard>,
}
impl<'a, 'ast> Visit<'ast> for Guards<'a> {
    fn visit_expr_match(&mut self, v: &'ast syn::ExprMatch) {
        if let Some((_, root)) = discriminator_call(&v.expr, self.helpers) {
            if let Some(root) = path(root) {
                for arm in &v.arms {
                    if arm.guard.is_none() {
                        if let Some(values) = literal_pat(&arm.pat) {
                            equality_guards(
                                &arm.body,
                                &root,
                                &values,
                                self.helpers,
                                &self.fn_name,
                                &mut self.rows,
                            );
                        }
                    }
                }
            }
        }
        visit::visit_expr_match(self, v);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        // A declared array accessor, iter(), and all() express a necessary
        // per-occurrence admission test. Match only a literal discriminant test,
        // not arbitrary closure bodies or predicates with unknown side effects.
        if m.method == "all" && m.args.len() == 1 {
            if let Expr::MethodCall(iter) = m.receiver.as_ref() {
                if iter.method == "iter" && iter.args.is_empty() {
                    if let Expr::Call(access) = iter.receiver.as_ref() {
                        if access.args.len() == 2
                            && path(&access.func).is_some_and(|n| self.arrays.contains_key(&n))
                            && path(&access.args[0]).is_some()
                        {
                            if let Some(key) = string(&access.args[1]) {
                                if let Expr::Closure(cl) = &m.args[0] {
                                    if cl.inputs.len() == 1 {
                                        if let Pat::Ident(arg) = &cl.inputs[0] {
                                            if let Expr::Macro(mac) = cl.body.as_ref() {
                                                if mac.mac.path.is_ident("matches") {
                                                    if let Ok(mm) = syn::parse2::<Matches>(
                                                        mac.mac.tokens.clone(),
                                                    ) {
                                                        if let Some((d, operand)) =
                                                            discriminator_call(
                                                                &mm.expr,
                                                                self.helpers,
                                                            )
                                                        {
                                                            if path(operand).as_deref()
                                                                == Some(
                                                                    arg.ident.to_string().as_str(),
                                                                )
                                                            {
                                                                if let Some(allowed) =
                                                                    literal_pat(&mm.pattern)
                                                                {
                                                                    let s = m.span().byte_range();
                                                                    self.rows.push(Guard {
                                                                        source_function: self
                                                                            .fn_name
                                                                            .clone(),
                                                                        source_span: [
                                                                            s.start, s.end,
                                                                        ],
                                                                        discriminator: d.clone(),
                                                                        root_values: None,
                                                                        path: vec![key],
                                                                        allowed,
                                                                        root_binding: path(
                                                                            &access.args[0],
                                                                        )
                                                                        .unwrap(),
                                                                        array_helper: path(
                                                                            &access.func,
                                                                        )
                                                                        .and_then(|f| {
                                                                            self.arrays
                                                                                .get(&f)
                                                                                .copied()
                                                                        }),
                                                                    });
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        visit::visit_expr_method_call(self, m);
    }
    fn visit_item(&mut self, _: &'ast Item) {} // separate lexical owner
}
/// Derive an inert isolated executable from the exact selected gate and
/// its locally verified helper definitions. It consumes the original AST
/// node at runtime and prints the actual predicate result. No desired
/// result, change to source, or permission to compile/execute is embedded.
fn probe_candidate(source: &str, guard: &Guard, predicate: &str, input: &Value) -> Option<Value> {
    let discriminator = source.get(guard.discriminator.span[0]..guard.discriminator.span[1])?;
    let array = if let Some([a, b]) = guard.array_helper {
        source.get(a..b)?
    } else {
        ""
    };
    let root = &guard.root_binding;
    // The helper and root were derived from the exact syntax; arbitrary
    // interpolated source text and external dependencies are not admitted.
    let source_text=format!("use serde_json::Value;\n{discriminator}\n{array}\nfn main() {{ let observed: Value = serde_json::from_reader(std::io::stdin()).expect(\"original structural input\"); let {root} = &observed; let accepted: bool = {predicate}; println!(\"{{}}\", accepted); }}\n");
    Some(
        json!({"schema":"asterion.control.original-source-predicate-probe/1","language":"rust","source":source_text,"sourceSha256":asterion_store::persistence::hash(source_text.as_bytes()),"stdinOriginalSourceNode":input,"actualOriginalInputNodeSha256":asterion_store::persistence::hash(input.to_string().as_bytes()),"actualOriginalHelperSpans":{"actualDiscriminator":guard.discriminator.span,"actualArrayAccessor":guard.array_helper},"actualOriginalPredicateSpan":guard.source_span,"actualOutputMeaning":"boolean result of isolated exact original predicate","actualIndependentExpectedResultNotProvided":true,"actualCompilationAndExecutionPerformed":false,"actualOriginalProgramWholeBehaviorEstablished":false,"externalEffectsAuthorized":false}),
    )
}
fn value_at<'a>(mut v: &'a Value, path: &[String]) -> Option<&'a Value> {
    for k in path {
        v = v.get(k)?;
    }
    Some(v)
}
fn original_path_header(line: &str) -> Option<&str> {
    let v = line.trim_end_matches(['\n', '\r']).strip_suffix(':')?;
    (!v.is_empty()
        && v.ends_with(".py")
        && !v.contains(char::is_whitespace)
        && v.split('/').all(|p| !p.is_empty() && p != ".." && p != "."))
    .then_some(v)
}
// Only explicit file-labelled source excerpts are analyzed. Natural
// language words are never converted into fictitious source input.
pub(super) fn has_explicit_original_source_material(objective:&str)->bool{
 objective.split_inclusive('\n').any(|line|original_path_header(line).is_some())
}
fn embedded_python(
    objective: &str,
    memory: u64,
    c: &AtomicBool,
) -> R<Vec<(String, usize, String, Value)>> {
    let mut starts = Vec::new();
    let mut offset = 0;
    for line in objective.split_inclusive('\n') {
        if let Some(path) = original_path_header(line) {
            starts.push((path.to_owned(), offset, offset + line.len()));
        } else if line.trim_end().ends_with(".md:") || line.trim_end().ends_with(".rs:") {
            starts.push((String::new(), offset, offset + line.len()));
        }
        offset += line.len();
    }
    let mut out = Vec::new();
    let mut used = 0;
    for (i, (path, _, a)) in starts.iter().enumerate() {
        if c.load(Ordering::Acquire) {
            return Err("E_CANCELLED: current cross-representation source admission".into());
        }
        if path.is_empty() {
            continue;
        }
        let z = starts.get(i + 1).map(|r| r.1).unwrap_or(objective.len());
        let Some(raw) = objective.get(*a..z) else {
            continue;
        };
        if raw.trim().is_empty() {
            continue;
        }
        let source = raw.trim_end().to_owned();
        if used + source.len() as u64 > memory / 8 {
            break;
        }
        if let Ok(ast) = super::super::super::python_syntax::module(&source, memory / 8) {
            used += resident_bytes(&ast)?.saturating_add(source.len() as u64);
            if used > memory / 3 {
                break;
            }
            out.push((path.clone(), *a, source, ast));
        }
    }
    Ok(out)
}
pub(super) fn analyze(files: &[Value], objective: &str, memory: u64, c: &AtomicBool) -> R<Value> {
    let inputs = embedded_python(objective, memory, c)?;
    let mut witnesses = vec![];
    let mut probes = BTreeMap::<String, Value>::new();
    let mut observation_programs=BTreeMap::<String,Value>::new();
    let mut retained = 0u64;
    let mut scanned = 0u64;
    let mut deferred = false;
    if inputs.is_empty() {
        return Ok(Value::Null);
    }
    for file in files
        .iter()
        .filter(|v| v["path"].as_str().is_some_and(|p| p.ends_with(".rs")))
    {
        if c.load(Ordering::Acquire) {
            return Err("E_CANCELLED: original implementation structural predicates".into());
        }
        let path = file["path"].as_str().unwrap_or("");
        let Some(source) = file["source"].as_str() else {
            continue;
        };
        if (source.len() as u64).saturating_mul(16)>memory/4 { deferred=true; break; }
        scanned = scanned.saturating_add(source.len() as u64);
        if scanned > memory / 3 {
            deferred = true;
            break;
        }

        let Ok(parsed) = syn::parse_file(source) else {
            continue;
        };
        let helpers = discriminators(&parsed.items);
        if helpers.is_empty() {
            continue;
        }
        let arrays = array_helpers(&parsed.items);
        let role_accessors=role_accessors(&parsed.items,&helpers);
        for item in &parsed.items {
            let Item::Fn(f) = item else { continue };
            let signature = f.sig.span().byte_range();
            let mut collector = Guards {
                helpers: &helpers,
                arrays: &arrays,
                fn_name: f.sig.ident.to_string(),
                rows: vec![],
            };
            collector.visit_block(&f.block);
            for guard in &collector.rows {
                let Some(predicate) = source.get(guard.source_span[0]..guard.source_span[1]) else {
                    continue;
                };
                if c.load(Ordering::Acquire) {
                    return Err("E_CANCELLED: original observed input comparison".into());
                }
                for (input_path, origin, input, ast) in &inputs {
                    let mut lines = vec![0];
                    for (i, b) in input.bytes().enumerate() {
                        if b == b'\n' {
                            lines.push(i + 1);
                        }
                    }
                    walk(ast, 0, &mut |node| {
                        if deferred {
                            return;
                        }
                        let selected = if let Some(values) = &guard.root_values {
                            if !value_at(node, &guard.discriminator.field)
                                .and_then(Value::as_str)
                                .is_some_and(|s| values.contains(s))
                            {
                                return;
                            }
                            value_at(node, &guard.path).into_iter().collect::<Vec<_>>()
                        } else if guard.array_helper.is_some() {
                            value_at(node, &guard.path)
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                                .collect::<Vec<_>>()
                        } else {
                            return;
                        };
                        for item in selected {
                            let Some(observed) =
                                value_at(item, &guard.discriminator.field).and_then(Value::as_str)
                            else {
                                continue;
                            };
                            if guard.allowed.contains(observed) {
                                continue;
                            }
                            let Some((a, z)) = span(item, &lines, input.len()) else {
                                continue;
                            };
                            let Some((parent_a, parent_z)) = span(node, &lines, input.len()) else {
                                continue;
                            };
                            let Some(fragment) = input.get(a..z) else {
                                continue;
                            };
                            let Some(parent) = input.get(parent_a..parent_z) else {
                                continue;
                            };
                            let probe = probe_candidate(source, guard, predicate, node);
                            let probe_id = probe.as_ref().map(|p| {
                                asterion_store::persistence::hash(p.to_string().as_bytes())
                            });
                            let row = json!({"actualImplementationSourcePath":path,"actualImplementationSourceSha256":file["sha256"],"actualImplementationFunction":guard.source_function,"actualOriginalImplementationDeclarationStart":signature.start,"actualRetainedSourceEffectGraphFunctionId":Value::Null,"actualControlFlowGraphAcquisitionRequired":true,"actualOriginalPredicateSpan":guard.source_span,"actualOriginalPredicateText":predicate,"actualDiscriminatorDefinition":guard.discriminator.function,"actualDiscriminatorDefinitionSpan":guard.discriminator.span,"actualDiscriminatorFieldPath":guard.discriminator.field,"actualNecessaryInputPath":guard.path,"actualAllowedLiteralDiscriminants":guard.allowed,"actualObservedDiscriminantOutsideAdmittedSet":observed,"actualSourceInputPath":input_path,"actualInputFragment":fragment,"actualParentInputFragment":parent,"actualOriginalDerivedProbeCandidateId":probe_id,"actualInputOwnerUtteranceByteSpan":[origin+a,origin+z],"actualParentInputOwnerUtteranceByteSpan":[origin+parent_a,origin+parent_z],"actualOriginalParentInputDiscriminator":value_at(node,&guard.discriminator.field),"actualStructuralPredicateFalseIfReachedWithTheseExactOperands":true,"actualRuntimeReachabilityOrDefectEstablished":false,"actualPreserveEffectAndAuthorizationBoundary":true});
                            let extent = resident_bytes(&row).unwrap_or(u64::MAX);
                            if retained.saturating_add(extent) > memory / 8 {
                                deferred = true;
                                break;
                            }
                            retained += extent;
                            witnesses.push(row);
                            if !observation_programs.values().any(|r|r["actualOriginalAccessorSourcePath"]==path&&r["actualOriginalAccessorSourceSha256"]==file["sha256"]){
                             if let Some(mut program)=observation_program(source,&role_accessors,node){
                              program["actualOriginalAccessorSourcePath"]=json!(path);program["actualOriginalAccessorSourceSha256"]=file["sha256"].clone();
                              let id=asterion_store::persistence::hash(json!([path,file["sha256"],program["sourceSha256"]]).to_string().as_bytes());
                              let bytes=resident_bytes(&program).unwrap_or(u64::MAX);
                              if retained.saturating_add(bytes)<=memory/8{retained+=bytes;observation_programs.insert(id,program);}
                             }
                            }

                            if let (Some(probe), Some(id)) = (probe, probe_id) {
                                if !probes.contains_key(&id) {
                                    let bytes = resident_bytes(&probe).unwrap_or(u64::MAX);
                                    if retained.saturating_add(bytes) > memory / 8 {
                                        deferred = true;
                                        break;
                                    }
                                    retained += bytes;
                                    probes.insert(id, probe);
                                }
                            }
                        }
                    });
                }
            }
        }
    }
    Ok(
        json!({"schema":"asterion.control.original-cross-representation-admission-evidence/1","actualOriginalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"actualOriginalSourceExcerptCount":inputs.len(),"actualObservedStructuralAdmissionExclusions":witnesses,"actualUnexecutedOriginalSourcePredicateProbeCandidates":probes,"actualIndependentlyDerivedOriginalStructuralObservationPrograms":observation_programs,"actualSourceBytesInspected":scanned,"actualResourceDeferred":deferred,"actualIndependentRuntimeReachabilityOrRepairStillRequired":true,"externalEffectsAuthorized":false}),
    )
}

/// Prioritize the exact implementation declarations implicated by actual
/// source counterexamples; no handwritten function-name route is used.
pub(super) fn focus(evidence: &Value) -> BTreeSet<(String, usize)> {
    evidence["actualObservedStructuralAdmissionExclusions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            Some((
                r["actualImplementationSourcePath"].as_str()?.to_owned(),
                usize::try_from(r["actualOriginalImplementationDeclarationStart"].as_u64()?)
                    .ok()?,
            ))
        })
        .collect()
}
pub(super) fn bind_graph(evidence: &mut Value, reports: &[Value], links: &[Value]) {
    if !evidence.is_object() { return; }
    if let Some(rows) = evidence["actualObservedStructuralAdmissionExclusions"].as_array_mut() {
        for r in rows {
            let Some(f) = reports.iter().find(|f| {
                f["actualSourcePath"] == r["actualImplementationSourcePath"]
                    && f["actualSourceSha256"] == r["actualImplementationSourceSha256"]
                    && f["actualDeclarationSpan"][0]
                        == r["actualOriginalImplementationDeclarationStart"]
                    && f["actualTestOnlySourceDeclaration"] != true
            }) else {
                continue;
            };
            let id = &f["actualFunctionId"];
            r["actualRetainedSourceEffectGraphFunctionId"] = id.clone();
            r["actualControlFlowGraphAcquisitionRequired"] = json!(false);
            r["actualIncomingOriginalSourceCallCandidates"] = json!(links
                .iter()
                .filter(|l| l["possibleTarget"] == *id)
                .collect::<Vec<_>>());
            r["actualSourceRuntimeReachabilityStillRequiresIndependentObservation"] = json!(true);
        }
    }
}

/// Reconsider an actual portable structural-observation program when the
/// source runtime refused to presume dictionary insertion history. The
/// original immutable record keys are projected through a fresh identity
/// mapping, then explicitly sorted. This is a new candidate source, not a
/// mutation of the reviewed implementation or a successful qualification.
 pub(super) fn revise_portable_observation_order(candidate:&Value,linked:&Value,request:&Value,execution:&Value,memory:u64)->R<Option<Value>>{
 let Some(source)=candidate["source"].as_str()else{return Ok(None)};let source_pin=asterion_store::persistence::hash(source.as_bytes());
 if candidate["sourceSha256"]!=source_pin||candidate["language"]!="python"||candidate["externalEffectsAuthorized"]!=false||candidate["actualAcquiredSourceRoleContractsProjectedFromOriginalImplementation"]!=true||
  linked["state"]!="linked"||linked["entry"]!=candidate["entry"]||!linked["sourceClosure"].as_array().is_some_and(|v|v.iter().any(|r|r["sourceSha256"]==source_pin))||
  request["operation"]!="cognition.program.run"||request["program"]!=linked["program"]||execution["state"]!="blocked"||execution["computationComplete"]!=false||
  execution["blocker"]["detail"]!="E_UNSUPPORTED: dictionary insertion order was not established by original source data"{return Ok(None)}
 let ast=super::super::super::python_syntax::module(source,memory/4)?;let mut lines=vec![0];for(i,b)in source.bytes().enumerate(){if b==b'\n'{lines.push(i+1);}}
 let mut names=BTreeSet::<String>::new();walk(&ast,0,&mut |n|{if n["_type"]=="Name"{if let Some(v)=n["id"].as_str(){names.insert(v.to_owned());}}});
 let mut fresh="__original_stable_mapping_keys".to_owned();while names.contains(&fresh){fresh.push('_');}
 let mut edits=vec![];walk(&ast,0,&mut |n|{
  if n["_type"]!="For"{return;}let it=&n["iter"];let target=&n["target"];
  if it["_type"]!="Call"||it["func"]["_type"]!="Attribute"||it["func"]["attr"]!="items"||it["func"]["value"]["_type"]!="Name"||!it["args"].as_array().is_some_and(Vec::is_empty)||!it["keywords"].as_array().is_some_and(Vec::is_empty){return;}
  if target["_type"]!="Tuple"{return;}let Some([key,child])=target["elts"].as_array().map(Vec::as_slice)else{return;};if key["_type"]!="Name"||child["_type"]!="Name"{return;}
  let (Some(key),Some(child),Some(mapping))=(key["id"].as_str(),child["id"].as_str(),it["func"]["value"]["id"].as_str())else{return;};if key==child||key==mapping||child==mapping{return;}
  let Some((a,z))=span(it,&lines,source.len())else{return;};let Some((start,_))=span(n,&lines,source.len())else{return;};let Some(line_start)=lines.get(n["lineno"].as_u64().unwrap_or(0).saturating_sub(1)as usize).copied()else{return;};
  let Some(indent)=source.get(line_start..start)else{return;};if !indent.bytes().all(|b|b==b' '){return;}
  let Some(tail)=source.get(z..)else{return;};let Some(colon)=tail.find(':')else{return;};if !tail[..colon].trim().is_empty(){return;}
  let Some(body)=n["body"].as_array().and_then(|v|v.first())else{return;};let Some((body_start,_))=span(body,&lines,source.len())else{return;};let Some(body_line)=lines.get(body["lineno"].as_u64().unwrap_or(0).saturating_sub(1)as usize).copied()else{return;};
  let Some(body_indent)=source.get(body_line..body_start)else{return;};if !body_indent.starts_with(indent)||body_indent==indent||!body_indent.bytes().all(|b|b==b' '){return;}
  let stop=z+colon+1;let replacement=format!("{fresh} = {{{key}: {key} for {key} in {mapping}}}\n{indent}for {key} in sorted({fresh}, reverse=True):\n{body_indent}{child} = {mapping}[{key}]");
  edits.push((start,stop,replacement,a,z));
 });
 if edits.len()!=1{return Ok(None)}let(a,z,replacement,iter_a,iter_z)=edits.remove(0);let Some(before)=source.get(a..z)else{return Ok(None);};let mut after=source.to_owned();after.replace_range(a..z,&replacement);super::super::super::python_syntax::module(&after,memory/4)?;
 Ok(Some(json!({"schema":"asterion.control.portable-observation-source-candidate-revision/1","language":"python","source":after,"sourceSha256":asterion_store::persistence::hash(after.as_bytes()),"entry":candidate["entry"],"actualOriginalAcquiredSourceRoleContractsProjectedFromOriginalImplementation":true,"actualExactPreviousGeneratedSourceSha256":source_pin,"actualOriginalFailedImportedSourceClosure":linked["sourceClosure"],"actualFailedProgramReceipt":execution["receipt"],"actualOriginalRuntimeBlocker":execution["blocker"],"actualExactSourceEdit":{"startByte":a,"endByte":z,"before":before,"after":replacement,"actualOriginalMappingIterationSpan":[iter_a,iter_z]},"actualRevisedOutputUsesExplicitCanonicalKeyOrder":true,"actualOriginalRolePathsAndValueSemanticsStillRequireIndependentReevaluation":true,"actualOriginalMappingInsertionOrderNotInvented":true,"actualNativeImportOrExecutionEstablished":false,"externalEffectsAuthorized":false})))
}

/// Independently reconstruct the structural role observation *from the
/// acquired source accessor contracts*, rather than from the proposed
/// program or its own claims. Local reproduction is not held-out transfer.
fn structural_observation_reference(input:&Value,contracts:&[Value],memory:u64,c:&AtomicBool)->R<Value>{
 let mut stack=vec![(input,Vec::<Value>::new())];let mut rows=Vec::<Value>::new();let mut visited=0u64;let mut extent=0u64;
 while let Some((node,path))=stack.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired role observation comparison".into())}visited=visited.checked_add(1).ok_or("E_RESOURCE: structural observation count")?;
  for contract in contracts{let Some(tag_path)=contract["actualOriginalDiscriminatorFieldPath"].as_array().and_then(|v|v.iter().map(|x|x.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};let Some(role_path)=contract["actualOriginalRoleFieldPath"].as_array().and_then(|v|v.iter().map(|x|x.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>())else{continue;};
   if value_at(node,&tag_path)!=contract.get("actualOriginalDiscriminant"){continue;}
   if let Some(role)=value_at(node,&role_path).and_then(Value::as_str){let row=json!({"actualSourceDiscriminant":contract["actualOriginalDiscriminant"],"actualObservedRole":role,"actualSourceNodePath":path,"actualObservedRoleFieldPath":role_path});extent=extent.saturating_add(resident_bytes(&row)?);if extent>memory/8{return Err("E_RESOURCE: exact source role reference comparison".into())}rows.push(row);}
  }
  match node{Value::Object(o)=>for (k,v) in o{if v.is_array()||v.is_object(){let mut p=path.clone();p.push(json!(k));stack.push((v,p));}},Value::Array(a)=>for(i,v)in a.iter().enumerate(){if v.is_array()||v.is_object(){let mut p=path.clone();p.push(json!(i));stack.push((v,p));}},_=>{}}
 }
 rows.sort_by_key(Value::to_string);Ok(json!({"actualSourceRoleOccurrences":rows,"actualVisitedStructuralNodes":visited,"actualRuntimeEffectsOrAliasSafetyEstablished":false}))
}
fn normalize_observation(value:&Value)->Option<Value>{let mut result=value.clone();result["actualSourceRoleOccurrences"].as_array_mut()?.sort_by_key(Value::to_string);Some(result)}
fn link_observer(candidate:&Value,memory:u64,work:u64,c:&AtomicBool)->R<Value>{
 let source=candidate["source"].as_str().ok_or("E_SCOPE: generated portable observation source")?;let sha=asterion_store::persistence::hash(source.as_bytes());if candidate["sourceSha256"]!=sha||candidate["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: generated portable observation source identity".into())}
 let request=json!({"operation":"cognition.engineering.repository.import","snapshot":{"repositoryId":"derived-original-structural-observation","revision":sha,"files":[{"path":"derived_structural_observation.py","module":"derived_structural_observation","source":source,"sha256":sha}]},"entry":candidate["entry"],"grant":{"memoryBytes":memory,"steps":work,"work":work}});
 super::super::super::repository::import(&request,c)
}
fn execute_observer(program:&Value,input:&Value,b:&mut super::super::super::transfer_learning::Budget,c:&AtomicBool)->R<(Value,Value)>{
 super::super::super::analysis::pure_closed(program)?;b.memory(&json!([program,input]))?;let grant=json!({"steps":b.remaining_steps(),"primitiveWork":b.remaining_primitive(),"memoryBytes":b.memory_limit()/2});let request=json!({"operation":"cognition.program.run","program":program,"input":input,"grant":grant});
 let result=crate::cognition::continuation::run(program,input,&grant,c)?;let receipt=&result["receipt"];b.spend(receipt["stepsThisGrant"].as_u64().unwrap_or(1).max(1),receipt["nativeWorkThisGrant"].as_u64().unwrap_or(0))?;Ok((request,result))
}
/// Local source competence acquisition in the native original-goal route.
/// The already reviewed structural input is used under the existing pure
/// interpreter allowance. On an actual admitted unsupported order result,
/// invent a new source revision and reopen it once. A blocked or suspended
/// candidate remains an unresolved frontier, never a successful skill.
 pub(super) fn acquire_local_observer(evidence:&Value,b:&mut super::super::super::transfer_learning::Budget,c:&AtomicBool)->R<Option<Value>>{
 let Some(artifact)=evidence["actualIndependentlyDerivedOriginalStructuralObservationPrograms"].as_object().and_then(|v|v.values().max_by_key(|r|r["actualOriginalAcquiredAccessorContracts"].as_array().map_or(0,Vec::len)))else{return Ok(None);};
 let Some(contracts)=artifact["actualOriginalAcquiredAccessorContracts"].as_array().filter(|v|!v.is_empty())else{return Ok(None)};let original=&artifact["stdinOriginalSourceNode"];
 let mut candidate=artifact["actualPortableObservationSourceCandidate"].clone();let input=json!({"original":original});let expected=structural_observation_reference(original,contracts,b.memory_limit(),c)?;
 let mut attempts=vec![];let mut linked=link_observer(&candidate,b.memory_limit(),b.remaining_steps(),c)?;if linked["state"]!="linked"||linked["program"].is_null(){return Ok(Some(json!({"state":"native-original-observation-link-unresolved","actualCandidate":candidate,"actualSourceLink":linked,"externalEffectsAuthorized":false})));}
 let (request,mut actual)=execute_observer(&linked["program"],&input,b,c)?;
 attempts.push(json!({"actualGeneratedSourceSha256":candidate["sourceSha256"],"actualNativeProgramDigest":linked["programDigest"],"actualNativeExecutionRequest":request,"actualNativeExecution":actual,"actualLocalSourceReferenceMatched":normalize_observation(&actual["result"]).as_ref()==Some(&expected)}));
 if actual["state"]=="blocked"&&!c.load(Ordering::Acquire){if let Some(revised)=revise_portable_observation_order(&candidate,&linked,&request,&actual,b.memory_limit())?{
    candidate=revised;linked=link_observer(&candidate,b.memory_limit(),b.remaining_steps(),c)?;if linked["state"]=="linked"&&linked["program"].is_object(){let(revised_request,r)=execute_observer(&linked["program"],&input,b,c)?;actual=r;attempts.push(json!({"actualGeneratedSourceSha256":candidate["sourceSha256"],"actualNativeProgramDigest":linked["programDigest"],"actualNativeExecutionRequest":revised_request,"actualNativeExecution":actual,"actualLocalSourceReferenceMatched":normalize_observation(&actual["result"]).as_ref()==Some(&expected)}));}
 }}
 let matched=linked["state"]=="linked"&&actual["state"]=="completed"&&normalize_observation(&actual["result"]).as_ref()==Some(&expected);
 let result=json!({"schema":"asterion.control.native-source-role-observer-acquisition/1","state":if matched{"native-local-source-observer-reproduced"}else{"native-source-observer-acquisition-unresolved"},"actualAcquiredSourceAccessorContracts":contracts,"actualFinalGeneratedSourceCandidate":candidate,"actualFinalNativeSourceLink":linked,"actualLocalOriginalStructuralInput":input,"actualIndependentSourceAccessorReference":expected,"actualNativeSourceAttempts":attempts,"actualLocalSourceContractReproduced":matched,"actualOriginalSourceObserverAcquisitionStillResourceDeferred":actual["state"]=="suspended","actualExactNativeObserverContinuation":if actual["state"]=="suspended"{actual["checkpoint"].clone()}else{Value::Null},"actualIndependentUnfamiliarTransferEstablished":false,"actualProductionSkillActivated":false,"externalEffectsAuthorized":false});b.memory(&result)?;Ok(Some(result))
}
