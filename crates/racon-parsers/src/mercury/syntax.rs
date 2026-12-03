//! Structural parser for the SPN subset of the Mercury Scripting Language.
//!
//! The parser understands the whole *shape* of an MSL script — global
//! assignments, model blocks of any kind (`SPN`, `RBD`, `CTMC`, `EFM`, ...),
//! and the `main` block — but only extracts the SPN block's places and
//! transitions. Everything stochastic (delays, phase-type distributions,
//! `solve(...)`, metrics, guards) is kept as raw token slices and ignored by
//! the structural builder.

use std::collections::HashMap;

use racon_core::RaconError;

use super::lexer::{Tok, Token};

/// Numeric values of the script's global (top-level) assignments.
pub(crate) type Env = HashMap<String, f64>;

/// One `key = value` argument; `value` is kept unevaluated.
#[derive(Debug, Clone)]
pub(crate) struct Param {
    pub key: String,
    pub value: Vec<Token>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransKind {
    Timed,
    Immediate,
}

#[derive(Debug, Clone)]
pub(crate) struct PlaceDecl {
    pub name: String,
    pub params: Vec<Param>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct TransDecl {
    pub name: String,
    pub kind: TransKind,
    pub params: Vec<Param>,
    pub line: usize,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct SpnModel {
    /// The model's name (`SPN Name { … }`), when the header names it.
    pub name: Option<String>,
    pub places: Vec<PlaceDecl>,
    pub transitions: Vec<TransDecl>,
}

/// The parsed script: global numeric environment plus the single SPN model.
#[derive(Debug, Clone)]
pub(crate) struct Script {
    pub env: Env,
    pub spn: SpnModel,
}

pub(crate) fn err(line: usize, reason: impl Into<String>) -> RaconError {
    RaconError::ParseError {
        format: "mercury".into(),
        reason: reason.into(),
        line: Some(line),
        col: None,
    }
}

/// Render tokens back to text for error messages.
pub(crate) fn render(tokens: &[Token]) -> String {
    let parts: Vec<String> = tokens
        .iter()
        .map(|t| match &t.tok {
            Tok::Ident(s) | Tok::Sym(s) => s.clone(),
            Tok::Num(n) => n.to_string(),
            Tok::Str(s) => format!("\"{s}\""),
        })
        .collect();
    parts.join(" ")
}

fn is_open(t: &Token) -> bool {
    t.is_sym("(") || t.is_sym("[") || t.is_sym("{")
}

fn is_close(t: &Token) -> bool {
    t.is_sym(")") || t.is_sym("]") || t.is_sym("}")
}

fn is_body_keyword(t: &Token) -> bool {
    matches!(
        t.ident(),
        Some(
            "place" | "Place" | "timedTransition" | "TimedTransition" | "immediateTransition"
                | "ImmediateTransition" | "metric"
        )
    )
}

/// Index of the bracket closing the one at `open`, if balanced.
pub(crate) fn find_close(tokens: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, t) in tokens.iter().enumerate().skip(open) {
        if is_open(t) {
            depth += 1;
        } else if is_close(t) {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Split on a separator symbol that appears at bracket depth 0.
pub(crate) fn split_top_level<'a>(tokens: &'a [Token], sep: &str) -> Vec<&'a [Token]> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, t) in tokens.iter().enumerate() {
        if is_open(t) {
            depth += 1;
        } else if is_close(t) {
            depth -= 1;
        } else if depth == 0 && t.is_sym(sep) {
            parts.push(&tokens[start..i]);
            start = i + 1;
        }
    }
    parts.push(&tokens[start..]);
    parts
}

struct Cursor<'a> {
    toks: &'a [Token],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn peek(&self, offset: usize) -> Option<&'a Token> {
        self.toks.get(self.pos + offset)
    }

    fn last_line(&self) -> usize {
        self.toks.last().map_or(1, |t| t.line)
    }

    /// Skip one top-level item: up to a depth-0 `;`, or through a balanced
    /// `{ ... }` block, whichever closes first.
    fn skip_item(&mut self) {
        let mut depth = 0i32;
        while let Some(t) = self.peek(0) {
            self.pos += 1;
            if is_open(t) {
                depth += 1;
            } else if is_close(t) {
                depth -= 1;
                if depth <= 0 && t.is_sym("}") {
                    return;
                }
            } else if depth == 0 && t.is_sym(";") {
                return;
            }
        }
    }

    /// Take tokens up to a depth-0 `;` (consumed, excluded) or a depth-0 `}`
    /// / end of input (not consumed). A missing final `;` is tolerated.
    fn take_statement(&mut self) -> &'a [Token] {
        let start = self.pos;
        let mut depth = 0i32;
        while let Some(t) = self.peek(0) {
            if depth == 0 && t.is_sym(";") {
                self.pos += 1;
                return &self.toks[start..self.pos - 1];
            }
            if depth == 0 && t.is_sym("}") {
                break;
            }
            if is_open(t) {
                depth += 1;
            } else if is_close(t) {
                depth -= 1;
            }
            self.pos += 1;
        }
        &self.toks[start..self.pos]
    }
}

