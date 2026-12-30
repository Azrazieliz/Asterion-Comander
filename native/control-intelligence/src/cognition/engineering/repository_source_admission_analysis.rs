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
        json!({"schema":"asterion.control.original-cross-representation-admission-evidence/1","actualOriginalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"actualOriginalSourceExcerptCount":inputs.len(),"actualObservedStructuralAdmissionExclusions":witnesses,"actualUnexecutedOriginalSourcePredicateProbeCandidates":probes,"actualSourceBytesInspected":scanned,"actualResourceDeferred":deferred,"actualIndependentRuntimeReachabilityOrRepairStillRequired":true,"externalEffectsAuthorized":false}),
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
