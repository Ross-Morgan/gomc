use std::collections::HashMap;

#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum Token {
    KwConst,
    KwVar,
    KwFn,
    KwWhen,
    KwIf,
    KwReturn,

    // Single char
    KwEq,
    KwPlus,
    KwMinus,
    KwCaret,
    KwStar,
    KwSlash,
    KwLParen,
    KwRParen,
    KwLBrace,
    KwRBrace,
    KwLBracket,
    KwRBracket,
    KwLGuillemet,
    KwRGuillemet,
    KwComma,
    KwSemicolon,
    KwExclamation,
    KwQuestionMark,
    KwDot,
    KwWhitespace,
    KwNewline,

    KwNumber(String),
    KwString(String),
    KwType,
    KwTrue,
    KwFalse,
    KwMaybe,
    KwAsync,
    KwAwait,
    KwNext,
    KwPrevious,
    KwClass,
    KwNew,
    KwUse,
    KwDelete,
    KwExport,
    KwTo,
    KwUndefined,
    KwIdent(String),
    KwSeconds,
}

fn parse(input: String) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            ' ' => {
                chars.next();
                tokens.push(Token::KwWhitespace);
            }
            '\t' => {
                chars.next();
                tokens.push(Token::KwWhitespace);
                tokens.push(Token::KwWhitespace);
                tokens.push(Token::KwWhitespace);
                tokens.push(Token::KwWhitespace);
            }
            '\n' => {
                chars.next();
                tokens.push(Token::KwNewline);
            }
            '0'..='9' => {
                let mut number = String::new();
                while let Some(&digit) = chars.peek() {
                    if digit.is_digit(10) {
                        number.push(digit);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::KwNumber(number));
            }
            '.' => {
                chars.next();
                tokens.push(Token::KwDot);
            }
            '+' => {
                chars.next();
                tokens.push(Token::KwPlus);
            }
            '-' => {
                chars.next();
                tokens.push(Token::KwMinus);
            }
            '^' => {
                chars.next();
                tokens.push(Token::KwCaret);
            }
            '*' => {
                chars.next();
                tokens.push(Token::KwStar);
            }
            '/' => {
                chars.next();
                tokens.push(Token::KwSlash);
            }
            '(' => {
                chars.next();
                tokens.push(Token::KwLParen);
            }
            ')' => {
                chars.next();
                tokens.push(Token::KwRParen);
            }
            '{' => {
                chars.next();
                tokens.push(Token::KwLBrace);
            }
            '}' => {
                chars.next();
                tokens.push(Token::KwRBrace);
            }
            '[' => {
                chars.next();
                tokens.push(Token::KwLBracket);
            }
            ']' => {
                chars.next();
                tokens.push(Token::KwRBracket);
            }
            ',' => {
                chars.next();
                tokens.push(Token::KwComma);
            }
            ';' => {
                chars.next();
                tokens.push(Token::KwSemicolon);
            }
            '!' => {
                chars.next();
                tokens.push(Token::KwExclamation);
            }
            '?' => {
                chars.next();
                tokens.push(Token::KwQuestionMark);
            }
            '<' => {
                chars.next();
                tokens.push(Token::KwLGuillemet);
            }
            '>' => {
                chars.next();
                tokens.push(Token::KwRGuillemet);
            }
            '\'' | '"' => {
                tokens.push(parse_string(&mut chars));
            }
            _ => {
                tokens.extend(parse_keyword(&mut chars));
            }
        }
    }

    tokens
}

/// As far as I can tell, strings can be declared with:
/// - Only single quotes in any quantity. i.e. '...', ''...'', '''...'''.
/// - Only double quotes in any quantity. i.e. "...", ""..."", """...""".
/// - Double quotes then single quotes, each in any quantity. i.e. "'...'", "''...''", "'''...'''", "'...'", "''...''", "'''...'''"
///
/// I haven't a damn clue what Lu(ke) intended, but I'd be silly to expect more from a satirical language.
///
/// [GoM](https://github.com/TodePond/GulfOfMexico) is the best, simply perfect, it's the greatest language, no one has ever made a better language. Make programming great again.
pub fn parse_string(chars: &mut std::iter::Peekable<std::str::Chars>) -> Token {
    let mut string = String::new();

    let mut opening_double_quotes = 0;
    let mut opening_single_quotes = 0;
    let mut escaped = false;

    while let Some(&'"') = chars.peek() {
        opening_double_quotes += 1;
        chars.next();
    }

    while let Some(&'\'') = chars.peek() {
        opening_single_quotes += 1;
        chars.next();
    }

    while let Some(&c) = chars.peek()
        && (!"\"'".contains(c) || escaped)
    {
        string.push(c);

        if c == '\\' {
            escaped = true;
        } else if "\"'".contains(c) {
            escaped = false;
        }

        chars.next();
    }

    // FIX: The following doesn't error as of current if the closing quotes aren't present, in fact I haven't even created an error type yet.

    while let Some(&'\'') = chars.peek()
        && opening_single_quotes > 0
    {
        opening_single_quotes -= 1;
        chars.next();
    }

    while let Some(&'"') = chars.peek()
        && opening_double_quotes > 0
    {
        opening_double_quotes -= 1;
        chars.next();
    }

    Token::KwString(string)
}

pub fn parse_keyword(chars: &mut std::iter::Peekable<std::str::Chars>) -> Vec<Token> {
    // Current plan is to list all keywords with map to relevant token, then consume characters and remove non-matching elements until one or none remains
    let mut keywords = HashMap::from([
        ("const".into(), Token::KwConst),
        ("var".into(), Token::KwVar),
        (""),
    ]);

    for subsequence in unique_ordered_subsequences("function") {
        keywords.insert(subsequence, Token::KwFn);
    }

    vec![]
}

fn unique_ordered_subsequences(s: &str) -> std::collections::BTreeSet<String> {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let mut out = BTreeSet::new();

    for mask in 1usize..(1usize << n) {
        let mut sub = String::new();

        for i in 0..n {
            if (mask & (1 << i)) != 0 {
                sub.push(chars[i]);
            }
        }

        out.insert(sub);
    }

    out
}
