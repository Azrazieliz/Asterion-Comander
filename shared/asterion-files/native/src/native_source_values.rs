//! Native source-language value algebra for the JSON projection of ordinary
//! Python values. This is general executable semantics, not an objective
//! vocabulary. Operations returning an actual Python-domain rejection use
//! the typed source exception channel; representation deficits and physical
//! grants are deliberately NOT catchable Python exceptions.
use crate::{owned_inference::Budget,Result};
use serde_json::{json,Value};
use std::cmp::Ordering;
use std::sync::atomic::AtomicBool;
#[path="native_source_heap.rs"]mod shared_heap;

fn domain<T>(class:&str,message:&str)->Result<T>{Err(Box::new(super::source_exception::domain(class,message)))}
fn extent<T>(detail:&str)->Result<T>{Err(format!("E_LIMIT: source value {detail}").into())}
fn projection<T>(detail:&str)->Result<T>{Err(format!("E_UNSUPPORTED: Python value representation: {detail}").into())}
fn arity(a:&[Value],n:usize)->Result<()>{if a.len()==n{Ok(())}else{Err("E_TYPE: exact native source value operand arity".into())}}
fn text<'a>(v:&'a Value,what:&str)->Result<&'a str>{match v.as_str(){Some(s)=>Ok(s),None=>domain("TypeError",what)}}
#[derive(Clone,Copy,Debug)]enum Num{Int(i128),Float(f64)}
impl Num{
 fn of(v:&Value)->Result<Self>{match v{
  Value::Bool(x)=>Ok(Self::Int(if *x{1}else{0})),
  Value::Number(x)=>if let Some(n)=x.as_i64(){Ok(Self::Int(n as i128))}else if let Some(n)=x.as_u64(){Ok(Self::Int(n as i128))}else{Ok(Self::Float(x.as_f64().filter(|n|n.is_finite()).ok_or("E_TYPE: finite represented Python numeric value")?))},
  _=>domain("TypeError","numeric operand required"),
 }}
 fn float(self)->f64{match self{Self::Int(n)=>n as f64,Self::Float(n)=>n}}
 fn is_zero(self)->bool{match self{Self::Int(n)=>n==0,Self::Float(n)=>n==0.0}}
}
fn integer(v:&Value,what:&str)->Result<i128>{match Num::of(v){Ok(Num::Int(n))=>Ok(n),_=>domain("TypeError",what)}}
fn int_value(n:i128)->Result<Value>{
 if let Ok(i)=i64::try_from(n){Ok(json!(i))}else if let Ok(u)=u64::try_from(n){Ok(json!(u))}else{projection("arbitrary-precision integer exceeds JSON integer carrier")}
}
fn float_value(n:f64)->Result<Value>{if n.is_finite(){Ok(json!(n))}else{projection("nonfinite float requires a distinct Python number carrier")}}
fn checked_int(n:Option<i128>)->Result<Value>{int_value(n.ok_or("E_UNSUPPORTED: Python arbitrary-precision integer exceeds native carrier")?)}
fn relation_int_float(i:i128,f:f64)->Ordering{
 // Represented integer operands fit the JSON 64-bit carrier, but converting
 // them to f64 first can lose distinctions above 2^53. Compare the exact
 // integral portion of the floating operand before its fractional part.
 if f>=i128::MAX as f64{return Ordering::Less;}if f<i128::MIN as f64{return Ordering::Greater;}
 let trunc=f.trunc();let order=i.cmp(&(trunc as i128));
 if order!=Ordering::Equal{return order;}
 if f>trunc{Ordering::Less}else if f<trunc{Ordering::Greater}else{Ordering::Equal}
}
fn numeric_order(a:Num,b:Num)->Ordering{match(a,b){(Num::Int(a),Num::Int(b))=>a.cmp(&b),(Num::Int(a),Num::Float(b))=>relation_int_float(a,b),(Num::Float(a),Num::Int(b))=>relation_int_float(b,a).reverse(),(Num::Float(a),Num::Float(b))=>a.partial_cmp(&b).unwrap_or(Ordering::Equal)}}
fn is_numeric(v:&Value)->bool{v.is_number()||v.is_boolean()}
fn eq(a:&Value,b:&Value,budget:&mut Budget,c:&AtomicBool)->Result<bool>{
 budget.charge(1,c)?;
 if is_numeric(a)&&is_numeric(b){return Ok(numeric_order(Num::of(a)?,Num::of(b)?)==Ordering::Equal);}
 match(a,b){
  (Value::Array(a),Value::Array(b))=>{if a.len()!=b.len(){return Ok(false);}for(x,y)in a.iter().zip(b){if !eq(x,y,budget,c)?{return Ok(false);}}Ok(true)},
  (Value::Object(a),Value::Object(b))=>{if a.len()!=b.len(){return Ok(false);}for(k,v)in a{let Some(other)=b.get(k)else{return Ok(false);};if !eq(v,other,budget,c)?{return Ok(false);}}Ok(true)},
  _=>Ok(a==b),
 }
}
fn order(a:&Value,b:&Value,budget:&mut Budget,c:&AtomicBool)->Result<Ordering>{
 budget.charge(1,c)?;
 if is_numeric(a)&&is_numeric(b){return Ok(numeric_order(Num::of(a)?,Num::of(b)?));}
 match(a,b){
  (Value::String(a),Value::String(b))=>Ok(a.cmp(b)),
  (Value::Array(a),Value::Array(b))=>{for(x,y)in a.iter().zip(b){if !eq(x,y,budget,c)?{return order(x,y,budget,c);}}Ok(a.len().cmp(&b.len()))},
  _=>domain("TypeError","ordered comparison between incompatible Python values"),
 }
}
fn reserve_repeat(size:u64,n:i128,b:&mut Budget,c:&AtomicBool)->Result<usize>{
 let n=n.max(0);let n=usize::try_from(n).map_err(|_|"E_LIMIT: Python repeated value extent")?;
 let extent=size.checked_mul(n as u64).ok_or("E_LIMIT: Python repeated value extent")?;
 b.reserve(extent.saturating_add(32))?;b.charge((extent/16).saturating_add(1),c)?;Ok(n)
}
fn repeat(value:&Value,n:i128,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 match value{
  Value::String(s)=>{if s.is_empty(){return Ok(json!(""));}let n=reserve_repeat(s.len()as u64,n,b,c)?;Ok(json!(s.repeat(n)))},
  Value::Array(a)=>{if a.is_empty(){return Ok(json!([]));}let size=super::value_bytes(value,b.max_bytes,0)?;let n=reserve_repeat(size,n,b,c)?;let capacity=a.len().checked_mul(n).ok_or("E_LIMIT: Python repeated sequence")?;let mut out=Vec::new();out.try_reserve_exact(capacity)?;for _ in 0..n{b.charge(1,c)?;out.extend(a.iter().cloned());}Ok(Value::Array(out))},
  _=>domain("TypeError","repetition requires a source string or sequence"),
 }
}
fn int_floor(a:i128,b:i128)->(i128,i128){let q=a/b;let r=a%b;if r!=0&&(r>0)!=(b>0){(q-1,r+b)}else{(q,r)}}
fn float_floor(a:f64,b:f64)->(f64,f64){
 // CPython's floor division couples the sign-corrected remainder to the
 // rounded quotient. Simple (a/b).floor() is wrong at familiar boundaries.
 let mut r=a%b;let mut q=(a-r)/b;
 if r!=0.0{if r.is_sign_negative()!=b.is_sign_negative(){r+=b;q-=1.0;}}
 else{r=0.0f64.copysign(b);}
 let div=if q!=0.0{let f=q.floor();if q-f>0.5{f+1.0}else{f}}else{0.0f64.copysign(a/b)};
 (div,r)
}
fn binary(op:&str,a:&Value,z:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 if op=="Add"{
  match(a,z){
   (Value::String(a),Value::String(z))=>{b.reserve((a.len()as u64).saturating_add(z.len()as u64))?;return Ok(json!(format!("{a}{z}")));},
   (Value::Array(a),Value::Array(z))=>{let mut result=Vec::new();result.try_reserve_exact(a.len().checked_add(z.len()).ok_or("E_LIMIT: concatenated sequence")?)?;result.extend(a.iter().cloned());result.extend(z.iter().cloned());return Ok(Value::Array(result));},
   _=>{},
  }
 }
 if op=="Mult"{
  if matches!(a,Value::String(_)|Value::Array(_)){return repeat(a,integer(z,"sequence multiplier must be an integer")?,b,c);}
  if matches!(z,Value::String(_)|Value::Array(_)){return repeat(z,integer(a,"sequence multiplier must be an integer")?,b,c);}
 }
 if op=="BitOr"{if let(Some(a),Some(z))=(a.as_object(),z.as_object()){let mut result=a.clone();result.extend(z.clone());return Ok(Value::Object(result));}}
 let x=Num::of(a)?;let y=Num::of(z)?;
 match op{
  "BitAnd"|"BitOr"|"BitXor"|"LShift"|"RShift"=>{
   let (Num::Int(x),Num::Int(y))=(x,y)else{return domain("TypeError","bitwise operation requires integers");};
   if a.is_boolean()&&z.is_boolean()&&matches!(op,"BitAnd"|"BitOr"|"BitXor"){return Ok(json!(match op{"BitAnd"=>(x&y)!=0,"BitOr"=>(x|y)!=0,_=>(x^y)!=0}));}
   return match op{
    "BitAnd"=>int_value(x&y),"BitOr"=>int_value(x|y),"BitXor"=>int_value(x^y),
    _ if y<0=>domain("ValueError","negative shift count"),
    "RShift"=>int_value(if y>=128{if x<0{-1}else{0}}else{x>>(y as u32)}),
    "LShift"=>if x==0{int_value(0)}else if y>=128{projection("arbitrary-precision left shift")}else{{
     let shift=y as u32;let result=x.checked_shl(shift).filter(|v|(*v>>shift)==x);
     checked_int(result)
    }},
    _=>unreachable!(),
   }
  },
  "Div"|"FloorDiv"|"Mod" if y.is_zero()=>return domain("ZeroDivisionError","division or modulo by zero"),
  "Pow" if x.is_zero()&&y.float()<0.0=>return domain("ZeroDivisionError","zero cannot be raised to a negative power"),
  _=>{},
 }
 if let(Num::Int(x),Num::Int(y))=(x,y){match op{
  "Add"=>return checked_int(x.checked_add(y)),"Sub"=>return checked_int(x.checked_sub(y)),"Mult"=>return checked_int(x.checked_mul(y)),
  "FloorDiv"=>return int_value(int_floor(x,y).0),"Mod"=>return int_value(int_floor(x,y).1),
  "Pow" if y>=0=>{
   if y==0{return int_value(1);}if matches!(x,-1|0|1){return int_value(if x==-1&&y%2==0{1}else{x});}
   let mut exponent=u128::try_from(y)?;let mut base=x;let mut result=1i128;
   while exponent>0{b.charge(1,c)?;if exponent&1!=0{result=result.checked_mul(base).ok_or("E_UNSUPPORTED: Python arbitrary-precision power")?;}exponent>>=1;if exponent>0{base=base.checked_mul(base).ok_or("E_UNSUPPORTED: Python arbitrary-precision power")?;}}
   return int_value(result);
  },
  _=>{},
 }}
 let x=x.float();let y=y.float();
 float_value(match op{"Add"=>x+y,"Sub"=>x-y,"Mult"=>x*y,"Div"=>x/y,"FloorDiv"=>float_floor(x,y).0,"Mod"=>float_floor(x,y).1,"Pow"=>{if x<0.0&&y.fract()!=0.0{return projection("complex Python power result");}x.powf(y)},_=>return Err("E_TYPE: unknown source arithmetic selector".into())})
}
fn unary(op:&str,v:&Value)->Result<Value>{match (op,Num::of(v)?){
 ("UAdd",Num::Int(n))=>int_value(n),("USub",Num::Int(n))=>checked_int(n.checked_neg()),("Invert",Num::Int(n))=>int_value(!n),
 ("UAdd",Num::Float(n))=>float_value(n),("USub",Num::Float(n))=>float_value(-n),("Invert",Num::Float(_))=>domain("TypeError","bitwise inversion requires integer"),
 _=>Err("E_TYPE: unknown source unary selector".into()),
}}
fn py_len(v:&Value)->Result<usize>{match v{Value::String(s)=>Ok(s.chars().count()),Value::Array(a)=>Ok(a.len()),Value::Object(o)=>Ok(o.len()),_=>domain("TypeError","object has no length")}}
fn sequence(v:&Value,unordered:bool,b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>>{
 match v{
  Value::Array(a)=>Ok(a.clone()),
  Value::String(s)=>{b.reserve((s.chars().count()as u64).saturating_mul(40))?;let mut out=Vec::new();for ch in s.chars(){b.charge(1,c)?;out.push(json!(ch.to_string()));}Ok(out)},
  Value::Object(o)if unordered=>Ok(o.keys().map(|k|json!(k)).collect()),
  Value::Object(_)=>projection("dictionary insertion-order iteration is not represented"),
  _=>domain("TypeError","object is not iterable"),
 }
}
fn index_position(v:&Value,len:usize)->Result<usize>{
 let mut i=integer(v,"sequence index must be an integer")?;let n=len as i128;if i<0{i+=n;}
 if i<0||i>=n{return domain("IndexError","sequence index out of range");}
 Ok(i as usize)
}
fn index(v:&Value,key:&Value)->Result<Value>{
 match v{
  Value::Object(o)=>{
   if let Some(key)=key.as_str(){return o.get(key).cloned().ok_or_else(||Box::new(super::source_exception::domain("KeyError",key))as Box<dyn std::error::Error>);}
   if key.is_object()||key.is_array(){return domain("TypeError","unhashable projected dictionary key");}
   domain("KeyError","missing represented dictionary key")
  },
  Value::Array(a)=>Ok(a[index_position(key,a.len())?].clone()),
  Value::String(s)=>{let i=index_position(key,s.chars().count())?;Ok(json!(s.chars().nth(i).ok_or("E_INTEGRITY: source string index")?.to_string()))},
  _=>domain("TypeError","object is not subscriptable"),
 }
}
fn bounded_indices(start:&Value,stop:&Value,step:&Value,len:usize)->Result<(i128,i128,i128)>{
 let n=len as i128;let step=if step.is_null(){1}else{integer(step,"slice step must be an integer")?};if step==0{return domain("ValueError","slice step cannot be zero");}
 let bound=|v:&Value,default:i128|->Result<i128>{if v.is_null(){return Ok(default);}let mut i=integer(v,"slice indices must be integers")?;if i<0{i+=n;}Ok(if step>0{i.clamp(0,n)}else{i.clamp(-1,n-1)})};
 Ok((bound(start,if step>0{0}else{n-1})?,bound(stop,if step>0{n}else{-1})?,step))
}
fn slice(v:&Value,start:&Value,stop:&Value,step:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 let (len,is_string)=match v{Value::Array(a)=>(a.len(),false),Value::String(s)=>(s.chars().count(),true),_=>return domain("TypeError","slice requires represented sequence")};
 let(mut i,z,step)=bounded_indices(start,stop,step,len)?;
 let positions=|i:i128|if step>0{i<z}else{i>z};
 if is_string{
  let text=v.as_str().unwrap();b.reserve((len as u64).saturating_mul(4).saturating_add(text.len()as u64))?;
  let chars=text.chars().collect::<Vec<_>>();let mut result=String::new();
  while positions(i){b.charge(1,c)?;result.push(chars[i as usize]);i=i.checked_add(step).ok_or("E_LIMIT: slice position")?;}
  Ok(json!(result))
 }else{
  let rows=v.as_array().unwrap();let mut result=Vec::new();while positions(i){b.charge(1,c)?;result.push(rows[i as usize].clone());i=i.checked_add(step).ok_or("E_LIMIT: slice position")?;}Ok(Value::Array(result))
 }
}
fn contains(v:&Value,key:&Value,b:&mut Budget,c:&AtomicBool)->Result<bool>{match v{
 Value::String(s)=>Ok(s.contains(text(key,"string containment requires text left operand")?)),
 Value::Array(rows)=>{for row in rows{if eq(row,key,b,c)?{return Ok(true);}}Ok(false)},
 Value::Object(o)=>if let Some(s)=key.as_str(){Ok(o.contains_key(s))}else if key.is_object()||key.is_array(){domain("TypeError","unhashable dictionary key")}else{Ok(false)},
 _=>domain("TypeError","argument of type is not iterable"),
}}
fn comparison(op:&str,a:&Value,z:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 Ok(json!(match op{
  "Eq"=>eq(a,z,b,c)?,"NotEq"=>!eq(a,z,b,c)?,
  "In"=>contains(z,a,b,c)?,"NotIn"=>!contains(z,a,b,c)?,
  "Lt"=>order(a,z,b,c)?==Ordering::Less,"LtE"=>order(a,z,b,c)?!=Ordering::Greater,
  "Gt"=>order(a,z,b,c)?==Ordering::Greater,"GtE"=>order(a,z,b,c)?!=Ordering::Less,
  _=>return Err("E_TYPE: unknown native Python comparison selector".into()),
 }))
}
fn py_space(ch:char)->bool{ch.is_whitespace()||matches!(ch,'\u{1c}'..='\u{1f}')}
fn float_text(n:&serde_json::Number)->String{
 let raw=n.to_string();let (negative,body)=if let Some(s)=raw.strip_prefix('-'){(true,s)}else{(false,raw.as_str())};
 let (mantissa,exponent)=body.split_once(['e','E']).map(|(m,e)|(m,e.parse::<i32>().unwrap_or(0))).unwrap_or((body,0));
 let point=mantissa.find('.').unwrap_or(mantissa.len())as i32;
 let digits=mantissa.chars().filter(|ch|*ch!='.').collect::<String>();
 let leading=digits.bytes().take_while(|ch|*ch==b'0').count()as i32;
 let digits=digits.trim_start_matches('0').trim_end_matches('0');
 let sign=if negative{"-"}else{""};if digits.is_empty(){return format!("{sign}0.0");}
 let point=point+exponent-leading;let scientific=point-1;
 if scientific< -4||scientific>=16{
  let coefficient=if digits.len()==1{digits.to_owned()}else{format!("{}.{}",&digits[..1],&digits[1..])};
  format!("{sign}{coefficient}e{}{:02}",if scientific<0{"-"}else{"+"},scientific.unsigned_abs())
 }else if point<=0{format!("{sign}0.{}{digits}","0".repeat((-point)as usize))}
 else if point as usize>=digits.len(){format!("{sign}{digits}{}.0","0".repeat(point as usize-digits.len()))}
 else{format!("{sign}{}.{}",&digits[..point as usize],&digits[point as usize..])}
}
fn py_string(v:&Value)->Result<String>{match v{
 Value::String(s)=>Ok(s.clone()),Value::Null=>Ok("None".into()),Value::Bool(b)=>Ok(if *b{"True".into()}else{"False".into()}),
 Value::Number(n)=>Ok(if n.is_f64(){float_text(n)}else{n.to_string()}),_=>projection("source collection repr requires insertion-order and tuple identity"),
}}
fn parse_integer(v:&Value,base:&Value)->Result<Value>{
 let base=if base.is_null(){None}else{Some(integer(base,"integer base must be an integer")?)};
 if !v.is_string(){
  if base.is_some(){return domain("TypeError","int() cannot use explicit base with non-string value");}
  return match Num::of(v)?{Num::Int(n)=>int_value(n),Num::Float(n)=>{
   if n>=i128::MAX as f64||n<i128::MIN as f64{return projection("integer conversion exceeds JSON numeric carrier");}
   int_value(n.trunc()as i128)
  }};
 }
 let raw=v.as_str().unwrap().trim_matches(py_space);
 let (negative,mut digits)=if let Some(rest)=raw.strip_prefix('-'){(true,rest)}else if let Some(rest)=raw.strip_prefix('+'){(false,rest)}else{(false,raw)};
 let mut radix=base.unwrap_or(10);
 if radix!=0&&!(2..=36).contains(&radix){return domain("ValueError","int() base must be >= 2 and <= 36, or 0");}
 let mut prefix=false;
 for (marker,r)in [("0x",16),("0X",16),("0o",8),("0O",8),("0b",2),("0B",2)]{if digits.starts_with(marker)&&(radix==0||radix==r){radix=r;digits=&digits[2..];prefix=true;break;}}
 let automatic_zero=radix==0;if radix==0{radix=10;}
 if prefix{digits=digits.strip_prefix('_').unwrap_or(digits);}
 if digits.is_empty()||digits.starts_with('_')||digits.ends_with('_')||digits.contains("__"){return domain("ValueError","invalid literal for int()");}
 if !digits.is_ascii(){return projection("non-ASCII decimal digit tables for int()");}
 let mut n=0i128;let mut first=None;
 for c in digits.chars().filter(|c|*c!='_'){
  let Some(d)=c.to_digit(radix as u32)else{return domain("ValueError","invalid literal for int()");};if first.is_none(){first=Some(d);}
  n=n.checked_mul(radix).and_then(|v|v.checked_add(d as i128)).ok_or("E_UNSUPPORTED: Python arbitrary-precision integer literal")?;
 }
 if automatic_zero&&first==Some(0)&&n!=0{return domain("ValueError","invalid leading-zero literal for int() with base 0");}
 int_value(if negative{-n}else{n})
}
fn parse_float(v:&Value)->Result<Value>{
 if is_numeric(v){return float_value(Num::of(v)?.float());}
 let raw=text(v,"float() argument must be a string or number")?.trim_matches(py_space);
 if !raw.is_ascii(){return projection("non-ASCII decimal digit tables for float()");}
 let bytes=raw.as_bytes();for(i,ch)in bytes.iter().enumerate(){if *ch==b'_'&&(i==0||i+1==bytes.len()||!bytes[i-1].is_ascii_digit()||!bytes[i+1].is_ascii_digit()){return domain("ValueError","invalid floating-point literal");}}
 let parsed=raw.replace('_',"").parse::<f64>().map_err(|_|Box::new(super::source_exception::domain("ValueError","could not convert string to float"))as Box<dyn std::error::Error>)?;
 float_value(parsed)
}
fn path_window(start:&Value,stop:&Value,n:usize)->Result<(usize,usize,bool)>{
 let len=n as i128;
 let mut start=if start.is_null(){0}else{integer(start,"source sequence bound must be an integer")?};
 let mut stop=if stop.is_null(){len}else{integer(stop,"source sequence bound must be an integer")?};
 if start<0{start+=len;}if stop<0{stop+=len;}
 let impossible=start>len||stop.clamp(0,len)<start.clamp(0,len);
 Ok((start.clamp(0,len)as usize,stop.clamp(0,len)as usize,impossible))
}
fn text_window<'a>(s:&'a str,start:&Value,stop:&Value)->Result<(&'a str,usize,bool)>{
 let (a,z,impossible)=path_window(start,stop,s.chars().count())?;
 let byte_at=|i|s.char_indices().nth(i).map_or(s.len(),|(i,_)|i);
 Ok((if a<=z{&s[byte_at(a)..byte_at(z)]}else{""},a,impossible))
}
fn split_text(s:&str,separator:&Value,maximum:&Value,reverse:bool)->Result<Vec<Value>>{
 let n=integer(maximum,"maxsplit must be integer")?;
 let limit=if n<0{usize::MAX}else{usize::try_from(n).unwrap_or(usize::MAX)};
 let rows=if !separator.is_null(){
  let sep=text(separator,"separator must be a string or None")?;if sep.is_empty(){return domain("ValueError","empty separator");}
  if reverse{let mut a=s.rsplitn(limit.saturating_add(1),sep).collect::<Vec<_>>();a.reverse();a}else{s.splitn(limit.saturating_add(1),sep).collect()}
 }else if reverse{
  let mut remaining=s.trim_end_matches(py_space);let mut result=Vec::new();let mut used=0usize;
  while !remaining.is_empty(){
   if used==limit{result.push(remaining);break;}
   let start=remaining.char_indices().rev().find(|(_,ch)|py_space(*ch)).map_or(0,|(i,ch)|i+ch.len_utf8());
   result.push(&remaining[start..]);remaining=remaining[..start].trim_end_matches(py_space);used+=1;
  }
  result.reverse();result
 }else{
  let mut remaining=s.trim_start_matches(py_space);let mut result=Vec::new();let mut used=0usize;
  while !remaining.is_empty(){
   if used==limit{result.push(remaining);break;}
   let end=remaining.char_indices().find(|(_,ch)|py_space(*ch)).map_or(remaining.len(),|(i,_)|i);
   result.push(&remaining[..end]);remaining=remaining[end..].trim_start_matches(py_space);used+=1;
  }
  result
 };
 Ok(rows.into_iter().map(|s|json!(s)).collect())
}
fn lines(s:&str,keep:bool)->Vec<Value>{
 let mut out=Vec::new();let mut cursor=0usize;let mut chars=s.char_indices().peekable();
 while let Some((at,ch))=chars.next(){
  if matches!(ch,'\n'|'\r'|'\u{b}'|'\u{c}'|'\u{1c}'|'\u{1d}'|'\u{1e}'|'\u{85}'|'\u{2028}'|'\u{2029}'){
   let mut end=at+ch.len_utf8();if ch=='\r'&&chars.peek().is_some_and(|(_,x)|*x=='\n'){let(i,x)=chars.next().unwrap();end=i+x.len_utf8();}
   out.push(json!(&s[cursor..if keep{end}else{at}]));cursor=end;
  }
 }
 if cursor<s.len(){out.push(json!(&s[cursor..]));}out
}
fn method(op:&str,a:&[Value],b:&mut Budget,c:&AtomicBool)->Result<Value>{
 let Some(v)=a.first()else{return Err("E_TYPE: source value method receiver".into());};let rest=&a[1..];
 if let Some(s)=v.as_str(){
  return match op{
   "strip"|"lstrip"|"rstrip"=>{arity(rest,1)?;let chars=if rest[0].is_null(){None}else{Some(text(&rest[0],"strip characters must be string or None")?)};let pred=|ch|chars.map_or_else(||py_space(ch),|s|s.contains(ch));Ok(json!(match op{"strip"=>s.trim_matches(pred),"lstrip"=>s.trim_start_matches(pred),_=>s.trim_end_matches(pred)}))},
   "lower"|"upper"|"capitalize"|"swapcase"=>{
    arity(rest,0)?;
    if matches!(op,"capitalize"|"swapcase")&&!s.is_ascii(){return projection("exact Python contextual Unicode title/case conversion");}
    let value=match op{"lower"=>s.to_lowercase(),"upper"=>s.to_uppercase(),"capitalize"=>{let mut chars=s.chars();if let Some(ch)=chars.next(){format!("{}{}",ch.to_uppercase(),chars.as_str().to_lowercase())}else{String::new()}},_=>s.chars().flat_map(|ch|if ch.is_uppercase(){ch.to_lowercase().collect::<Vec<_>>()}else if ch.is_lowercase(){ch.to_uppercase().collect()}else{vec![ch]}).collect()};
    Ok(json!(value))
   },
   "split"|"rsplit"=>{arity(rest,2)?;b.reserve((s.len()as u64).saturating_mul(40))?;Ok(Value::Array(split_text(s,&rest[0],&rest[1],op=="rsplit")?))},
   "splitlines"=>{arity(rest,1)?;let keep=rest[0].as_bool().ok_or("E_TYPE: exact projected splitlines keepends")?;b.reserve((s.len()as u64).saturating_mul(40))?;Ok(Value::Array(lines(s,keep)))},
   "join"=>{arity(rest,1)?;let data=sequence(&rest[0],false,b,c)?;let mut parts=Vec::new();let mut size=0usize;for row in &data{let part=text(row,"sequence item is not a string")?;size=size.checked_add(part.len()).ok_or("E_LIMIT: Python joined text")?;parts.push(part);}size=size.checked_add(s.len().checked_mul(parts.len().saturating_sub(1)).ok_or("E_LIMIT: Python join separators")?).ok_or("E_LIMIT: Python join text")?;b.reserve(size as u64)?;Ok(json!(parts.join(s)))},
   "replace"=>{arity(rest,3)?;let old=text(&rest[0],"replace old value must be text")?;let new=text(&rest[1],"replace new value must be text")?;let count=integer(&rest[2],"replace count must be integer")?;let limit=if count<0{usize::MAX}else{usize::try_from(count).unwrap_or(usize::MAX)};let matches=s.matches(old).count().min(limit);let size=s.len().checked_add(matches.checked_mul(new.len().saturating_sub(old.len())).ok_or("E_LIMIT: Python replacement text")?).ok_or("E_LIMIT: Python replacement text")?;b.reserve(size as u64)?;Ok(json!(s.replacen(old,new,limit)))},
   "startswith"|"endswith"=>{arity(rest,3)?;let(window,_,impossible)=text_window(s,&rest[1],&rest[2])?;if impossible{return Ok(json!(false));}let predicate=|needle:&Value|->Result<bool>{let needle=text(needle,"prefix or suffix must be a string")?;Ok(if op=="startswith"{window.starts_with(needle)}else{window.ends_with(needle)})};if let Some(rows)=rest[0].as_array(){for row in rows{if predicate(row)?{return Ok(json!(true));}}Ok(json!(false))}else{Ok(json!(predicate(&rest[0])?))}},
   "find"|"rfind"|"index"|"rindex"|"count"=>{arity(rest,3)?;let needle=text(&rest[0],"search value must be text")?;let(window,start,impossible)=text_window(s,&rest[1],&rest[2])?;
    if op=="count"{return Ok(json!(if impossible{0}else{window.matches(needle).count()}));}
    let found=if impossible{None}else if matches!(op,"rfind"|"rindex"){window.rfind(needle)}else{window.find(needle)};
    if let Some(byte)=found{Ok(json!(start+window[..byte].chars().count()))}else if matches!(op,"index"|"rindex"){domain("ValueError","substring not found")}else{Ok(json!(-1))}
   },
   "isascii"=>{arity(rest,0)?;Ok(json!(s.is_ascii()))},
   "isdecimal"|"isdigit"|"isnumeric"=>{arity(rest,0)?;if !s.is_ascii(){return projection("exact Python Unicode decimal/digit/numeric classification tables");}Ok(json!(!s.is_empty()&&s.bytes().all(|c|c.is_ascii_digit())))},
   "isalpha"|"isalnum"=>{arity(rest,0)?;if !s.is_ascii(){return projection("exact Python Unicode letter/alphanumeric classification tables");}Ok(json!(!s.is_empty()&&s.bytes().all(|c|if op=="isalpha"{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()})))},
   "isspace"=>{arity(rest,0)?;Ok(json!(!s.is_empty()&&s.chars().all(py_space)))},
   _=>domain("AttributeError","string lacks this represented source method"),
  };
 }
 if let Some(rows)=v.as_array(){
  return match op{
   "copy"=>{arity(rest,0)?;Ok(v.clone())},
   "count"=>{if rest.len()!=1&&(rest.len()!=3||!rest[1].is_null()||!rest[2].is_null()){return domain("TypeError","sequence count takes exactly one argument");}let mut n=0usize;for row in rows{if eq(row,&rest[0],b,c)?{n+=1;}}Ok(json!(n))},
   "index"=>{arity(rest,3)?;let(start,stop,impossible)=path_window(&rest[1],&rest[2],rows.len())?;if !impossible{for i in start..stop{if eq(&rows[i],&rest[0],b,c)?{return Ok(json!(i));}}}domain("ValueError","sequence does not contain requested value")},
   _=>domain("AttributeError","sequence lacks represented source method"),
  };
 }
 if let Some(o)=v.as_object(){
  return match op{
   "get"=>{arity(rest,2)?;let key=&rest[0];if key.is_array()||key.is_object(){return domain("TypeError","unhashable projected dictionary key");}Ok(key.as_str().and_then(|k|o.get(k)).cloned().unwrap_or_else(||rest[1].clone()))},
   "copy"=>{arity(rest,0)?;Ok(v.clone())},
   _=>projection("dictionary method requires retained insertion identity or explicit source state mutation"),
  };
 }
 domain("AttributeError","value lacks source builtin method")
}
fn to_dict(v:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 if v.is_object(){return Ok(v.clone());}
 let entries=sequence(v,false,b,c)?;let mut out=serde_json::Map::new();
 for row in entries{let pair=sequence(&row,false,b,c)?;if pair.len()!=2{return domain("ValueError","dictionary update sequence item does not have length 2");}
  let key=text(&pair[0],"represented dictionary key must be text")?;out.insert(key.into(),pair[1].clone());}
 Ok(Value::Object(out))
}
fn sorted_values(mut values:Vec<Value>,reverse:bool,keyed:bool,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 if keyed&&values.iter().any(|r|r.get("key").is_none()||r.get("value").is_none()){return Err("E_TYPE: exact source ordering callback decoration".into());}
 let mut failure=None;
 values.sort_by(|x,y|{
  if failure.is_some(){return Ordering::Equal;}
  let (x,y)=if keyed{(&x["key"],&y["key"])}else{(x,y)};
  match order(x,y,b,c){Ok(o)=>if reverse{o.reverse()}else{o},Err(e)=>{failure=Some(e);Ordering::Equal}}
 });
 if let Some(error)=failure{return Err(error);}
 if keyed{Ok(Value::Array(values.into_iter().map(|mut row|row["value"].take()).collect()))}else{Ok(Value::Array(values))}
}
/// Mutable list/dictionary transition over already resolved native source
/// values. Raw container references survive insertion; the independent
/// projected operands are used only for equality/order comparisons.
pub(super) fn mutable_transition(mut data:Value,action:&str,args:&[Value],projected:&Value,projected_args:&[Value],b:&mut Budget,c:&AtomicBool)->Result<Value>{
 let mut result=Value::Null;
 if let Some(values)=data.as_array_mut(){match action{
  "append"=>{arity(args,1)?;values.push(args[0].clone());},
  "extend"=>{arity(args,1)?;values.extend(sequence(&args[0],false,b,c)?);},
  "insert"=>{arity(args,2)?;let n=values.len()as i128;let mut index=integer(&args[0],"list insert index must be an integer")?;if index<0{index+=n;}values.insert(index.clamp(0,n)as usize,args[1].clone());},
  "pop"=>{if args.len()>1{return domain("TypeError","list.pop takes at most one argument");}let i=index_position(args.first().unwrap_or(&json!(-1)),values.len())?;result=values.remove(i);},
  "remove"=>{arity(args,1)?;let comparison=projected.as_array().ok_or("E_TYPE: source list comparison projection")?;let wanted=projected_args.first().ok_or("E_TYPE: source remove comparison argument")?;let mut found=None;for(i,name)in values.iter().enumerate(){b.charge(1,c)?;if name==&args[0]||comparison.get(i).is_some_and(|v|v==wanted)||eq(comparison.get(i).ok_or("E_INTEGRITY: source list comparison item")?,wanted,b,c)?{found=Some(i);break;}}let Some(i)=found else{return domain("ValueError","list.remove(x): x not in list");};values.remove(i);},
  "reverse"=>{arity(args,0)?;values.reverse();},
  "sort"=>{arity(args,1)?;let reverse=args[0].as_bool().ok_or("E_TYPE: source list sort reverse flag")?;let keys=projected.as_array().ok_or("E_TYPE: source list ordering projection")?;if keys.len()!=values.len(){return Err("E_INTEGRITY: source ordering extent".into());}let decorated=values.iter().zip(keys).map(|(value,key)|json!({"value":value,"key":key})).collect::<Vec<_>>();*values=sorted_values(decorated,reverse,true,b,c)?.as_array().cloned().ok_or("E_INTEGRITY: source sort result")?;},
  "clear"=>{arity(args,0)?;values.clear();},
  "set"=>{arity(args,2)?;let i=index_position(&args[0],values.len())?;values[i]=args[1].clone();},
  "delete"=>{arity(args,1)?;let i=index_position(&args[0],values.len())?;values.remove(i);},
  "slice_set"|"slice_delete"=>{arity(args,if action=="slice_set"{4}else{3})?;let(start,stop,step)=bounded_indices(&args[0],&args[1],&args[2],values.len())?;
   if action=="slice_set"&&step==1{let replacement=sequence(&args[3],false,b,c)?;let from=start as usize;let to=stop.max(start)as usize;values.splice(from..to,replacement);}
   else{let mut positions=vec![];let mut i=start;while if step>0{i<stop}else{i>stop}{b.charge(1,c)?;positions.push(i as usize);i=i.checked_add(step).ok_or("E_LIMIT: source mutable slice cursor")?;}
    if action=="slice_set"{let replacement=sequence(&args[3],false,b,c)?;if replacement.len()!=positions.len(){return domain("ValueError","attempt to assign sequence of different size to extended slice");}for(i,value)in positions.into_iter().zip(replacement){values[i]=value;}}
    else{positions.sort_unstable_by(|a,z|z.cmp(a));for i in positions{values.remove(i);}}
   }
  },
  _=>return domain("AttributeError","list has no admitted mutable operation"),
 }}else if let Some(values)=data.as_object_mut(){match action{
  "clear"=>{arity(args,0)?;values.clear();},
  "get"|"pop"|"setdefault"=>{if !(1..=2).contains(&args.len()){return domain("TypeError","dictionary method argument count");}let key=text(&args[0],"represented dictionary key must be text")?;let default=args.get(1).cloned().unwrap_or(Value::Null);result=match action{"get"=>values.get(key).cloned().unwrap_or(default),"pop"=>match values.remove(key){Some(value)=>value,None if args.len()==2=>default,None=>return domain("KeyError",key)},_=>values.entry(key.to_owned()).or_insert(default).clone()};},
  "update"=>{arity(args,1)?;let other=to_dict(&args[0],b,c)?;values.extend(other.as_object().ok_or("E_INTEGRITY: source dictionary update")?.clone());},
  "set"=>{arity(args,2)?;values.insert(text(&args[0],"represented dictionary key must be text")?.into(),args[1].clone());},
  "delete"=>{arity(args,1)?;let key=text(&args[0],"represented dictionary key must be text")?;if values.remove(key).is_none(){return domain("KeyError",key);}},
  _=>return domain("AttributeError","dictionary has no admitted mutable operation"),
 }}else{return domain("TypeError","mutable source operation requires list or dictionary identity");}
 Ok(json!({"value":data,"result":result}))
}
fn merge_keywords(a:&Value,z:&Value)->Result<Value>{
 let mut a=a.as_object().cloned().ok_or("E_TYPE: prior source keyword binding record")?;
 let Some(z)=z.as_object()else{return domain("TypeError","argument after ** must be a mapping");};
 for (key,value) in z{if a.contains_key(key){return domain("TypeError",&format!("multiple values for keyword argument {key}"));}a.insert(key.clone(),value.clone());}
 Ok(Value::Object(a))
}
fn bind_call(positional:&Value,keywords:&Value,signature:&Value)->Result<Value>{
 let actual=positional.as_array().ok_or("E_TYPE: source positional binding sequence")?;
 let mut keywords=keywords.as_object().cloned().ok_or("E_TYPE: source keyword binding record")?;
 let positional=signature["positional"].as_array().ok_or("E_TYPE: exact source positional signature")?.iter().map(|n|n.as_str().ok_or("E_TYPE: source formal identity")).collect::<std::result::Result<Vec<_>,_>>()?;
 let keyword_only=signature["keywordOnly"].as_array().ok_or("E_TYPE: exact source keyword-only signature")?.iter().map(|n|n.as_str().ok_or("E_TYPE: source formal identity")).collect::<std::result::Result<Vec<_>,_>>()?;
 let posonly=signature["positionalOnly"].as_u64().and_then(|n|usize::try_from(n).ok()).filter(|n|*n<=positional.len()).ok_or("E_TYPE: positional-only binding count")?;
 let vararg=signature["vararg"].as_str();let kwarg=signature["kwarg"].as_str();
 let mut names=std::collections::BTreeSet::new();
 if positional.iter().chain(&keyword_only).copied().chain(vararg).chain(kwarg).any(|n|!names.insert(n)){return Err("E_TYPE: duplicate original source formal identity".into());}
 let defaults=signature["defaults"].as_object().ok_or("E_TYPE: original source defaults")?;
 let value_for=|formal:&str,provided:Option<Value>|->Result<Value>{
  let default=defaults.get(formal);
  if let Some(value)=provided{return Ok(if default.is_some_and(|d|d["kind"]=="ellipsis"){json!([true,value])}else{value});}
  match default{Some(d)if d["kind"]=="json"=>Ok(d["value"].clone()),Some(d)if d["kind"]=="ellipsis"=>Ok(json!([false,null])),Some(_)=>Err("E_TYPE: unresolved source default descriptor".into()),None=>domain("TypeError",&format!("missing required Python argument {formal}"))}
 };
 if actual.len()>positional.len()&&vararg.is_none(){return domain("TypeError","too many positional Python arguments");}
 let mut output=Vec::new();
 for(i,formal)in positional.iter().enumerate(){
  let keyword=if i>=posonly{keywords.remove(*formal)}else{None};
  let supplied=actual.get(i).cloned();
  if supplied.is_some()&&keyword.is_some(){return domain("TypeError",&format!("multiple values for Python argument {formal}"));}
  output.push(value_for(formal,supplied.or(keyword))?);
 }
 for formal in keyword_only{output.push(value_for(formal,keywords.remove(formal))?);}
 if vararg.is_some(){output.push(json!(actual[positional.len().min(actual.len())..]));}
 if kwarg.is_some(){output.push(Value::Object(keywords));}else if let Some(key)=keywords.keys().next(){return domain("TypeError",&format!("unexpected or positional-only Python keyword {key}"));}
 Ok(Value::Array(output))
}
pub(super) fn execute(operator:&str,mut args:Vec<Value>,b:&mut Budget,c:&AtomicBool)->Result<Value>{
 let live=args.iter().try_fold(0u64,|sum,v|->Result<u64>{Ok(sum.checked_add(super::value_bytes(v,b.max_bytes,0)?).ok_or("E_LIMIT: source value operands")?)})?;
 b.reserve(live.saturating_mul(2).saturating_add(256))?;b.charge((live/32).saturating_add(1),c)?;
 match operator{
  "merge_keywords"=>{arity(&args,2)?;merge_keywords(&args[0],&args[1])},
  "bind_call"=>{arity(&args,3)?;bind_call(&args[0],&args[1],&args[2])},
  "index"=>{arity(&args,2)?;index(&args[0],&args[1])},
  "slice"=>{arity(&args,4)?;slice(&args[0],&args[1],&args[2],&args[3],b,c)},
  "length"=>{arity(&args,1)?;Ok(json!(py_len(&args[0])?))},
  "sequence"=>{arity(&args,2)?;let unordered=args[1].as_bool().ok_or("E_TYPE: source collection order qualification")?;Ok(Value::Array(sequence(&args[0],unordered,b,c)?))},
  "dict"=>{arity(&args,1)?;to_dict(&args[0],b,c)},
  "int"=>{arity(&args,3)?;if args[2]==true&&args[1].is_null(){return domain("TypeError","int() explicit base must be an integer");}parse_integer(&args[0],&args[1])},
  "float"=>{arity(&args,1)?;parse_float(&args[0])},
  "str"=>{arity(&args,1)?;Ok(json!(py_string(&args[0])?))},
  "zip"=>{
   if args.is_empty(){return Ok(json!([]));}
   let rows=args.iter().map(|v|sequence(v,false,b,c)).collect::<Result<Vec<_>>>()?;
   let len=rows.iter().map(Vec::len).min().unwrap_or(0);
   b.reserve((len as u64).saturating_mul(rows.len()as u64).saturating_mul(32))?;b.charge(len as u64,c)?;
   Ok(Value::Array((0..len).map(|i|Value::Array(rows.iter().map(|row|row[i].clone()).collect())).collect()))
  },
  "range"=>{
   arity(&args,3)?;let start=integer(&args[0],"range requires integer bound")?;let end=integer(&args[1],"range requires integer bound")?;let step=integer(&args[2],"range requires integer step")?;
   if step==0{return domain("ValueError","range() arg 3 must not be zero");}
   let extent=if step>0&&start<end{(end-start-1)/step+1}else if step<0&&start>end{(start-end-1)/(-step)+1}else{0};
   let n=usize::try_from(extent).map_err(|_|"E_LIMIT: source range extent")?;b.reserve((n as u64).checked_mul(32).ok_or("E_LIMIT: source range memory")?)?;b.charge(n as u64,c)?;
   let mut out=Vec::new();out.try_reserve_exact(n)?;let mut i=start;for j in 0..n{if j%4096==0{b.charge(1,c)?;}out.push(int_value(i)?);i=i.checked_add(step).ok_or("E_LIMIT: source range counter")?;}Ok(Value::Array(out))
  },
  "sum"=>{arity(&args,2)?;let seq=sequence(&args[0],false,b,c)?;let mut result=args.remove(1);if !is_numeric(&result){return domain("TypeError","sum() start must be numeric in this value profile");}for v in seq{b.charge(1,c)?;result=binary("Add",&result,&v,b,c)?;}Ok(result)},
  "min"|"max"|"min_keyed"|"max_keyed"=>{
   arity(&args,3)?;let seq=sequence(&args[0],false,b,c)?;let keyed=operator.ends_with("_keyed");
   if keyed&&seq.iter().any(|r|r.get("key").is_none()||r.get("value").is_none()){return Err("E_TYPE: source min/max callback decoration".into());}
   let mut rows=seq.into_iter();let Some(mut best)=rows.next()else{if args[1]==true{return Ok(args[2].clone());}return domain("ValueError","min/max argument is an empty sequence");};
   for value in rows{
    let relation=if keyed{order(&value["key"],&best["key"],b,c)?}else{order(&value,&best,b,c)?};
    if (operator.starts_with("min")&&relation==Ordering::Less)||(operator.starts_with("max")&&relation==Ordering::Greater){best=value;}
   }
   Ok(if keyed{best["value"].take()}else{best})
  },
  "sorted"|"sorted_keyed"=>{arity(&args,2)?;let values=sequence(&args[0],false,b,c)?;let reverse=args[1].as_bool().ok_or("E_TYPE: Python sort reverse flag")?;sorted_values(values,reverse,operator=="sorted_keyed",b,c)},
  _ if operator.starts_with("shared_")=>shared_heap::execute(operator,args,b,c),
  _ if operator.starts_with("binary.")=>{arity(&args,2)?;binary(&operator[7..],&args[0],&args[1],b,c)},
  _ if operator.starts_with("unary.")=>{arity(&args,1)?;unary(&operator[6..],&args[0])},
  _ if operator.starts_with("compare.")=>{arity(&args,2)?;comparison(&operator[8..],&args[0],&args[1],b,c)},
  _ if operator.starts_with("method.")=>method(&operator[7..],&args,b,c),
  _=>Err("E_TYPE: unknown native source value operation".into()),
 }
}
