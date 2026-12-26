//! Concrete source emission for original discriminated alternatives. The
//! ordinary typed source frontend supplies independently derived case names,
//! field types and discriminant values, never runtime value tags or an
//! interpreter. Every target declaration is an actual language-native type.
use serde_json::Value;
#[derive(Clone,Debug)]pub(super) struct Field{pub source:String,pub target:String,pub ty:String}
#[derive(Clone,Debug)]pub(super) struct Case{pub tag:String,pub fields:Vec<Field>}
fn q(s:&str)->String{serde_json::to_string(s).unwrap()}
pub(super) fn case_id(name:&str,tag:&str)->String{format!("{name}_Case_{}",&asterion_store::persistence::hash(tag.as_bytes())[..12])}
pub(super) fn rust_case(tag:&str)->String{format!("Case_{}",&asterion_store::persistence::hash(tag.as_bytes())[..12])}
pub(super) fn declarations(language:&str,name:&str,discriminant:&str,cases:&[Case])->Result<String,String>{
 if cases.len()<2||cases.len()>32{return Err("E_TYPE: original discriminated alternative declaration extent".into());}let mut out=String::new();
 match language{
 "rust"=>{out.push_str(&format!("#[derive(Clone, Debug, PartialEq)]\npub enum {name} {{\n"));for case in cases{let id=rust_case(&case.tag);if case.fields.is_empty(){out.push_str(&format!("    {id},\n"));}else{out.push_str(&format!("    {id} {{ {} }},\n",case.fields.iter().map(|f|format!("{}: {}",f.target,f.ty)).collect::<Vec<_>>().join(", ")));}}out.push_str("}\n");out.push_str(&format!("impl {name} {{\n    pub fn discriminant(&self) -> &'static str {{\n        match self {{\n"));for case in cases{let id=rust_case(&case.tag);out.push_str(&format!("            Self::{id}{} => {},\n",if case.fields.is_empty(){""}else{" { .. }"},q(&case.tag)));}out.push_str("        }\n    }\n}\n\n");},
 "java"=>{let permits=cases.iter().map(|c|case_id(name,&c.tag)).collect::<Vec<_>>().join(", ");out.push_str(&format!("    public sealed interface {name} permits {permits} {{ String discriminant(); }}\n"));for case in cases{let id=case_id(name,&case.tag);let fields=case.fields.iter().map(|f|format!("{} {}",f.ty,f.target)).collect::<Vec<_>>().join(", ");out.push_str(&format!("    public record {id}({fields}) implements {name} {{\n        @Override public String discriminant() {{ return {}; }}\n    }}\n",q(&case.tag)));}},
 "kotlin"=>{out.push_str(&format!("sealed interface {name} {{ val discriminant: String }}\n"));for case in cases{let id=case_id(name,&case.tag);let tag=q(&case.tag).replace('$',"\\$");if case.fields.is_empty(){out.push_str(&format!("object {id}: {name} {{ override val discriminant: String get() = {tag} }}\n"));}else{let fields=case.fields.iter().map(|f|format!("val {}: {}",f.target,f.ty)).collect::<Vec<_>>().join(", ");out.push_str(&format!("data class {id}({fields}): {name} {{ override val discriminant: String get() = {tag} }}\n"));}}out.push('\n');},
 "cpp"=>{for case in cases{let id=case_id(name,&case.tag);out.push_str(&format!("struct {id} {{\n"));for f in &case.fields{out.push_str(&format!("    {} {};\n",f.ty,f.target));}out.push_str("};\n");let equal=if case.fields.is_empty(){"true".into()}else{case.fields.iter().map(|f|format!("a.{} == b.{}",f.target,f.target)).collect::<Vec<_>>().join(" && ")};out.push_str(&format!("inline bool operator==(const {id}& a,const {id}& b) {{ return {equal}; }}\ninline bool operator!=(const {id}& a,const {id}& b) {{ return !(a==b); }}\n"));}
 out.push_str(&format!("using {name} = std::variant<{}>;\n",cases.iter().map(|c|case_id(name,&c.tag)).collect::<Vec<_>>().join(", ")));out.push_str(&format!("inline std::string discriminant_{name}(const {name}& value) {{\n"));for case in cases{out.push_str(&format!("    if (std::holds_alternative<{}>(value)) return {};\n",case_id(name,&case.tag),q(&case.tag)));}out.push_str("    throw std::logic_error(\"original variant discriminant unavailable\");\n}\n\n");},
 "typescript"=>{out.push_str(&format!("export type {name} =\n"));for(i,case)in cases.iter().enumerate(){let fields=case.fields.iter().map(|f|format!("{}: {};",q(&f.source),f.ty)).collect::<Vec<_>>().join(" ");out.push_str(&format!("    | {{ {}: {}; {fields} }}{}\n",q(discriminant),q(&case.tag),if i+1==cases.len(){";"}else{""}));}out.push('\n');},
 "javascript"=>{},"c"=>return Err("E_UNSUPPORTED: C original discriminated variant requires explicit tag/union ownership ABI".into()),_=>return Err("E_UNSUPPORTED: original target variant type declaration".into())}
 Ok(out)
}
pub(super) fn constructor(language:&str,name:&str,qualified:&str,discriminant:&str,case:&Case,values:&[(String,String,String)])->Result<String,String>{
 let id=case_id(name,&case.tag);let positional=values.iter().map(|(_,_,v)|v.clone()).collect::<Vec<_>>().join(", ");let named=values.iter().map(|(_,field,value)|format!("{field}: {value}")).collect::<Vec<_>>().join(", ");
 Ok(match language{"rust"=>format!("{qualified}::{}{}",rust_case(&case.tag),if values.is_empty(){String::new()}else{format!(" {{ {named} }}")}),
 "java"=>format!("new control.generated.Types.{id}({positional})"),
 "kotlin"=>if values.is_empty(){format!("control.generated.types.{id}")}else{format!("control.generated.types.{id}({positional})")},
 "cpp"=>format!("{qualified}{{{id}{{{positional}}}}}"),
 "typescript"|"javascript"=>{let mut fields=vec![format!("{}: {}",q(discriminant),q(&case.tag))];fields.extend(values.iter().map(|(key,_,value)|format!("{}: {value}",q(key))));format!("{{ {} }}",fields.join(", "))},
 _=>return Err("E_UNSUPPORTED: original discriminated source constructor target".into())})
}
pub(super) fn discriminant(language:&str,name:&str,discriminant:&str,expression:&str)->Result<String,String>{Ok(match language{
 "rust"=>format!("({expression}).discriminant().to_owned()"),"java"=>format!("({expression}).discriminant()"),"kotlin"=>format!("({expression}).discriminant"),"cpp"=>format!("discriminant_{name}({expression})"),"typescript"|"javascript"=>format!("({expression})[{}]",q(discriminant)),_=>return Err("E_UNSUPPORTED: original source discriminant access target".into())})}
