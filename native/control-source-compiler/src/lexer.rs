//! Exact shared lexical source positions, including Unicode byte boundaries.
use std::sync::atomic::{AtomicBool,Ordering};
fn cancelled(cancel:&AtomicBool)->Result<(),String>{
    if cancel.load(Ordering::Relaxed){Err("E_CANCELLED: native computation interrupted".into())}
    else {Ok(())}
}
#[derive(Clone, Debug)]
pub struct Token {
    pub word: String,
    pub line: usize,
    pub byte: usize,
    pub end: usize,
    pub identifier: bool,
}
pub fn tokens(source: &str, language: &str, cancel: &AtomicBool) -> Result<Vec<Token>, String> {
    let c = source.char_indices().collect::<Vec<_>>();
    let mut i = 0;
    let mut line = 1;
    let mut out = Vec::new();
    while i < c.len() {
        if i % 4096 == 0 {
            cancelled(cancel)?;
        }
        let (byte, ch) = c[i];
        if ch.is_whitespace() {
            if ch == '\n' {
                line += 1
            }
            i += 1;
            continue;
        }
        if (ch == '/' && c.get(i + 1).is_some_and(|x| x.1 == '/'))
            || (ch == '#' && language == "python")
        {
            while i < c.len() && c[i].1 != '\n' {
                i += 1
            }
            continue;
        }
        if ch == '/' && c.get(i + 1).is_some_and(|x| x.1 == '*') {
            let mut depth = 1;
            i += 2;
            while i < c.len() && depth > 0 {
                if c[i].1 == '\n' {
                    line += 1
                }
                if c[i].1 == '/' && c.get(i + 1).is_some_and(|x| x.1 == '*') && matches!(language,"rust"|"kotlin") {
                    depth += 1;
                    i += 2
                } else if c[i].1 == '*' && c.get(i + 1).is_some_and(|x| x.1 == '/') {
                    depth -= 1;
                    i += 2
                } else {
                    i += 1
                }
            }
            if depth != 0 {
                return Err(format!("E_SOURCE: unterminated comment near byte {byte}"));
            }
            continue;
        }
        if language == "rust" && (ch == 'r' || ch == 'b') {
            let mut j = i + 1;
            if ch == 'b' && c.get(j).is_some_and(|x| x.1 == 'r') {
                j += 1
            }
            let hash_begin = j;
            while c.get(j).is_some_and(|x| x.1 == '#') {
                j += 1
            }
            if c.get(j).is_some_and(|x| x.1 == '"') && (ch == 'r' || j > i + 1) {
                let hashes = j - hash_begin;
                let start_line = line;
                i = j + 1;
                let mut closed = false;
                while i < c.len() {
                    if c[i].1 == '\n' {
                        line += 1
                    }
                    if c[i].1 == '"'
                        && (0..hashes).all(|n| c.get(i + 1 + n).is_some_and(|x| x.1 == '#'))
                    {
                        i += 1 + hashes;
                        closed = true;
                        break;
                    }
                    i += 1;
                }
                if !closed {
                    return Err(format!(
                        "E_SOURCE: unterminated raw literal at line {start_line}"
                    ));
                }
                out.push(Token {
                    word: "<literal>".into(),
                    line: start_line,
                    byte,
                    end: c.get(i).map_or(source.len(), |x| x.0),
                    identifier: false,
                });
                continue;
            }
        }
        // A Groovy regex/slashy value following the match operator is
        // opaque static source; brackets inside it are not code scopes.
        if language=="groovy"&&ch=='/'&&out.last().is_some_and(|token:&Token|token.word=="~"){
            let start_line=line;i+=1;let mut closed=false;
            while i<c.len(){if c[i].1=='\n'{line+=1;}if c[i].1=='\\'{i+=2;continue;}if c[i].1=='/'{i+=1;closed=true;break;}i+=1;}
            if !closed{return Err(format!("E_SOURCE: unterminated Groovy regex at line {start_line}"));}
            out.push(Token{word:"<literal>".into(),line:start_line,byte,end:c.get(i).map_or(source.len(),|x|x.0),identifier:false});continue;
        }
        // A Rust lifetime must not be interpreted as a character literal.
        let lifetime = language == "rust"
            && ch == '\''
            && c.get(i + 1)
                .is_some_and(|x| x.1.is_alphabetic() || x.1 == '_')
            && !c.get(i + 2).is_some_and(|x| x.1 == '\'');
        if (ch == '\'' || ch == '"' || ch == '`') && !lifetime {
            let start_line = line;
            let quote = ch;
            let triple = matches!(language, "python" | "java" | "kotlin" | "groovy")
                && c.get(i + 1).is_some_and(|x| x.1 == quote)
                && c.get(i + 2).is_some_and(|x| x.1 == quote);
            i += if triple { 3 } else { 1 };
            let mut closed = false;
            while i < c.len() {
                if c[i].1 == '\n' {
                    line += 1
                }
                if c[i].1 == '\\' && !(language=="kotlin"&&triple) {
                    i += 2;
                    continue;
                }
                if c[i].1 == quote
                    && (!triple
                        || (c.get(i + 1).is_some_and(|x| x.1 == quote)
                            && c.get(i + 2).is_some_and(|x| x.1 == quote)))
                {
                    i += if triple { 3 } else { 1 };
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err(format!(
                    "E_SOURCE: unterminated literal at line {start_line}"
                ));
            }
            out.push(Token {
                word: "<literal>".into(),
                line: start_line,
                byte,
                end: c.get(i).map_or(source.len(), |x| x.0),
                identifier: false,
            });
            continue;
        }
        if ch.is_alphabetic() || ch == '_' || ch == '$' {
            let begin = i;
            i += 1;
            while i < c.len() && (c[i].1.is_alphanumeric() || c[i].1 == '_' || c[i].1 == '$') {
                i += 1
            }
            let end = c.get(i).map_or(source.len(), |x| x.0);
            out.push(Token {
                word: source[c[begin].0..end].into(),
                line,
                byte,
                end,
                identifier: true,
            });
            continue;
        }
        out.push(Token {
            word: ch.to_string(),
            line,
            byte,
            end: byte + ch.len_utf8(),
            identifier: false,
        });
        i += 1;
    }
    Ok(out)
}
