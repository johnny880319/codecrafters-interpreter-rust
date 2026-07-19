use codecrafters_interpreter::environment::Environment;
use codecrafters_interpreter::error;
use codecrafters_interpreter::evaluate::{self, EvalValue, evaluate_expression};
use codecrafters_interpreter::resolve::{self, FunctionType};
use codecrafters_interpreter::scanning;
use codecrafters_interpreter::statement::{self, Stmt};

fn eval(source: &str) -> EvalValue {
    let (tokens, _) = scanning::scan_tokens(source).unwrap_or_else(|e| {
        eprintln!("Failed to scan tokens: {e}");
        (Vec::new(), Vec::new())
    });
    let mut stmts = statement::parse_program(&tokens).unwrap_or_else(|e| {
        error::handle_error(e);
    });

    let resolver = &mut resolve::Resolver::new();
    for stmt in &mut stmts {
        resolve::resolve_statement(stmt, resolver, FunctionType::None).unwrap_or_else(|e| {
            error::handle_error(e);
        });
    }

    let env = &mut Environment::new();
    let (last, init) = stmts.split_last().unwrap();
    for stmt in init {
        let _ = evaluate::evaluate_statement(stmt, env);
    }
    match last {
        Stmt::Expr(expr) => evaluate_expression(expr, env).unwrap(),
        _ => panic!("Last statement is not an expression"),
    }
}

#[test]
fn closure_captures_mutation() {
    assert_eq!(
        eval(
            r"
fun f() {
    var a = 0;
    {
        fun g() {
            return a;
        }
        var a = 2; // should not affect the closure
        return g(); // 0
    }
}
f();
        "
        ),
        EvalValue::Number(0.0)
    );
}

#[test]
fn basic_function() {
    assert_eq!(
        eval(
            r#"
fun f() {
    return "abc";
}
f();
        "#
        ),
        EvalValue::String("abc".to_string())
    );
}

#[test]
fn recursive_functions() {
    assert_eq!(
        eval(
            r"

fun isEven(n) {
    if (n == 0) return true;
    return isOdd(n - 1);
}

fun isOdd(n) {
    if (n == 0) return false;
    return isEven(n - 1);
}

isEven(3);

            "
        ),
        EvalValue::Bool(false)
    );
}