/// Parse a full MSL script and return its single SPN model.
///
/// # Errors
/// - no `SPN` block, or more than one;
/// - an unclosed SPN block, or an unsupported statement inside it;
/// - malformed place/transition declarations.
pub(crate) fn parse_script(tokens: &[Token]) -> Result<Script, RaconError> {
    let mut cur = Cursor { toks: tokens, pos: 0 };
    let mut env = Env::new();
    let mut spn: Option<(SpnModel, usize)> = None;

    while let Some(t) = cur.peek(0) {
        let is_assign = t.ident().is_some()
            && cur.peek(1).is_some_and(|n| n.is_sym("="));
        if is_assign {
            let stmt = cur.take_statement();
            assign(&mut env, stmt);
        } else if t.ident().is_some_and(|s| s.eq_ignore_ascii_case("spn")) {
            if let Some((_, first_line)) = &spn {
                return Err(err(
                    t.line,
                    format!(
                        "Multiple SPN blocks are not supported (first one at line {first_line})"
                    ),
                ));
            }
            let line = t.line;
            cur.pos += 1;
            spn = Some((parse_spn(&mut cur, &mut env)?, line));
        } else {
            // main { ... }, RBD/CTMC/EFM/... blocks, stray statements.
            cur.skip_item();
        }
    }

    let (spn, _) = spn.ok_or_else(|| err(cur.last_line(), "No SPN model block found"))?;
    Ok(Script { env, spn })
}

/// Record `name = expr` when the right-hand side is numeric; a non-numeric
/// reassignment (string, `solve(...)`, ...) shadows any earlier value.
fn assign(env: &mut Env, stmt: &[Token]) {
    let Some(name) = stmt.first().and_then(Token::ident) else {
        return;
    };
    match eval(&stmt[2..], env) {
        Some(v) => env.insert(name.to_string(), v),
        None => env.remove(name),
    };
}

/// Parse an SPN block. The cursor sits right after the `SPN` keyword.
///
/// Accepts `SPN Name { ... }` (MSL) and the legacy brace-less form
/// `SPN Model` followed by declarations up to `main` or end of input.
fn parse_spn(cur: &mut Cursor<'_>, env: &mut Env) -> Result<SpnModel, RaconError> {
    let mut name = None;
    while let Some(ident) = cur
        .peek(0)
        .filter(|t| !is_body_keyword(t))
        .and_then(Token::ident)
    {
        // `SPN Model Name {`: the last word of the header is the model's name.
        name = Some(ident.to_string());
        cur.pos += 1;
    }
    let braced = cur.peek(0).is_some_and(|t| t.is_sym("{"));
    let open_line = cur.peek(0).map_or(cur.last_line(), |t| t.line);
    if braced {
        cur.pos += 1;
    }

    let mut model = SpnModel { name, ..SpnModel::default() };
    loop {
        let Some(t) = cur.peek(0) else {
            if braced {
                return Err(err(open_line, "Unclosed SPN block: missing '}'"));
            }
            break;
        };
        if t.is_sym("}") {
            cur.pos += 1;
            if braced {
                break;
            }
            return Err(err(t.line, "Unexpected '}' in SPN model"));
        }
        if !braced && t.ident() == Some("main") {
            break;
        }
        if t.is_sym(";") {
            cur.pos += 1;
            continue;
        }
        let stmt = cur.take_statement();
        parse_spn_statement(stmt, env, &mut model)?;
    }
    Ok(model)
}

fn parse_spn_statement(
    stmt: &[Token],
    env: &mut Env,
    model: &mut SpnModel,
) -> Result<(), RaconError> {
    let head = &stmt[0];
    let line = head.line;
    let kind = match head.ident() {
        Some("place" | "Place") => None,
        Some("timedTransition" | "TimedTransition") => Some(TransKind::Timed),
        Some("immediateTransition" | "ImmediateTransition") => Some(TransKind::Immediate),
        Some("metric") => return Ok(()),
        Some(_) if stmt.get(1).is_some_and(|t| t.is_sym("=")) => {
            assign(env, stmt);
            return Ok(());
        }
        _ => {
            return Err(err(
                line,
                format!("Unsupported statement in SPN model: '{}'", render(stmt)),
            ))
        }
    };

    let name = stmt
        .get(1)
        .and_then(Token::ident)
        .ok_or_else(|| err(line, format!("Expected a name after '{}'", render(&stmt[..1]))))?
        .to_string();

    let params = match stmt.get(2) {
        // `place p;` is valid; a transition always needs its arc lists.
        None if kind.is_none() => Vec::new(),
        None => {
            return Err(err(
                line,
                format!("Transition '{name}' needs a parameter list '( inputs = [...], ... )'"),
            ))
        }
        Some(t) if t.is_sym("(") => {
            let close = find_close(stmt, 2)
                .ok_or_else(|| err(line, format!("Unbalanced parentheses in '{name}'")))?;
            if close + 1 != stmt.len() {
                return Err(err(
                    line,
                    format!("Unexpected tokens after '{name}(...)': '{}'", render(&stmt[close + 1..])),
                ));
            }
            parse_params(&stmt[3..close], line)?
        }
        Some(_) => {
            return Err(err(
                line,
                format!("Expected '(' or ';' after '{name}', found '{}'", render(&stmt[2..])),
            ))
        }
    };

    match kind {
        None => model.places.push(PlaceDecl { name, params, line }),
        Some(kind) => model.transitions.push(TransDecl { name, kind, params, line }),
    }
    Ok(())
}

