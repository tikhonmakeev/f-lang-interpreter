use f28::parse;
#[test]
fn trees() {
    for (source, expected) in [
        ("()", "Program\n  List @1:1\n"),
        (
            "(plus 1 (times 2 3))",
            "Program\n  List @1:1\n    Atom plus @1:2\n    Integer 1 @1:7\n    List @1:9\n      Atom times @1:10\n      Integer 2 @1:16\n      Integer 3 @1:18\n",
        ),
        (
            "'x\n'(1 ())\n''true",
            "Program\n  Quote @1:1\n    Atom x @1:2\n  Quote @2:1\n    List @2:2\n      Integer 1 @2:3\n      List @2:5\n  Quote @3:1\n    Quote @3:2\n      Boolean true @3:3\n",
        ),
        (
            "42 -3.5 +4 true false null счёт2",
            "Program\n  Integer 42 @1:1\n  Real -3.5 @1:4\n  Integer +4 @1:9\n  Boolean true @1:12\n  Boolean false @1:17\n  Null @1:23\n  Atom счёт2 @1:28\n",
        ),
        (
            "((lambda () 1))",
            "Program\n  List @1:1\n    List @1:2\n      Atom lambda @1:3\n      List @1:10\n      Integer 1 @1:13\n",
        ),
        (
            "// first\r\n\t(quote x) // end",
            "Program\n  List @2:2\n    Atom quote @2:3\n    Atom x @2:9\n",
        ),
    ] {
        assert_eq!(parse(source).unwrap().to_string(), expected, "{source}");
    }
}
#[test]
fn diagnostics() {
    for (source, expected) in [
        ("", "Expected an element, found end of file at 1:1"),
        (
            "// comment\n",
            "Expected an element, found end of file at 2:1",
        ),
        (")", "Unexpected ')' at 1:1"),
        ("(plus 1 2))", "Unexpected ')' at 1:11"),
        ("(plus 1", "Expected ')' for '(' at 1:1 at 1:8"),
        ("(x\n (y", "Expected ')' for '(' at 2:2 at 2:4"),
        ("'", "Expected an element after quote at 1:1 at 1:2"),
        ("(')", "Expected an element after quote at 1:2 at 1:3"),
        ("(plus 1 @)", "Unexpected character '@' at 1:9"),
    ] {
        assert_eq!(parse(source).unwrap_err().to_string(), expected, "{source}");
    }
}
#[test]
fn syntax_only() {
    for source in [
        "unknown",
        "(plus 1)",
        "(plus true 2)",
        "(break)",
        "(return 7)",
        "9999999999999999999999999999999999",
        "(4 minus times)",
    ] {
        assert!(parse(source).is_ok(), "{source}");
    }
}
#[test]
fn nesting() {
    let nested = |n| format!("{}x{}", "(".repeat(n), ")".repeat(n));
    let tree = parse(&nested(100)).unwrap().to_string();
    assert_eq!(tree.matches("List @").count(), 100);
    assert!(tree.contains(&format!("{}Atom x @1:101", "  ".repeat(101))));
    assert_eq!(
        parse(&nested(50000)).unwrap_err().to_string(),
        "Nesting limit exceeded at 1:129"
    );
}
