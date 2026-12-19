use crate::Error;
use crate::ast::{Expr, Identifier, Node, Program};
use crate::builtins;
use crate::number::Number;
use crate::value::{Callable, EnvId, Function, Value};
use std::collections::HashMap;
use std::rc::Rc;

const MAX_DEPTH: usize = 96;

enum Flow {
    Value(Value),
    Return(Value),
    Break,
}
type Eval = Result<Flow, Error>;

impl Flow {
    fn catch_return(self) -> Self {
        match self {
            Self::Return(value) => Self::Value(value),
            other => other,
        }
    }
}

#[derive(Default)]
struct Environment {
    names: HashMap<Identifier, Value>,
    parent: Option<EnvId>,
}

struct Runtime {
    scopes: Vec<Environment>,
}

fn identifier(node: &Node) -> Result<&Identifier, Error> {
    match &node.expr {
        Expr::Atom(id) => Ok(id),
        _ => Err(node.pos.error("Expected a name")),
    }
}

fn names(node: &Node) -> Result<Vec<Identifier>, Error> {
    let Expr::List(items) = &node.expr else {
        return Err(node.pos.error("Expected a list of names"));
    };
    let mut result = Vec::new();
    for item in items.iter() {
        let name = identifier(item)?;
        if result.contains(name) {
            return Err(item.pos.error(format!("Duplicate name {}", name.as_str())));
        }
        result.push(name.clone());
    }
    Ok(result)
}

fn check_arity(node: &Node, count: usize) -> Result<(), Error> {
    if node.children().len() != count + 1 {
        return Err(Error::Runtime(node.arity_error(count)));
    }
    Ok(())
}

impl Program {
    /// выполняем дерево как есть и сразу отдаём каждый результат в `output`
    /// так что если дальше будет ошибка, прошлые результаты уже у нас
    ///
    /// ```
    /// let mut lines = Vec::new();
    /// f28::parse("(plus 2 3)")?.optimize()?.run(|line| lines.push(line))?;
    /// assert_eq!(lines, ["5"]);
    /// # Ok::<(), f28::Error>(())
    /// ```
    pub fn run(&self, mut output: impl FnMut(String)) -> Result<(), Error> {
        let mut runtime = Runtime {
            scopes: vec![Environment::default()],
        };
        for node in &self.0 {
            match runtime.eval(node, EnvId(0), 0)? {
                Flow::Value(value) => output(value.display()?),
                Flow::Return(value) => {
                    output(value.display()?);
                    break;
                }
                Flow::Break => break,
            }
        }
        Ok(())
    }
}

impl Runtime {
    fn local(&mut self, parent: EnvId, names: HashMap<Identifier, Value>) -> EnvId {
        let id = EnvId(self.scopes.len());
        self.scopes.push(Environment {
            parent: Some(parent),
            names,
        });
        id
    }

    fn lookup(&self, name: &Identifier, env: EnvId) -> Option<Value> {
        let mut current = Some(env);
        while let Some(id) = current {
            let scope = &self.scopes[id.0];
            if let Some(value) = scope.names.get(name) {
                return Some(value.clone());
            }
            current = scope.parent;
        }
        builtins::arity(name.as_str()).map(|_| Value::Function(Callable::Builtin(name.clone())))
    }

    fn eval(&mut self, node: &Node, env: EnvId, depth: usize) -> Eval {
        if depth >= MAX_DEPTH {
            return Err(node.pos.error("Recursion limit exceeded"));
        }
        let value = match &node.expr {
            Expr::Atom(name) => self
                .lookup(name, env)
                .ok_or_else(|| node.pos.error(format!("Unknown name {}", name.as_str())))?,
            Expr::Quote(child) => Value::quoted(child)?,
            Expr::List(items) if !items.is_empty() => return self.form(node, env, depth + 1),
            Expr::CheckedNumber(operand) => {
                let flow = self.eval(operand, env, depth + 1)?;
                let Flow::Value(value) = flow else {
                    return Ok(flow);
                };
                match value.number(operand.site)? {
                    Number::Real(0.0) => Value::Num(Number::Real(0.0)),
                    _ => value,
                }
            }
            _ => Value::quoted(node)?,
        };
        Ok(Flow::Value(value))
    }

    fn form(&mut self, node: &Node, env: EnvId, depth: usize) -> Eval {
        let args = &node.children()[1..];
        match node.head() {
            "quote" => {
                check_arity(node, 1)?;
                Ok(Flow::Value(Value::quoted(&args[0])?))
            }
            "setq" => {
                check_arity(node, 2)?;
                let name = identifier(&args[0])?;
                let flow = self.eval(&args[1], env, depth)?;
                if let Flow::Value(value) = &flow {
                    self.scopes[env.0].names.insert(name.clone(), value.clone());
                }
                Ok(flow)
            }
            "lambda" | "func" => self.function(node, env),
            "prog" => self.program_block(node, env, depth),
            "cond" => {
                if !matches!(args.len(), 2 | 3) {
                    return Err(node.pos.error("cond expects 2 or 3 arguments"));
                }
                let test = self.eval(&args[0], env, depth)?;
                let Flow::Value(value) = test else {
                    return Ok(test);
                };
                if value.boolean(args[0].site)? {
                    self.eval(&args[1], env, depth)
                } else if args.len() == 3 {
                    self.eval(&args[2], env, depth)
                } else {
                    Ok(Flow::Value(Value::Null))
                }
            }
            "while" => {
                check_arity(node, 2)?;
                self.while_loop(&args[0], &args[1], env, depth)
            }
            "return" => {
                check_arity(node, 1)?;
                match self.eval(&args[0], env, depth)? {
                    Flow::Value(value) => Ok(Flow::Return(value)),
                    flow => Ok(flow),
                }
            }
            "break" => {
                check_arity(node, 0)?;
                Ok(Flow::Break)
            }
            _ => self.call(node, env, depth),
        }
    }

