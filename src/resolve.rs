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

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: &str) -> Result<(), LoxError> {
        let is_global = self.scopes.len() == 1;
        if let Some(scope) = self.scopes.last_mut() {
            if scope.get(name).is_some() && !is_global {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Variable '{}' already declared in this scope.",
                    name
                )));
            }
            scope.insert(name.to_string(), is_global);
        }
        Ok(())
    }

    fn define(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), true);
        }
    }
}

impl Default for Resolver {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum FunctionType {
    None,
    Function,
}

/// # Errors
///
/// Will return `Err` if the statement cannot be resolved.
pub fn resolve_statement(
    stmt: &mut Stmt,
    resolver: &mut Resolver,
    function_type: FunctionType,
) -> Result<(), LoxError> {
    match stmt {
        Stmt::Var { name, initializer } => {
            resolver.declare(name)?;
            if initializer != &Expr::Nil {
                resolve_expression(initializer, resolver)?;
                resolver.define(name);
            }
        }
        Stmt::Expr(expr) | Stmt::Print(expr) => {
            resolve_expression(expr, resolver)?;
        }
        Stmt::Return(expr) => {
            if function_type == FunctionType::None {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Cannot return from top-level code."
                )));
            }
            resolve_expression(expr, resolver)?;
        }
        Stmt::Block(stmts) => {
            resolver.push_scope();
            let result = (|| {
                for stmt in stmts {
                    resolve_statement(stmt, resolver, function_type)?;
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
            resolve_statement(then_branch, resolver, function_type)?;
            if let Some(else_branch) = else_branch {
                resolve_statement(else_branch, resolver, function_type)?;
            }
        }
        Stmt::While {
            condition,
            loop_branch,
        } => {
            resolve_expression(condition, resolver)?;
            resolve_statement(loop_branch, resolver, function_type)?;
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
                    resolve_statement(initializer, resolver, function_type)?;
                }
                if let Some(condition) = condition {
                    resolve_expression(condition, resolver)?;
                }
                if let Some(increment) = increment {
                    resolve_expression(increment, resolver)?;
                }
                resolve_statement(loop_branch, resolver, function_type)
            })();

            resolver.pop_scope();
            return result;
        }
        Stmt::Fun { name, params, body } => {
            let Stmt::Block(stmts) = body.as_mut() else {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Function body must be a block statement."
                )));
            };
            resolver.define(name);
            resolver.push_scope();
            let result = (|| {
                for param in params.iter() {
                    resolver.declare(param)?;
                }
                for param in params.iter() {
                    resolver.define(param);
                }
                for stmt in stmts {
                    resolve_statement(stmt, resolver, FunctionType::Function)?;
                }
                Ok(())
            })();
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
                match scope.get(value) {
                    Some(&true) => {
                        *depth = i;
                        return Ok(());
                    }
                    Some(&false) => {
                        return Err(LoxError::CompileError(anyhow::anyhow!(
                            "Cannot read local variable '{}' in its own initializer.",
                            value
                        )));
                    }
                    None => {}
                }
            }
        }
        Expr::Group(inner) => resolve_expression(inner, resolver)?,
        Expr::Unary { right, .. } => resolve_expression(right, resolver)?,
        Expr::Binary { left, right, .. } => {
            resolve_expression(left, resolver)?;
            resolve_expression(right, resolver)?;
        }
        Expr::Assign { target, value } => {
            resolve_expression(target, resolver)?;
            resolve_expression(value, resolver)?;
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
