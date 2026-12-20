//! Conservative rename for a selected Python module-level callable.
//! Lexical spans are edited, never attributed member names or shadowed locals.
use super::{binding,checked,AtomicBool,Value,json};
use std::ops::Range;

struct Token<'a>{
    text:&'a str,
    span:Range<usize>,
    logical:usize,
    indent:usize,
    first:bool,
    depth:usize,
}
fn white(ch:u8)->bool{matches!(ch,b' '|b'\t')}
fn word(ch:u8)->bool{ch.is_ascii_alphanumeric()||ch==b'_'}
fn quote(ch:u8)->bool{matches!(ch,b'\''|b'"')}
fn literal_end(bytes:&[u8],start:usize,cancel:&AtomicBool)->Result<usize,String>{
    let mark=bytes[start];
    let triple=bytes.get(start..start+3)==Some(&[mark;3][..]);
    let width=if triple{3}else{1};
    let mut at=start+width;
    while at<bytes.len(){
        checked(cancel)?;
        if bytes[at]==b'\\'{at=at.saturating_add(2);continue;}
        if bytes.get(at..at+width)==Some(&[mark;3][..width]){return Ok(at+width);}
        if !triple&&matches!(bytes[at],b'\r'|b'\n'){return Err("Expected a complete Python literal".into());}
        at+=1;
    }
    Err("Expected a complete Python literal".into())
}
fn lex<'a>(source:&'a str,cancel:&AtomicBool)->Result<Vec<Token<'a>>,String>{
    let bytes=source.as_bytes();let mut result=Vec::new();let mut matching=Vec::new();
    let mut at=0;let mut logical=0;let mut indent=0;let mut physical_leading=true;let mut first=true;
    while at<bytes.len(){
        checked(cancel)?;
        let ch=bytes[at];
        if white(ch){
            if physical_leading{
                indent=if ch==b'\t'{(indent/8+1)*8}else{indent+1};
            }
            at+=1;continue;
        }
        if ch==b'#'{
            at+=bytes[at..].iter().position(|&ch|matches!(ch,b'\r'|b'\n')).unwrap_or(bytes.len()-at);
            continue;
        }
        if matches!(ch,b'\r'|b'\n'){
            if matching.is_empty(){logical+=1;first=true;}
            at+=if ch==b'\r'&&bytes.get(at+1)==Some(&b'\n'){2}else{1};
            physical_leading=true;indent=0;continue;
        }
        if ch==b'\\'{
            if bytes.get(at+1)==Some(&b'\n'){at+=2;}
            else if bytes.get(at+1..at+3)==Some(&b"\r\n"[..]){at+=3;}
            else{return Err("Unsupported Python line continuation".into());}
            physical_leading=true;indent=0;continue;
        }
        let start=at;let depth=matching.len();physical_leading=false;
        if word(ch){
            at+=bytes[at..].iter().take_while(|&&ch|word(ch)).count();
            if bytes.get(at).is_some_and(|&ch|quote(ch)){
                match source[start..at].to_ascii_lowercase().as_str(){
                    "r"|"b"|"u"|"rb"|"br"=>at=literal_end(bytes,at,cancel)?,
                    "f"|"fr"|"rf"|"t"|"tr"|"rt"=>return Err("Cannot qualify references embedded in formatted or template strings".into()),
                    _=>{},
                }
            }
        }else if quote(ch){at=literal_end(bytes,at,cancel)?;}
        else if ch.is_ascii_graphic(){
            match ch{
                b'('=>matching.push(b')'),b'['=>matching.push(b']'),b'{'=>matching.push(b'}'),
                b')'|b']'|b'}' if matching.pop()!=Some(ch)=>return Err("Unbalanced Python delimiters".into()),
                _=>{},
            }
            at+=1;
        }else{return Err("Cannot establish Python identifier bindings outside the ASCII source profile".into());}
        result.push(Token{text:&source[start..at],span:start..at,logical,indent,first,depth});
        first=false;
    }
    if !matching.is_empty(){return Err("Unbalanced Python delimiters".into());}
    Ok(result)
}
fn definition<'a,'s>(tokens:&'a [Token<'s>],at:usize)->Option<&'a Token<'s>>{
    let def=tokens.get(at)?;
    if def.first{Some(def)}
    else{at.checked_sub(1).and_then(|i|tokens.get(i))
        .filter(|t|t.first&&t.logical==def.logical&&t.text=="async")}
}
fn shadow_regions(tokens:&[Token<'_>],old:&str,cancel:&AtomicBool)->Result<Vec<Range<usize>>,String>{
    let mut protected=Vec::new();
    for (at,t) in tokens.iter().enumerate(){
        checked(cancel)?;
        if t.text!="def"{continue;}
        let head=definition(tokens,at).ok_or("Unsupported Python function declaration")?;
        let open=at+2;
        if !tokens.get(open).is_some_and(|t|t.text=="("&&t.depth==0){return Err("Unsupported Python callable signature".into());}
        let mut slot=true;let mut shadow=None;let mut close=None;
        for (i,p) in tokens.iter().enumerate().skip(open+1).take_while(|(_,p)|p.logical==head.logical){
            checked(cancel)?;
            if p.depth!=1{continue;}
            if p.text==")"{close=Some(i);break;}
            if p.text==","{slot=true;continue;}
            if slot&&p.text!="*"{
                if p.text==old{shadow=Some(i);}
                slot=false;
            }
        }
        let close=close.ok_or("Missing Python callable signature boundary")?;
        let Some(formal)=shadow else{continue;};
        let after=tokens.iter().enumerate().skip(close+1).take_while(|(_,t)|t.logical==head.logical);
        let mut suite=None;
        for (i,t) in after{
            checked(cancel)?;
            if t.depth!=0{continue;}
            if t.text=="lambda"{return Err("Cannot qualify a lambda-shaped function annotation".into());}
            if t.text==":"{suite=Some(i+1);break;}
        }
        let start=suite.ok_or("Missing Python callable suite boundary")?;
        let first=tokens.get(start).ok_or("Missing callable body")?;
        let end=if first.logical==head.logical{
            tokens[start..].iter().position(|t|t.logical!=head.logical).map_or(tokens.len(),|i|start+i)
        }else{
            if first.indent<=head.indent{return Err("Missing indented callable body".into());}
            tokens[start..].iter().position(|t|t.first&&t.indent<=head.indent).map_or(tokens.len(),|i|start+i)
        };
        protected.push(formal..formal+1);
        protected.push(start..end);
    }
    protected.sort_by_key(|r|r.start);
    let mut joined:Vec<Range<usize>>=Vec::new();
    for range in protected{
        if let Some(last)=joined.last_mut().filter(|last|last.end>=range.start){last.end=last.end.max(range.end);}
        else{joined.push(range);}
    }
    Ok(joined)
}
fn is_protected(ranges:&[Range<usize>],at:usize)->bool{
    ranges.get(ranges.partition_point(|r|r.end<=at)).is_some_and(|r|r.contains(&at))
}
pub(super) fn callable(source:&str,old:&str,new:&str,cancel:&AtomicBool)->Result<(String,Value),String>{
    let mangled=|name:&str|name.starts_with("__")&&!name.ends_with("__");
    let soft=|name:&str|matches!(name,"match"|"case"|"type");
    if !binding(old)||!binding(new)||old==new||mangled(old)||mangled(new)||soft(old)||soft(new){
        return Err("Expected distinct ordinary function names".into());
    }
    let tokens=lex(source,cancel)?;
    let shadow=shadow_regions(&tokens,old,cancel)?;
    let mut declaration=None;let mut calls=0usize;let mut preserved_members=0usize;let mut preserved_shadows=0usize;
    let mut spans=Vec::new();
    for (i,t) in tokens.iter().enumerate(){
        checked(cancel)?;
        let next=tokens.get(i+1);
        let previous=i.checked_sub(1).and_then(|j|tokens.get(j));
        if matches!(t.text,"global"|"nonlocal"|"lambda"|"eval"|"exec"|"globals"|"locals"|"vars"|
            "getattr"|"setattr"|"delattr"|"__all__"|"__dict__"|"__builtins__"|"__getattr__"|
            "__getattribute__"|"__import__"|"breakpoint"|"currentframe"|"modules")||
            t.text=="import"&&next.is_some_and(|t|t.text=="*"){
            return Err("Cannot prove a module callable rename across reflective bindings".into());
        }
        let member=previous.is_some_and(|t|t.text==".");
        if t.text==new&&!member{return Err(format!("The new callable name {new} already occurs in a lexical binding context"));}
        if t.text!=old{continue;}
        if previous.is_some_and(|t|t.text=="def"){
            let head=i.checked_sub(1).and_then(|j|definition(&tokens,j)).ok_or("Unsupported callable declaration")?;
            if head.indent==0&&head.depth==0{
                if declaration.replace(i).is_some(){return Err("More than one module callable matches the requested name".into());}
                spans.push(t.span.clone());continue;
            }
        }
        if is_protected(&shadow,i){preserved_shadows+=1;continue;}
        if member{preserved_members+=1;continue;}
        if previous.is_some_and(|t|matches!(t.text,"def"|"class"))||!next.is_some_and(|t|t.text=="("&&t.logical==tokens[i].logical){
            return Err("An occurrence may be an unqualified binding, alias or indirect callable reference; no rename was made".into());
        }
        calls+=1;spans.push(t.span.clone());
    }
    if declaration.is_none(){return Err(format!("No unique module-level Python function named {old}"));}
    let mut revised=source.to_owned();
    for span in spans.iter().rev(){
        checked(cancel)?;
        if source.get(span.start..span.end)!=Some(old){return Err("E_INVARIANT: callable rename span changed".into());}
        revised.replace_range(span.start..span.end,new);
    }
    Ok((revised,json!({"change":"rename","from":old,"to":new,"tokens":spans.len(),
        "scope":"selected-module-direct-callable-bindings","declarations":1,"directCalls":calls,
        "preservedMemberTokens":preserved_members,"preservedShadowTokens":preserved_shadows,
        "crossFileReferencesChecked":false,"codeExecuted":false})))
}
