use crate::Error;
use crate::analyzer::Analysis;
use crate::ast::{Expr, Node, Program};
use crate::builtins::arithmetic;
use crate::number::Number;

impl Program {
    /// Проверяет программу и возвращает упрощённое дерево либо ошибки анализа.
    pub fn optimize(&self) -> Result<Program, Error> {
        let analysis = Analysis::new(self)?;
        let nodes = self
            .0
            .iter()
            .map(|node| simplify(node, &analysis))
            .collect();
        Ok(Program(nodes))
    }
}

fn simplify(node: &Node, analysis: &Analysis) -> Node {
    let items = node.children();
    if items.is_empty() || node.head() == "quote" {
        return node.clone();
    }
    if analysis.conditions.contains(&node.pos) {
        let index = if matches!(items[1].expr, Expr::Boolean(true)) {
            2
        } else {
            3
        };
        let Some(branch) = items.get(index) else {
            return Node::new(node.pos, Expr::Null);
        };
        let mut result = simplify(branch, analysis);
        result.site = node.site;
        return result;
    }
    let mut children = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let mut child = simplify(item, analysis);
        // Иначе ((cond true quote plus) ...) может стать специальной формой.
        if index == 0 && node.head().is_empty() && !child.name().is_empty() {
            child = item.clone();
        }
        children.push(child);
    }
    if analysis.calls.contains(&node.pos)
        && arithmetic(node.head())
        && children.len() == 3
        && let Some(result) = fold(node, &children[1], &children[2])
    {
        return result;
    }
    Node::new(node.pos, Expr::List(children.into()))
}

fn numeric(node: &Node) -> bool {
    matches!(node.expr, Expr::Integer(_) | Expr::Real(_))
}

fn integer_zero(node: &Node) -> bool {
    matches!(&node.expr, Expr::Integer(text) if text.parse::<i64>() == Ok(0))
}

fn fold(call: &Node, a: &Node, b: &Node) -> Option<Node> {
    if numeric(a) && numeric(b) {
        // Ошибку оставляем до запуска, чтобы не потерять вывод до неё.
        let x = Number::literal(a).ok()?;
        let y = Number::literal(b).ok()?;
        let result = x.calculate(call.head(), y, call.pos).ok()?;
        return Some(Node::new(call.pos, result.expression()));
    }
    if call.head() != "plus" {
        return None;
    }
    let operand = if integer_zero(a) {
        b
    } else if integer_zero(b) {
        a
    } else {
        return None;
    };
    if matches!(operand.expr, Expr::CheckedNumber(_)) {
        return Some(operand.clone());
    }
    Some(Node::new(
        call.pos,
        Expr::CheckedNumber(Box::new(operand.clone())),
    ))
}

#[cfg(test)]
mod tests {
    use crate::parse;
    #[test]
    fn three_rules() {
        let program = parse("(cond true (times 3 4)) (plus 0 x)").unwrap();
        let before = program.to_string();
        let after = program.optimize().unwrap().to_string();
        assert_eq!(before, program.to_string());
        assert!(after.contains("Integer 12"));
        assert!(!after.contains("cond"));
        assert!(after.contains("CheckedNumber"));
    }
}
