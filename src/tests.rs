use crate::{interpreter::Interpreter, parser::Parser, scanner::Scanner};

fn execute_code(code: &str) -> String {
    let mut scanner = Scanner::new(code.chars().collect());
    scanner.scan();
    let tokens = scanner.tokens();
    let mut parser = Parser::new(tokens);
    let stmts = parser.parse();
    assert!(!stmts.is_err());
    let stmts = stmts.ok().unwrap();
    let mut interp = Interpreter::new();
    let res = interp.interpret_statements(&stmts);
    assert!(
        !res.is_err(),
        "interpreter returned an error: {:?}",
        res.err()
    );
    return interp.output();
}

#[test]
fn test_func_call() {
    let code = r"
fun fib(n) {
  if (n <= 1) return n;
  return fib(n - 2) + fib(n - 1);
}

for (var i = 0; i < 20; i = i + 1) {
  print fib(i);
}
";
    let expected =
        "0\n1\n1\n2\n3\n5\n8\n13\n21\n34\n55\n89\n144\n233\n377\n610\n987\n1597\n2584\n4181";
    assert_eq!(execute_code(code), expected);
}

#[test]
fn test_print_inside_function() {
    let code = r#"
fun greet() { print "hi"; }
greet();
greet();
"#;
    assert_eq!(execute_code(code), "hi\nhi");
}

#[test]
fn test_closure() {
    let code = r#"
fun makeCounter() {
  var i = 0;
  fun count() {
    i = i + 1;
    print i;
  }

  return count;
}

var counter = makeCounter();
counter(); // "1".
counter(); // "2".
"#;
    let expected = "1\n2";
    assert_eq!(execute_code(code), expected)
}
