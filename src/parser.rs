use crate::Error;
use crate::ast::{Expr, Identifier, Node, Program};
use crate::lexer::{Kind, Token, lex};

const MAX_NESTING: usize = 128;

/// Строит дерево. Возвращает первую ошибку лексики или синтаксиса.
///
/// ```
/// assert_eq!(f28::parse("()")?.to_string(), "Program\n  List @1:1\n");
/// # Ok::<(), f28::Error>(())
/// ```
pub fn parse(source: &str) -> Result<Program, Error> {
    let tokens = lex(source)?;
    let mut parser = Parser {
        tokens: &tokens,
        index: 0,
    };
    let mut nodes = Vec::new();
    while parser.current().kind != Kind::Eof {
        nodes.push(parser.element(0)?);
    }
    if nodes.is_empty() {
        return Err(parser.error("Expected an element, found end of file"));
    }
    Ok(Program(nodes))
}

struct Parser<'a> {
    tokens: &'a [Token],
    index: usize,
}

impl Parser<'_> {
    // lex всегда добавляет EOF, и парсер не шагает за него.
    fn current(&self) -> &Token {
        &self.tokens[self.index]
    }
    fn error(&self, message: &str) -> Error {
        Error::Parse(format!("{message} at {}", self.current().pos))
    }
    fn element(&mut self, depth: usize) -> Result<Node, Error> {
        if depth >= MAX_NESTING && matches!(self.current().kind, Kind::Quote | Kind::LParen) {
            return Err(self.error("Nesting limit exceeded"));
        }
        let token = &self.tokens[self.index];
        let pos = token.pos;
        self.index += 1;
        let expr = match token.kind {
            Kind::Identifier => Expr::Atom(Identifier::from_token(token.text.clone())),
            Kind::Boolean => Expr::Boolean(token.text == "true"),
            Kind::Integer => Expr::Integer(token.text.clone()),
            Kind::Real => Expr::Real(token.text.clone()),
            Kind::Null => Expr::Null,
            Kind::LParen => {
                let mut children = Vec::new();
                while self.current().kind != Kind::RParen {
                    if self.current().kind == Kind::Eof {
                        return Err(self.error(&format!("Expected ')' for '(' at {pos}")));
                    }
                    children.push(self.element(depth + 1)?);
                }
                self.index += 1;
                Expr::List(children.into())
            }
            Kind::Quote => {
                if matches!(self.current().kind, Kind::Eof | Kind::RParen) {
                    return Err(self.error(&format!("Expected an element after quote at {pos}")));
                }
                Expr::Quote(Box::new(self.element(depth + 1)?))
            }
            Kind::RParen => return Err(Error::Parse(format!("Unexpected ')' at {pos}"))),
            Kind::Eof => {
                return Err(Error::Parse(format!(
                    "Expected an element, found end of file at {pos}"
                )));
            }
        };
        Ok(Node::new(pos, expr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lists_and_quotes() {
        let tree = parse("'(()) 3").unwrap();
        assert_eq!(tree.0.len(), 2);
        assert!(tree.to_string().contains("      List @1:3"));
        assert!(parse("(')").is_err());
        assert!(parse(")").is_err());
    }
}
