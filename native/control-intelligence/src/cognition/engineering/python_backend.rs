//! Python lowering of admitted ordinary WP09 functions and control flow.
//! Generic compiler support, not a target-specific corrected source template.
use super::{analysis, nonempty, python_source::literal, required};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
pub(super) const RUNTIME: &str = r#"import math as @P@math
import fractions as @P@fractions

def @P@real(value):
    if type(value) is int:
        if not -(2 ** 63) <= value <= 2 ** 64 - 1:
            raise ValueError("native integer input extent")
        value = float(value)
    if type(value) is not float or not @P@math.isfinite(value):
        raise TypeError("native finite binary64")
    return value

def @P@arithmetic(operator, *values):
    a = [@P@real(value) for value in values]
    if operator == "add":
        result = 0.0
        for x in a: result += x
    elif operator == "mul":
        result = 1.0
        for x in a: result *= x
    elif operator in ("sub", "div", "pow", "atan2"):
        if len(a) != 2: raise TypeError("native binary arithmetic arity")
        x, y = a
        if operator == "sub": result = x-y
        elif operator == "div": result = x/y
        elif operator == "pow": result = @P@math.pow(x,y)
        else:
            if x == 0.0 and y == 0.0: raise ValueError("native atan2 origin")
            result = @P@math.atan2(x,y)
    elif operator in ("min", "max"):
        if not a: raise TypeError("native empty arithmetic reduction")
        result = min(a) if operator == "min" else max(a)
    else:
        if not a: raise TypeError("native unary arithmetic operand")
        x = a[0]
        if operator == "neg": result = -x
        elif operator == "abs": result = abs(x)
        elif operator == "sqrt": result = @P@math.sqrt(x)
        elif operator == "sin": result = @P@math.sin(x)
        elif operator == "cos": result = @P@math.cos(x)
        elif operator == "exp": result = @P@math.exp(x)
        elif operator == "log": result = @P@math.log(x)
        elif operator == "acos":
            if len(a) != 1: raise TypeError("native acos arity")
            result = @P@math.acos(x)
        elif operator == "floor": result = float(@P@math.floor(x))
        elif operator == "ceil": result = float(@P@math.ceil(x))
        else: raise ValueError("native arithmetic operator")
    if not @P@math.isfinite(result): raise ValueError("native nonfinite arithmetic")
    return result

def @P@equal(left,right):
    if type(left) is not type(right): return False
    if type(left) is list: return len(left)==len(right) and all(@P@equal(a,b) for a,b in zip(left,right))
    if type(left) is dict: return left.keys()==right.keys() and all(@P@equal(left[k],right[k]) for k in left)
    if type(left) is float: @P@real(left); @P@real(right)
    return left == right

def @P@represented_real(value):
    if type(value) is int:
        if not -(2 ** 63) <= value <= 2 ** 64 - 1: raise ValueError("native integer input extent")
        return @P@fractions.Fraction(value)
    if type(value) is float:
        @P@real(value)
        return @P@fractions.Fraction.from_float(value)
    if type(value) is dict and value.keys() == {"numerator","denominator"}:
        n, d = value["numerator"], value["denominator"]
        if type(n) is not int or type(d) is not int or not -(2 ** 63) <= n < 2 ** 63 or not 1 <= d < 2 ** 64 or @P@math.gcd(abs(n),d) != 1:
            raise ValueError("native reduced rational")
        return @P@fractions.Fraction(n,d)
    raise TypeError("native finite represented-real operand")

def @P@compare(operator,left,right,exact_real):
    if operator == "eq": return @P@equal(left,right)
    if operator == "ne": return not @P@equal(left,right)
    if operator == "in":
        if type(right) is not list: raise TypeError("native membership list")
        return any(@P@equal(left,item) for item in right)
    if exact_real or (type(left) is dict and type(right) is dict and "numerator" in left and "numerator" in right):
        left,right = @P@represented_real(left),@P@represented_real(right)
    else:
        if type(left) not in (int,float) or type(right) not in (int,float): raise TypeError("native numerical comparison")
        if type(left) is not type(right): raise TypeError("native default comparison requires same numeric type")
        if type(left) is float: @P@real(left)
        if type(right) is float: @P@real(right)
    if operator == "lt": return left < right
    if operator == "le": return left <= right
    if operator == "gt": return left > right
    if operator == "ge": return left >= right
    raise ValueError("native comparator")

