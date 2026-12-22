//! Deterministic native Python syntax projection. Source bytes, never host execution,
//! are the authority. The projection feeds the existing semantic compiler and linker.
use rustpython_parser::{ast, Parse};
use rustpython_parser::text_size::TextRange;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use unicode_normalization::UnicodeNormalization;

pub(crate) fn line_starts(source:&str)->Vec<usize>{
    let bytes=source.as_bytes();let mut starts=vec![0];let mut i=0;
    while i<bytes.len(){
        if bytes[i]==b'\r'{i+=1;if bytes.get(i)==Some(&b'\n'){i+=1;}starts.push(i);}
        else if bytes[i]==b'\n'{i+=1;starts.push(i);}
        else{i+=1;}
    }
    starts
}
struct Locations { starts: Vec<usize>,depth:std::cell::Cell<usize>,exceeded:std::cell::Cell<bool> }
impl Locations {
    fn new(source: &str) -> Self {
        Self { starts:line_starts(source),depth:std::cell::Cell::new(0),exceeded:std::cell::Cell::new(false) }
    }
    fn bounded(&self,f:impl FnOnce()->Value)->Value{
        let depth=self.depth.get();
        if depth>=128{self.exceeded.set(true);return Value::Null;}
        self.depth.set(depth+1);let result=f();self.depth.set(depth);result
    }
    fn point(&self, pos: usize) -> (usize,usize) {
        let line = self.starts.partition_point(|start| *start <= pos) - 1;
        (line+1,pos-self.starts[line])
    }
    fn span(&self, kind: &str, range: TextRange, mut fields: Value) -> Value {
        let (line,col) = self.point(u32::from(range.start()) as usize);
        let (end_line,end_col) = self.point(u32::from(range.end()) as usize);
        fields["_type"] = json!(kind);
        fields["lineno"] = json!(line);
        fields["col_offset"] = json!(col);
        fields["end_lineno"] = json!(end_line);
        fields["end_col_offset"] = json!(end_col);
        fields
    }
}
trait Project { fn project(&self, loc: &Locations) -> Value; }
impl<T: Project> Project for Box<T> { fn project(&self, l: &Locations) -> Value { (**self).project(l) } }
impl<T: Project> Project for Option<T> { fn project(&self, l: &Locations) -> Value { self.as_ref().map(|v| v.project(l)).unwrap_or(Value::Null) } }
impl<T: Project> Project for Vec<T> { fn project(&self, l: &Locations) -> Value { Value::Array(self.iter().map(|v| v.project(l)).collect()) } }
impl Project for String { fn project(&self, _: &Locations) -> Value { json!(self) } }
impl Project for ast::Identifier { fn project(&self, _: &Locations) -> Value { json!(self.as_str().nfkc().collect::<String>()) } }
impl Project for bool { fn project(&self, _: &Locations) -> Value { json!(u8::from(*self)) } }
impl Project for ast::ConversionFlag { fn project(&self, _: &Locations) -> Value { json!(*self as i8) } }
impl Project for ast::Int { fn project(&self, _: &Locations) -> Value { json!(self.to_u32()) } }
impl Project for ast::Constant {
    fn project(&self, _: &Locations) -> Value {
        use ast::Constant::*;
        match self {
            None => Value::Null,
            Bool(v) => json!(v),
            Str(v) => json!(v),
            Int(v) => match v.to_string().parse::<i64>() {
                Ok(n)=>json!(n), Err(_)=>json!({"_unsupportedPythonConstant":"integer-outside-i64","decimal":v.to_string()})
            },
            Float(v) if v.is_finite() => json!(v),
            Float(v) => json!({"_unsupportedPythonConstant":"nonfinite-float","value":v.to_string()}),
            Ellipsis => json!({"_unsupportedPythonConstant":"ellipsis"}),
            Bytes(v)=>json!({"_unsupportedPythonConstant":"bytes","bytes":v}),
            Tuple(_)=>json!({"_unsupportedPythonConstant":"tuple-constant"}),
            Complex {real,imag}=>json!({"_unsupportedPythonConstant":"complex","real":real.to_string(),"imag":imag.to_string()}),
        }
    }
}
impl Project for ast::Arguments {
    fn project(&self, l: &Locations) -> Value {
        json!({"_type":"arguments",
            "posonlyargs":self.posonlyargs.iter().map(|a| a.def.project(l)).collect::<Vec<_>>(),
            "args":self.args.iter().map(|a| a.def.project(l)).collect::<Vec<_>>(),
            "defaults":self.posonlyargs.iter().chain(&self.args).filter_map(|a| a.default.as_ref().map(|v|v.project(l))).collect::<Vec<_>>(),
            "kwonlyargs":self.kwonlyargs.iter().map(|a|a.def.project(l)).collect::<Vec<_>>(),
            "kw_defaults":self.kwonlyargs.iter().map(|a|a.default.project(l)).collect::<Vec<_>>(),
            "vararg":self.vararg.project(l),"kwarg":self.kwarg.project(l)})
    }
}