    fn function(&mut self, node: &Node, env: EnvId) -> Eval {
        let items = node.children();
        let (name, params, body) = if node.head() == "func" {
            check_arity(node, 3)?;
            (Some(identifier(&items[1])?), &items[2], &items[3])
        } else {
            check_arity(node, 2)?;
            (None, &items[1], &items[2])
        };
        let function = Function {
            params: names(params)?,
            body: body.clone(),
            env,
        };
        let value = Value::Function(Callable::User(Rc::new(function)));
        if let Some(name) = name {
            self.scopes[env.0].names.insert(name.clone(), value.clone());
        }
        Ok(Flow::Value(value))
    }

    fn program_block(&mut self, node: &Node, env: EnvId, depth: usize) -> Eval {
        let items = node.children();
        if items.len() < 3 {
            return Err(node.pos.error("prog expects local names and a body"));
        }
        let locals = names(&items[1])?
            .into_iter()
            .map(|name| (name, Value::Null))
            .collect();
        let local = self.local(env, locals);
        let mut last = Value::Null;
        for item in &items[2..] {
            match self.eval(item, local, depth)? {
                Flow::Value(value) => last = value,
                flow => return Ok(flow.catch_return()),
            }
        }
        Ok(Flow::Value(last))
    }

    fn while_loop(&mut self, test: &Node, body: &Node, env: EnvId, depth: usize) -> Eval {
        loop {
            match self.eval(test, env, depth)? {
                Flow::Break => break,
                Flow::Return(value) => return Ok(Flow::Return(value)),
                Flow::Value(value) => {
                    if !value.boolean(test.site)? {
                        break;
                    }
                }
            }
            match self.eval(body, env, depth)? {
                Flow::Break => break,
                Flow::Return(value) => return Ok(Flow::Return(value)),
                Flow::Value(_) => {}
            }
        }
        Ok(Flow::Value(Value::Null))
    }

    fn call(&mut self, node: &Node, env: EnvId, depth: usize) -> Eval {
        let items = node.children();
        // сначала запоминаем функцию, вдруг в аргументах её переопределят
        let flow = self.eval(&items[0], env, depth)?;
        let Flow::Value(callee) = flow else {
            return Ok(flow);
        };
        let mut args = Vec::new();
        for arg in &items[1..] {
            match self.eval(arg, env, depth)? {
                Flow::Value(value) => args.push(value),
                flow => return Ok(flow),
            }
        }
        match callee {
            Value::Function(Callable::User(function)) => {
                check_arity(node, function.params.len())?;
                let names = function.params.iter().cloned().zip(args).collect();
                let local = self.local(function.env, names);
                Ok(self.eval(&function.body, local, depth)?.catch_return())
            }
            Value::Function(Callable::Builtin(id)) => {
                let name = id.as_str();
                let count =
                    builtins::arity(name).ok_or_else(|| node.pos.error("Unknown function"))?;
                check_arity(node, count)?;
                if name == "eval" {
                    if let Value::List(list) = &args[0] {
                        return self.eval(list, env, depth);
                    }
                    return Ok(Flow::Value(args.remove(0)));
                }
                Ok(Flow::Value(builtins::apply(name, &args, node)?))
            }
            _ => Err(items[0].site.error("Not a function")),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::parse;
    fn run(source: &str) -> String {
        let mut lines = Vec::new();
        parse(source).unwrap().run(|s| lines.push(s)).unwrap();
        lines.join(" ")
    }
    #[test]
    fn lexical_scope() {
        assert_eq!(run("(setq x 5) (prog (x) (setq x 7)) x"), "5 7 5");
        assert_eq!(
            run("(func add (x) (lambda (y) (plus x y))) ((add 2) 3)"),
            "<function> 5"
        );
        assert_eq!(
            run("(func f (n) (cond (equal n 0) 1 (times n (f (minus n 1))))) (f 4)"),
            "<function> 24"
        );
    }
    #[test]
    fn control_flow() {
        assert_eq!(
            run("(func stop () (break)) (while true (stop)) 8"),
            "<function> null 8"
        );
        assert_eq!(run("(plus (prog () (return 3) 2) 4)"), "7");
    }
    #[test]
    fn builtins() {
        assert_eq!(
            run("(eval (cons 'plus '(2 3))) (head (tail '(1 2)))"),
            "5 2"
        );
        assert_eq!(
            run("(isatom 'x) (xor (greater 2 3) (not false))"),
            "true true"
        );
    }
}
