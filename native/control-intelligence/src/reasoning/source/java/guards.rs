//! Evaluate pure integer predicates in Java order, splitting an input box
//! before inspecting a conditionally reachable operand or statement. No
//! boolean expression or source string is passed through to the runtime.
use super::{
    extrema, Context, Evaluated, Expr, Node, Parser, Result, Site, Statement, MAX_DEPTH,
    UNSUPPORTED,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Relation {
    Lt,
    Le,
    Eq,
    Ne,
    Ge,
    Gt,
}

pub(super) enum Predicate {
    Test(Relation, Site, Box<Node>, Box<Node>),
    All(Vec<Predicate>),
    Any(Vec<Predicate>),
}

impl Parser<'_, '_> {
    fn adjacent(&mut self, a: &str, b: &str) -> bool {
        if self.peek() == a
            && self
                .t
                .get(self.at + 1)
                .is_some_and(|next| next.word == b && next.byte == self.t[self.at].end)
        {
            self.at += 2;
            true
        } else {
            false
        }
    }
    // A parenthesized arithmetic operand is followed by another arithmetic
    // operator or comparison. A complete predicate can only be followed by
    // a logical operator or the closing parenthesis in this grammar.
    fn predicate_group(&self) -> bool {
        if self.peek() != "(" {
            return false;
        }
        let mut depth = 0;
        for i in self.at..self.t.len() {
            match self.t[i].word.as_str() {
                "(" => depth += 1,
                ")" => {
                    depth -= 1;
                    if depth == 0 {
                        return self
                            .t
                            .get(i + 1)
                            .is_some_and(|t| matches!(t.word.as_str(), ")" | "|" | "&"));
                    }
                }
                _ => (),
            }
        }
        false
    }
    fn atom(&mut self, depth: usize) -> Result<Predicate> {
        if self.predicate_group() {
            self.need("(")?;
            let inner = self.predicate(depth + 1)?;
            self.need(")")?;
            return Ok(inner);
        }
        let left = self.expr(0, depth)?;
        let site = Site::from(
            self.t
                .get(self.at)
                .ok_or("E_SOURCE: missing integer comparison")?,
        );
        let relation = if self.adjacent("=", "=") {
            Relation::Eq
        } else if self.adjacent("!", "=") {
            Relation::Ne
        } else if self.adjacent("<", "=") {
            Relation::Le
        } else if self.adjacent(">", "=") {
            Relation::Ge
        } else if self.eat("<") {
            Relation::Lt
        } else if self.eat(">") {
            Relation::Gt
        } else {
            return Err(format!("{UNSUPPORTED}; expected integer comparison"));
        };
        let right = self.expr(0, depth)?;
        Ok(Predicate::Test(
            relation,
            site,
            Box::new(left),
            Box::new(right),
        ))
    }
    pub(super) fn predicate(&mut self, depth: usize) -> Result<Predicate> {
        if depth + self.stack > MAX_DEPTH {
            return Err("E_RESOURCE: nested Java predicate".into());
        }
        let mut choices = Vec::new();
        loop {
            let mut required = vec![self.atom(depth)?];
            while self.adjacent("&", "&") {
                required.push(self.atom(depth)?);
            }
            choices.push(if required.len() == 1 {
                required.pop().unwrap()
            } else {
                Predicate::All(required)
            });
            if !self.adjacent("|", "|") {
                break;
            }
        }
        Ok(if choices.len() == 1 {
            choices.pop().unwrap()
        } else {
            Predicate::Any(choices)
        })
    }
}

enum Verdict {
    Known(bool),
    Split(String, i64),
}

impl Relation {
    // All non-equality relations are monotone in the difference. For
    // equality, equal endpoint verdicts alone cannot exclude an inner root.
    fn constant(self, lo: i128, hi: i128) -> Option<Verdict> {
        let value = match self {
            Self::Eq | Self::Ne => {
                if lo <= 0 && hi >= 0 && lo != hi {
                    return None;
                }
                (lo == 0) == (self == Self::Eq)
            }
            _ => {
                let threshold = i128::from(matches!(self, Self::Le | Self::Gt));
                if lo < threshold && hi >= threshold {
                    return None;
                }
                (lo < threshold) == matches!(self, Self::Lt | Self::Le)
            }
        };
        Some(Verdict::Known(value))
    }
    fn classify(self, ctx: &mut Context<'_, '_>, a: Evaluated, b: Evaluated) -> Result<Verdict> {
        let [al, ah] = a.extent.map(i128::from);
        let [bl, bh] = b.extent.map(i128::from);
        if let Some(v) = self.constant(al - bh, ah - bl) {
            return Ok(v);
        }
        // Narrow further only after structural proof that the original
        // operands are affine over the same axis. No sampled branch proof.
        let (left, u) = extrema::endpoints(&a.expr, &ctx.domain, ctx.meter)?;
        let (right, v) = extrema::endpoints(&b.expr, &ctx.domain, ctx.meter)?;
        let axis = extrema::axis(left, right)?;
        let (start, end) = (u[0] - v[0], u[1] - v[1]);
        if let Some(v) = self.constant(start.min(end), start.max(end)) {
            return Ok(v);
        }
        let name = axis.ok_or("E_VERIFY: missing comparison axis")?;
        let [lo, hi] = ctx.domain[name].map(i128::from);
        if hi <= lo || (end - start) % (hi - lo) != 0 {
            return Err("E_VERIFY: invalid affine guard".into());
        }
        let slope = (end - start) / (hi - lo);
        if slope == 0 {
            return Err("E_VERIFY: constant guard was not resolved".into());
        }
        let cut = if matches!(self, Self::Eq | Self::Ne) {
            // A nonintegral root never satisfies an integer equality. An
            // interior integer root requires two cuts to isolate one input.
            if start % slope != 0 {
                return Ok(Verdict::Known(self == Self::Ne));
            }
            let root = lo - start / slope;
            if root == lo {
                lo + 1
            } else {
                root
            }
        } else {
            // The first input where the normalized strict predicate changes.
            // Avoid adding 1 to an original Java value of maximum width.
            let boundary = i128::from(matches!(self, Self::Le | Self::Gt));
            if slope > 0 {
                lo + 1 + (boundary - start - 1) / slope
            } else {
                lo + 1 + (start - boundary) / (-slope)
            }
        };
        if !(lo < cut && cut <= hi) {
            return Err("E_VERIFY: guard cut outside live domain".into());
        }
        Ok(Verdict::Split(name.into(), cut as i64))
    }
}

impl Context<'_, '_> {
    fn test(&mut self, p: &Predicate) -> Result<Verdict> {
        self.meter.charge(1)?;
        match p {
            Predicate::Test(relation, _, left, right) => {
                let a = self.eval(left)?;
                let b = self.eval(right)?;
                relation.classify(self, a, b)
            }
            Predicate::All(terms) | Predicate::Any(terms) => {
                let and = matches!(p, Predicate::All(_));
                for term in terms {
                    match self.test(term)? {
                        Verdict::Known(v) if v == and => continue,
                        // Resolve a split before examining the RHS. It may
                        // be undefined where evaluation is short-circuited.
                        outcome => return Ok(outcome),
                    }
                }
                Ok(Verdict::Known(and))
            }
        }
    }

    fn path(&mut self, body: &[Statement], remaining: &mut usize) -> Result<Expr> {
        let mut declared = Vec::new();
        let mut result = None;
        for (i, statement) in body.iter().enumerate() {
            match statement {
                Statement::Local(name, term) => {
                    let value = self.eval(term)?;
                    self.values.insert(name.clone(), value);
                    declared.push(name);
                    continue;
                }
                Statement::Return(_, answer) => result = Some(self.eval(answer)?.expr),
                Statement::Guard {
                    predicate, answer, ..
                } => match self.test(predicate)? {
                    Verdict::Known(true) => result = Some(self.eval(answer)?.expr),
                    Verdict::Known(false) => continue,
                    Verdict::Split(name, threshold) => {
                        *remaining = remaining
                            .checked_sub(1)
                            .ok_or("E_RESOURCE: WP09 conditional extent")?;
                        self.reserve(1)?;
                        let [lo, hi] = self.domain[&name];
                        // Both continuations restart at this pure predicate,
                        // not at the start of the method. Earlier locals are
                        // shared and later declarations stay branch-local.
                        self.domain.insert(name.clone(), [lo, threshold - 1]);
                        let low = self.path(&body[i..], remaining)?;
                        self.domain.insert(name.clone(), [threshold, hi]);
                        let high = self.path(&body[i..], remaining)?;
                        self.domain.insert(name.clone(), [lo, hi]);
                        result = Some(Expr::IfLt {
                            name,
                            threshold,
                            args: [Box::new(low), Box::new(high)],
                        });
                    }
                },
            }
            break;
        }
        for name in declared {
            self.values.remove(name);
        }
        result.ok_or_else(|| "E_SOURCE: no reachable return".into())
    }
    pub(super) fn program(&mut self, body: &[Statement]) -> Result<Expr> {
        // Also bound terminal min/max guards when distributing them over
        // multiple live branches. This fits the boundary evidence reserve.
        fn guard_nodes(expr: &Expr) -> usize {
            match expr {
                Expr::IfLt { args, .. } => 1 + guard_nodes(&args[0]) + guard_nodes(&args[1]),
                _ => 0,
            }
        }
        const LIMIT: usize = 16;
        let mut remaining = LIMIT;
        let expr = self.path(body, &mut remaining)?;
        if guard_nodes(&expr) > LIMIT {
            return Err("E_RESOURCE: WP09 conditional extent".into());
        }
        Ok(expr)
    }
}