fn parse_params(args: &[Token], line: usize) -> Result<Vec<Param>, RaconError> {
    let mut params = Vec::new();
    for arg in split_top_level(args, ",") {
        if arg.is_empty() {
            continue;
        }
        let key = arg[0].ident().filter(|_| arg.get(1).is_some_and(|t| t.is_sym("=")));
        let Some(key) = key else {
            return Err(err(
                line,
                format!("Expected 'key = value' argument, found '{}'", render(arg)),
            ));
        };
        params.push(Param {
            key: key.to_string(),
            value: arg[2..].to_vec(),
        });
    }
    Ok(params)
}

/// Evaluate a numeric expression (`+ - * / % ^`, unary minus, parentheses,
/// numbers and global variables). Returns `None` for anything else — strings,
/// function calls, phase-type tuples — which the caller treats as
/// "not a numeric constant".
pub(crate) fn eval(tokens: &[Token], env: &Env) -> Option<f64> {
    let mut p = Eval { toks: tokens, pos: 0, env };
    let v = p.sum()?;
    (p.pos == tokens.len() && v.is_finite()).then_some(v)
}

struct Eval<'a> {
    toks: &'a [Token],
    pos: usize,
    env: &'a Env,
}

impl Eval<'_> {
    fn eat(&mut self, sym: &str) -> bool {
        let hit = self.toks.get(self.pos).is_some_and(|t| t.is_sym(sym));
        if hit {
            self.pos += 1;
        }
        hit
    }

    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            if self.eat("+") {
                v += self.product()?;
            } else if self.eat("-") {
                v -= self.product()?;
            } else {
                return Some(v);
            }
        }
    }

    fn product(&mut self) -> Option<f64> {
        let mut v = self.unary()?;
        loop {
            if self.eat("*") {
                v *= self.unary()?;
            } else if self.eat("/") {
                v /= self.unary()?;
            } else if self.eat("%") {
                v %= self.unary()?;
            } else {
                return Some(v);
            }
        }
    }

    fn unary(&mut self) -> Option<f64> {
        if self.eat("-") {
            return Some(-self.unary()?);
        }
        if self.eat("+") {
            return self.unary();
        }
        let base = self.atom()?;
        if self.eat("^") {
            return Some(base.powf(self.unary()?));
        }
        Some(base)
    }

    fn atom(&mut self) -> Option<f64> {
        let t = self.toks.get(self.pos)?;
        self.pos += 1;
        match &t.tok {
            Tok::Num(n) => Some(*n),
            Tok::Ident(name) => self.env.get(name).copied(),
            Tok::Sym(s) if s == "(" => {
                let v = self.sum()?;
                self.eat(")").then_some(v)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::lexer::tokenize;
    use super::*;

    fn ev(src: &str, env: &Env) -> Option<f64> {
        eval(&tokenize(src).unwrap(), env)
    }

    #[test]
    fn evaluates_arithmetic_with_variables() {
        let env = Env::from([("k".to_string(), 5.0)]);
        assert_eq!(ev("2 * (k + 1) - 2^3", &env), Some(4.0));
        assert_eq!(ev("-k", &env), Some(-5.0));
        assert_eq!(ev("unknown", &env), None);
        assert_eq!(ev("solve(M, m)", &env), None);
        assert_eq!(ev("( type = \"Erlang\" )", &env), None);
        assert_eq!(ev("1 / 0", &env), None);
    }

    #[test]
    fn skips_non_spn_blocks_and_collects_globals() {
        let src = "a = 2; b = a * 3; s = \"x\";
            RBD R { block HW( MTTF = 1, MTTR = 2 ); top HW; metric m = mttf; }
            SPN Net { place p( tokens = b ); }
            main { a = 100; println(a); }";
        let script = parse_script(&tokenize(src).unwrap()).unwrap();
        assert_eq!(script.env.get("b"), Some(&6.0));
        assert_eq!(script.env.get("a"), Some(&2.0), "main must not rebind globals");
        assert!(!script.env.contains_key("s"));
        assert_eq!(script.spn.places.len(), 1);
    }

    #[test]
    fn rejects_two_spn_blocks_and_missing_spn() {
        let two = "SPN A { place p; } SPN B { place q; }";
        assert!(parse_script(&tokenize(two).unwrap()).is_err());
        assert!(parse_script(&tokenize("main { }").unwrap()).is_err());
    }
}
