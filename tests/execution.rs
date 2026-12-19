use f28::{Error, lex, parse};
use std::fs;

fn compare(source: &str, expected: &str, error: Option<&str>) {
    let program = parse(source).unwrap();
    let before = program.to_string();
    program.check().unwrap();
    let optimized = program.optimize().unwrap();
    assert_eq!(program.to_string(), before);
    for tree in [&program, &optimized] {
        let mut lines = Vec::new();
        let result = tree.run(|line| lines.push(line));
        assert_eq!(lines.join("\n"), expected, "{source}");
        assert_eq!(
            result,
            error.map_or(Ok(()), |msg| Err(Error::Runtime(msg.into()))),
            "{source}"
        );
    }
}

#[test]
fn programs() {
    let programs = [
        ("01_calcul", "5\n6\n42\n3.5\n7\n2.5"),
        ("02_vars", "5\n3\n15\n10\n30\n30"),
        ("03_max", "<function>\n7\n10"),
        ("04_sign", "<function>\n-1\n0\n1"),
        ("05_factorial", "<function>\n120\n3628800"),
        ("06_loops", "<function>\n128\n1024\n0\nnull\n5"),
        (
            "07_lists",
            "(10 20 30)\n10\n(20 30)\n(5 10 20 30)\n(plus 2 3)\n5",
        ),
        ("08_types", "true\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue"),
        (
            "09_logic",
            "true\ntrue\nfalse\ntrue\nfalse\ntrue\n<function>\ntrue\nfalse",
        ),
        (
            "10_closures",
            "81\n<function>\n42\n<function>\n<function>\n15",
        ),
        ("11_calculator", "<function>\n660.0"),
    ];
    assert_eq!(fs::read_dir("programs").unwrap().count(), programs.len());
    for (name, expected) in programs {
        let source = fs::read_to_string(format!("programs/{name}.f")).unwrap();
        assert!(
            lex(&source)
                .unwrap()
                .last()
                .unwrap()
                .to_string()
                .ends_with("EOF ")
        );
        assert!(parse(&source).unwrap().to_string().starts_with("Program\n"));
        compare(&source, expected, None);
    }
}
#[test]
fn execution() {
    for (source, expected) in [
        ("(setq x 7) (plus 0 x) (plus x 0)", "7\n7\n7"),
        ("(setq x -0.0) (plus +00 x) (plus x -00)", "-0.0\n0.0\n0.0"),
        (
            "(setq x 1) (plus (minus 2 2) (setq x (plus x 1))) x",
            "1\n2\n2",
        ),
        (
            "(setq x 9223372036854775807) (plus (plus 0 x) 0)",
            "9223372036854775807\n9223372036854775807",
        ),
        ("(setq plus minus) (plus 0 3)", "<function>\n-3"),
        ("(func f (x) (plus x 0)) (f 3.5)", "<function>\n3.5"),
        ("(setq x 3) (isreal (plus 0.0 x))", "3\ntrue"),
        ("(setq 𐐀7 9) 𐐀7", "9\n9"),
        ("(cond true (return 7) 0) (plus true 1)", "7"),
        ("(prog () (plus (return 8) (plus true 1)))", "8"),
        ("(setq x (return 4)) (plus 1)", "4"),
        ("(cond (return 3) (plus 1) 2) (plus 1)", "3"),
        ("(cond (equal 1 2) (return 1) (return 2)) (plus 1)", "2"),
        ("(while true (prog () (break) (plus 1))) 3", "null\n3"),
        ("(while (break) (plus 1)) 4", "null\n4"),
        ("(while true (return 5)) (plus 1)", "5"),
        ("(plus 2 (times 3 4))", "14"),
        ("(cond true 7 (plus true 2))", "7"),
        ("(cond false (plus 1) 2)", "2"),
        ("(cond (less 1 2) 7 (plus 1))", "7"),
        ("(cond false 1)", "null"),
        ("(setq n 0) (cond true (setq n 1) (setq n 2)) n", "0\n1\n1"),
        ("(setq n 0) (cond false (setq n 1) (setq n 2)) n", "0\n2\n2"),
        ("(setq n 0) (cond false (setq n 1)) n", "0\nnull\n0"),
        ("(setq n 2) (plus n 4)", "2\n6"),
        (
            "(prog (plus) (setq plus not) (plus true)) (plus 1 2)",
            "false\n3",
        ),
        ("(func f (plus) (plus true)) (f not)", "<function>\nfalse"),
        (
            "(func f () (plus true)) (setq plus not) (f)",
            "<function>\n<function>\nfalse",
        ),
        (
            "(func f () (plus 1 2)) (setq plus times) (f)",
            "<function>\n<function>\n2",
        ),
        (
            "(setq f (lambda (p) (cond (less p 0) plus minus))) ((f -1) 1 2) ((f 1) 1 2)",
            "<function>\n3\n-1",
        ),
        ("(setq x 9) (prog () (setq x null) x) x", "9\nnull\n9"),
        ("(setq x 1) (plus (setq x 3) x)", "1\n6"),
        (
            "(setq n 0) (and false (equal (setq n 1) 1)) n",
            "0\nfalse\n1",
        ),
        (
            "(func f (a b) b) (f (setq f not) 2) (f false)",
            "<function>\n2\ntrue",
        ),
        (
            "(setq x 0) (while (less x 2) (setq x (plus x 1))) x",
            "0\nnull\n2",
        ),
        (
            "(func stop () (break)) (while true (stop)) 8",
            "<function>\nnull\n8",
        ),
        (
            "(func f () (plus (prog () (return 3) 99) 4)) (f)",
            "<function>\n7",
        ),
        ("(return 7) (plus true 2)", "7"),
        ("1 (break) (plus 1)", "1"),
        (
            "'(plus true 2) (quote (plus 1)) ''x",
            "(plus true 2)\n(plus 1)\n(quote x)",
        ),
        ("(eval (cons 'plus '(2 3))) (eval 'x) (eval ())", "5\nx\n()"),
        ("(eval (cons (lambda (x) (plus x 1)) '(2)))", "3"),
        (
            "(setq e eval) (e '(setq plus minus)) (plus 5 2)",
            "<function>\n<function>\n3",
        ),
        (
            "(setq quote minus) ((cond true quote plus) 6 2)",
            "<function>\n4",
        ),
        (
            "(less 9007199254740992 9007199254740993) (less false true)",
            "true\ntrue",
        ),
        ("(divide 4 2) (divide 2 4) (divide 4.0 2)", "2\n0.5\n2.0"),
        (
            "(equal -0.0 0.0) (isnull ()) (islist null)",
            "true\nfalse\nfalse",
        ),
    ] {
        compare(source, expected, None);
    }
}
#[test]
fn runtime_errors() {
    for (source, error) in [
        ("(prog (x) (plus 0 x))", "Expected a number at 1:19"),
        ("(plus (cond false 1 true) 0)", "Expected a number at 1:7"),
        ("(plus 0 missing)", "Unknown name missing at 1:9"),
        ("unknown", "Unknown name unknown at 1:1"),
        (
            "(prog () (setq f plus)\n(f 1))",
            "f expects 2 arguments, got 1 at 2:1",
        ),
        (
            "(prog () (setq x true)\n(plus x 2))",
            "Expected a number at 2:7",
        ),
        ("(1 2)", "Not a function at 1:2"),
        ("(divide 4 0)", "Division by zero at 1:1"),
        ("(plus 9223372036854775807 1)", "Integer overflow at 1:1"),
        (
            "(divide -9223372036854775808 -1)",
            "Integer overflow at 1:1",
        ),
        ("(plus 9223372036854775808 1)", "Number out of range at 1:7"),
        ("(head '())", "head of empty list at 1:7"),
        ("(lambda (x x) x)", "Duplicate name x at 1:12"),
        ("(plus (cond false 0 true) 1)", "Expected a number at 1:7"),
        (
            "(cond (less 2 1) 7 (plus 1))",
            "plus expects 2 arguments, got 1 at 1:20",
        ),
    ] {
        compare(source, "", Some(error));
    }
    compare("42\n(divide 1 0)", "42", Some("Division by zero at 2:1"));
}
#[test]
fn optimized_trees() {
    for (source, expected) in [
        (
            "(plus (minus 3 3) x)",
            "CheckedNumber @1:1\n    Atom x @1:19",
        ),
        ("(plus x -00)", "CheckedNumber @1:1\n    Atom x @1:7"),
        ("(plus 0 4)", "Integer 4 @1:1"),
        ("(plus 2 (times 3 4))", "Integer 14 @1:1"),
        ("(cond true 8 3)", "Integer 8 @1:12"),
        ("(cond false 1 2)", "Integer 2 @1:15"),
        ("(cond false 1)", "Null @1:1"),
    ] {
        assert_eq!(
            parse(source).unwrap().optimize().unwrap().to_string(),
            format!("Program\n  {expected}\n")
        );
    }
}
#[test]
fn unchanged() {
    for source in [
        "'(plus 2 3)",
        "(quote (cond false 1 2))",
        "(divide 1 0)",
        "'(plus 0 x)",
        "(setq plus minus) (plus 0 x)",
        "(plus x 0.0)",
        "(plus 9223372036854775807 1)",
        "(setq plus minus) (plus 2 3)",
    ] {
        let program = parse(source).unwrap();
        assert_eq!(
            program.optimize().unwrap().to_string(),
            program.to_string(),
            "{source}"
        );
    }
}
#[test]
fn recursion_limit() {
    let source = "(func down (n) (cond (equal n 0) 0 (down (minus n 1)))) (down 200)";
    let mut output = Vec::new();
    let err = parse(source)
        .unwrap()
        .optimize()
        .unwrap()
        .run(|line| output.push(line))
        .unwrap_err();
    assert_eq!(output, ["<function>"]);
    assert!(
        matches!(err, Error::Runtime(message) if message.starts_with("Recursion limit exceeded at "))
    );
}

#[test]
fn dynamic_lists() {
    let source = "(setq n 0) (setq xs ()) (while (less n 200) (setq xs (cons xs (cons (setq n (plus n 1)) ()))))";
    let err = parse(source).unwrap().run(|_| {}).unwrap_err();
    assert!(
        matches!(err, Error::Runtime(message) if message.starts_with("List nesting limit exceeded"))
    );
}
