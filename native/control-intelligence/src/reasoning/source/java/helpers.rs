//! Resolve only non-overloaded, private static helpers in the same class.
//! Cache immutable typed bodies, not caller arguments or evaluated outcomes.
use super::{Form, Node, Parser, Result, Statement, Symbol, Token, Ty, MAX_DEPTH};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

pub(super) fn header<'a>(tokens: &'a [Token], symbol: &Symbol) -> Result<(usize, Ty, &'a [Token])> {
    let i = symbol.index;
    if i < 2 || tokens[i - 2].word != "static" {
        return Err("E_UNSUPPORTED: direct static int/long method required".into());
    }
    let mut start = i - 2;
    if start > 0
        && matches!(
            tokens[start - 1].word.as_str(),
            "public" | "private" | "protected"
        )
    {
        start -= 1;
    }
    // Even an otherwise arithmetic synchronized method has observable
    // synchronization semantics. Never silently discard method modifiers.
    if start > 0 && !matches!(tokens[start - 1].word.as_str(), "{" | "}" | ";") {
        return Err("E_UNSUPPORTED: method modifier or annotation".into());
    }
    let returns = Ty::parse(&tokens[i - 1].word)?;
    let method = &tokens[i + 1..=symbol.end];
    if method.windows(2).any(|p| {
        p[0].end == p[1].byte && p[0].word == p[1].word && matches!(p[0].word.as_str(), "+" | "-")
    }) {
        return Err("E_UNSUPPORTED: Java mutation is not pure".into());
    }
    Ok((start, returns, method))
}

pub(super) struct Helper {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub body: Vec<Statement>,
    returns: Ty,
    depth: usize,
}

pub(super) struct Resolver<'s> {
    tokens: &'s [Token],
    declarations: BTreeMap<&'s str, Option<&'s Symbol>>,
    pending: BTreeSet<String>,
    cache: BTreeMap<String, Rc<Helper>>,
    pub calls: Vec<Value>,
}
impl<'s> Resolver<'s> {
    pub fn new(tokens: &'s [Token], symbols: &'s [Symbol], entry: &Symbol) -> Self {
        let mut declarations = BTreeMap::new();
        // Direct class members only. No imports of static members,
        // inheritance, nested types or anonymous-class method resolution.
        let mut direct = BTreeSet::new();
        let mut braces = 0usize;
        for (i, t) in tokens.iter().enumerate() {
            match t.word.as_str() {
                "{" => braces += 1,
                "}" => braces = braces.saturating_sub(1),
                _ if braces == 1 && t.identifier => {
                    direct.insert(i);
                }
                _ => (),
            }
        }
        let classes = symbols.iter().filter(|s| s.kind == "class").count();
        let simple = classes == 1
            && direct.contains(&entry.index)
            && !tokens.iter().any(|t| {
                matches!(
                    t.word.as_str(),
                    "extends" | "implements" | "interface" | "enum" | "record"
                )
            })
            && !tokens
                .windows(2)
                .any(|p| p[0].word == "import" && p[1].word == "static");
        if simple {
            for s in symbols
                .iter()
                .filter(|s| s.kind == "function" && direct.contains(&s.index))
            {
                declarations
                    .entry(s.name.as_str())
                    .and_modify(|v| *v = None)
                    .or_insert(Some(s));
            }
        }
        Self {
            tokens,
            declarations,
            pending: [entry.name.clone()].into(),
            cache: BTreeMap::new(),
            calls: Vec::new(),
        }
    }

    pub fn call(
        &mut self,
        caller: &Symbol,
        token: &Token,
        args: Vec<Node>,
        stack: usize,
    ) -> Result<Node> {
        let name = token.word.as_str();
        let symbol = self
            .declarations
            .get(name)
            .copied()
            .ok_or("E_SCOPE: unresolved or nonlocal static helper")?
            .ok_or("E_AMBIGUOUS: overloaded Java helper")?;
        let helper = if let Some(value) = self.cache.get(name) {
            value.clone()
        } else {
            if !self.pending.insert(name.to_owned()) {
                return Err("E_UNSUPPORTED: recursive static helper".into());
            }
            if self.pending.len() > 8 || stack >= MAX_DEPTH {
                return Err("E_RESOURCE: helper call nesting".into());
            }
            let (start, returns, method) = header(self.tokens, symbol)?;
            if self.tokens[start].word != "private" {
                return Err("E_SCOPE: non-private helper".into());
            }
            let (params, body) = Parser {
                t: method,
                at: 0,
                returns,
                names: BTreeMap::new(),
                owner: symbol,
                resolver: self,
                stack,
            }
            .parse()?;
            let mut depth = 0;
            for statement in &body {
                match statement {
                    Statement::Local(_, node) | Statement::Return(_, node) => {
                        depth = depth.max(node.depth)
                    }
                    Statement::Guard { .. } => {
                        return Err(
                            "E_UNSUPPORTED: helper must have straight-line arithmetic".into()
                        )
                    }
                }
            }
            self.pending.remove(name);
            let helper = Rc::new(Helper {
                name: name.to_owned(),
                params,
                body,
                returns,
                depth,
            });
            self.cache.insert(name.to_owned(), helper.clone());
            helper
        };
        if helper.params.len() != args.len()
            || args
                .iter()
                .zip(&helper.params)
                .any(|(arg, (_, ty))| arg.ty > *ty)
        {
            return Err(
                "E_TYPE: helper arguments require matching arity and non-narrowing types".into(),
            );
        }
        let depth = args
            .iter()
            .map(|arg| arg.depth)
            .max()
            .unwrap_or(0)
            .max(helper.depth)
            + 1;
        if depth > MAX_DEPTH {
            return Err("E_RESOURCE: expanded helper syntax depth".into());
        }
        self.calls.push(json!({"caller":caller.id,"method":name,"target":symbol.id,"line":token.line,
            "byteStart":token.byte,"resolution":"private_static_same_class","returnType":helper.returns.name(),
            "argumentCount":args.len()}));
        Ok(Node {
            ty: helper.returns,
            depth,
            form: Form::Call(helper, super::Site::from(token), args),
        })
    }
}