def @P@fold(values, initial, step):
    if type(values) is not list:
        raise TypeError("native collection")
    for ordinal, element in enumerate(values):
        initial = step(element, ordinal, initial)
    return initial

def @P@iterate(state, maximum, condition, body):
    if type(maximum) is not int or maximum < 0 or maximum > (1 << 64) - 1:
        raise ValueError("native iterate maximum")
    index = 0
    while True:
        active = condition(state, index)
        if type(active) is not bool:
            raise TypeError("native iterate condition")
        if not active or index == maximum:
            return {"state": state, "iterations": index, "complete": not active}
        state = body(state, index)
        index += 1

def @P@map(values, step):
    if type(values) is not list:
        raise TypeError("native collection")
    return [step(element, ordinal) for ordinal, element in enumerate(values)]

def @P@truth(value):
    if type(value) is not bool:
        raise TypeError("native boolean")
    return value

def @P@filter(values, predicate):
    if type(values) is not list:
        raise TypeError("native collection")
    return [element for ordinal, element in enumerate(values) if @P@truth(predicate(element, ordinal))]

def @P@numeric_sort(values, key, unique):
    if type(values) is not list:
        raise TypeError("native sorting collection")
    rows = [(@P@represented_real(key(value)), ordinal, value) for ordinal, value in enumerate(values)]
    rows.sort(key=lambda r: (r[0], r[1]))
    return [row[2] for i, row in enumerate(rows) if not unique or i == 0 or row[0] != rows[i-1][0]]

def @P@kind(value, kind):
    return (kind == "any" or (kind == "null" and value is None) or
            (kind == "object" and type(value) is dict) or
            (kind == "array" and type(value) is list) or
            (kind == "string" and type(value) is str) or
            (kind == "boolean" and type(value) is bool) or
            (kind == "integer" and type(value) is int) or
            (kind == "number" and type(value) in (int, float)))

def @P@match(value, name, kind):
    matched = @P@kind(value, kind)
    return {"matched": matched, "bindings": {name: value} if matched else {}}

def @P@get(value, path, default):
    if type(path) is not str or (path and not path.startswith("/")):
        raise TypeError("native JSON pointer")
    if not path:
        return value
    current = value
    for encoded in path.split("/")[1:]:
        key = encoded.replace("~1", "/").replace("~0", "~")
        if type(current) is dict and key in current:
            current = current[key]
        elif type(current) is list and (key == "0" or (key and key[0] in "123456789" and all(c in "0123456789" for c in key))) and len(key) <= 20 and int(key) < len(current):
            current = current[int(key)]
        else:
            if default is not None:
                return default()
            raise KeyError(path)
    return current

def @P@at(value, key):
    if (type(value) is dict and type(key) is str and key in value) or (type(value) is list and type(key) is int and 0 <= key < len(value)):
        return value[key]
    raise KeyError("native index")

def @P@keys(value):
    if type(value) is not dict:
        raise TypeError("native record")
    return sorted(value)

def @P@entries(value):
    return [[key, value[key]] for key in @P@keys(value)]

def @P@merge(values, replace):
    result = {}
    for value in values:
        if type(value) is not dict:
            raise TypeError("native merge operand")
        for key, item in value.items():
            if type(key) is not str:
                raise TypeError("native merge key")
            if not replace and key in result and not @P@equal(result[key],item):
                raise ValueError("native merge conflict")
            result[key] = item
    return result

def @P@concat(values):
    if all(type(value) is str for value in values):
        return "".join(values)
    if not all(type(value) is list for value in values):
        raise TypeError("native concatenation")
    return [item for value in values for item in value]

def @P@range(start, end):
    if type(start) is not int or type(end) is not int or start < -(2 ** 63) or end > 2 ** 63 - 1 or start > end:
        raise ValueError("native range")
    return list(range(start, end))

def @P@add(left, right):
    if type(left) is not int or type(right) is not int:
        raise TypeError("native exact integer")
    result = left + right
    if result < -(2 ** 63) or result > 2 ** 64 - 1:
        raise ValueError("native exact integer extent")
    return result

