//! Source transformations for a single explicitly selected project revision.
//! The caller owns persistence. A failed requirement discards all edits.
use super::*;
use std::sync::atomic::Ordering;
#[path="edit/selection.rs"]
mod selection;
#[path="edit/examples.rs"]
mod examples;
#[path="edit/rename_callable.rs"]
mod rename_callable;

fn binding(word:&str)->bool{
    let mut chars=word.chars();
    chars.next().is_some_and(|c|c=='_'||c.is_ascii_alphabetic())&&
        chars.all(|c|c=='_'||c.is_ascii_alphanumeric())&&
        !matches!(word,"False"|"None"|"True"|"and"|"as"|"assert"|"async"|"await"|"break"|"class"|"continue"|
        "def"|"del"|"elif"|"else"|"except"|"finally"|"for"|"from"|"global"|"if"|"import"|"in"|"is"|
        "lambda"|"nonlocal"|"not"|"or"|"pass"|"raise"|"return"|"try"|"while"|"with"|"yield"|"__debug__")
}
fn unquote(text:&str)->&str{
    let value=text.trim();
    for q in ["\u{60}\u{60}\u{60}","\u{60}","\"","'"]{
        if let Some(body)=value.strip_prefix(q).and_then(|b|b.strip_suffix(q)){return body;}
    }
    value
}
fn checked(cancel:&AtomicBool)->Result<(),String>{
    if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source edit interrupted".into());}
    Ok(())
}
fn rename(src:&str,old:&str,new:&str,python:bool,cancel:&AtomicBool)->Result<(String,usize),String>{
    if !binding(old)||!binding(new)||old==new{return Err("Expected two distinct identifier names".into());}
    let bytes=src.as_bytes();
    let mut at=0;let mut last=0;let mut count=0;let mut out=String::new();
    while at<bytes.len(){
        checked(cancel)?;
        let rest=&src[at..];
        if (python&&rest.starts_with('#'))||(!python&&rest.starts_with("//")){
            at+=rest.find('\n').unwrap_or(rest.len());continue;
        }
        if !python&&rest.starts_with("/*"){
            at+=rest[2..].find("*/").ok_or("Unterminated block comment")?+4;continue;
        }
        let ch=rest.chars().next().unwrap();
        if matches!(ch,'\''|'"'|'\u{60}'){
            let delimiter=if rest.starts_with("'''")||rest.starts_with("\"\"\""){&rest[..3]}else{&rest[..1]};
            at+=delimiter.len();
            loop{
                if at>=bytes.len(){return Err("Unterminated string".into());}
                if src[at..].starts_with(delimiter){at+=delimiter.len();break;}
                if bytes[at]==b'\\'{at+=1;}
                at+=src[at..].chars().next().ok_or("Incomplete escape")?.len_utf8();
            }
            continue;
        }
        if ch.is_alphanumeric()||ch=='_'||ch=='$'{
            let end=at+rest.find(|c:char|!(c.is_alphanumeric()||c=='_'||c=='$')).unwrap_or(rest.len());
            let token=&src[at..end];
            if token==new{return Err(format!("The new identifier {new} already occurs in code"));}
            if token==old{
                out.push_str(&src[last..at]);out.push_str(new);last=end;count+=1;
            }
            at=end;
        }else{at+=ch.len_utf8();}
    }
    if count==0{return Err(format!("No code identifier named {old}"));}
    out.push_str(&src[last..]);Ok((out,count))
}
// Track logical lines without mistaking docstrings, comments or bracketed
// expressions for executable statements or function boundaries.
#[derive(Default)]
struct PythonLex {
    quote:Option<(u8,bool)>,
    delimiters:Vec<u8>,
    continued:bool,
}
impl PythonLex {
    fn logical_start(&self)->bool{self.quote.is_none()&&self.delimiters.is_empty()&&!self.continued}
    fn scan(&mut self,line:&str)->Result<(),String>{
        self.continued=false;
        let bytes=line.as_bytes();
        let mut i=0;
        while i<bytes.len(){
            let ch=bytes[i];
            if let Some((quote,triple))=self.quote{
                if ch==b'\\'{
                    self.continued=i+1==bytes.len();
                    i+=2;
                    continue;
                }
                if ch==quote&&(!triple||bytes.get(i..i+3)==Some(&[quote;3][..])){
                    self.quote=None;
                    i+=if triple{3}else{1};
                }else{i+=1;}
                continue;
            }
            match ch{
                b'#'=>break,
                b'\\' if i+1==bytes.len()=>{self.continued=true;break;}
                b'\\'=>return Err("Cannot delimit Python source with an invalid line continuation".into()),
                b'\''|b'"'=>{
                    let triple=bytes.get(i..i+3)==Some(&[ch;3][..]);
                    // Treat a formatted string as opaque within its line. For
                    // multiline f-strings a nested expression can reuse the
                    // same delimiters, so the simple quote scanner abstains.
                    if triple{
                        let prefix=&bytes[..i];
                        let start=prefix.iter().rposition(|b|!b.is_ascii_alphanumeric()&&*b!=b'_')
                            .map_or(0,|p|p+1);
                        let prefix=&prefix[start..];
                        if prefix.eq_ignore_ascii_case(b"f")||prefix.eq_ignore_ascii_case(b"fr")
                            ||prefix.eq_ignore_ascii_case(b"rf"){
                            return Err("Cannot delimit a triple-quoted formatted string safely".into());
                        }
                    }
                    self.quote=Some((ch,triple));
                    i+=if triple{3}else{1};
                    continue;
                }
                b'('=>self.delimiters.push(b')'),
                b'['=>self.delimiters.push(b']'),
                b'{'=>self.delimiters.push(b'}'),
                b')'|b']'|b'}'=>if self.delimiters.pop()!=Some(ch){return Err("Unbalanced Python delimiter".into());},
                _=>{},
            }
            i+=1;
        }
        if self.quote.is_some_and(|(_,triple)|!triple)&&!self.continued{
            return Err("Unterminated Python string".into());
        }
        Ok(())
    }
}
fn selection_signature(line:&str,name:&str,arg:&str)->Result<bool,String>{
    let Some(def)=keyword(line,"def")else{
        if keyword(line,"async").and_then(|r|keyword(r.trim_start(),"def"))
            .and_then(|r|r.trim_start().split_once('(')).is_some_and(|(found,_)|found.trim()==name){
            return Err("The selected Python function is asynchronous".into());
        }
        return Ok(false);
    };
    let def=def.trim_start();
    let headline=def.split_once('#').map_or(def,|(source,_)|source).trim_end();
    let Some((decl,body))=headline.split_once('(')else{return Ok(false);};
    if decl.trim()!=name{return Ok(false);}
    let Some((param,tail))=body.split_once(')')else{return Err("Expected a complete Python function signature on one line".into());};
    let param=param.trim_end().strip_suffix(',').unwrap_or(param);
    let (param,annotation)=param.split_once(':').map_or((param,None),|(n,a)|(n,Some(a.trim())));
    let tail=tail.trim();
    let typed_return=tail.strip_prefix("->").and_then(|tail|tail.strip_suffix(':')).is_some_and(|t|!t.trim().is_empty());
    if param.trim()!=arg||annotation.is_some_and(|a|a.is_empty()||a.contains(['=',',']))
        ||!(tail==":"||typed_return){
        return Err("Incompatible single-argument Python function signature".into());
    }
    Ok(true)
}
// An existing plain standalone docstring belongs to the function's public
// metadata, not to the algorithm being replaced.
fn plain_docstring_end(source:&str,start:usize)->Option<usize>{
    let original=&source[start..];
    let text=if original.starts_with(['r','R','u','U']){&original[1..]}else{original};
    let bytes=text.as_bytes();
    let quote=*bytes.first()?;
    if !matches!(quote,b'\''|b'"'){return None;}
    let width=if bytes.get(..3)==Some(&[quote;3][..]){3}else{1};
    let mut i=width;
    while i<bytes.len(){
        if bytes[i]==b'\\'{i+=2;continue;}
        if bytes[i]==b'\n'&&width==1{return None;}
        if bytes.get(i..i+width)==Some(&[quote;3][..width]){
            let remainder=&text[i+width..];
            let line=first_line(remainder);
            let trivia=line.trim();
            if !trivia.is_empty()&&!trivia.starts_with('#'){return None;}
            return Some(source.len()-remainder.len()+line.len()+usize::from(remainder.len()>line.len()));
        }
        i+=1;
    }
    None
}
enum PythonSuiteStart{Block,Inline(usize)}
// Join a selected def's continued parameter list for the signature reader only.
// Preserve byte offsets: each physical separator and stripped comment becomes
// the same number of ASCII spaces. The source being edited remains untouched.
fn continued_python_signature<'a>(line:&'a str,raw:&'a str,name:&str,
    lines:&mut std::str::SplitInclusive<'a,char>,cancel:&AtomicBool)
    ->Result<Option<(String,usize)>,String>
{
    let Some((decl,params))=line.split_once('(')else{return Ok(None);};
    if keyword(decl,"def").map(str::trim)!=Some(name){return Ok(None);}
    let before_comment=params.split('#').next().unwrap_or(params);
    if before_comment.contains(')'){return Ok(None);}
    // The existing signature contracts don't qualify quoted annotations,
    // default expressions or nested callable signatures across lines.
    fn ordinary(text:&str)->bool{!text.contains(['\'','"','\\','(',')','='])}
    if !ordinary(before_comment){return Err("Unsupported continued Python declaration".into());}
    let mut joined=String::new();
    let mut extent=0;
    let mut physical=raw;
    loop{
        checked(cancel)?;
        let text=physical.trim_end_matches(['\r','\n']);
        let code=text.split('#').next().unwrap_or(text);
        if extent!=0{
            if let Some((prefix,_))=code.split_once(')'){
                if !ordinary(prefix){return Err("Unsupported continued Python parameter".into());}
                joined.push_str(text);
                return Ok(Some((joined,extent+physical.len())));
            }
            if !ordinary(code){return Err("Unsupported continued Python parameter".into());}
        }
        joined.push_str(code);
        for _ in code.len()..physical.len(){joined.push(' ');}
        extent+=physical.len();
        physical=lines.next().ok_or("Incomplete Python function declaration")?;
    }
}

