// SPDX-License-Identifier: Apache-2.0
//! Parser for the single-file Nirmal prototype.
use crate::{lex, Kind, Token};
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Ty {
    I32,
    Bool,
    Unit,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Expr {
    Int(i64),
    Bool(bool),
    Name(String),
    Call(String, Vec<Expr>),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
}
#[derive(Debug, PartialEq, Eq)]
pub enum Stmt {
    Bind(bool, String, Option<Ty>, Expr),
    Assign(String, Expr),
    Return(Option<Expr>),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Break,
    Continue,
    Eval(Expr),
}
#[derive(Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub result: Ty,
    pub body: Vec<Stmt>,
}
struct Parser {
    t: Vec<Token>,
    pos: usize,
    end: usize,
}
impl Parser {
    fn peek(&self) -> Option<&Kind> {
        self.t.get(self.pos).map(|t| &t.kind)
    }
    fn at(&self, s: &str) -> bool {
        matches!(self.peek(),Some(Kind::Word(x)|Kind::Symbol(x)) if x==s)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.at(s) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn err(&self, s: &str) -> String {
        format!(
            "{} at byte {}",
            s,
            self.t.get(self.pos).map_or(self.end, |t| t.start)
        )
    }
    fn need(&mut self, s: &str) -> Result<(), String> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.err(&format!("expected {s}")))
        }
    }
    fn name(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(Kind::Word(w))
                if !matches!(
                    w.as_str(),
                    "ਕੰਮ" | "ਰੱਖ"
                        | "ਬਦਲ"
                        | "ਜੇ"
                        | "ਨਹੀਂਤਾਂ"
                        | "ਜਦਤੱਕ"
                        | "ਵਾਪਸ"
                        | "ਰੋਕ"
                        | "ਜਾਰੀ"
                        | "ਸੱਚ"
                        | "ਝੂਠ"
                        | "ਪੂਰਨ੩੨"
                        | "ਪੂਰਨ32"
                        | "ਤਰਕ"
                        | "ਖਾਲੀ"
                ) =>
            {
                let w = w.clone();
                self.pos += 1;
                Ok(w)
            }
            _ => Err(self.err("expected identifier")),
        }
    }
    fn ty(&mut self) -> Result<Ty, String> {
        if self.eat("ਪੂਰਨ੩੨") || self.eat("ਪੂਰਨ32") {
            Ok(Ty::I32)
        } else if self.eat("ਤਰਕ") {
            Ok(Ty::Bool)
        } else if self.eat("ਖਾਲੀ") {
            Ok(Ty::Unit)
        } else {
            Err(self.err("unsupported type"))
        }
    }
    fn function(&mut self) -> Result<Function, String> {
        self.need("ਕੰਮ")?;
        let name = self.name()?;
        self.need("(")?;
        let mut params = Vec::new();
        if !self.at(")") {
            loop {
                let n = self.name()?;
                self.need(":")?;
                params.push((n, self.ty()?));
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.need(")")?;
        let result = if self.eat("->") { self.ty()? } else { Ty::Unit };
        let body = self.block(0)?;
        Ok(Function {
            name,
            params,
            result,
            body,
        })
    }
    fn block(&mut self, depth: usize) -> Result<Vec<Stmt>, String> {
        if depth > 64 {
            return Err(self.err("block nesting limit"));
        }
        self.need("{")?;
        let mut b = Vec::new();
        while !self.eat("}") {
            if self.peek().is_none() {
                return Err(self.err("unterminated block"));
            }
            b.push(self.stmt(depth)?);
        }
        Ok(b)
    }
    fn stmt(&mut self, d: usize) -> Result<Stmt, String> {
        let mutable = self.eat("ਬਦਲ");
        if mutable || self.eat("ਰੱਖ") {
            let n = self.name()?;
            let ty = if self.eat(":") {
                Some(self.ty()?)
            } else {
                None
            };
            self.need("=")?;
            let e = self.expr(0, 0)?;
            self.need(";")?;
            return Ok(Stmt::Bind(mutable, n, ty, e));
        }
        if self.eat("ਵਾਪਸ") {
            let e = if self.at(";") {
                None
            } else {
                Some(self.expr(0, 0)?)
            };
            self.need(";")?;
            return Ok(Stmt::Return(e));
        }
        if self.eat("ਜੇ") {
            let e = self.expr(0, 0)?;
            let a = self.block(d + 1)?;
            let b = if self.eat("ਨਹੀਂਤਾਂ") {
                self.block(d + 1)?
            } else {
                Vec::new()
            };
            return Ok(Stmt::If(e, a, b));
        }
        if self.eat("ਜਦਤੱਕ") {
            let e = self.expr(0, 0)?;
            return Ok(Stmt::While(e, self.block(d + 1)?));
        }
        if self.eat("ਰੋਕ") {
            self.need(";")?;
            return Ok(Stmt::Break);
        }
        if self.eat("ਜਾਰੀ") {
            self.need(";")?;
            return Ok(Stmt::Continue);
        }
        if matches!(self.peek(), Some(Kind::Word(_)))
            && matches!(self.t.get(self.pos+1).map(|t|&t.kind),Some(Kind::Symbol(s)) if s=="=")
        {
            let n = self.name()?;
            self.need("=")?;
            let e = self.expr(0, 0)?;
            self.need(";")?;
            return Ok(Stmt::Assign(n, e));
        }
        let e = self.expr(0, 0)?;
        self.need(";")?;
        Ok(Stmt::Eval(e))
    }
    fn expr(&mut self, min: u8, d: usize) -> Result<Expr, String> {
        self.expression(min, d).map(|(expr, _)| expr)
    }
    // Limit both parser recursion and the height of the resulting tree.
    // Left-associative chains inside parentheses compound the two depths.
    fn expression(&mut self, min: u8, d: usize) -> Result<(Expr, usize), String> {
        if d > 64 {
            return Err(self.err("expression nesting limit"));
        }
        let mut height = 0;
        let mut lhs = if self.eat("-") {
            let (arg, h) = self.expression(7, d + 1)?;
            height = h + 1;
            Expr::Unary("-".into(), Box::new(arg))
        } else if self.eat("!") {
            let (arg, h) = self.expression(7, d + 1)?;
            height = h + 1;
            Expr::Unary("!".into(), Box::new(arg))
        } else if self.eat("(") {
            let (e, h) = self.expression(0, d + 1)?;
            height = h;
            self.need(")")?;
            e
        } else if self.eat("ਸੱਚ") {
            Expr::Bool(true)
        } else if self.eat("ਝੂਠ") {
            Expr::Bool(false)
        } else if let Some(Kind::Number(n)) = self.peek() {
            let n = *n;
            self.pos += 1;
            Expr::Int(n)
        } else {
            let n = self.name()?;
            if self.eat("(") {
                let mut a = Vec::new();
                if !self.at(")") {
                    loop {
                        let (arg, h) = self.expression(0, d + 1)?;
                        height = height.max(h + 1);
                        a.push(arg);
                        if !self.eat(",") {
                            break;
                        }
                    }
                }
                self.need(")")?;
                Expr::Call(n, a)
            } else {
                Expr::Name(n)
            }
        };
        let mut compared = false;
        if height > 64 {
            return Err(self.err("expression height limit"));
        }
        while let Some(Kind::Symbol(s)) = self.peek() {
            let p = match s.as_str() {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" => 3,
                "<" | "<=" | ">" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                _ => break,
            };
            let op = s.clone();
            if p < min {
                break;
            }
            if p == 4 {
                if compared {
                    return Err(self.err("chained comparison"));
                }
                compared = true
            }
            self.pos += 1;
            let (rhs, h) = self.expression(p + 1, d + 1)?;
            height = height.max(h) + 1;
            if height > 64 {
                return Err(self.err("expression height limit"));
            }
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok((lhs, height))
    }
}
pub fn parse(source: &str) -> Result<Vec<Function>, String> {
    let mut p = Parser {
        t: lex(source)?,
        pos: 0,
        end: source.len(),
    };
    let mut f = Vec::new();
    while p.peek().is_some() {
        f.push(p.function()?)
    }
    Ok(f)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn depth_limits() {
        let chain = " + 1".repeat(40);
        for e in [
            format!("(1{chain}){chain}"),
            format!("{}1{}", "(".repeat(65), ")".repeat(65)),
            format!("{}1", "-".repeat(65)),
        ] {
            assert!(parse(&format!("ਕੰਮ f() {{ {e}; }}"))
                .unwrap_err()
                .contains("limit"));
        }
        let nested = format!("ਕੰਮ f() {{ {} {} }}", "ਜੇ ਸੱਚ {".repeat(65), "}".repeat(65));
        assert!(parse(&nested).unwrap_err().contains("limit"));
    }
    #[test]
    fn addition() {
        let f = parse("ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ32) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }").unwrap();
        assert_eq!(f[0].params.len(), 2);
        assert!(f[0].params.iter().all(|(_, t)| *t == Ty::I32));
        assert_eq!(f[0].result, Ty::I32);
    }
    #[test]
    fn precedence() {
        let f = parse("ਕੰਮ f(){ ਵਾਪਸ 2 + 3 * 4; }").unwrap();
        let product = Expr::Binary("*".into(), Box::new(Expr::Int(3)), Box::new(Expr::Int(4)));
        let sum = Expr::Binary("+".into(), Box::new(Expr::Int(2)), Box::new(product));
        assert_eq!(f[0].body[0], Stmt::Return(Some(sum)));
    }
    #[test]
    fn loops() {
        assert!(parse("ਕੰਮ f(){ ਬਦਲ ਗਿਣਤੀ = 1; ਜਦਤੱਕ ਗਿਣਤੀ < 5 { ਗਿਣਤੀ = ਗਿਣਤੀ + 1; } }").is_ok());
    }
    #[test]
    fn conditions() {
        assert!(parse("ਕੰਮ f(){ ਜੇ ਸੱਚ { ਵਾਪਸ; } ਨਹੀਂਤਾਂ { ਵਾਪਸ; } }").is_ok());
    }
    #[test]
    fn calls() {
        assert!(parse("ਕੰਮ f(){ ਰੱਖ x = g(20, 22); }").is_ok());
    }
    #[test]
    fn missing_semicolon() {
        assert!(parse("ਕੰਮ f(){ ਵਾਪਸ 1 }").is_err());
    }
    #[test]
    fn missing_brace() {
        assert!(parse("ਕੰਮ f(){").is_err());
    }
    #[test]
    fn bad_type() {
        assert!(parse("ਕੰਮ f(x: bad){}").is_err());
    }
    #[test]
    fn chained() {
        assert!(parse("ਕੰਮ f(){ ਵਾਪਸ 1 < 2 < 3; }").is_err());
    }
    #[test]
    fn reserved() {
        assert!(parse("ਕੰਮ ਜੇ(){}").is_err());
    }
}
