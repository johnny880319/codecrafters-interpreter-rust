use crate::parsing::Expr;
use anyhow::Result;

pub fn evaluate_expression(expr: Expr) -> Result<Expr> {
    match expr {
        Expr::Number(_) | Expr::String(_) | Expr::Bool(_) | Expr::Nil => Ok(expr),
        Expr::Group(inner) => evaluate_expression(*inner),
        Expr::Unary { operator, right } => {
            let evaluated_right = evaluate_expression(*right)?;
            match (operator.as_str(), evaluated_right) {
                ("-", Expr::Number(value)) => Ok(Expr::Number(-value)),
                ("!", Expr::Bool(value)) => Ok(Expr::Bool(!value)),
                ("!", Expr::Nil) => Ok(Expr::Bool(true)),
                ("!", _) => Ok(Expr::Bool(false)),
                _ => Err(anyhow::anyhow!("Unsupported unary operation")),
            }
        }
        Expr::Binary {
            operator,
            left,
            right,
        } => {
            let evaluated_left = evaluate_expression(*left)?;
            let evaluated_right = evaluate_expression(*right)?;
            match (operator.as_str(), evaluated_left, evaluated_right) {
                ("+", Expr::Number(l), Expr::Number(r)) => Ok(Expr::Number(l + r)),
                ("+", Expr::String(l), Expr::String(r)) => Ok(Expr::String(l + &r)),
                ("-", Expr::Number(l), Expr::Number(r)) => Ok(Expr::Number(l - r)),
                ("*", Expr::Number(l), Expr::Number(r)) => Ok(Expr::Number(l * r)),
                ("/", Expr::Number(l), Expr::Number(r)) => Ok(Expr::Number(l / r)),
                ("<", Expr::Number(l), Expr::Number(r)) => Ok(Expr::Bool(l < r)),
                (">", Expr::Number(l), Expr::Number(r)) => Ok(Expr::Bool(l > r)),
                ("<=", Expr::Number(l), Expr::Number(r)) => Ok(Expr::Bool(l <= r)),
                (">=", Expr::Number(l), Expr::Number(r)) => Ok(Expr::Bool(l >= r)),
                ("==", l, r) => Ok(Expr::Bool(l == r)),
                ("!=", l, r) => Ok(Expr::Bool(l != r)),
                _ => Err(anyhow::anyhow!("Unsupported binary operation")),
            }
        }
    }
}
