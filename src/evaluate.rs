use crate::environment::Environment;
use crate::error::LoxError;
use crate::parsing::Expr;
use anyhow::Result;

#[derive(PartialEq, Clone)]
pub enum EvalValue {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}

pub fn evaluate_expression(expr: Expr, env: &mut Environment) -> Result<EvalValue, LoxError> {
    match expr {
        Expr::Number(value) => Ok(EvalValue::Number(value)),
        Expr::String(value) => Ok(EvalValue::String(value)),
        Expr::Bool(value) => Ok(EvalValue::Bool(value)),
        Expr::Nil => Ok(EvalValue::Nil),
        Expr::Identifier(value) => env.get(&value),
        Expr::Group(inner) => evaluate_expression(*inner, env),
        Expr::Unary { operator, right } => {
            let evaluated_right = evaluate_expression(*right, env)?;
            match (operator.as_str(), evaluated_right) {
                ("-", EvalValue::Number(value)) => Ok(EvalValue::Number(-value)),
                ("!", EvalValue::Bool(value)) => Ok(EvalValue::Bool(!value)),
                ("!", EvalValue::Nil) => Ok(EvalValue::Bool(true)),
                ("!", _) => Ok(EvalValue::Bool(false)),
                _ => Err(LoxError::RuntimeError(anyhow::anyhow!(
                    "Unsupported unary operation".to_string()
                ))),
            }
        }
        Expr::Binary {
            operator,
            left,
            right,
        } => {
            if operator == "=" {
                if let Expr::Identifier(identifier) = *left {
                    let evaluated_right = evaluate_expression(*right, env)?;
                    env.assign(&identifier, evaluated_right.clone())?;
                    return Ok(evaluated_right);
                }
                return Err(LoxError::RuntimeError(anyhow::anyhow!(
                    "Invalid assignment target".to_string()
                )));
            }

            // must ensure that evaluate left expression before right expression, to avoid side effects
            let evaluated_left = evaluate_expression(*left, env)?;
            let evaluated_right = evaluate_expression(*right, env)?;
            match (operator.as_str(), evaluated_left, evaluated_right) {
                ("+", EvalValue::Number(l), EvalValue::Number(r)) => Ok(EvalValue::Number(l + r)),
                ("+", EvalValue::String(l), EvalValue::String(r)) => Ok(EvalValue::String(l + &r)),
                ("-", EvalValue::Number(l), EvalValue::Number(r)) => Ok(EvalValue::Number(l - r)),
                ("*", EvalValue::Number(l), EvalValue::Number(r)) => Ok(EvalValue::Number(l * r)),
                ("/", EvalValue::Number(l), EvalValue::Number(r)) => Ok(EvalValue::Number(l / r)),
                ("<", EvalValue::Number(l), EvalValue::Number(r)) => Ok(EvalValue::Bool(l < r)),
                (">", EvalValue::Number(l), EvalValue::Number(r)) => Ok(EvalValue::Bool(l > r)),
                ("<=", EvalValue::Number(l), EvalValue::Number(r)) => Ok(EvalValue::Bool(l <= r)),
                (">=", EvalValue::Number(l), EvalValue::Number(r)) => Ok(EvalValue::Bool(l >= r)),
                ("==", l, r) => Ok(EvalValue::Bool(l == r)),
                ("!=", l, r) => Ok(EvalValue::Bool(l != r)),
                _ => Err(LoxError::RuntimeError(anyhow::anyhow!(
                    "Unsupported binary operation".to_string()
                ))),
            }
        }
    }
}