fn python_suite<'a>(source:&'a str,name:&str,cancel:&AtomicBool,
    mut select:impl FnMut(&str)->Result<Option<PythonSuiteStart>,String>)
    ->Result<(std::ops::Range<usize>,&'a str,&'static str),String>
{
    let mut lex=PythonLex::default();
    let mut offset=0;
    let mut found=false;
    let mut active=false;
    let mut inline=false;
    let mut decorated=false;
    let mut first_statement=true;
    let mut docstring_end=0;
    let mut start=None;
    let mut end=0;
    let mut indent="";
    let mut newline="\n";
    let mut lines=source.split_inclusive('\n');
    while let Some(raw)=lines.next(){
        checked(cancel)?;
        let line=raw.trim_end_matches(['\r','\n']);
        let content=indent_only(line);
        let prefix=line.len()-content.len();
        let logical=lex.logical_start();
        let structural=logical&&!content.is_empty()&&!content.starts_with('#');
        let joined=if structural&&prefix==0{continued_python_signature(line,raw,name,&mut lines,cancel)?}else{None};
        let (header,extent)=joined.as_ref().map_or((line,raw.len()),|(text,width)|(text.as_str(),*width));
        if structural&&prefix==0{
            active=false;
            if let Some(selected)=select(header)?{
                if found||decorated{return Err("Ambiguous or decorated Python function".into());}
                found=true;
                newline=if raw.ends_with("\r\n"){"\r\n"}else{"\n"};
                match selected{
                    PythonSuiteStart::Block=>active=true,
                    PythonSuiteStart::Inline(column)=>{
                        if column>=header.len()||!header.is_char_boundary(column){
                            return Err("Cannot delimit inline Python suite".into());
                        }
                        start=Some(offset+column);end=offset+header.len();inline=true;
                    }
                }
            }
            decorated=content.starts_with('@');
        }else if active&&(structural||!logical){
            if first_statement&&structural{
                first_statement=false;
                docstring_end=plain_docstring_end(source,offset+prefix).unwrap_or(0);
            }
            if offset>=docstring_end{
                if start.is_none(){start=Some(offset);indent=&line[..prefix];}
                end=offset+line.len();
            }
        }
        lex.scan(header)?;
        offset+=extent;
    }
    if !lex.logical_start(){return Err("Incomplete Python string, expression or line continuation".into());}
    if !found{return Err(format!("No matching top-level Python function {name}"));}
    let start=start.ok_or("The selected Python function has no editable body")?;
    if !inline&&indent.is_empty(){return Err("Cannot establish Python suite indentation".into());}
    Ok((start..end,indent,newline))
}
fn python_selection(source:&str,requirement:&str,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
    let Some(result)=selection::synthesize(requirement)else{return Ok(None);};
    let evidence=&result["evidence"];let spec=&evidence["contract"];
    let name=spec["function"].as_str().ok_or("Missing function identity")?;
    let arg=spec["parameter"].as_str().ok_or("Missing parameter identity")?;
    let (suite,indent,newline)=python_suite(source,name,cancel,
        |line|selection_signature(line,name,arg).map(|matched|matched.then_some(PythonSuiteStart::Block)))?;
    let generated=evidence["synthesizedSource"].as_str().ok_or("Missing synthesized implementation")?;
    let (_,body)=generated.split_once('\n').ok_or("Missing synthesized suite")?;
    let mut revised=String::with_capacity(source.len());
    revised.push_str(&source[..suite.start]);
    for (i,line) in body.lines().enumerate(){
        if i!=0{revised.push_str(newline);}
        let body=line.strip_prefix("    ").ok_or("Invalid synthesized suite indentation")?;
        revised.push_str(indent);
        revised.push_str(body);
    }
    revised.push_str(&source[suite.end..]);
    Ok(Some((revised,json!({"change":"python-selection","function":name,"contract":spec,
        "comparedInputs":evidence["independentlyComparedInputs"],"sourceDecoded":evidence["conditionRoundTripVerified"]}))))
}
const CODE_FENCE:&str="\u{60}\u{60}\u{60}";
fn first_line(input:&str)->&str{input.split_once('\n').map_or(input,|(line,_)|line)}
fn indent_only(input:&str)->&str{input.trim_start_matches([' ','\t'])}
fn keyword<'a>(input:&'a str,word:&str)->Option<&'a str>{
    let (front,rest)=(input.get(..word.len())?,input.get(word.len()..)?);
    (front.eq_ignore_ascii_case(word)&&!rest.starts_with(|c:char|!c.is_whitespace())).then_some(rest)
}
fn operand_start(input:&str)->&str{
    let next=input.trim_start();
    if next.starts_with(CODE_FENCE){next}else{indent_only(input)}
}

