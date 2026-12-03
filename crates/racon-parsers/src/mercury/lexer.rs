//! Tokenizer for the Mercury Scripting Language (MSL).
//!
//! Produces a flat token stream with 1-based line numbers. Comments
//! (`// ...` and `/* ... */`) are discarded. Characters that carry no
//! structural meaning for the SPN subset become single-character symbols,
//! so unknown syntax degrades into tokens instead of lexing failures.

use racon_core::RaconError;

/// A lexical token kind.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tok {
    Ident(String),
    Num(f64),
    Str(String),
    /// Punctuation or operator (`(`, `..`, `->`, `>=`, ...).
    Sym(String),
}

/// A token together with the line it starts on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Token {
    pub tok: Tok,
    pub line: usize,
}

impl Token {
    pub fn is_sym(&self, s: &str) -> bool {
        matches!(&self.tok, Tok::Sym(x) if x == s)
    }

    pub fn ident(&self) -> Option<&str> {
        match &self.tok {
            Tok::Ident(s) => Some(s),
            _ => None,
        }
    }
}

const TWO_CHAR_SYMS: [&str; 8] = ["..", "->", "==", "!=", ">=", "<=", "&&", "||"];

fn lex_err(line: usize, reason: String) -> RaconError {
    RaconError::ParseError {
        format: "mercury".into(),
        reason,
        line: Some(line),
        col: None,
    }
}

/// Split MSL source text into tokens.
///
/// # Errors
/// Returns `RaconError::ParseError` for unterminated strings, unterminated
/// block comments, or malformed numeric literals.
pub(crate) fn tokenize(input: &str) -> Result<Vec<Token>, RaconError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;

    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();

        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let start_line = line;
            i += 2;
            loop {
                match (chars.get(i), chars.get(i + 1)) {
                    (Some('*'), Some('/')) => {
                        i += 2;
                        break;
                    }
                    (Some(ch), _) => {
                        if *ch == '\n' {
                            line += 1;
                        }
                        i += 1;
                    }
                    (None, _) => {
                        return Err(lex_err(start_line, "Unterminated block comment".into()))
                    }
                }
            }
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            tokens.push(Token { tok: Tok::Ident(text), line });
        } else if c.is_ascii_digit()
            || (c == '.' && next.is_some_and(|n| n.is_ascii_digit()))
        {
            let (value, end) = lex_number(&chars, i, line)?;
            tokens.push(Token { tok: Tok::Num(value), line });
            i = end;
        } else if c == '"' {
            let start_line = line;
            let mut text = String::new();
            i += 1;
            loop {
                match chars.get(i) {
                    Some('"') => {
                        i += 1;
                        break;
                    }
                    Some('\\') if i + 1 < chars.len() => {
                        text.push(chars[i + 1]);
                        i += 2;
                    }
                    Some(ch) => {
                        if *ch == '\n' {
                            line += 1;
                        }
                        text.push(*ch);
                        i += 1;
                    }
                    None => return Err(lex_err(start_line, "Unterminated string literal".into())),
                }
            }
            tokens.push(Token { tok: Tok::Str(text), line: start_line });
        } else {
            let pair: String = [c, next.unwrap_or('\0')].iter().collect();
            if TWO_CHAR_SYMS.contains(&pair.as_str()) {
                tokens.push(Token { tok: Tok::Sym(pair), line });
                i += 2;
            } else {
                tokens.push(Token { tok: Tok::Sym(c.to_string()), line });
                i += 1;
            }
        }
    }
    Ok(tokens)
}

/// Lex `123`, `1.5`, `.5`, `2e-3`. A `..` right after digits is the concat
/// operator, not a decimal point.
fn lex_number(chars: &[char], start: usize, line: usize) -> Result<(f64, usize), RaconError> {
    let mut i = start;
    let digits = |i: &mut usize| {
        while *i < chars.len() && chars[*i].is_ascii_digit() {
            *i += 1;
        }
    };
    digits(&mut i);
    if chars.get(i) == Some(&'.') && chars.get(i + 1) != Some(&'.') {
        i += 1;
        digits(&mut i);
    }
    if matches!(chars.get(i), Some('e') | Some('E')) {
        let mut j = i + 1;
        if matches!(chars.get(j), Some('+') | Some('-')) {
            j += 1;
        }
        if chars.get(j).is_some_and(|c| c.is_ascii_digit()) {
            i = j;
            digits(&mut i);
        }
    }
    let text: String = chars[start..i].iter().collect();
    text.parse::<f64>()
        .map(|v| (v, i))
        .map_err(|_| lex_err(line, format!("Malformed number '{text}'")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Tok> {
        tokenize(src).unwrap().into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn lexes_numbers_strings_and_comments() {
        let toks = kinds("k = 2.5e1; // c\n/* x\n y */ s = \"a\\\"b\" .. 1;");
        assert_eq!(toks[2], Tok::Num(25.0));
        assert!(toks.contains(&Tok::Str("a\"b".into())));
        assert!(toks.contains(&Tok::Sym("..".into())));
        assert!(!toks.iter().any(|t| matches!(t, Tok::Ident(s) if s == "c" || s == "x")));
    }

    #[test]
    fn tracks_lines_across_block_comments() {
        let toks = tokenize("a\n/*\n\n*/ b").unwrap();
        assert_eq!(toks[1].line, 4);
    }

    #[test]
    fn rejects_unterminated_string() {
        assert!(tokenize("x = \"abc").is_err());
    }
}
