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

    fn with_scope<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.scopes.push(HashMap::new());
        let result = f(self);
        self.scopes.pop();
        result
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
    Method,
    InitMethod,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum ClassType {
    None,
    Class,
    Subclass,
}

/// # Errors
///
/// Will return `Err` if the statement cannot be resolved.
#[allow(clippy::too_many_lines)]
pub fn resolve_statement(
    stmt: &mut Stmt,
    resolver: &mut Resolver,
    function_type: FunctionType,
    class_type: ClassType,
) -> Result<(), LoxError> {
    match stmt {
        Stmt::Var { name, initializer } => {
            resolver.declare(name)?;
            if initializer != &Expr::Nil {
                resolve_expression(initializer, resolver, class_type)?;
                resolver.define(name);
            }
        }
        Stmt::Expr(expr) | Stmt::Print(expr) => {
            resolve_expression(expr, resolver, class_type)?;
        }
        Stmt::Return(expr) => match function_type {
            FunctionType::Function | FunctionType::Method => {
                resolve_expression(expr, resolver, class_type)?;
            }
            FunctionType::InitMethod if *expr == Expr::Nil => {
                resolve_expression(expr, resolver, class_type)?;
            }
            _ => {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Cannot return from top-level code."
                )));
            }
        },
        Stmt::Block(stmts) => resolver.with_scope(|resolver| {
            for stmt in stmts {
                resolve_statement(stmt, resolver, function_type, class_type)?;
            }
            Ok(())
        })?,
        Stmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            resolve_expression(condition, resolver, class_type)?;
            resolve_statement(then_branch, resolver, function_type, class_type)?;
            if let Some(else_branch) = else_branch {
                resolve_statement(else_branch, resolver, function_type, class_type)?;
            }
        }
        Stmt::While {
            condition,
            loop_branch,
        } => {
            resolve_expression(condition, resolver, class_type)?;
            resolve_statement(loop_branch, resolver, function_type, class_type)?;
        }
        Stmt::For {
            initializer,
            condition,
            increment,
            loop_branch,
        } => resolver.with_scope(|resolver| {
            if let Some(initializer) = initializer {
                resolve_statement(initializer, resolver, function_type, class_type)?;
            }
            if let Some(condition) = condition {
                resolve_expression(condition, resolver, class_type)?;
            }
            if let Some(increment) = increment {
                resolve_expression(increment, resolver, class_type)?;
            }
            resolve_statement(loop_branch, resolver, function_type, class_type)
        })?,
        Stmt::Fun { name, params, body } => {
            let new_function_type = match class_type {
                ClassType::None => FunctionType::Function,
                ClassType::Class | ClassType::Subclass if name == "init" => {
                    FunctionType::InitMethod
                }
                ClassType::Class | ClassType::Subclass => FunctionType::Method,
            };
            resolver.declare(name)?;
            resolver.define(name);
            resolver.with_scope(|resolver| {
                for param in params.iter() {
                    resolver.declare(param)?;
                }
                for param in params.iter() {
                    resolver.define(param);
                }
                for stmt in body {
                    resolve_statement(stmt, resolver, new_function_type, class_type)?;
                }
                Ok(())
            })?;
        }
        Stmt::Class {
            name,
            methods,
            parent,
        } => {
            let new_class_type = match parent {
                Some(parent)
                    if let Expr::Identifier {
                        name: parent_name, ..
                    } = parent.clone() =>
                {
                    if *name == parent_name {
                        return Err(LoxError::CompileError(anyhow::anyhow!(
                            "A class cannot inherit from itself."
                        )));
                    }
                    resolve_expression(parent, resolver, class_type)?;
                    ClassType::Subclass
                }
                _ => ClassType::Class,
            };
            resolver.declare(name)?;
            resolver.define(name);
            resolver.with_scope(|resolver| {
                resolver.define("this");
                for method in methods {
                    resolve_statement(method, resolver, function_type, new_class_type)?;
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}

fn resolve_expression(
    expr: &mut Expr,
    resolver: &mut Resolver,
    class_type: ClassType,
) -> Result<(), LoxError> {
    match expr {
        Expr::Number(..)
        | Expr::String(..)
        | Expr::Bool(..)
        | Expr::Nil
        | Expr::Property { .. } => {}
        Expr::This { depth } => match class_type {
            ClassType::Class | ClassType::Subclass => *depth = compute_depth(resolver, "this")?,
            ClassType::None => {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Cannot use 'this' outside of a class."
                )));
            }
        },
        Expr::Super { depth, .. } => match class_type {
            ClassType::Subclass => *depth = compute_depth(resolver, "this")?,
            _ => {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Cannot use 'super' outside of a subclass."
                )));
            }
        },
        Expr::Identifier { name, depth } => *depth = compute_depth(resolver, name)?,
        Expr::Group(inner) => resolve_expression(inner, resolver, class_type)?,
        Expr::Unary { right, .. } => {
            resolve_expression(right, resolver, class_type)?;
        }
        Expr::Binary { left, right, .. } => {
            resolve_expression(left, resolver, class_type)?;
            resolve_expression(right, resolver, class_type)?;
        }
        Expr::Assign { target, value } => {
            resolve_expression(target, resolver, class_type)?;
            resolve_expression(value, resolver, class_type)?;
        }
        Expr::FunctionCall { callee, arguments } => {
            for arg in arguments {
                resolve_expression(arg, resolver, class_type)?;
            }
            resolve_expression(callee, resolver, class_type)?;
        }
    }
    Ok(())
}

fn compute_depth(resolver: &Resolver, name: &str) -> Result<usize, LoxError> {
    for (i, scope) in resolver.scopes.iter().rev().enumerate() {
        match scope.get(name) {
            Some(&true) => {
                return Ok(i);
            }
            Some(&false) => {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Cannot read local variable '{}' in its own initializer.",
                    name
                )));
            }
            None => {}
        }
    }
    Ok(0)
}