// The code payload is verbatim. Fence language tags and boundary newlines
// are framing, not source. Leave escapes in quoted spans untouched as well.
fn quoted_source(input:&str)->Result<Option<(&str,&str)>,String>{
    if let Some(rest)=input.strip_prefix(CODE_FENCE){
        let header=first_line(rest);
        if let Some(end)=header.find(CODE_FENCE){return Ok(Some((&rest[..end],&rest[end+CODE_FENCE.len()..])));}
        if !header.trim().bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'+'|b'-'))
            ||rest.len()==header.len(){
            return Err("Expected an inline or multiline code fence".into());
        }
        let body=&rest[header.len()+1..];
        let mut offset=0;
        for line in body.split_inclusive('\n'){
            let trimmed=indent_only(line);
            if trimmed.starts_with(CODE_FENCE){
                let code=&body[..offset];
                let code=code.strip_suffix("\r\n").or_else(||code.strip_suffix('\n')).unwrap_or(code);
                let close=offset+line.len()-trimmed.len()+CODE_FENCE.len();
                return Ok(Some((code,&body[close..])));
            }
            offset+=line.len();
        }
        return Err("Missing closing code fence".into());
    }
    let Some(mark @ ('\''|'"'|'\u{60}'))=input.chars().next() else{return Ok(None);};
    let text=&input[mark.len_utf8()..];
    let mut escaped=false;
    for (i,ch) in first_line(text).char_indices(){
        if escaped{escaped=false;continue;}
        if ch==mark{return Ok(Some((&text[..i],&text[i+mark.len_utf8()..])));}
        escaped=ch=='\\'&&mark!='\u{60}';
    }
    Ok(None)
}
fn after_connector<'a>(tail:&'a str,connector:&str)->Option<&'a str>{
    let token=tail.trim_start();
    (token.len()!=tail.len()).then_some(())?;
    keyword(token,connector)
}
struct Replacement<'a>{before:&'a str,after:&'a str,all:bool,consumed:usize}
fn replacement(input:&str)->Result<Option<Replacement<'_>>,String>{
    let start=indent_only(input);
    let start=keyword(start,"please").map(indent_only).unwrap_or(start);
    let (left,word,all)=if let Some(left)=keyword(start,"replace"){
        let left=indent_only(left);
        if let Some(rest)=keyword(left,"all"){(rest,"with",true)}else{(left,"with",false)}
    }else if let Some(left)=keyword(start,"change"){(left,"to",false)}
    else{return Ok(None);};
    let left=operand_start(left);
    let pair=quoted_source(left)?.and_then(|(code,tail)|after_connector(tail,word).map(|right|(code,right)));
    let (before,right)=if let Some(pair)=pair{pair}
        else if left.starts_with(CODE_FENCE){return Err(format!("Expected {word} after the first code fence"));}
        else{
            let original=first_line(left);
            let low=original.to_ascii_lowercase();
            let marker=format!(" {word} ");
            let at=low.find(marker.as_str()).ok_or("Missing replacement text")?;
            (original[..at].trim(),&left[at+marker.len()..])
        };
    let right=operand_start(right);
    let quoted=quoted_source(right)?.filter(|(_,tail)|right.starts_with(CODE_FENCE)
        ||matches!(first_line(tail).trim(),""|"."));
    let (after,tail)=if let Some(pair)=quoted{pair}else{
        let raw=first_line(right);
        let value=raw.trim();
        let value=value.strip_suffix('.').unwrap_or(value).trim_end();
        if value.is_empty(){return Err("Missing replacement text; use empty quotes to delete a source span".into());}
        (value,&right[raw.len()..])
    };
    let suffix=first_line(tail);
    if !matches!(suffix.trim(),""|"."){return Err("Unexpected text after the replacement source".into());}
    let consumed=input.len()-tail.len()+suffix.len()+usize::from(tail.len()>suffix.len());
    Ok(Some(Replacement{before,after,all,consumed}))
}

