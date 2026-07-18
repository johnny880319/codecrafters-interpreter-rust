use crate::error::LoxError;
use crate::expression::Expr;
use crate::statement::Stmt;
use anyhow::Result;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Resolver {
    scopes: Vec<HashMap<String, bool>>,
}

impl Resolver {
    #[must_use]
    pub fn new() -> Self {
        let mut scope = HashMap::new();
        scope.insert("clock".to_string(), true);
        Self {
            scopes: vec![scope],
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn set(&mut self, name: &str, is_defined: bool) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), is_defined);
        }
    }
}

impl Default for Resolver {
    fn default() -> Self {
        Self::new()
    }
}

/// # Errors
///
/// Will return `Err` if the statement cannot be resolved.
pub fn resolve_statement(stmt: &mut Stmt, resolver: &mut Resolver) -> Result<(), LoxError> {
    match stmt {
        Stmt::Var { name, initializer } => {
            let is_defined = if initializer == &Expr::Nil {
                false
            } else {
                resolve_expression(initializer, resolver)?;
                true
            };
            resolve_expression(initializer, resolver)?;
            resolver.set(name, is_defined);
        }
        Stmt::Expr(expr) | Stmt::Print(expr) | Stmt::Return(expr) => {
            resolve_expression(expr, resolver)?;
        }
        Stmt::Block(stmts) => {
            resolver.push_scope();
            let result = (|| {
                for stmt in stmts {
                    resolve_statement(stmt, resolver)?;
                }
                Ok(())
            })();
            resolver.pop_scope();
            return result;
        }
        Stmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            resolve_expression(condition, resolver)?;
            resolve_statement(then_branch, resolver)?;
            if let Some(else_branch) = else_branch {
                resolve_statement(else_branch, resolver)?;
            }
        }
        Stmt::While {
            condition,
            loop_branch,
        } => {
            resolve_expression(condition, resolver)?;
            resolve_statement(loop_branch, resolver)?;
        }
        Stmt::For {
            initializer,
            condition,
            increment,
            loop_branch,
        } => {
            resolver.push_scope();

            let result = (|| {
                if let Some(initializer) = initializer {
                    resolve_statement(initializer, resolver)?;
                }
                if let Some(condition) = condition {
                    resolve_expression(condition, resolver)?;
                }
                if let Some(increment) = increment {
                    resolve_expression(increment, resolver)?;
                }
                resolve_statement(loop_branch, resolver)
            })();

            resolver.pop_scope();
            return result;
        }
        Stmt::Fun { name, params, body } => {
            resolver.set(name, true);
            resolver.push_scope();
            for param in params {
                resolver.set(param, true);
            }
            let result = resolve_statement(body, resolver);
            resolver.pop_scope();
            return result;
        }
    }
    Ok(())
}

fn resolve_expression(expr: &mut Expr, resolver: &mut Resolver) -> Result<(), LoxError> {
    match expr {
        Expr::Number(..) | Expr::String(..) | Expr::Bool(..) | Expr::Nil => {}
        Expr::Identifier(value, depth) => {
            for (i, scope) in resolver.scopes.iter().rev().enumerate() {
                if scope.contains_key(value) {
                    *depth = i;
                    return Ok(());
                }
            }
            *depth = resolver.scopes.len();
        }
        Expr::Group(inner) => resolve_expression(inner, resolver)?,
        Expr::Unary { right, .. } => resolve_expression(right, resolver)?,
        Expr::Binary { left, right, .. } => {
            resolve_expression(left, resolver)?;
            resolve_expression(right, resolver)?;
        }
        Expr::FunctionCall { callee, arguments } => {
            for arg in arguments {
                resolve_expression(arg, resolver)?;
            }
            resolve_expression(callee, resolver)?;
        }
    }
    Ok(())
}
