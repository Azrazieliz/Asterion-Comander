//! Deliberately small Java front end. Parse and type-check the whole selected
//! body, including unreachable code, before specializing pure integer dataflow.
//! Interval checks happen in Java evaluation order on reachable paths only.
//! No input is handed to javac, a shell, reflection, or a class loader.
#[path="java/extrema.rs"]
mod extrema;
#[path="java/guards.rs"]
mod guards;
#[path="java/helpers.rs"]
mod helpers;
#[path="java/interpret.rs"]
mod interpret;
#[path="java/overflow.rs"]
mod overflow;
#[path="java/widening.rs"]
mod widening;
use super::{text, Symbol, Token};
use crate::{
    evolution::{lowering, Domain, Expr, Meter, SAFE},
    reasoning::synthesis,
};
use asterion_store::persistence::hash;
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

const MAX_DEPTH: usize = 40;
const UNSUPPORTED: &str = "E_UNSUPPORTED: outside pure Java integer method subset";
type Result<T> = std::result::Result<T, String>;

fn grant(q: &Value, key: &str, default: u64) -> Result<u64> {
    q.get(key).map_or(Ok(default), |v| {
        v.as_u64()
            .ok_or_else(|| format!("E_INPUT: unsigned {key} required"))
    })
}
fn memory(q: &Value) -> Result<u64> {
    grant(
        q,
        "memory_bytes",
        asterion_store::operative::Limits::default().memory_bytes,
    )
}
pub(super) fn meter<'a>(q: &Value, cancel: &'a AtomicBool) -> Result<Meter<'a>> {
    Meter::new(grant(q, "maximumWork", 5_000_000)?, cancel)
}
pub(super) fn admit(q: &Value, source: &str, compared: bool) -> Result<()> {
    if source.len() as u128 * 320 + (16 << 20) > memory(q)? as u128
        || source.len() as u64 > grant(q, "maximumWork", 5_000_000)?
    {
        return Err("E_RESOURCE: source token or work admission exceeded".into());
    }
    // Java rewrites Unicode escapes before recognizing even comments.
    // The structural lexer does not; never lower a potentially different body.
    if source.contains("\\u") || source.replace("\r\n", "\n").contains('\r') {
        return Err("E_UNSUPPORTED: Java preprocessing required".into());
    }
    if q["semanticTarget"]
        .get(if compared {
            "compareSourceFileSha256"
        } else {
            "sourceFileSha256"
        })
        .is_some_and(|pin| pin != &hash(source.as_bytes()))
    {
        return Err("E_CONFLICT: target source revision changed".into());
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Ty {
    Int,
    Long,
}
impl Ty {
    fn parse(name: &str) -> Result<Self> {
        match name {
            "int" => Ok(Self::Int),
            "long" => Ok(Self::Long),
            _ => Err(UNSUPPORTED.into()),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Int => "int",
            Self::Long => "long",
        }
    }
    fn check(self, lo: i128, hi: i128) -> Result<[i64; 2]> {
        let (min, max) = match self {
            Self::Int => (i32::MIN as i128, i32::MAX as i128),
            Self::Long => (-(SAFE as i128), SAFE as i128),
        };
        if lo > hi || lo < min || hi > max {
            return Err(format!(
                "E_RANGE: cannot prove {} intermediate [{lo},{hi}] safe for Java and WP09",
                self.name()
            ));
        }
        Ok([lo as i64, hi as i64])
    }
}
#[derive(Clone, Copy)]
enum Op {
    Add,
    Sub,
    Mul,
    Quot,
    Min,
    Max,
    ShiftLeft,
}
struct Site {
    line: usize,
    byte: usize,
}
impl From<&Token> for Site {
    fn from(t: &Token) -> Self {
        Self {
            line: t.line,
            byte: t.byte,
        }
    }
}
impl Site {
    fn locate(&self, detail: &str) -> String {
        format!("{detail} at Java line {} byte {}", self.line, self.byte)
    }
}
enum Form {
    Literal(i64, Option<usize>),
    Name(String),
    Widen(Site, Box<Node>),
    Binary(Op, Site, Box<Node>, Box<Node>),
    Call(std::rc::Rc<helpers::Helper>, Site, Vec<Node>),
}
struct Node {
    form: Form,
    ty: Ty,
    depth: usize,
}
impl Node {
    fn literal(n: i64, ty: Ty, decimal_end: Option<usize>) -> Self {
        Self {
            form: Form::Literal(n, decimal_end),
            ty,
            depth: 1,
        }
    }
    fn binary(op: Op, a: Self, b: Self, token: &Token) -> Result<Self> {
        let depth = 1 + a.depth.max(b.depth);
        if depth > MAX_DEPTH {
            return Err("E_RESOURCE: arithmetic syntax nesting".into());
        }
        Ok(Self {
            // A long shift distance never widens the shifted operand.
            ty: if matches!(op, Op::ShiftLeft) {
                a.ty
            } else {
                a.ty.max(b.ty)
            },
            form: Form::Binary(op, Site::from(token), Box::new(a), Box::new(b)),
            depth,
        })
    }
}
enum Statement {
    Local(String, Node),
    Guard {
        condition: Site,
        returned: Site,
        predicate: guards::Predicate,
        answer: Node,
    },
    Return(Site, Node),
}
struct Parser<'a, 'b> {
    owner: &'a Symbol,
    resolver: &'b mut helpers::Resolver<'a>,
    stack: usize,
    t: &'a [Token],
    at: usize,
    returns: Ty,
    names: BTreeMap<String, Ty>,
}
impl<'a> Parser<'a, '_> {
    fn peek(&self) -> &'a str {
        self.t.get(self.at).map_or("", |t| t.word.as_str())
    }
    fn take(&mut self) -> Result<&'a Token> {
        let t = self
            .t
            .get(self.at)
            .ok_or("E_SOURCE: incomplete integer method")?;
        self.at += 1;
        Ok(t)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(format!("{UNSUPPORTED}; expected {s}"))
        }
    }
    fn declare(&mut self, ty: Ty, name: String) -> Result<()> {
        if matches!(
            name.as_str(),
            "Math"
                | "return"
                | "int"
                | "long"
                | "static"
                | "class"
                | "final"
                | "void"
                | "this"
                | "super"
                | "new"
        ) {
            return Err(UNSUPPORTED.into());
        }
        synthesis::validate_vars(std::slice::from_ref(&name))?;
        if self.names.insert(name, ty).is_some() {
            return Err("E_SCOPE: duplicate declaration".into());
        }
        Ok(())
    }
    fn number(&mut self, first: &Token) -> Result<Node> {
        let mut digits = first.word.clone();
        let mut end = first.end;
        while let Some(t) = self.t.get(self.at) {
            if t.byte != end || !t.word.as_bytes()[0].is_ascii_digit() {
                break;
            }
            digits.push_str(&t.word);
            end = t.end;
            self.at += 1;
        }
        if digits.len() > 1 && digits.starts_with('0') {
            return Err("E_UNSUPPORTED: non-decimal literal".into());
        }
        let ty = if self
            .t
            .get(self.at)
            .is_some_and(|t| t.byte == end && matches!(t.word.as_str(), "L" | "l"))
        {
            self.at += 1;
            Ty::Long
        } else {
            Ty::Int
        };
        let n = digits
            .parse::<i64>()
            .map_err(|_| "E_RANGE: integer literal")?;
        ty.check(n as i128, n as i128)?;
        Ok(Node::literal(n, ty, (ty == Ty::Int).then_some(end)))
    }
    fn expr(&mut self, precedence: u8, depth: usize) -> Result<Node> {
        if self.stack + depth > MAX_DEPTH {
            return Err("E_RESOURCE: nested Java expression".into());
        }
        let first = self.take()?;
        let mut value = match first.word.as_str() {
            "(" if self.eat("long") => {
                self.need(")")?;
                // A primitive cast consumes a unary expression, not a whole
                // product. Keep the operand's original type until evaluation:
                // (long)x * y and (long)(x * y) can behave differently.
                let inner = self.expr(3, depth + 1)?;
                if inner.depth >= MAX_DEPTH {
                    return Err("E_RESOURCE: nested Java cast".into());
                }
                Node {
                    ty: Ty::Long,
                    depth: inner.depth + 1,
                    form: Form::Widen(Site::from(first), Box::new(inner)),
                }
            }
            "(" => {
                let v = self.expr(0, depth + 1)?;
                self.need(")")?;
                v
            }
            "-" => Node::binary(
                Op::Sub,
                Node::literal(0, Ty::Int, None),
                self.expr(3, depth + 1)?,
                first,
            )?,
            "Math" => {
                self.need(".")?;
                let op = match self.take()?.word.as_str() {
                    "addExact" => Op::Add,
                    "subtractExact" => Op::Sub,
                    "multiplyExact" => Op::Mul,
                    "min" => Op::Min,
                    "max" => Op::Max,
                    _ => return Err(UNSUPPORTED.into()),
                };
                self.need("(")?;
                let a = self.expr(0, depth + 1)?;
                self.need(",")?;
                let b = self.expr(0, depth + 1)?;
                self.need(")")?;
                Node::binary(op, a, b, first)?
            }
            _ if first.word.as_bytes()[0].is_ascii_digit() => self.number(first)?,
            _ if first.identifier && self.peek() == "(" => {
                self.need("(")?;
                let mut args = Vec::new();
                if !self.eat(")") {
                    loop {
                        args.push(self.expr(0, depth + 1)?);
                        if self.eat(")") {
                            break;
                        }
                        self.need(",")?;
                    }
                }
                self.resolver
                    .call(self.owner, first, args, self.stack + depth + 1)?
            }
            name if first.identifier => {
                let ty = *self
                    .names
                    .get(name)
                    .ok_or_else(|| format!("E_SCOPE: undeclared or nonlocal reference {name}"))?;
                Node {
                    form: Form::Name(name.into()),
                    ty,
                    depth: 1,
                }
            }
            _ => return Err(UNSUPPORTED.into()),
        };
        loop {
            let (rank, op) = match self.peek() {
                "+" => (1, Op::Add),
                "-" => (1, Op::Sub),
                "*" => (2, Op::Mul),
                "/" => (2, Op::Quot),
                "<" if self
                    .t
                    .get(self.at + 1)
                    .is_some_and(|t| t.word == "<" && t.byte == self.t[self.at].end) =>
                {
                    (0, Op::ShiftLeft)
                }
                _ => break,
            };
            if rank < precedence {
                break;
            }
            let site = &self.t[self.at];
            self.at += if matches!(op, Op::ShiftLeft) { 2 } else { 1 };
            value = Node::binary(op, value, self.expr(rank + 1, depth + 1)?, site)?;
        }
        Ok(value)
    }
    fn assignment(&mut self, dst: Ty) -> Result<Node> {
        let term = self.expr(0, 0)?;
        if term.ty > dst {
            return Err("E_TYPE: implicit narrowing from long to int".into());
        }
        self.need(";")?;
        Ok(term)
    }
    fn parse(&mut self) -> Result<(Vec<(String, Ty)>, Vec<Statement>)> {
        self.need("(")?;
        let mut params = Vec::new();
        if !self.eat(")") {
            loop {
                self.eat("final");
                let ty = Ty::parse(&self.take()?.word)?;
                let name = self.take()?.word.clone();
                self.declare(ty, name.clone())?;
                params.push((name, ty));
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        self.need("{")?;
        let mut body = Vec::new();
        loop {
            if self.eat("return") {
                body.push(Statement::Return(
                    Site::from(&self.t[self.at - 1]),
                    self.assignment(self.returns)?,
                ));
                self.need("}")?;
                if self.at != self.t.len() {
                    return Err(UNSUPPORTED.into());
                }
                return Ok((params, body));
            }
            if self.eat("if") {
                let condition = Site::from(&self.t[self.at - 1]);
                self.need("(")?;
                let predicate = self.predicate(0)?;
                self.need(")")?;
                let braces = self.eat("{");
                self.need("return")?;
                let returned = Site::from(&self.t[self.at - 1]);
                let answer = self.assignment(self.returns)?;
                if braces {
                    self.need("}")?;
                }
                body.push(Statement::Guard {
                    condition,
                    returned,
                    predicate,
                    answer,
                });
            } else {
                self.eat("final");
                let ty = Ty::parse(&self.take()?.word)?;
                let name = self.take()?.word.clone();
                self.need("=")?;
                let term = self.assignment(ty)?;
                self.declare(ty, name.clone())?;
                body.push(Statement::Local(name, term));
            }
        }
    }
}

#[derive(Clone)]
struct Evaluated {
    expr: Expr,
    extent: [i64; 2],
    depth: usize,
}
impl Evaluated {
    fn number(value: i64) -> Self {
        Self {
            expr: Expr::Const { value },
            extent: [value; 2],
            depth: 1,
        }
    }
}
struct Context<'a, 'b> {
    values: BTreeMap<String, Evaluated>,
    domain: Domain,
    bytes: u64,
    node_bytes: u64,
    meter: &'a mut Meter<'b>,
    diagnose_overflow: bool,
    rejected: Option<overflow::Failure>,
}
impl Context<'_, '_> {
    fn reserve(&mut self, nodes: u64) -> Result<()> {
        self.meter.charge(nodes)?;
        self.bytes = self
            .bytes
            .checked_sub(nodes.saturating_mul(self.node_bytes))
            .ok_or("E_RESOURCE: local source expansion exceeds memory grant")?;
        Ok(())
    }
    fn eval(&mut self, node: &Node) -> guards::Step<Evaluated> {
        self.reserve(1)?;
        match &node.form {
            Form::Literal(n, _) => Ok(Evaluated::number(*n)),
            // A signed int (or an already admitted long) is represented
            // exactly. Check all inner operations before erasing the cast.
            Form::Widen(_, operand) => self.eval(operand),
            Form::Name(name) => {
                let size = self
                    .values
                    .get(name)
                    .ok_or("E_SCOPE: missing local")?
                    .expr
                    .nodes();
                self.reserve(size)?;
                let mut v = self.values[name].clone();
                extrema::restrict_local(&mut v, &self.domain, self.meter)?;
                Ok(v)
            }
            Form::Call(helper, _, args) => {
                // Evaluate all arguments in the caller, left to right, even
                // those unused by the callee. Do not capture caller locals.
                let mut locals = BTreeMap::new();
                for (arg, (name, _)) in args.iter().zip(&helper.params) {
                    locals.insert(name.clone(), self.eval(arg)?);
                }
                let previous = std::mem::replace(&mut self.values, locals);
                let value = self.frame(&helper.body);
                self.values = previous;
                value
            }
            Form::Binary(op, site, a, b) => {
                let a = self.eval(a)?;
                let b = self.eval(b)?;
                if matches!(op, Op::Min | Op::Max) {
                    return Ok(extrema::choose(
                        a,
                        b,
                        matches!(op, Op::Max),
                        &self.domain,
                        self.meter,
                    )?);
                }
                let b = if matches!(op, Op::ShiftLeft) {
                    let Expr::Const { value } = b.expr else {
                        return Err("E_UNSUPPORTED: require constant Java shift distance".into());
                    };
                    let distance = value & if node.ty == Ty::Long { 63 } else { 31 };
                    if distance > 52 {
                        return Err(site
                            .locate("E_RANGE: shift scale exceeds WP09 safe integers")
                            .into());
                    }
                    // Range admission below rejects shifts that would rely
                    // on discarded Java high bits, even for long operands.
                    Evaluated::number(1i64 << distance)
                } else {
                    b
                };
                let [al, ah] = a.extent.map(i128::from);
                let [bl, bh] = b.extent.map(i128::from);
                let [lo, hi] = match op {
                    Op::Add => [al + bl, ah + bh],
                    Op::Sub => [al - bh, ah - bl],
                    Op::Mul | Op::ShiftLeft => {
                        let mut ends = [al * bl, al * bh, ah * bl, ah * bh];
                        ends.sort();
                        [ends[0], ends[3]]
                    }
                    Op::Min | Op::Max => unreachable!("checked above"),
                    Op::Quot => {
                        if !matches!(b.expr, Expr::Const { value } if value > 0) {
                            return Err(site.locate(
                                "E_DOMAIN: require positive constant divisor after specialization",
                            ).into());
                        }
                        [al / bl, ah / bl]
                    }
                };
                // Even if a later operation widens to long or discards the
                // local, an int product must first fit its original Java type.
                let extent = match node.ty.check(lo, hi) {
                    Ok(extent) => extent,
                    Err(detail) => {
                        if self.diagnose_overflow
                            && node.ty == Ty::Int
                            && matches!(op, Op::Add | Op::Sub | Op::Mul)
                        {
                            self.meter.charge(1 + self.domain.len() as u64)?;
                            self.rejected = Some(overflow::Failure {
                                domain: self.domain.clone(),
                                byte: site.byte,
                                line: site.line,
                            });
                        }
                        return Err(site.locate(&detail).into());
                    }
                };
                if matches!(a.expr, Expr::Const { .. }) && matches!(b.expr, Expr::Const { .. }) {
                    return Ok(Evaluated::number(extent[0]));
                }
                let depth = a.depth.max(b.depth) + 1;
                if depth > MAX_DEPTH {
                    return Err("E_RESOURCE: expanded Java expression depth".into());
                }
                let args = [Box::new(a.expr), Box::new(b.expr)];
                let expr = match op {
                    Op::Add => Expr::Add { args },
                    Op::Sub => Expr::Sub { args },
                    Op::Mul | Op::ShiftLeft => Expr::Mul { args },
                    Op::Min | Op::Max => unreachable!("checked above"),
                    Op::Quot => Expr::Quot { args },
                };
                Ok(Evaluated {
                    expr,
                    extent,
                    depth,
                })
            }
        }
    }
}

pub(super) enum Assessment {
    Executable(Box<Unit>),
    Rejected(Value),
}
pub(super) struct Unit {
    pub compiled: lowering::Checked,
    body: Vec<Statement>,
}
pub(super) fn compare(
    q: &Value,
    before: &Unit,
    after: Option<&Unit>,
    meter: &mut Meter<'_>,
) -> Result<Value> {
    let mut report = match after {
        Some(revised) => lowering::compare(q, &before.compiled, &revised.compiled, meter)?,
        None => lowering::compare_acquisition(q, &before.compiled, meter, |inputs, work| {
            let bindings = &before.compiled.document["bindings"];
            match interpret::observe(&before.body, bindings, inputs, work)? {
                overflow::Observation::Returned(value) => Ok(value),
                _ => Err("E_VERIFY: admitted method failed during observation replay".into()),
            }
        })?,
    };
    let witness = &mut report["witness"];
    if !witness.is_null() {
        let trace_budget = memory(q)? / 16;
        for (name, unit) in [("reference", Some(before)), ("candidate", after)] {
            // A learned program is not a second Java method. It has a WP09
            // replay, not an invented source-language trace.
            let Some(unit) = unit else { continue };
            let trace = interpret::trace(
                &unit.body,
                &unit.compiled.document["bindings"],
                &witness["inputs"],
                meter,
                trace_budget,
            )?;
            if trace["result"] != witness[name] {
                return Err(
                    "E_VERIFY: original integer method disagrees with a lowered witness".into(),
                );
            }
            witness["sourceReplay"][name] = trace;
        }
    }
    Ok(report)
}

pub(super) fn lower(
    q: &Value,
    source: &str,
    tokens: &[Token],
    symbols: &[Symbol],
    meter: &mut Meter<'_>,
    cancel: &AtomicBool,
) -> Result<Assessment> {
    let target = &q["semanticTarget"];
    let diagnose_overflow = target.get("diagnoseOverflow").map_or(Ok(false), |flag| {
        flag.as_bool()
            .ok_or("E_INPUT: diagnoseOverflow must be boolean")
    })?;
    let suggest_widening = target
        .get("suggestLiteralWidening")
        .map_or(Ok(false), |flag| {
            flag.as_bool()
                .ok_or("E_INPUT: suggestLiteralWidening must be boolean")
        })?;
    if suggest_widening && !diagnose_overflow {
        return Err("E_INPUT: suggestLiteralWidening requires diagnoseOverflow".into());
    }
    if diagnose_overflow && target.get("comparePath").is_some() {
        return Err("E_INPUT: overflow diagnosis requires a single target".into());
    }
    let name = text(target, "method")?;
    let mut matches = symbols
        .iter()
        .filter(|s| s.kind == "function" && s.name == name);
    let symbol = matches.next().ok_or("E_SCOPE: target method not found")?;
    if matches.next().is_some() {
        return Err("E_AMBIGUOUS: target Java method must be unique".into());
    }
    // Do this once per source unit, not once per referenced helper.
    if tokens
        .iter()
        .enumerate()
        .any(|(i, t)| t.word == "Math" && tokens.get(i + 1).is_none_or(|next| next.word != "."))
    {
        return Err("E_AMBIGUOUS: cannot resolve potentially shadowed Math".into());
    }
    let (start, returns, method) = helpers::header(tokens, symbol)?;
    let mut resolver = helpers::Resolver::new(tokens, symbols, symbol);
    meter.charge(source.len() as u64)?;
    let mut parser = Parser {
        t: method,
        at: 0,
        owner: symbol,
        resolver: &mut resolver,
        stack: 0,
        returns,
        names: BTreeMap::new(),
    };
    let (params, body) = parser.parse()?;
    let domain: Domain = serde_json::from_value(target["domain"].clone())
        .map_err(|e| format!("E_INPUT: bounded Java input domain: {e}"))?;
    let bindings = target.get("bindings").cloned().unwrap_or_else(|| json!({}));
    let constants = bindings
        .as_object()
        .ok_or("E_INPUT: integer bindings required")?;
    if domain.is_empty() || domain.len() + constants.len() != params.len() {
        return Err("E_SCOPE: each parameter needs exactly one domain or binding".into());
    }
    let mut values = BTreeMap::new();
    let mut signature = json!({});
    for (name, ty) in &params {
        signature[name] = json!(ty.name());
        let v = match (domain.get(name), constants.get(name)) {
            (Some(&[lo, hi]), None) => Evaluated {
                expr: Expr::Input { name: name.clone() },
                extent: ty.check(lo.into(), hi.into())?,
                depth: 1,
            },
            (None, Some(fixed)) => {
                let value = fixed.as_i64().ok_or("E_TYPE: integer specialization")?;
                ty.check(value.into(), value.into())?;
                Evaluated::number(value)
            }
            _ => return Err("E_SCOPE: ambiguous or missing Java parameter".into()),
        };
        values.insert(name.clone(), v);
    }
    let mut context = Context {
        values,
        domain: domain.clone(),
        bytes: memory(q)? / 4,
        node_bytes: 1024 + domain.keys().map(String::len).max().unwrap_or(0) as u64,
        meter,
        diagnose_overflow,
        rejected: None,
    };
    let method = json!({"name":name,"symbol":symbol.id,"line":tokens[symbol.index].line,
        "byteStart":tokens[start].byte,"byteEnd":tokens[symbol.end].end,"returnType":returns.name()});
    let expr = match context.program(&body) {
        Ok(expr) => expr,
        Err(reason) => {
            let Some(failure) = context.rejected else {
                return Err(reason);
            };
            let replay = failure.replay(source, &body, &bindings, meter)?;
            let proposal = if suggest_widening {
                Some(
                    widening::Request {
                        q,
                        source,
                        body: &body,
                        returns,
                        domain: &domain,
                        bindings: &bindings,
                        cancel,
                    }
                    .run(&replay["witness"], meter)?,
                )
            } else {
                None
            };
            let mut assessment = json!({
                "status":"rejected_range","reason":reason,"sourceFileSha256":hash(source.as_bytes()),
                "method":method,"domain":domain,"bindings":bindings,"parameters":signature,
                "overflow":replay,"workUnits":meter.spent,"activationPerformed":false,
                "rejectedSourceExecuted":false,"wp09Executed":false,"javaExecuted":false,"generalIntelligenceQualified":false,
                "scope":"Original restricted Java syntax only. A conservative rejection is not proof of a runtime overflow."
            });
            if let Some(proposal) = proposal {
                assessment["wp09Executed"] = proposal["wp09Executed"].clone();
                assessment["widening"] = proposal;
            }
            return Ok(Assessment::Rejected(assessment));
        }
    };
    let mut checked = lowering::check(q, &expr, &domain, meter)?;
    let result = &mut checked.document;
    result["sourceFileSha256"] = json!(hash(source.as_bytes()));
    result["method"] = method;
    result["parameters"] = signature;
    result["parameterOrder"] = json!(params.iter().map(|(name, _)| name).collect::<Vec<_>>());
    result["resolvedCalls"] = Value::Array(resolver.calls);
    result["bindings"] = bindings;
    interpret::verify(&body, result, meter)?;
    result["workUnits"] = json!(meter.spent);
    result["assumptions"]=json!(["Well-formed Java compilation unit; Math resolves to java.lang.Math.",
        "Pure static int/long arithmetic only. No external call resolution, class initialization, or JVM execution."]);
    Ok(Assessment::Executable(Box::new(Unit {
        compiled: checked,
        body,
    })))
}