fn operation(src:&str,file:&str,input:&str,cancel:&AtomicBool)->Result<(String,Value,usize),String>{
    if let Some(Replacement{before,after,all,consumed})=replacement(input)?{
        if before.is_empty()||before==after{return Err("Expected a nonempty, changed source span".into());}
        let n=src.matches(before).count();
        if n==0||(!all&&n!=1){return Err(format!("The requested source span has {n} matches"));}
        return Ok((src.replace(before,after),json!({"change":"replace","spans":n}),consumed));
    }
    let requirement=first_line(input);
    let consumed=requirement.len()+usize::from(input.len()>requirement.len());
    let python=file.to_ascii_lowercase().ends_with(".py");
    let line=requirement.trim();
    if python{
        if let Some((source,proof))=python_selection(src,line,cancel)?{return Ok((source,proof,consumed));}
    }
    let line=line.strip_suffix('.').unwrap_or(line);
    let low=line.to_ascii_lowercase();
    let line=if low.starts_with("please "){line[7..].trim_start()}else{line};
    let low=line.to_ascii_lowercase();
    if low.starts_with("rename "){
        let at=low.find(" to ").filter(|i|*i>7).ok_or("Specify the old and new names")?;
        let mut old=line[7..at].trim();
        let lower_name=old.to_ascii_lowercase();
        let declared_kind=["function","variable","method","class","identifier"].into_iter()
            .find(|kind|keyword(&lower_name,kind).is_some_and(|tail|!tail.trim_start().is_empty()));
        if let Some(kind)=declared_kind{old=old[kind.len()..].trim_start();}
        let old=unquote(old);let new=unquote(&line[at+4..]);
        if python{
            // A plain rename selects semantics, not an instruction to
            // replace every identically spelled token in the selected file.
            return match declared_kind{
                None|Some("function")=>{
                    let (revised,proof)=rename_callable::callable(src,old,new,cancel)?;
                    Ok((revised,proof,consumed))
                },
                Some("method")=>Err("A Python method rename requires verified class and receiver bindings; no rename was made".into()),
                _=>Err("This Python binding cannot yet be renamed safely. No rename was made; select an exact source span if you intend a text edit.".into()),
            };
        }
        let (new_src,n)=rename(src,old,new,python,cancel)?;
        return Ok((new_src,json!({"change":"rename","from":old,"to":new,"tokens":n}),consumed));
    }
    Err("No complete source transformation matches this requirement".into())
}
pub(super) fn edit(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let original=q["source"].as_str().ok_or("E_INPUT: project source")?;
    let file=q["filename"].as_str().ok_or("E_INPUT: source filename")?;
    let structured=q.get("sourceRepair");
    let requirements=q.get("requirements").map(|value|value.as_str().ok_or("E_INPUT: source requirements")).transpose()?;
    if structured.is_some()&&(requirements.is_some()||q.get("resolvedProjectSkill").is_some()){
        return Err("E_INPUT: choose exactly one typed source repair or textual edit request".into());
    }
    if structured.is_none()&&requirements.is_none(){return Err("E_INPUT: source requirements".into());}
    let base=asterion_store::persistence::hash(original.as_bytes());
    if q["baseRevision"]!=base{return Err("E_REVISION: project source changed".into());}
    let mut current=original.to_string();let mut operations=vec![];
    let repair=if let Some(evidence)=structured{
        examples::structured_repair(q,original,file,evidence,cancel)
    }else{
        let requirements=requirements.ok_or("E_INPUT: missing textual requirements")?;
        match examples::skill_request(original,file,requirements,cancel){
            Ok(Some(plan))=>{
                let Some(skill)=q.get("resolvedProjectSkill")else{
                    return Ok(json!({"state":"requires-skill","objectiveComplete":false,"baseRevision":base,"plan":plan}));
                };
                examples::reuse(original,file,&plan,skill,cancel).map(Some)
            },
            Ok(None)=>examples::repair(q,original,file,requirements,cancel),
            Err(error)=>Err(error),
        }
    };
    match repair{
        Ok(Some((_,mut proof))) if proof["repairEvidenceNeeded"].is_object()=>{
            let mut evidence=proof["repairEvidenceNeeded"].take();
            evidence["baseRevision"]=json!(base);
            let wider=evidence["returnArms"].as_array().is_some_and(|arms|
                arms.iter().any(|arm|arm["needsWiderFit"]==true));
            let detail=if wider{
                "Add fitting examples that leave an unused input for separate validation."
            }else{
                "Add separate validation examples inside the fitting bounds for each selected return."
            };
            return Ok(json!({"state":"unresolved","objectiveComplete":false,"codeExecuted":false,
                "baseRevision":base,"detail":detail,"repairEvidenceNeeded":evidence}));
        },
        Ok(Some((next,proof)))=>{operations.push(proof);current=next;},
        Ok(None)=>{},
        Err(detail)=>{checked(cancel)?;return Ok(json!({"state":"unresolved","objectiveComplete":false,
            "detail":detail,"baseRevision":base}));}
    }
    if operations.is_empty(){
        let mut remaining=requirements.ok_or("E_INVARIANT: structured repair produced no operation")?;
        let mut line_number=1;
        while !remaining.is_empty(){
            checked(cancel)?;
            let line=first_line(remaining);
            if line.trim().is_empty(){
                remaining=&remaining[line.len()+usize::from(remaining.len()>line.len())..];
                line_number+=1;
                continue;
            }
            match operation(&current,file,remaining,cancel){
                Ok((next,proof,used))=>{
                    operations.push(proof);current=next;
                    line_number+=remaining.as_bytes()[..used].iter().filter(|&&b|b==b'\n').count();
                    remaining=&remaining[used..];
                },
                Err(detail)=>return Ok(json!({"state":"unresolved","objectiveComplete":false,
                    "failedRequirement":line_number,"detail":detail,"baseRevision":base}))
            }
        }
    }
    checked(cancel)?;
    if current==original||current.trim().is_empty(){
        return Ok(json!({"state":"unresolved","objectiveComplete":false,"detail":"No source change"}));
    }
    let revision=asterion_store::persistence::hash(current.as_bytes());
    Ok(json!({"state":"edited","baseRevision":base,"revision":revision,"source":current,
        "changes":operations,"codeExecuted":false,"objectiveComplete":true}))
}
