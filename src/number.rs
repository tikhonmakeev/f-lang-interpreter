use crate::ast::{Expr, Node};
use crate::{Error, Position};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Number {
    Int(i64),
    Real(f64),
}

impl Number {
    pub fn literal(node: &Node) -> Result<Self, Error> {
        let value = match &node.expr {
            Expr::Integer(s) => s.parse().ok().map(Self::Int),
            Expr::Real(s) => s
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite())
                .map(Self::Real),
            _ => return Err(node.pos.error("Expected a number")),
        };
        value.ok_or_else(|| node.pos.error("Number out of range"))
    }

    pub fn real(self) -> f64 {
        match self {
            Self::Int(n) => n as f64,
            Self::Real(n) => n,
        }
    }

    pub fn text(self) -> String {
        match self {
            Self::Int(n) => n.to_string(),
            Self::Real(n) if n == 0.0 || (0.001..1e7).contains(&n.abs()) => format!("{n:?}"),
            Self::Real(n) => {
                let text = format!("{n:E}");
                if !text.contains('.') {
                    text.replace('E', ".0E")
                } else {
                    text
                }
            }
        }
    }

    pub fn expression(self) -> Expr {
        match self {
            Self::Int(_) => Expr::Integer(self.text()),
            Self::Real(_) => Expr::Real(self.text()),
        }
    }

    pub fn calculate(self, op: &str, other: Self, pos: Position) -> Result<Self, Error> {
        if op == "divide" && other.real() == 0.0 {
            return Err(pos.error("Division by zero"));
        }
        if let (Self::Int(a), Self::Int(b)) = (self, other) {
            let result = match op {
                "plus" => a.checked_add(b),
                "minus" => a.checked_sub(b),
                "times" => a.checked_mul(b),
                // Остаток MIN % -1 тоже переполняется.
                "divide" => match a.checked_rem(b) {
                    Some(0) => a.checked_div(b),
                    Some(_) => return Ok(Self::Real(self.real() / other.real())),
                    None => None,
                },
                _ => None,
            };
            return result
                .map(Self::Int)
                .ok_or_else(|| pos.error("Integer overflow"));
        }
        let a = self.real();
        let b = other.real();
        let result = match op {
            "plus" => a + b,
            "minus" => a - b,
            "times" => a * b,
            "divide" => a / b,
            _ => return Err(pos.error("Unknown arithmetic operation")),
        };
        if !result.is_finite() {
            return Err(pos.error("Real overflow"));
        }
        Ok(Self::Real(result))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Number::*;
    #[test]
    fn division() {
        let pos = Position { line: 1, column: 1 };
        assert_eq!(Int(3).calculate("divide", Int(2), pos), Ok(Real(1.5)));
        assert_eq!(Int(4).calculate("divide", Int(2), pos), Ok(Int(2)));
        assert!(Int(i64::MIN).calculate("divide", Int(-1), pos).is_err());
        assert!(Int(3).calculate("divide", Real(-0.0), pos).is_err());
        assert!(Real(f64::MAX).calculate("times", Int(2), pos).is_err());
    }
    #[test]
    fn literal_range() {
        let tree = crate::parse("9223372036854775808").unwrap();
        assert_eq!(
            Number::literal(&tree.0[0]).unwrap_err().to_string(),
            "Number out of range at 1:1"
        );
    }
}
