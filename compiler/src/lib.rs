// SPDX-License-Identifier: Apache-2.0
// Initial restricted lexer: decimal integers and Gurmukhi identifiers.
#[derive(Debug, PartialEq, Eq)]
pub enum Kind { Word(String), Number(i64), Symbol(String) }
#[derive(Debug, PartialEq, Eq)]
pub struct Token { pub kind: Kind, pub start: usize, pub end: usize }
fn digit(c: char) -> Option<(u32,bool)> {
    if c.is_ascii_digit() { Some((c as u32 - 48,false)) }
    else if ('੦'..='੯').contains(&c) { Some((c as u32 - 0xA66,true)) }
    else { None }
}
fn start(c:char)->bool { c=='_' || c.is_ascii_alphabetic() || (( '\u{0a05}'..='\u{0a39}').contains(&c) || ('\u{0a59}'..='\u{0a5e}').contains(&c) || ('\u{0a72}'..='\u{0a74}').contains(&c)) && c.is_alphabetic() }
fn cont(c:char)->bool { start(c) || digit(c).is_some() || matches!(c,'\u{0a01}'..='\u{0a03}'|'\u{0a3c}'|'\u{0a3e}'..='\u{0a42}'|'\u{0a47}'..='\u{0a48}'|'\u{0a4b}'..='\u{0a4d}'|'\u{0a70}'..='\u{0a71}') }
pub fn lex(s:&str)->Result<Vec<Token>,String> {
    let mut it=s.char_indices().peekable(); let mut out=Vec::new();
    while let Some((i,c))=it.next() {
        if c.is_ascii_whitespace(){continue}
        let mut end=i+c.len_utf8();
        if c=='/' && it.peek().is_some_and(|&(_,x)|x=='/') {
            while let Some((_,x))=it.next(){if x=='\n'{break}} continue
        }
        let kind=if let Some((d,script))=digit(c){
            let mut n=i64::from(d);
            while let Some(&(j,x))=it.peek(){
                if let Some((v,b))=digit(x){
                    if b!=script{return Err(format!("mixed numeral scripts at {j}"))}
                    n=n.checked_mul(10).and_then(|n|n.checked_add(i64::from(v))).ok_or_else(||format!("literal too large at {i}"))?;
                    it.next();end=j+x.len_utf8();
                }else{if cont(x){return Err(format!("unsupported numeric suffix at {j}"))}break}
            }
            Kind::Number(n)
        }else if start(c){
            while let Some(&(j,x))=it.peek(){if !cont(x){break}it.next();end=j+x.len_utf8();}
            Kind::Word(s[i..end].to_owned())
        }else if "(){}[]:;,+-*/%=!<>|&".contains(c){
            if let Some(&(j,x))=it.peek(){
                if matches!((c,x),('-','>')|('=','=')|('!','=')|('<','=')|('>','=')|('&','&')|('|','|')|(':',':')){
                    it.next();end=j+x.len_utf8();
                }
            }
            Kind::Symbol(s[i..end].to_owned())
        }else{return Err(format!("unsupported character at byte {i}"))};
        out.push(Token{kind,start:i,end});
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn punjabi(){let t=lex("ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨)").unwrap();assert_eq!(t[0].kind,Kind::Word("ਕੰਮ".into()));assert_eq!(t[6].kind,Kind::Symbol(")".into()));}
    #[test] fn digits(){assert_eq!(lex("42 ੪੨").unwrap().iter().map(|t| &t.kind).collect::<Vec<_>>(),vec![&Kind::Number(42),&Kind::Number(42)]);}
    #[test] fn mixed(){assert!(lex("4੨").is_err());}
    #[test] fn invisible(){assert!(lex("ਕੰਮ\u{200b}").is_err());}
    #[test] fn operators(){assert_eq!(lex("-> <= &&").unwrap().len(),3);}
    #[test] fn overflow(){assert!(lex("999999999999999999999999").is_err());}
    #[test] fn spans(){let t=lex("ਕੰਮ 42").unwrap();assert_eq!(&"ਕੰਮ 42"[t[0].start..t[0].end],"ਕੰਮ");}
    #[test] fn comments(){assert_eq!(lex("// ignored\n42").unwrap().len(),1);}
}

pub mod parser;
