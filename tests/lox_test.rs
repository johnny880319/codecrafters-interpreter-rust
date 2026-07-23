use anyhow::Result;
use codecrafters_interpreter::environment::Environment;
use codecrafters_interpreter::error::LoxError;
use codecrafters_interpreter::evaluate::{self, EvalValue, evaluate_expression};
use codecrafters_interpreter::resolve::{self, ClassType, FunctionType};
use codecrafters_interpreter::scanning;
use codecrafters_interpreter::statement::{self, Stmt};

fn eval(source: &str) -> Result<EvalValue, LoxError> {
    let (tokens, _) = scanning::scan_tokens(source)
        .map_err(|e| LoxError::CompileError(anyhow::anyhow!("Error scanning tokens: {}", e)))?;

    let mut stmts = statement::parse_program(&tokens)?;

    let resolver = &mut resolve::Resolver::new();
    for stmt in &mut stmts {
        resolve::resolve_statement(stmt, resolver, FunctionType::None, ClassType::None)?;
    }

    let env = &mut Environment::new();
    let (last, init) = stmts.split_last().unwrap();
    for stmt in init {
        let _ = evaluate::evaluate_statement(stmt, env);
    }
    match last {
        Stmt::Expr(expr) => evaluate_expression(expr, env),
        _ => Err(LoxError::CompileError(anyhow::anyhow!(
            "Last statement is not an expression."
        ))),
    }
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
        )
        .unwrap(),
        EvalValue::String("abc".to_string())
    );
}

#[test]
fn single_expression() {
    assert_eq!(
        eval(
            r"
123;
          "
        )
        .unwrap(),
        EvalValue::Number(123.0)
    );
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
        )
        .unwrap(),
        EvalValue::Number(0.0)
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
        )
        .unwrap(),
        EvalValue::Bool(false)
    );
}

#[test]
fn class_property_assignment() {
    assert_eq!(
        eval(
            r"
class MyClass {}
var a = MyClass();
a.prop = 123;
a.prop;
          "
        )
        .unwrap(),
        EvalValue::Number(123.0)
    );
}

#[test]
fn class_method_return_values() {
    assert_eq!(
        eval(
            r#"
class Foo {
    returnSelf() {
        return Foo;
    }

    getString() {
        return "abc";
    }
}

Foo().returnSelf()().getString();
          "#
        )
        .unwrap(),
        EvalValue::String("abc".to_string())
    );
}

#[test]
fn class_init_method() {
    assert_eq!(
        eval(
            r#"
class Bar {
    init() {
        this.x = "foo";
    }
}

Bar().x;
          "#
        )
        .unwrap(),
        EvalValue::String("foo".to_string())
    );
}

#[test]
fn class_inheritance() {
    assert_eq!(
        eval(
            r#"
class A {
    foo() {
        return "y";
    }
}
class B < A {}

B().foo();
          "#
        )
        .unwrap(),
        EvalValue::String("y".to_string())
    );
}

#[test]
fn class_method_closure() {
    assert_eq!(
        eval(
            r#"
class MyClass {
    my_method() {
        return this.my_property;
    }
}

var my_instance = MyClass();
my_instance.my_property = "Hello";
var get_hello = my_instance.my_method;
get_hello();
          "#
        )
        .unwrap(),
        EvalValue::String("Hello".to_string())
    );
}

#[test]
fn class_super_method() {
    assert_eq!(
        eval(
            r#"
class MyClass {
    my_method() {
        return this.my_property;
    }

    other_method() {
        return "Bye";
    }
}

class MySubClass < MyClass {
    other_method() {
        return super.my_method();
    }
}

var my_instance = MySubClass();
my_instance.my_property = "Hello";
var get_hello = my_instance.other_method;
get_hello();
          "#
        )
        .unwrap(),
        EvalValue::String("Hello".to_string())
    );
}

#[test]
fn class_super_method_inheritance() {
    assert_eq!(
        eval(
            r#"
class A {
    say() {
        return "A";
    }
}

class B < A {
    test() {
        return super.say();
    }

    say() {
        return "B";
    }
}

class C < B {
    say() {
        return "C";
    }
}

C().test();
          "#
        )
        .unwrap(),
        EvalValue::String("A".to_string())
    );
}

#[test]
fn init_function() {
    assert_eq!(
        eval(
            r"
fun init() {
    return 5;
}
init();
        "
        )
        .unwrap(),
        EvalValue::Number(5.0)
    );
}

// Expect Error
#[test]
fn duplicate_function_names() {
    assert!(matches!(
        eval(
            r"
{
    fun f() {
        return 1;
    }

    fun f() {
        return 2;
    }
}
123;
        "
        ),
        Err(LoxError::CompileError(_))
    ));
}

// Expect Error
#[test]
fn duplicate_class_names() {
    assert!(matches!(
        eval(
            r"
class A < A {}
12345;
        "
        ),
        Err(LoxError::CompileError(_))
    ));
}