def @P@object(entries):
    if type(entries) is not list:
        raise TypeError("native object entries")
    result = {}
    for entry in entries:
        if type(entry) is not list or len(entry) != 2 or type(entry[0]) is not str:
            raise TypeError("native object entry")
        if entry[0] in result:
            raise ValueError("native duplicate computed key")
        result[entry[0]] = entry[1]
    return result

class @P@PredicateFailure(ValueError):
    def __init__(self, code):
        super().__init__(code)
        self.code = code

def @P@require(condition, value, code):
    if type(condition) is not bool:
        raise TypeError("native condition")
    if not condition:
        raise @P@PredicateFailure(code)
    return value()

def @P@attempt(value):
    # Only the owned assertion rejection is a recoverable branch.
    # Type, resource, source and arbitrary application errors propagate.
    try:
        return {"accepted": True, "value": value(), "error": None}
    except @P@PredicateFailure as error:
        return {"accepted": False, "value": None, "error": {"code": "E_PREDICATE", "message": error.code}}

def @P@integer(left, right, operator):
    if type(left) is not int or type(right) is not int:
        raise TypeError("native exact integer")
    if operator == "add":
        result = left + right
    elif operator == "sub":
        result = left - right
    elif operator == "mul":
        result = left * right
    elif operator == "div":
        result = abs(left) // abs(right)
        if (left < 0) != (right < 0):
            result = -result
    elif operator == "rem":
        result = left % abs(right)
    elif operator == "and":
        result = left & right
    elif operator == "or":
        result = left | right
    elif operator == "xor":
        result = left ^ right
    elif operator in ("shl", "shr"):
        if not 0 <= right < 64:
            raise ValueError("native shift extent")
        result = left << right if operator == "shl" else left >> right
    else:
        raise ValueError("native integer operation")
    if result < -(2 ** 63) or result > 2 ** 64 - 1:
        raise ValueError("native exact integer extent")
    return result

