use crate::ast::{Expr, Identifier, Node};
use crate::number::Number;
use crate::{Error, Position};
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
pub(crate) struct EnvId(pub usize);

#[derive(Debug)]
pub(crate) struct Function {
    pub params: Vec<Identifier>,
    pub body: Node,
    pub env: EnvId,
}

#[derive(Clone, Debug)]
pub(crate) enum Callable {
    Builtin(Identifier),
    User(Rc<Function>),
}

#[derive(Clone, Debug)]
pub(crate) enum Value {
    Num(Number),
    Bool(bool),
    Null,
    Atom(Node),
    List(Node),
    Function(Callable),
}

impl Value {
    pub fn quoted(node: &Node) -> Result<Self, Error> {
        let value = match &node.expr {
            Expr::Integer(_) | Expr::Real(_) => Self::Num(Number::literal(node)?),
            Expr::Boolean(b) => Self::Bool(*b),
            Expr::Null => Self::Null,
            Expr::Atom(_) => Self::Atom(node.clone()),
            Expr::List(_) => Self::List(node.clone()),
            Expr::Quote(child) => {
                let quote = Node::new(node.pos, Expr::Atom(Identifier::from_token("quote".into())));
                Self::List(Node::new(
                    node.pos,
                    Expr::List(vec![quote, *child.clone()].into()),
                ))
            }
            Expr::Stored(f) => Self::Function(f.clone()),
            Expr::CheckedNumber(_) => return Err(node.pos.error("Invalid data")),
        };
        Ok(value)
    }

    // cons может положить в список даже уже созданную функцию.
    pub fn data(&self, pos: Position) -> Node {
        let expr = match self {
            Self::Num(n) => n.expression(),
            Self::Bool(b) => Expr::Boolean(*b),
            Self::Null => Expr::Null,
            Self::Atom(node) | Self::List(node) => return node.clone(),
            Self::Function(f) => Expr::Stored(f.clone()),
        };
        Node::new(pos, expr)
    }

    pub fn number(&self, pos: Position) -> Result<Number, Error> {
        match self {
            Self::Num(n) => Ok(*n),
            _ => Err(pos.error("Expected a number")),
        }
    }
    pub fn boolean(&self, pos: Position) -> Result<bool, Error> {
        match self {
            Self::Bool(b) => Ok(*b),
            _ => Err(pos.error("Expected a boolean")),
        }
    }
    pub fn list(&self, pos: Position) -> Result<&[Node], Error> {
        match self {
            Self::List(node) => Ok(node.children()),
            _ => Err(pos.error("Expected a list")),
        }
    }
    pub fn display(&self) -> Result<String, Error> {
        Ok(match self {
            Self::Num(n) => n.text(),
            Self::Bool(b) => b.to_string(),
            Self::Null => "null".into(),
            Self::Atom(node) => node.name().into(),
            Self::Function(_) => "<function>".into(),
            Self::List(node) => {
                let mut words = Vec::new();
                for child in node.children() {
                    words.push(Self::quoted(child)?.display()?);
                }
                format!("({})", words.join(" "))
            }
        })
    }
}