impl Project for ast::BoolOp { fn project(&self, _: &Locations) -> Value { json!({"_type":format!("{self:?}")}) } }
impl Project for ast::Operator { fn project(&self, _: &Locations) -> Value { json!({"_type":format!("{self:?}")}) } }
impl Project for ast::UnaryOp { fn project(&self, _: &Locations) -> Value { json!({"_type":format!("{self:?}")}) } }
impl Project for ast::CmpOp { fn project(&self, _: &Locations) -> Value { json!({"_type":format!("{self:?}")}) } }
impl Project for ast::ExprContext { fn project(&self, _: &Locations) -> Value { json!({"_type":format!("{self:?}")}) } }
impl Project for ast::Stmt { fn project(&self,l:&Locations)->Value {l.bounded(||match self {Self::FunctionDef(x)=>x.project(l),Self::AsyncFunctionDef(x)=>x.project(l),Self::ClassDef(x)=>x.project(l),Self::Return(x)=>x.project(l),Self::Delete(x)=>x.project(l),Self::Assign(x)=>x.project(l),Self::TypeAlias(x)=>x.project(l),Self::AugAssign(x)=>x.project(l),Self::AnnAssign(x)=>x.project(l),Self::For(x)=>x.project(l),Self::AsyncFor(x)=>x.project(l),Self::While(x)=>x.project(l),Self::If(x)=>x.project(l),Self::With(x)=>x.project(l),Self::AsyncWith(x)=>x.project(l),Self::Match(x)=>x.project(l),Self::Raise(x)=>x.project(l),Self::Try(x)=>x.project(l),Self::TryStar(x)=>x.project(l),Self::Assert(x)=>x.project(l),Self::Import(x)=>x.project(l),Self::ImportFrom(x)=>x.project(l),Self::Global(x)=>x.project(l),Self::Nonlocal(x)=>x.project(l),Self::Expr(x)=>x.project(l),Self::Pass(x)=>x.project(l),Self::Break(x)=>x.project(l),Self::Continue(x)=>x.project(l),})}}
impl Project for ast::Expr { fn project(&self,l:&Locations)->Value {l.bounded(||match self {Self::BoolOp(x)=>x.project(l),Self::NamedExpr(x)=>x.project(l),Self::BinOp(x)=>x.project(l),Self::UnaryOp(x)=>x.project(l),Self::Lambda(x)=>x.project(l),Self::IfExp(x)=>x.project(l),Self::Dict(x)=>x.project(l),Self::Set(x)=>x.project(l),Self::ListComp(x)=>x.project(l),Self::SetComp(x)=>x.project(l),Self::DictComp(x)=>x.project(l),Self::GeneratorExp(x)=>x.project(l),Self::Await(x)=>x.project(l),Self::Yield(x)=>x.project(l),Self::YieldFrom(x)=>x.project(l),Self::Compare(x)=>x.project(l),Self::Call(x)=>x.project(l),Self::FormattedValue(x)=>x.project(l),Self::JoinedStr(x)=>x.project(l),Self::Constant(x)=>x.project(l),Self::Attribute(x)=>x.project(l),Self::Subscript(x)=>x.project(l),Self::Starred(x)=>x.project(l),Self::Name(x)=>x.project(l),Self::List(x)=>x.project(l),Self::Tuple(x)=>x.project(l),Self::Slice(x)=>x.project(l),})}}
impl Project for ast::Pattern { fn project(&self,l:&Locations)->Value {l.bounded(||match self {Self::MatchValue(x)=>x.project(l),Self::MatchSingleton(x)=>x.project(l),Self::MatchSequence(x)=>x.project(l),Self::MatchMapping(x)=>x.project(l),Self::MatchClass(x)=>x.project(l),Self::MatchStar(x)=>x.project(l),Self::MatchAs(x)=>x.project(l),Self::MatchOr(x)=>x.project(l),})}}
impl Project for ast::TypeParam { fn project(&self,l:&Locations)->Value {l.bounded(||match self {Self::TypeVar(x)=>x.project(l),Self::ParamSpec(x)=>x.project(l),Self::TypeVarTuple(x)=>x.project(l),})}}
impl Project for ast::ExceptHandler { fn project(&self,l:&Locations)->Value {l.bounded(||match self {Self::ExceptHandler(x)=>x.project(l),})}}
impl Project for ast::StmtFunctionDef { fn project(&self,l:&Locations)->Value { l.span("FunctionDef",self.range,json!({"name":self.name.project(l),"args":self.args.project(l),"body":self.body.project(l),"decorator_list":self.decorator_list.project(l),"returns":self.returns.project(l),"type_comment":self.type_comment.project(l),"type_params":self.type_params.project(l)})) } }
impl Project for ast::StmtAsyncFunctionDef { fn project(&self,l:&Locations)->Value { l.span("AsyncFunctionDef",self.range,json!({"name":self.name.project(l),"args":self.args.project(l),"body":self.body.project(l),"decorator_list":self.decorator_list.project(l),"returns":self.returns.project(l),"type_comment":self.type_comment.project(l),"type_params":self.type_params.project(l)})) } }
impl Project for ast::StmtClassDef { fn project(&self,l:&Locations)->Value { l.span("ClassDef",self.range,json!({"name":self.name.project(l),"bases":self.bases.project(l),"keywords":self.keywords.project(l),"body":self.body.project(l),"decorator_list":self.decorator_list.project(l),"type_params":self.type_params.project(l)})) } }
impl Project for ast::StmtReturn { fn project(&self,l:&Locations)->Value { l.span("Return",self.range,json!({"value":self.value.project(l)})) } }
impl Project for ast::StmtDelete { fn project(&self,l:&Locations)->Value { l.span("Delete",self.range,json!({"targets":self.targets.project(l)})) } }
impl Project for ast::StmtAssign { fn project(&self,l:&Locations)->Value { l.span("Assign",self.range,json!({"targets":self.targets.project(l),"value":self.value.project(l),"type_comment":self.type_comment.project(l)})) } }
impl Project for ast::StmtTypeAlias { fn project(&self,l:&Locations)->Value { l.span("TypeAlias",self.range,json!({"name":self.name.project(l),"type_params":self.type_params.project(l),"value":self.value.project(l)})) } }
impl Project for ast::StmtAugAssign { fn project(&self,l:&Locations)->Value { l.span("AugAssign",self.range,json!({"target":self.target.project(l),"op":self.op.project(l),"value":self.value.project(l)})) } }
impl Project for ast::StmtAnnAssign { fn project(&self,l:&Locations)->Value { l.span("AnnAssign",self.range,json!({"target":self.target.project(l),"annotation":self.annotation.project(l),"value":self.value.project(l),"simple":self.simple.project(l)})) } }
impl Project for ast::StmtFor { fn project(&self,l:&Locations)->Value { l.span("For",self.range,json!({"target":self.target.project(l),"iter":self.iter.project(l),"body":self.body.project(l),"orelse":self.orelse.project(l),"type_comment":self.type_comment.project(l)})) } }
impl Project for ast::StmtAsyncFor { fn project(&self,l:&Locations)->Value { l.span("AsyncFor",self.range,json!({"target":self.target.project(l),"iter":self.iter.project(l),"body":self.body.project(l),"orelse":self.orelse.project(l),"type_comment":self.type_comment.project(l)})) } }
impl Project for ast::StmtWhile { fn project(&self,l:&Locations)->Value { l.span("While",self.range,json!({"test":self.test.project(l),"body":self.body.project(l),"orelse":self.orelse.project(l)})) } }
impl Project for ast::StmtIf { fn project(&self,l:&Locations)->Value { l.span("If",self.range,json!({"test":self.test.project(l),"body":self.body.project(l),"orelse":self.orelse.project(l)})) } }
impl Project for ast::StmtWith { fn project(&self,l:&Locations)->Value { l.span("With",self.range,json!({"items":self.items.project(l),"body":self.body.project(l),"type_comment":self.type_comment.project(l)})) } }
impl Project for ast::StmtAsyncWith { fn project(&self,l:&Locations)->Value { l.span("AsyncWith",self.range,json!({"items":self.items.project(l),"body":self.body.project(l),"type_comment":self.type_comment.project(l)})) } }
impl Project for ast::StmtMatch { fn project(&self,l:&Locations)->Value { l.span("Match",self.range,json!({"subject":self.subject.project(l),"cases":self.cases.project(l)})) } }
impl Project for ast::StmtRaise { fn project(&self,l:&Locations)->Value { l.span("Raise",self.range,json!({"exc":self.exc.project(l),"cause":self.cause.project(l)})) } }
impl Project for ast::StmtTry { fn project(&self,l:&Locations)->Value { l.span("Try",self.range,json!({"body":self.body.project(l),"handlers":self.handlers.project(l),"orelse":self.orelse.project(l),"finalbody":self.finalbody.project(l)})) } }
impl Project for ast::StmtTryStar { fn project(&self,l:&Locations)->Value { l.span("TryStar",self.range,json!({"body":self.body.project(l),"handlers":self.handlers.project(l),"orelse":self.orelse.project(l),"finalbody":self.finalbody.project(l)})) } }
impl Project for ast::StmtAssert { fn project(&self,l:&Locations)->Value { l.span("Assert",self.range,json!({"test":self.test.project(l),"msg":self.msg.project(l)})) } }
impl Project for ast::StmtImport { fn project(&self,l:&Locations)->Value { l.span("Import",self.range,json!({"names":self.names.project(l)})) } }
impl Project for ast::StmtImportFrom { fn project(&self,l:&Locations)->Value { l.span("ImportFrom",self.range,json!({"module":self.module.project(l),"names":self.names.project(l),"level":json!(self.level.map(|n|n.to_u32()).unwrap_or(0))})) } }
impl Project for ast::StmtGlobal { fn project(&self,l:&Locations)->Value { l.span("Global",self.range,json!({"names":self.names.project(l)})) } }
impl Project for ast::StmtNonlocal { fn project(&self,l:&Locations)->Value { l.span("Nonlocal",self.range,json!({"names":self.names.project(l)})) } }
impl Project for ast::StmtExpr { fn project(&self,l:&Locations)->Value { l.span("Expr",self.range,json!({"value":self.value.project(l)})) } }
impl Project for ast::StmtPass { fn project(&self,l:&Locations)->Value { l.span("Pass",self.range,json!({})) } }
impl Project for ast::StmtBreak { fn project(&self,l:&Locations)->Value { l.span("Break",self.range,json!({})) } }
impl Project for ast::StmtContinue { fn project(&self,l:&Locations)->Value { l.span("Continue",self.range,json!({})) } }
impl Project for ast::ExprBoolOp { fn project(&self,l:&Locations)->Value { l.span("BoolOp",self.range,json!({"op":self.op.project(l),"values":self.values.project(l)})) } }
impl Project for ast::ExprNamedExpr { fn project(&self,l:&Locations)->Value { l.span("NamedExpr",self.range,json!({"target":self.target.project(l),"value":self.value.project(l)})) } }
impl Project for ast::ExprBinOp { fn project(&self,l:&Locations)->Value { l.span("BinOp",self.range,json!({"left":self.left.project(l),"op":self.op.project(l),"right":self.right.project(l)})) } }
impl Project for ast::ExprUnaryOp { fn project(&self,l:&Locations)->Value { l.span("UnaryOp",self.range,json!({"op":self.op.project(l),"operand":self.operand.project(l)})) } }
impl Project for ast::ExprLambda { fn project(&self,l:&Locations)->Value { l.span("Lambda",self.range,json!({"args":self.args.project(l),"body":self.body.project(l)})) } }
impl Project for ast::ExprIfExp { fn project(&self,l:&Locations)->Value { l.span("IfExp",self.range,json!({"test":self.test.project(l),"body":self.body.project(l),"orelse":self.orelse.project(l)})) } }
impl Project for ast::ExprDict { fn project(&self,l:&Locations)->Value { l.span("Dict",self.range,json!({"keys":self.keys.project(l),"values":self.values.project(l)})) } }
impl Project for ast::ExprSet { fn project(&self,l:&Locations)->Value { l.span("Set",self.range,json!({"elts":self.elts.project(l)})) } }
impl Project for ast::ExprListComp { fn project(&self,l:&Locations)->Value { l.span("ListComp",self.range,json!({"elt":self.elt.project(l),"generators":self.generators.project(l)})) } }
impl Project for ast::ExprSetComp { fn project(&self,l:&Locations)->Value { l.span("SetComp",self.range,json!({"elt":self.elt.project(l),"generators":self.generators.project(l)})) } }
impl Project for ast::ExprDictComp { fn project(&self,l:&Locations)->Value { l.span("DictComp",self.range,json!({"key":self.key.project(l),"value":self.value.project(l),"generators":self.generators.project(l)})) } }
impl Project for ast::ExprGeneratorExp { fn project(&self,l:&Locations)->Value { l.span("GeneratorExp",self.range,json!({"elt":self.elt.project(l),"generators":self.generators.project(l)})) } }
impl Project for ast::ExprAwait { fn project(&self,l:&Locations)->Value { l.span("Await",self.range,json!({"value":self.value.project(l)})) } }
impl Project for ast::ExprYield { fn project(&self,l:&Locations)->Value { l.span("Yield",self.range,json!({"value":self.value.project(l)})) } }
impl Project for ast::ExprYieldFrom { fn project(&self,l:&Locations)->Value { l.span("YieldFrom",self.range,json!({"value":self.value.project(l)})) } }
impl Project for ast::ExprCompare { fn project(&self,l:&Locations)->Value { l.span("Compare",self.range,json!({"left":self.left.project(l),"ops":self.ops.project(l),"comparators":self.comparators.project(l)})) } }
impl Project for ast::ExprCall { fn project(&self,l:&Locations)->Value { l.span("Call",self.range,json!({"func":self.func.project(l),"args":self.args.project(l),"keywords":self.keywords.project(l)})) } }
impl Project for ast::ExprFormattedValue { fn project(&self,l:&Locations)->Value { l.span("FormattedValue",self.range,json!({"value":self.value.project(l),"conversion":self.conversion.project(l),"format_spec":self.format_spec.project(l)})) } }
impl Project for ast::ExprJoinedStr { fn project(&self,l:&Locations)->Value { l.span("JoinedStr",self.range,json!({"values":self.values.project(l)})) } }
impl Project for ast::ExprConstant { fn project(&self,l:&Locations)->Value { l.span("Constant",self.range,json!({"value":self.value.project(l),"kind":self.kind.project(l)})) } }
impl Project for ast::ExprAttribute { fn project(&self,l:&Locations)->Value { l.span("Attribute",self.range,json!({"value":self.value.project(l),"attr":self.attr.project(l),"ctx":self.ctx.project(l)})) } }
impl Project for ast::ExprSubscript { fn project(&self,l:&Locations)->Value { l.span("Subscript",self.range,json!({"value":self.value.project(l),"slice":self.slice.project(l),"ctx":self.ctx.project(l)})) } }
impl Project for ast::ExprStarred { fn project(&self,l:&Locations)->Value { l.span("Starred",self.range,json!({"value":self.value.project(l),"ctx":self.ctx.project(l)})) } }
impl Project for ast::ExprName { fn project(&self,l:&Locations)->Value { l.span("Name",self.range,json!({"id":self.id.project(l),"ctx":self.ctx.project(l)})) } }
impl Project for ast::ExprList { fn project(&self,l:&Locations)->Value { l.span("List",self.range,json!({"elts":self.elts.project(l),"ctx":self.ctx.project(l)})) } }
impl Project for ast::ExprTuple { fn project(&self,l:&Locations)->Value { l.span("Tuple",self.range,json!({"elts":self.elts.project(l),"ctx":self.ctx.project(l)})) } }
impl Project for ast::ExprSlice { fn project(&self,l:&Locations)->Value { l.span("Slice",self.range,json!({"lower":self.lower.project(l),"upper":self.upper.project(l),"step":self.step.project(l)})) } }
impl Project for ast::Comprehension { fn project(&self,l:&Locations)->Value { json!({"_type":"comprehension","target":self.target.project(l),"iter":self.iter.project(l),"ifs":self.ifs.project(l),"is_async":self.is_async.project(l)}) } }
impl Project for ast::ExceptHandlerExceptHandler { fn project(&self,l:&Locations)->Value { l.span("ExceptHandler",self.range,json!({"type":self.type_.project(l),"name":self.name.project(l),"body":self.body.project(l)})) } }
impl Project for ast::Arg { fn project(&self,l:&Locations)->Value { l.span("arg",self.range,json!({"arg":self.arg.project(l),"annotation":self.annotation.project(l),"type_comment":self.type_comment.project(l)})) } }
impl Project for ast::Keyword { fn project(&self,l:&Locations)->Value { l.span("keyword",self.range,json!({"arg":self.arg.project(l),"value":self.value.project(l)})) } }
impl Project for ast::Alias { fn project(&self,l:&Locations)->Value { l.span("alias",self.range,json!({"name":self.name.project(l),"asname":self.asname.project(l)})) } }
impl Project for ast::WithItem { fn project(&self,l:&Locations)->Value { json!({"_type":"withitem","context_expr":self.context_expr.project(l),"optional_vars":self.optional_vars.project(l)}) } }
impl Project for ast::MatchCase { fn project(&self,l:&Locations)->Value { json!({"_type":"match_case","pattern":self.pattern.project(l),"guard":self.guard.project(l),"body":self.body.project(l)}) } }
impl Project for ast::PatternMatchValue { fn project(&self,l:&Locations)->Value { l.span("MatchValue",self.range,json!({"value":self.value.project(l)})) } }
impl Project for ast::PatternMatchSingleton { fn project(&self,l:&Locations)->Value { l.span("MatchSingleton",self.range,json!({"value":self.value.project(l)})) } }
impl Project for ast::PatternMatchSequence { fn project(&self,l:&Locations)->Value { l.span("MatchSequence",self.range,json!({"patterns":self.patterns.project(l)})) } }
impl Project for ast::PatternMatchMapping { fn project(&self,l:&Locations)->Value { l.span("MatchMapping",self.range,json!({"keys":self.keys.project(l),"patterns":self.patterns.project(l),"rest":self.rest.project(l)})) } }
impl Project for ast::PatternMatchClass { fn project(&self,l:&Locations)->Value { l.span("MatchClass",self.range,json!({"cls":self.cls.project(l),"patterns":self.patterns.project(l),"kwd_attrs":self.kwd_attrs.project(l),"kwd_patterns":self.kwd_patterns.project(l)})) } }
impl Project for ast::PatternMatchStar { fn project(&self,l:&Locations)->Value { l.span("MatchStar",self.range,json!({"name":self.name.project(l)})) } }
impl Project for ast::PatternMatchAs { fn project(&self,l:&Locations)->Value { l.span("MatchAs",self.range,json!({"pattern":self.pattern.project(l),"name":self.name.project(l)})) } }
impl Project for ast::PatternMatchOr { fn project(&self,l:&Locations)->Value { l.span("MatchOr",self.range,json!({"patterns":self.patterns.project(l)})) } }
impl Project for ast::TypeParamTypeVar { fn project(&self,l:&Locations)->Value { l.span("TypeVar",self.range,json!({"name":self.name.project(l),"bound":self.bound.project(l)})) } }
impl Project for ast::TypeParamParamSpec { fn project(&self,l:&Locations)->Value { l.span("ParamSpec",self.range,json!({"name":self.name.project(l)})) } }
impl Project for ast::TypeParamTypeVarTuple { fn project(&self,l:&Locations)->Value { l.span("TypeVarTuple",self.range,json!({"name":self.name.project(l)})) } }