"#;
struct Backend {
    prefix: String,
    next: u64,
    functions: BTreeMap<String, String>,
    inputs: BTreeMap<String, String>,
    function_inputs: BTreeMap<String, BTreeSet<String>>,
}
fn input_key(path: &str) -> Result<String, String> {
    Ok(path
        .strip_prefix('/')
        .and_then(|v| v.split('/').next())
        .filter(|v| !v.is_empty())
        .ok_or("E_SCOPE: constructor input parameter")?
        .replace("~1", "/")
        .replace("~0", "~"))
}
fn identifier(node: &Value, key: &str) -> Result<String, String> {
    required(node, key)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("E_TYPE: native {key} identifier"))
}
impl Backend {
    fn fresh(&mut self) -> String {
        let name = format!("{}v{}", self.prefix, self.next);
        self.next += 1;
        name
    }
    fn expr(
        &mut self,
        node: &Value,
        scope: &BTreeMap<String, String>,
        depth: usize,
    ) -> Result<String, String> {
        if depth > 256 {
            return Err("E_RESOURCE: Python backend source stack admission".into());
        }
        let op = nonempty(node, "op")?;
        Ok(match op.as_str() {
            "const" => literal(&node["value"])?,
            "input" => {
                let path=node["path"].as_str().unwrap_or("");
                if path.is_empty(){
                    // A source program may pass its entire explicit input
                    // record to a newly linked project, not just a single
                    // field. Reconstruct only admitted Python parameters.
                    return Ok(format!("{{{}}}",self.inputs.iter().map(|(key,value)|Ok(format!("{}: {}",literal(&json!(key))?,value))).collect::<Result<Vec<_>,String>>()?.join(", ")));
                }
                let key = input_key(path)?;
                let root=self.inputs.get(&key).cloned().ok_or("E_SCOPE: original constructor signature does not provide an input")?;
                if let Some((_,tail))=path.strip_prefix('/').and_then(|v|v.split_once('/')){
                    format!("{}get({root}, {}, None)",self.prefix,literal(&json!(format!("/{tail}")))?)
                }else{root}
            }
            "var" => scope
                .get(&identifier(node, "name")?)
                .cloned()
                .ok_or("E_SCOPE: Python backend lexical binding")?,
            "array" => format!(
                "[{}]",
                node["items"]
                    .as_array()
                    .ok_or("E_TYPE: native array")?
                    .iter()
                    .map(|n| self.expr(n, scope, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?
                    .join(", ")
            ),
            "record" => format!(
                "{{{}}}",
                node["fields"]
                    .as_object()
                    .ok_or("E_TYPE: native record")?
                    .iter()
                    .map(|(k, n)| Ok(format!(
                        "{}: {}",
                        literal(&json!(k))?,
                        self.expr(n, scope, depth + 1)?
                    )))
                    .collect::<Result<Vec<_>, String>>()?
                    .join(", ")
            ),
            "merge" => {
                let args=node["args"].as_array().ok_or("E_TYPE: native merge")?.iter().map(|n|self.expr(n,scope,depth+1)).collect::<Result<Vec<_>,_>>()?.join(", ");
                format!("{}merge([{args}], {})",self.prefix,if node["replace"]==true{"True"}else{"False"})
            }
            "if" => format!(
                "({} if {} else {})",
                self.expr(&node["then"], scope, depth + 1)?,
                self.expr(&node["condition"], scope, depth + 1)?,
                self.expr(&node["else"], scope, depth + 1)?
            ),
            "let" => {
                let mut local = scope.clone();
                let mut bindings = Vec::new();
                for binding in node["bindings"].as_array().ok_or("E_TYPE: native let")? {
                    let value = self.expr(&binding["value"], &local, depth + 1)?;
                    let alias = self.fresh();
                    local.insert(identifier(binding, "name")?, alias.clone());
                    bindings.push((alias, value));
                }
                let mut body = self.expr(&node["body"], &local, depth + 1)?;
                for (alias, value) in bindings.into_iter().rev() {
                    body = format!("(lambda {alias}: {body})({value})");
                }
                body
            }
            "call" => {
                let name = identifier(node, "name")?;
                let target = self
                    .functions
                    .get(&name)
                    .cloned()
                    .ok_or("E_DEPENDENCY: emitted owned function")?;
                let mut args = node["args"]
                    .as_array()
                    .ok_or("E_TYPE: native call")?
                    .iter()
                    .map(|v| self.expr(v, scope, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?;
                for key in self
                    .function_inputs
                    .get(&name)
                    .ok_or("E_DEPENDENCY: emitted function input closure")?
                {
                    args.push(
                        self.inputs
                            .get(key)
                            .cloned()
                            .ok_or("E_SCOPE: transitive original input closure")?,
                    );
                }
                format!("{target}({})", args.join(", "))
            }
            "fold" => {
                let value = self.expr(&node["value"], scope, depth + 1)?;
                let initial = self.expr(&node["initial"], scope, depth + 1)?;
                let item = self.fresh();
                let index = self.fresh();
                let acc = self.fresh();
                let mut local = scope.clone();
                local.insert(
                    node["itemName"].as_str().unwrap_or("item").into(),
                    item.clone(),
                );
                local.insert(
                    node["indexName"].as_str().unwrap_or("index").into(),
                    index.clone(),
                );
                local.insert(
                    node["accumulatorName"].as_str().unwrap_or("acc").into(),
                    acc.clone(),
                );
                let body = self.expr(&node["body"], &local, depth + 1)?;
                format!(
                    "{}fold({value}, {initial}, lambda {item}, {index}, {acc}: {body})",
                    self.prefix
                )
            }
            "iterate" => {
                let initial=self.expr(&node["initial"],scope,depth+1)?;
                let maximum=self.expr(&node["maximum"],scope,depth+1)?;
                let state=node["stateName"].as_str().unwrap_or("state");
                let index=node["indexName"].as_str().unwrap_or("iteration");
                if state.is_empty()||index.is_empty()||state==index{return Err("E_TYPE: distinct iterate state/index bindings".into());}
                let state_name=self.fresh();let index_name=self.fresh();let mut local=scope.clone();
                local.insert(state.into(),state_name.clone());local.insert(index.into(),index_name.clone());
                let condition=self.expr(&node["condition"],&local,depth+1)?;let body=self.expr(&node["body"],&local,depth+1)?;
                format!("{}iterate({initial},{maximum},lambda {state_name},{index_name}: {condition},lambda {state_name},{index_name}: {body})",self.prefix)
            }
            "map" | "filter" => {
                let value=self.expr(&node["value"],scope,depth+1)?;
                let item=self.fresh();let index=self.fresh();let mut local=scope.clone();
                local.insert(node["itemName"].as_str().unwrap_or("item").into(),item.clone());
                local.insert(node["indexName"].as_str().unwrap_or("index").into(),index.clone());
                let body=self.expr(&node["body"],&local,depth+1)?;
                format!("{}{op}({value}, lambda {item}, {index}: {body})",self.prefix)
            }
            "sort" | "unique" if node["order"]=="numeric" => {
                let value=self.expr(&node["value"],scope,depth+1)?;
                let item=self.fresh();let mut local=scope.clone();local.insert("item".into(),item.clone());
                let key=if let Some(key)=node.get("key"){self.expr(key,&local,depth+1)?}else{item.clone()};
                format!("{}numeric_sort({value}, lambda {item}: {key}, {})",self.prefix,if op=="unique"{"True"}else{"False"})
            }
            "get" => {
                let value = self.expr(&node["value"], scope, depth + 1)?;
                let path = if node["path"].is_string() {
                    literal(&node["path"])?
                } else {
                    self.expr(&node["path"], scope, depth + 1)?
                };
                let fallback = match node.get("default") {
                    None => "None".into(),
                    Some(v) => format!("lambda: {}", self.expr(v, scope, depth + 1)?),
                };
                format!("{}get({value}, {path}, {fallback})", self.prefix)
            }
            "at" => {
                let a = self.expr(&node["value"], scope, depth + 1)?;
                let b = self.expr(&node["key"], scope, depth + 1)?;
                format!("{}at({a}, {b})", self.prefix)
            }
            "length" => format!("len({})", self.expr(&node["value"], scope, depth + 1)?),
            "keys" | "entries" => {
                let value = self.expr(&node["value"], scope, depth + 1)?;
                format!("{}{op}({value})", self.prefix)
            }
            "concat" => {
                let args = node["args"]
                    .as_array()
                    .ok_or("E_TYPE: native concatenation")?
                    .iter()
                    .map(|v| self.expr(v, scope, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?
                    .join(", ");
                format!("{}concat([{args}])", self.prefix)
            }
            "range" => {
                let a = self.expr(&node["start"], scope, depth + 1)?;
                let b = self.expr(&node["end"], scope, depth + 1)?;
                format!("{}range({a}, {b})", self.prefix)
            }
            "integer" => {
                let args = node["args"]
                    .as_array()
                    .filter(|v| v.len() == 2)
                    .ok_or("E_TYPE: integer arithmetic")?;
                let a = self.expr(&args[0], scope, depth + 1)?;
                let b = self.expr(&args[1], scope, depth + 1)?;
                let operator = node["operator"]
                    .as_str()
                    .ok_or("E_TYPE: integer operator")?;
                if operator == "add" {
                    format!("{}add({a}, {b})", self.prefix)
                } else if ["sub", "mul", "div", "rem", "and", "or", "xor", "shl", "shr"]
                    .contains(&operator)
                {
                    format!(
                        "{}integer({a}, {b}, {})",
                        self.prefix,
                        literal(&json!(operator))?
                    )
                } else {
                    return Err("E_UNSUPPORTED: exact integer source operation".into());
                }
            }
            "object" => {
                let entries = self.expr(&node["entries"], scope, depth + 1)?;
                format!("{}object({entries})", self.prefix)
            }
            "attempt" => {
                let value=self.expr(&node["value"],scope,depth+1)?;
                format!("{}attempt(lambda: {value})",self.prefix)
            }
            "assert" => {
                let condition = self.expr(&node["condition"], scope, depth + 1)?;
                let value = self.expr(&node["value"], scope, depth + 1)?;
                let code=match node.get("code"){None=>"required owned constraint",Some(v)=>v.as_str().ok_or("E_TYPE: Python owned predicate identifier")?};
                format!(
                    "{}require({condition}, lambda: {value}, {})",
                    self.prefix,
                    literal(&json!(code))?
                )
            }
            "text.chars" => format!("list({})", self.expr(&node["value"], scope, depth + 1)?),
            "match" => {
                let p = node["pattern"]
                    .as_object()
                    .filter(|v| v.len() == 2 && v.contains_key("$var") && v.contains_key("$type"))
                    .ok_or("E_UNSUPPORTED: Python backend admits typed binding patterns")?;
                let value = self.expr(&node["value"], scope, depth + 1)?;
                format!(
                    "{}match({value}, {}, {})",
                    self.prefix,
                    literal(&p["$var"])?,
                    literal(&p["$type"])?
                )
            }
            "arithmetic" => {
                let op=node["operator"].as_str().ok_or("E_TYPE: binary64 operator")?;
                if !matches!(op,"add"|"mul"|"sub"|"div"|"pow"|"min"|"max"|"neg"|"abs"|"sqrt"|"sin"|"cos"|"exp"|"log"|"acos"|"atan2"|"floor"|"ceil"){return Err("E_UNSUPPORTED: Python binary64 operator".into());}
                let args=node["args"].as_array().ok_or("E_TYPE: binary64 operands")?.iter().map(|x|self.expr(x,scope,depth+1)).collect::<Result<Vec<_>,_>>()?;
                format!("{}arithmetic({}{})",self.prefix,literal(&json!(op))?,if args.is_empty(){String::new()}else{format!(", {}",args.join(", "))})
            }
            "compare" => {
                let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: comparison operands")?;
                let op=node["operator"].as_str().ok_or("E_TYPE: comparator")?;
                if !matches!(op,"eq"|"ne"|"lt"|"le"|"gt"|"ge"|"in"){return Err("E_UNSUPPORTED: Python backend comparator".into());}
                let exact=match node.get("numeric"){None=>false,Some(_) if matches!(op,"eq"|"ne"|"in")=>false,Some(v) if v=="exact-real"=>true,_=>return Err("E_UNSUPPORTED: explicit numeric comparison policy".into())};
                let left=self.expr(&args[0],scope,depth+1)?;let right=self.expr(&args[1],scope,depth+1)?;format!("{}compare({}, {}, {}, {})",self.prefix,literal(&json!(op))?,left,right,if exact{"True"}else{"False"})
            }
            "and" | "or" => {
                let args = node["items"]
                    .as_array()
                    .ok_or("E_TYPE: boolean terms")?
                    .iter()
                    .map(|v| self.expr(v, scope, depth + 1))
                    .collect::<Result<Vec<_>, _>>()?;
                if args.is_empty() {
                    if op == "and" {
                        "True".into()
                    } else {
                        "False".into()
                    }
                } else {
                    format!("({})", args.join(&format!(" {op} ")))
                }
            }
            "not" => format!("(not {})", self.expr(&node["value"], scope, depth + 1)?),
            _ => {
                return Err(format!(
                    "E_UNSUPPORTED: Python control-flow backend has no qualified lowering for {op}"
                ))
            }
        })
    }
}
pub(crate) fn compile(
    source: &str,
    binding: &Value,
    program: &Value,
) -> Result<(String, String), String> {
    compile_with_ports(source,binding,program,&BTreeMap::new())
}
/// Package-only lowering of already derived, fixed source boundaries. The
/// native function identity remains exact; generated coordinator calls its
/// own local typed subprocess adapter rather than evaluating a duplicate.
pub(crate) fn compile_with_ports(source:&str,binding:&Value,program:&Value,ports:&BTreeMap<String,String>)->Result<(String,String),String>{
    analysis::pure_closed(program)?;
    let mut counter = 0u64;
    let prefix = loop {
        let text = format!("_asterion_native_{counter}_");
        if !source.contains(&text) {
            break text;
        }
        counter = counter
            .checked_add(1)
            .ok_or("E_RESOURCE: source helper namespace")?;
    };
    let parameters = binding["parameters"]
        .as_array()
        .ok_or("E_TYPE: original Python signature")?;
    let functions = program["functions"]
        .as_object()
        .ok_or("E_TYPE: native owned functions")?;
    let names = functions
        .keys()
        .enumerate()
        .map(|(i, name)| (name.clone(), format!("{prefix}f{i}")))
        .collect::<BTreeMap<_, _>>();
    // Native function inputs are global to a program. Python helper functions
    // receive exactly their transitive input closure as additional parameters;
    // neither ambient Python globals nor undeclared original inputs are used.
    let mut function_inputs = BTreeMap::<String, BTreeSet<String>>::new();
    let mut calls = BTreeMap::<String, Vec<String>>::new();
    for (name, function) in functions {
        let inspected = analysis::analyze_program(
            &json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":function["body"]}),
            None,
        )?;
        let mut inputs = BTreeSet::new();
        for path in inspected["inputPaths"]
            .as_array()
            .ok_or("E_INVARIANT: inspected function inputs")?
        {
            let path=path.as_str().ok_or("E_TYPE: original input path")?;
            if path.is_empty(){
                for p in parameters{inputs.insert(p.as_str().ok_or("E_TYPE: original source parameter")?.to_owned());}
                continue;
            }
            let key = input_key(path)?;
            if !parameters.iter().any(|p| p == &key) {
                return Err(
                    "E_SCOPE: original constructor signature does not provide an input".into(),
                );
            }
            inputs.insert(key);
        }
        function_inputs.insert(name.clone(), inputs);
        calls.insert(
            name.clone(),
            serde_json::from_value(inspected["calls"].clone())
                .map_err(|_| "E_INVARIANT: inspected function calls")?,
        );
    }
    loop {
        let prior = function_inputs.clone();
        for (name, targets) in &calls {
            for target in targets {
                function_inputs.get_mut(name).unwrap().extend(
                    prior
                        .get(target)
                        .ok_or("E_DEPENDENCY: emitted input closure target")?
                        .iter()
                        .cloned(),
                );
            }
        }
        if function_inputs == prior {
            break;
        }
    }
    let mut backend = Backend {
        prefix: prefix.clone(),
        next: 0,
        functions: names.clone(),
        inputs: BTreeMap::new(),
        function_inputs,
    };
    let mut prelude = RUNTIME.replace("@P@", &prefix);
    for (name, function) in functions {
        let mut scope = BTreeMap::new();
        let mut args = Vec::new();
        for param in function["parameters"]
            .as_array()
            .ok_or("E_TYPE: owned function signature")?
        {
            let alias = backend.fresh();
            scope.insert(
                param
                    .as_str()
                    .ok_or("E_TYPE: owned function parameter")?
                    .into(),
                alias.clone(),
            );
            args.push(alias);
        }
        backend.inputs.clear();
        for key in backend.function_inputs[name].clone() {
            let alias = backend.fresh();
            backend.inputs.insert(key, alias.clone());
            args.push(alias);
        }
        let body = if let Some(port)=ports.get(name){
            if args.len()!=1||!port.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'){return Err("E_SCOPE: generated local source boundary must bind exactly one typed record".into());}
            format!("_asterion_local_port({}, {})",json!(port),args[0])
        }else{backend.expr(&function["body"], &scope, 0)?};
        prelude.push_str(&format!(
            "def {}({}):\n    return {body}\n\n",
            names[name],
            args.join(", ")
        ));
    }
    backend.inputs.clear();
    let mut aliases = Vec::new();
    let mut actual = Vec::new();
    for p in parameters {
        let name = p.as_str().ok_or("E_TYPE: original source parameter")?;
        let alias = backend.fresh();
        backend.inputs.insert(name.into(), alias.clone());
        aliases.push(alias);
        actual.push(
            if binding["signature"]["ellipsisParameters"]
                .as_array()
                .is_some_and(|v| v.iter().any(|p| p == name))
            {
                format!("[{name} is not ..., None if {name} is ... else {name}]")
            } else if binding["signature"]["vararg"] == name {
                format!("list({name})")
            } else {
                name.to_owned()
            },
        );
    }
    let body = backend.expr(&program["body"], &BTreeMap::new(), 0)?;
    prelude.push_str(&format!(
        "def {prefix}entry({}):\n    return {body}\n\n",
        aliases.join(", ")
    ));
    Ok((format!("{prefix}entry({})", actual.join(", ")), prelude))
}
