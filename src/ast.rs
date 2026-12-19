use crate::Position;
use std::{fmt, rc::Rc};

#[derive(Clone, Debug, Hash, Eq, PartialEq)]
pub(crate) struct Identifier(String);

impl Identifier {
    pub(crate) fn from_token(text: String) -> Self {
        Self(text)
    }
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// программа хотя бы с одним выражением, при выводе видны дерево и позиции
#[derive(Debug)]
pub struct Program(pub(crate) Vec<Node>);

#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub pos: Position,
    // даже если от cond осталась одна ветка, ошибку показываем на месте всего аргумента
    pub site: Position,
    pub expr: Expr,
}

#[derive(Clone, Debug)]
pub(crate) enum Expr {
    Atom(Identifier),
    Integer(String),
    Real(String),
    Boolean(bool),
    Null,
    List(Rc<[Node]>),
    Quote(Box<Node>),
    CheckedNumber(Box<Node>),
    Stored(crate::value::Callable),
}

impl Node {
    pub fn new(pos: Position, expr: Expr) -> Self {
        Self {
            pos,
            site: pos,
            expr,
        }
    }
    pub fn name(&self) -> &str {
        match &self.expr {
            Expr::Atom(id) => id.as_str(),
            _ => "",
        }
    }
    pub fn children(&self) -> &[Node] {
        match &self.expr {
            Expr::List(items) => items,
            _ => &[],
        }
    }
    pub fn head(&self) -> &str {
        self.children().first().map_or("", Node::name)
    }
    pub fn arity_error(&self, expected: usize) -> String {
        let name = if self.head().is_empty() {
            "Function"
        } else {
            self.head()
        };
        let suffix = if expected == 1 { "" } else { "s" };
        let actual = self.children().len() - 1;
        format!(
            "{name} expects {expected} argument{suffix}, got {actual} at {}",
            self.pos
        )
    }

    fn print(&self, f: &mut fmt::Formatter<'_>, depth: usize) -> fmt::Result {
        let label = match &self.expr {
            Expr::Atom(id) => format!("Atom {}", id.as_str()),
            Expr::Integer(n) => format!("Integer {n}"),
            Expr::Real(n) => format!("Real {n}"),
            Expr::Boolean(b) => format!("Boolean {b}"),
            Expr::Stored(_) => "<function>".into(),
            Expr::Null => "Null".into(),
            Expr::List(_) => "List".into(),
            Expr::Quote(_) => "Quote".into(),
            Expr::CheckedNumber(_) => "CheckedNumber".into(),
        };
        writeln!(f, "{}{label} @{}", "  ".repeat(depth), self.pos)?;
        if let Expr::Quote(child) | Expr::CheckedNumber(child) = &self.expr {
            child.print(f, depth + 1)?;
        }
        for item in self.children() {
            item.print(f, depth + 1)?;
        }
        Ok(())
    }
}
impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Program")?;
        for node in &self.0 {
            node.print(f, 1)?;
        }
        Ok(())
    }
}