pub(crate) fn module(source: &str, memory: u64) -> Result<Value,String> {
    // Syntax trees carry significant per-node allocation overhead. Admission
    // is based on the renewable caller memory grant, not a feature count.
    if (source.len() as u64).saturating_mul(64) > memory {
        return Err("E_RESOURCE: native Python parser memory admission".into());
    }
    let syntax = ast::Suite::parse(source, "<exact-source>").map_err(|e|format!("E_SYNTAX: native Python source: {e}"))?;
    let locations=Locations::new(source);
    let projection = json!({"_type":"Module","body":syntax.project(&locations),"type_ignores":[]});
    if locations.exceeded.get(){return Err("E_RESOURCE: native Python syntax structural stack admission".into());}
    if super::resident_bytes(&projection)?.saturating_mul(4) > memory {
        return Err("E_RESOURCE: native Python syntax projection exceeds memory grant".into());
    }
    Ok(projection)
}

pub(super) fn definitions(source: &str, memory: u64) -> Result<Value,String> {
    let syntax=module(source,memory)?;
    let mut defs=BTreeMap::new();
    for node in syntax["body"].as_array().unwrap() {
        if node["_type"]=="FunctionDef" || node["_type"]=="AsyncFunctionDef" {
            let name=node["name"].as_str().ok_or("E_SYNTAX: native definition name")?;
            if defs.insert(name.to_owned(),node.clone()).is_some() {
                return Err("E_SOURCE: duplicate top-level Python function binding requires repository linkage".into());
            }
        }
    }
    Ok(json!(defs))
}
pub(crate) fn parse(request:&Value)->Result<Value,String> {
    let source=super::required(request,"source")?.as_str().ok_or("E_TYPE: exact Python source")?;
    let syntax=module(source,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20))?;
    Ok(json!({"state":"parsed","sourceSha256":super::python_source::raw_digest(source),
        "syntax":syntax,"parserAuthority":"native RustPython syntax from exact supplied bytes",
        "ambientCodeExecuted":false,"semanticQualification":false}))
}
