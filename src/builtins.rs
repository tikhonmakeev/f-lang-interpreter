use crate::ast::{Expr, Node};
use crate::number::Number;
use crate::value::Value;
use crate::{Error, Position};
use std::cmp::Ordering;

pub(crate) fn arity(name: &str) -> Option<usize> {
    match name {
        "head" | "tail" | "isint" | "isreal" | "isbool" | "isnull" | "isatom" | "islist"
        | "not" | "eval" => Some(1),
        "plus" | "minus" | "times" | "divide" | "equal" | "nonequal" | "less" | "lesseq"
        | "greater" | "greatereq" | "cons" | "and" | "or" | "xor" => Some(2),
        _ => None,
    }
}
pub(crate) fn arithmetic(name: &str) -> bool {
    matches!(name, "plus" | "minus" | "times" | "divide")
}

fn compare(op: &str, a: &Value, b: &Value, pos: Position) -> Result<bool, Error> {
    let order = match (a, b) {
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        (Value::Num(Number::Int(x)), Value::Num(Number::Int(y))) => x.cmp(y),
        (Value::Num(x), Value::Num(y)) => {
            let (left, right) = (x.real(), y.real());
            if left == right {
                Ordering::Equal
            } else {
                left.total_cmp(&right)
            }
        }
        _ => return Err(pos.error("Expected two numbers or two booleans")),
    };
    Ok(match op {
        "equal" => order.is_eq(),
        "nonequal" => order.is_ne(),
        "less" => order.is_lt(),
        "lesseq" => order.is_le(),
        "greater" => order.is_gt(),
        "greatereq" => order.is_ge(),
        _ => return Err(pos.error(format!("Unknown function {op}"))),
    })
}

// Через cons в цикле можно построить список глубже любого исходного выражения.
fn check_depth(node: &Node, remaining: usize) -> Result<(), Error> {
    if remaining == 0 {
        return Err(node.pos.error("List nesting limit exceeded"));
    }
    for child in node.children() {
        check_depth(child, remaining - 1)?;
    }
    Ok(())
}

// Арность уже проверена в месте вызова. eval нужен доступ к окружению.
pub(crate) fn apply(name: &str, args: &[Value], call: &Node) -> Result<Value, Error> {
    let first = call.children()[1].site;
    let a = &args[0];
    let result = match name {
        "isint" => Value::Bool(matches!(a, Value::Num(Number::Int(_)))),
        "isreal" => Value::Bool(matches!(a, Value::Num(Number::Real(_)))),
        "isbool" => Value::Bool(matches!(a, Value::Bool(_))),
        "isnull" => Value::Bool(matches!(a, Value::Null)),
        "isatom" => Value::Bool(matches!(a, Value::Atom(_))),
        "islist" => Value::Bool(matches!(a, Value::List(_))),
        "not" => Value::Bool(!a.boolean(first)?),
        "head" | "tail" => {
            let Some((head, tail)) = a.list(first)?.split_first() else {
                return Err(first.error(format!("{name} of empty list")));
            };
            if name == "head" {
                Value::quoted(head)?
            } else {
                Value::List(Node::new(call.pos, Expr::List(tail.into())))
            }
        }
        _ => {
            let second = call.children()[2].site;
            let b = &args[1];
            match name {
                "cons" => {
                    const MAX_LIST_DEPTH: usize = 160;
                    if let Value::List(list) = a {
                        check_depth(list, MAX_LIST_DEPTH)?;
                    }
                    let mut items = vec![a.data(first)];
                    items.extend_from_slice(b.list(second)?);
                    Value::List(Node::new(call.pos, Expr::List(items.into())))
                }
                "and" | "or" | "xor" => {
                    let x = a.boolean(first)?;
                    let y = b.boolean(second)?;
                    Value::Bool(match name {
                        "and" => x && y,
                        "or" => x || y,
                        _ => x ^ y,
                    })
                }
                op if arithmetic(op) => Value::Num(a.number(first)?.calculate(
                    op,
                    b.number(second)?,
                    call.pos,
                )?),
                _ => Value::Bool(compare(name, a, b, call.pos)?),
            }
        }
    };
    Ok(result)
}
