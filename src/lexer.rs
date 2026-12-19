use crate::{Error, Position};
use std::fmt;
use unicode_general_category::{GeneralCategory, get_general_category};

#[derive(Debug, PartialEq, Clone, Copy)]
pub(crate) enum Kind {
    LParen,
    RParen,
    Quote,
    Identifier,
    Integer,
    Real,
    Boolean,
    Null,
    Eof,
}

/// Токен с позицией и исходным написанием. Display выдаёт строку режима lex.
#[derive(Debug)]
pub struct Token {
    pub(crate) kind: Kind,
    pub(crate) text: String,
    pub(crate) pos: Position,
}
impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = format!("{:?}", self.kind).to_uppercase();
        write!(f, "{} {label} {}", self.pos, self.text)
    }
}

fn letter(c: char) -> bool {
    use GeneralCategory::*;
    matches!(
        get_general_category(c),
        UppercaseLetter | LowercaseLetter | TitlecaseLetter | ModifierLetter | OtherLetter
    )
}

/// Разбивает текст на токены до EOF. При неизвестном символе сообщает его позицию.
///
/// Именно символы определяют столбец, включая буквы за пределами BMP.
/// ```
/// let tokens = f28::lex("𐐀2")?;
/// assert_eq!(tokens[1].to_string(), "1:3 EOF ");
/// # Ok::<(), f28::Error>(())
/// ```
pub fn lex(source: &str) -> Result<Vec<Token>, Error> {
    let chars: Vec<char> = source
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .collect();
    let mut tokens = Vec::new();
    let mut line = 1;
    let mut line_start = 0;
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        let pos = Position {
            line,
            column: i - line_start + 1,
        };
        let c = chars[i];
        i += 1;
        let kind = match c {
            '\n' => {
                line += 1;
                line_start = i;
                continue;
            }
            // Как Character.isWhitespace в Java, включая разделители и неразрывные пробелы.
            '\u{1c}'..='\u{1f}' => continue,
            '\u{85}' | '\u{a0}' | '\u{2007}' | '\u{202f}' => {
                return Err(Error::Lex(format!("Unexpected character '{c}' at {pos}")));
            }
            c if c.is_whitespace() => continue,
            '/' if chars.get(i) == Some(&'/') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            '(' => Kind::LParen,
            ')' => Kind::RParen,
            '\'' => Kind::Quote,
            c if letter(c) => {
                while i < chars.len() && (letter(chars[i]) || chars[i].is_ascii_digit()) {
                    i += 1;
                }
                Kind::Identifier
            }
            c if c.is_ascii_digit()
                || (matches!(c, '+' | '-') && chars.get(i).is_some_and(char::is_ascii_digit)) =>
            {
                while chars.get(i).is_some_and(char::is_ascii_digit) {
                    i += 1;
                }
                if chars.get(i) == Some(&'.') && chars.get(i + 1).is_some_and(char::is_ascii_digit)
                {
                    i += 1;
                    while chars.get(i).is_some_and(char::is_ascii_digit) {
                        i += 1;
                    }
                    Kind::Real
                } else {
                    Kind::Integer
                }
            }
            _ => return Err(Error::Lex(format!("Unexpected character '{c}' at {pos}"))),
        };
        let text: String = chars[start..i].iter().collect();
        let kind = match text.as_str() {
            "true" | "false" => Kind::Boolean,
            "null" => Kind::Null,
            _ => kind,
        };
        tokens.push(Token { kind, text, pos });
    }
    tokens.push(Token {
        kind: Kind::Eof,
        text: String::new(),
        pos: Position {
            line,
            column: i - line_start + 1,
        },
    });
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn positions() {
        let tokens = lex("// comment\r\n(plus счёт2 -1.5)\n'x true false null truex +4").unwrap();
        assert_eq!(
            tokens.iter().map(Token::to_string).collect::<Vec<_>>(),
            [
                "2:1 LPAREN (",
                "2:2 IDENTIFIER plus",
                "2:7 IDENTIFIER счёт2",
                "2:13 REAL -1.5",
                "2:17 RPAREN )",
                "3:1 QUOTE '",
                "3:2 IDENTIFIER x",
                "3:4 BOOLEAN true",
                "3:9 BOOLEAN false",
                "3:15 NULL null",
                "3:20 IDENTIFIER truex",
                "3:26 INTEGER +4",
                "3:28 EOF "
            ]
        );
    }
    #[test]
    fn unicode() {
        let tokens = lex("𐐀x𐐁2 // конец\r𐐂").unwrap();
        assert_eq!(
            tokens.iter().map(Token::to_string).collect::<Vec<_>>(),
            ["1:1 IDENTIFIER 𐐀x𐐁2", "2:1 IDENTIFIER 𐐂", "2:2 EOF "]
        );
        assert_eq!(
            lex("𐐀 🐈").unwrap_err().to_string(),
            "Unexpected character '🐈' at 1:3"
        );
        assert!(lex("x_2").is_err());
    }
}
