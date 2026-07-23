use crate::evaluate::EvalValue;
use crate::expression::Expr;
use crate::scanning::{ScanError, Token};

pub fn print_scan_results(tokens: &[Token], errors: &[ScanError]) {
    for token in tokens {
        println!(
            "{} {} {}",
            token.kind.as_str(),
            token.lexeme,
            token.literal.as_deref().unwrap_or("null")
        );
    }
    for error in errors {
        eprintln!("[line {}] Error: {}", error.line, error.message);
    }
}

pub fn print_parse_results(expr: Expr) {
    match expr {
        Expr::Number(value) => {
            print!("{}", format_number(value));
        }
        Expr::String(value) => {
            print!("{value}");
        }
        Expr::Bool(value) => {
            print!("{value}");
        }
        Expr::Nil => {
            print!("nil");
        }
        Expr::Identifier { name, .. } => {
            print!("{name}");
        }
        Expr::Group(expr) => {
            print!("(group ");
            print_parse_results(*expr);
            print!(")");
        }
        Expr::Unary { operator, right } => {
            print!("({operator} ");
            print_parse_results(*right);
            print!(")");
        }
        Expr::Binary {
            operator,
            left,
            right,
        } => {
            print!("({operator} ");
            print_parse_results(*left);
            print!(" ");
            print_parse_results(*right);
            print!(")");
        }
        Expr::Assign { target, value } => {
            print!("(= ");
            print_parse_results(*target);
            print!(" ");
            print_parse_results(*value);
            print!(")");
        }
        Expr::FunctionCall { arguments, .. } => {
            print!("function call with {} arguments", arguments.len());
        }
        Expr::Property { property, .. } => {
            print!("property access: {property}");
        }
        Expr::This { .. } => {
            print!("this");
        }
        Expr::Super { .. } => {
            print!("super");
        }
    }
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.1}")
    } else {
        format!("{value}")
    }
}

pub fn print_evaluate_results(eval_value: EvalValue) {
    match eval_value {
        EvalValue::Number(value) => {
            println!("{value}");
        }
        EvalValue::String(value) => {
            println!("{value}");
        }
        EvalValue::Bool(value) => {
            println!("{value}");
        }
        EvalValue::Nil => {
            println!("nil");
        }
        EvalValue::Function { name, .. } | EvalValue::NativeFunction { name, .. } => {
            println!("<fn {name}>");
        }
        EvalValue::Class { name, .. } => {
            println!("{name}");
        }
        EvalValue::ClassInstance { name, .. } => {
            println!("{name} instance");
        }
    }
}
