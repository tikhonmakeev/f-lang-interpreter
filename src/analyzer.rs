use crate::ast::{Expr, Node, Program};
use crate::builtins::{arithmetic, arity};
use crate::{Error, Position};
use std::collections::HashSet;

type Names = HashSet<String>;
// Такое имя не может встретиться в исходнике. После eval возможно любое присваивание.
const ANY: &str = "*";

#[derive(PartialEq, Clone, Copy)]
enum Exit {
    Next,
    Return,
    Break,
}

#[derive(Default)]
pub(crate) struct Analysis {
    // У каждого узла исходного дерева своя позиция начала токена.
    pub calls: HashSet<Position>,
    pub conditions: HashSet<Position>,
    future: Names,
    uses_eval: bool,
    errors: Vec<String>,
}

impl Program {
    /// Проверяет известные вызовы и возвращает все найденные ошибки.
    pub fn check(&self) -> Result<(), Error> {
        Analysis::new(self).map(|_| ())
    }
}

impl Analysis {
    pub fn new(program: &Program) -> Result<Self, Error> {
        let mut analysis = Self::default();
        for node in &program.0 {
            analysis.bindings(node);
        }
        if analysis.uses_eval {
            analysis.future.insert(ANY.into());
        }
        analysis.sequence(&program.0, &mut Names::new(), true);
        if analysis.errors.is_empty() {
            Ok(analysis)
        } else {
            Err(Error::Analysis(analysis.errors))
        }
    }

    fn bindings(&mut self, node: &Node) {
        if node.head() == "quote" {
            return;
        }
        if node.name() == "eval" {
            self.uses_eval = true;
        }
        let items = node.children();
        if matches!(node.head(), "func" | "setq") && items.len() > 1 {
            self.future.insert(items[1].name().into());
        }
        let params = match node.head() {
            "func" => items.get(2),
            "lambda" | "prog" => items.get(1),
            _ => None,
        };
        if let Some(params) = params {
            for param in params.children() {
                self.future.insert(param.name().into());
            }
        }
        for item in items {
            self.bindings(item);
        }
    }

    fn sequence(&mut self, nodes: &[Node], scope: &mut Names, diagnose: bool) -> Exit {
        for node in nodes {
            let exit = self.scan(node, scope, diagnose);
            if exit != Exit::Next {
                return exit;
            }
        }
        Exit::Next
    }

    fn scan(&mut self, node: &Node, scope: &mut Names, diagnose: bool) -> Exit {
        let items = node.children();
        if items.is_empty() {
            return Exit::Next;
        }
        let name = node.head();
        let args = &items[1..];
        match name {
            "quote" => {}
            "break" => {
                if args.is_empty() {
                    return Exit::Break;
                }
            }
            "return" => {
                if let [value] = args {
                    if self.scan(value, scope, diagnose) == Exit::Break {
                        return Exit::Break;
                    }
                    return Exit::Return;
                }
            }
            "setq" => {
                if let [id, value] = args {
                    let exit = self.scan(value, scope, diagnose);
                    if exit != Exit::Next {
                        return exit;
                    }
                    scope.insert(id.name().into());
                }
            }
            "func" | "lambda" | "prog" => {
                let index = if name == "func" { 2 } else { 1 };
                if items.len() <= index + 1 {
                    return Exit::Next;
                }
                let mut local = scope.clone();
                // К моменту вызова функции внешние имена могут измениться.
                if name != "prog" {
                    local.extend(self.future.iter().cloned());
                }
                if name == "func" {
                    scope.insert(items[1].name().into());
                }
                for param in items[index].children() {
                    local.insert(param.name().into());
                }
                let exit = self.sequence(&items[index + 1..], &mut local, diagnose);
                if name == "prog" && exit == Exit::Break {
                    return exit;
                }
            }
            "cond" => return self.condition(node, args, scope, diagnose),
            "while" => return self.scan_loop(args, scope, diagnose),
            _ => {
                let known = arity(name).is_some() && !scope.contains(name) && !scope.contains(ANY);
                let exit = self.sequence(items, scope, diagnose);
                if exit != Exit::Next {
                    return exit;
                }
                if known {
                    self.calls.insert(node.pos);
                    if diagnose {
                        self.check_call(node, args);
                    }
                }
                if name == "eval" || (!known && self.uses_eval) {
                    scope.insert(ANY.into());
                }
            }
        }
        Exit::Next
    }

    fn condition(&mut self, node: &Node, args: &[Node], scope: &mut Names, diagnose: bool) -> Exit {
        if !matches!(args.len(), 2 | 3) {
            return Exit::Next;
        }
        let exit = self.scan(&args[0], scope, diagnose);
        if exit != Exit::Next {
            return exit;
        }
        if let Expr::Boolean(test) = args[0].expr {
            self.conditions.insert(node.pos);
            let branch = if test { 1 } else { 2 };
            return match args.get(branch) {
                Some(selected) => self.scan(selected, scope, diagnose),
                None => Exit::Next,
            };
        }
        // Обе ветви возможны. Ошибку в одной из них пока выдавать рано.
        let mut then_scope = scope.clone();
        let yes = self.scan(&args[1], &mut then_scope, false);
        let no = self.sequence(&args[2..], scope, false);
        scope.extend(then_scope);
        if yes == no { yes } else { Exit::Next }
    }

    fn scan_loop(&mut self, args: &[Node], scope: &mut Names, diagnose: bool) -> Exit {
        let [test, body] = args else {
            return Exit::Next;
        };
        if matches!(test.expr, Expr::Boolean(false)) {
            return Exit::Next;
        }
        scope.extend(self.future.iter().cloned());
        match self.scan(test, scope, diagnose) {
            Exit::Break => return Exit::Next,
            Exit::Return => return Exit::Return,
            Exit::Next => {}
        }
        let always = matches!(test.expr, Expr::Boolean(true));
        let exit = self.scan(body, scope, diagnose && always);
        if always && exit == Exit::Return {
            exit
        } else {
            Exit::Next
        }
    }

    fn check_call(&mut self, node: &Node, args: &[Node]) {
        let name = node.head();
        if let Some(count) = arity(name)
            && count != args.len()
        {
            self.errors.push(node.arity_error(count));
        }
        if arithmetic(name) {
            for arg in args {
                if matches!(arg.expr, Expr::Boolean(_) | Expr::Null) {
                    self.errors
                        .push(format!("{name} expects a number at {}", arg.pos));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::parse;
    #[test]
    fn known_calls() {
        let errors = parse("42\n(plus 1)\n(plus true 2)")
            .unwrap()
            .check()
            .unwrap_err();
        assert_eq!(
            errors.to_string(),
            "plus expects 2 arguments, got 1 at 2:1\nplus expects a number at 3:7"
        );
        for code in [
            "(setq plus not) (plus true)",
            "(eval '(setq plus not)) (plus true)",
        ] {
            assert!(parse(code).unwrap().check().is_ok());
        }
    }
}
