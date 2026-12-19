//! разбираем и запускаем программы на F
#![warn(missing_docs)]

mod analyzer;
mod ast;
mod builtins;
mod lexer;
mod number;
mod optimizer;
mod parser;
mod runtime;
mod value;

pub use ast::Program;
pub use lexer::{Token, lex};
pub use parser::parse;
use std::fmt;

/// ошибка с указанием места в коде
#[derive(Debug, PartialEq)]
pub enum Error {
    /// попался незнакомый символ
    Lex(String),
    /// не получилось разобрать программу
    Parse(String),
    /// всё, что нашёл анализатор, по порядку
    Analysis(Vec<String>),
    /// что-то пошло не так при вычислении выражения
    Runtime(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Analysis(messages) => f.write_str(&messages.join("\n")),
            Self::Lex(s) | Self::Parse(s) | Self::Runtime(s) => f.write_str(s),
        }
    }
}
impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Position {
    line: usize,
    column: usize,
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}
impl Position {
    fn error(self, message: impl fmt::Display) -> Error {
        Error::Runtime(format!("{message} at {self}"))
    }
}
