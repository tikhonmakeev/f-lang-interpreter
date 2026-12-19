use f28::parse;
use std::{fs, process::Command};

fn cli(args: &[&str]) -> (i32, String, String) {
    let result = Command::new(env!("CARGO_BIN_EXE_f28"))
        .args(args)
        .output()
        .unwrap();
    (
        result.status.code().unwrap(),
        String::from_utf8(result.stdout).unwrap(),
        String::from_utf8(result.stderr).unwrap(),
    )
}

#[test]
fn arguments_and_io() {
    for args in [
        vec![],
        vec!["parse"],
        vec!["parse", "a", "b"],
        vec!["bad", "a"],
    ] {
        let (code, out, err) = cli(&args);
        assert_eq!(code, 2);
        assert!(out.is_empty() && err.contains("Usage"));
    }
    assert_eq!(
        cli(&["parse", "missing.f"]),
        (1, String::new(), "F error: cannot read missing.f\n".into())
    );
    let file = std::env::temp_dir().join(format!("f28-input-{}.f", std::process::id()));
    fs::write(&file, [0xff]).unwrap();
    let path = file.to_str().unwrap();
    assert_eq!(
        cli(&["run", path]),
        (1, String::new(), format!("F error: cannot read {path}\n"))
    );
    fs::write(&file, "42\n(divide 1 0)").unwrap();
    assert_eq!(
        cli(&["run", path]),
        (
            1,
            "42\n".into(),
            "F error: Division by zero at 2:1\n".into()
        )
    );
    fs::write(&file, "42\n(plus 1)\n(plus true 2)").unwrap();
    assert_eq!(cli(&["run",path]),(1,String::new(),"F error: plus expects 2 arguments, got 1 at 2:1\nF error: plus expects a number at 3:7\n".into()));
    fs::remove_file(file).unwrap();
}

#[test]
fn error_files() {
    assert_eq!(
        cli(&["lex", "errors/lexer_error.f"]),
        (
            1,
            String::new(),
            "F error: Unexpected character '.' at 3:12\n".into()
        )
    );
    for file in [
        "lexer_error",
        "parser_extra_close",
        "parser_missing_close",
        "parser_quote",
    ] {
        let (code, out, err) = cli(&["parse", &format!("errors/{file}.f")]);
        assert_eq!(code, 1);
        assert!(out.is_empty() && err.starts_with("F error:"));
    }
    for (name, msg, raw) in [
        (
            "type",
            "plus expects a number at 1:7",
            "Expected a number at 1:7",
        ),
        (
            "arity",
            "plus expects 2 arguments, got 1 at 1:1",
            "plus expects 2 arguments, got 1 at 1:1",
        ),
    ] {
        let file = format!("errors/analyzer_{name}.f");
        let (code, out, err) = cli(&["parse", &file]);
        assert_eq!(code, 0);
        assert!(out.starts_with("Program\n") && err.is_empty());
        let tree = parse(&fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(
            tree.run(|_| panic!("unexpected output"))
                .unwrap_err()
                .to_string(),
            raw
        );
        for mode in ["check", "opt", "run"] {
            assert_eq!(
                cli(&[mode, &file]),
                (1, String::new(), format!("F error: {msg}\n"))
            );
        }
    }
}

#[test]
fn modes() {
    let file = "programs/05_factorial.f";
    assert_eq!(cli(&["check", file]), (0, "OK\n".into(), String::new()));
    assert_eq!(
        cli(&["run", file]),
        (0, "<function>\n120\n3628800\n".into(), String::new())
    );
    let (code, out, err) = cli(&["lex", file]);
    assert_eq!(code, 0);
    assert!(err.is_empty() && out.ends_with("EOF \n"));
    let (code, out, err) = cli(&["opt", "demo/zero.f"]);
    assert_eq!(code, 0);
    assert!(err.is_empty() && out.contains("CheckedNumber"));
}