pub(super) fn case_test(language:&str,name:&str,qualified:&str,discriminant:&str,expression:&str,case:&Case,positive:bool)->Result<String,String>{let id=case_id(name,&case.tag);let test=match language{
 "rust"=>format!("matches!(&({expression}), {qualified}::{}{})",rust_case(&case.tag),if case.fields.is_empty(){""}else{" { .. }"}),
 "java"=>format!("(({expression}) instanceof control.generated.Types.{id})"),"kotlin"=>format!("(({expression}) is control.generated.types.{id})"),"cpp"=>format!("std::holds_alternative<{id}>({expression})"),"typescript"|"javascript"=>format!("(({expression})[{}] === {})",q(discriminant),q(&case.tag)),_=>return Err("E_UNSUPPORTED: original source variant predicate target".into())};Ok(if positive{test}else{format!("!({test})")})}
pub(super) fn field_projection(language:&str,name:&str,qualified:&str,expression:&str,case:&Case,field:&Field)->Result<String,String>{let id=case_id(name,&case.tag);let f=&field.target;Ok(match language{
 "rust"=>format!("match &({expression}) {{ {qualified}::{} {{ {f}, .. }} => {f}.clone(), _ => panic!(\"original discriminant mismatch\") }}",rust_case(&case.tag)),
 "java"=>format!("((control.generated.Types.{id}) ({expression})).{f}()"),
 "kotlin"=>format!("(({expression}) as control.generated.types.{id}).{f}"),
 "cpp"=>format!("std::get<{id}>({expression}).{f}"),
 "typescript"|"javascript"=>format!("({expression})[{}]",q(&field.source)),
 _=>return Err("E_UNSUPPORTED: original source variant field target".into())})}
/// Recognize a literal discriminant predicate in an ordinary source AST.
/// Selection/refinement is still checked against actual declared case values
/// by the owning typed frontend.
pub(super) fn discriminant_predicate(node:&Value)->Option<(&Value,&str,&str,bool)>{if node["_type"]!="Compare"{return None;}let ops=node["ops"].as_array().filter(|x|x.len()==1)?;let equal=match ops[0]["_type"].as_str()?{"Eq"|"Is"=>true,"NotEq"|"IsNot"=>false,_=>return None};let rhs=node["comparators"].as_array().filter(|x|x.len()==1)?.first()?;let lhs=&node["left"];
 let (access,literal)=if lhs["_type"]=="Subscript"&&rhs["_type"]=="Constant"{(lhs,rhs)}else if rhs["_type"]=="Subscript"&&lhs["_type"]=="Constant"{(rhs,lhs)}else{return None;};let key=access["slice"]["value"].as_str().filter(|_|access["slice"]["_type"]=="Constant")?;let tag=literal["value"].as_str()?;Some((&access["value"],key,tag,equal))}
