use crate::environment::Environment;
use crate::error::LoxError;
use crate::expression::Expr;
use crate::printing;
use crate::statement::Stmt;
use anyhow::Result;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum EvalValue {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
    Function {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
        closure: Environment,
    },
    NativeFunction {
        name: String,
        func: fn(&[Self]) -> Result<Self, LoxError>,
    },
    Class {
        name: String,
        methods: Vec<Stmt>,
    },
    ClassInstance {
        name: String,
        properties: Rc<RefCell<HashMap<String, Self>>>,
    },
}

impl PartialEq for EvalValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Number(a), Self::Number(b)) => a == b,
            (Self::String(a), Self::String(b)) => a == b,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Nil, Self::Nil) => true,
            _ => false,
        }
    }
}

/// # Errors
///
/// Will return `Err` if the statement cannot be evaluated.
#[allow(clippy::too_many_lines)]
pub fn evaluate_statement(stmt: &Stmt, env: &Environment) -> Result<Option<EvalValue>, LoxError> {
    match stmt {
        Stmt::Var { name, initializer } => {
            let val = evaluate_expression(initializer, env)?;
            env.set(name, val);
            Ok(None)
        }
        Stmt::Expr(expr) => {
            evaluate_expression(expr, env)?;
            Ok(None)
        }
        Stmt::Print(expr) => {
            let val = evaluate_expression(expr, env)?;
            printing::print_evaluate_results(val);
            Ok(None)
        }
        Stmt::Return(expr) => {
            let val = evaluate_expression(expr, env)?;
            Ok(Some(val))
        }
        Stmt::Block(stmts) => {
            let new_env = env.push_scope();

            for stmt in stmts {
                if let Some(val) = evaluate_statement(stmt, &new_env)? {
                    return Ok(Some(val));
                }
            }
            Ok(None)
        }
        Stmt::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let cond_val = evaluate_expression(condition, env)?;
            match cond_val {
                EvalValue::Bool(false) | EvalValue::Nil => else_branch.as_ref().map_or_else(
                    || Ok(None),
                    |else_branch| evaluate_statement(else_branch, env),
                ),
                _ => evaluate_statement(then_branch, env),
            }
        }
        Stmt::While {
            condition,
            loop_branch,
        } => loop {
            let cond_val = evaluate_expression(condition, env)?;
            match cond_val {
                EvalValue::Bool(false) | EvalValue::Nil => break Ok(None),
                _ => {
                    if let Some(val) = evaluate_statement(loop_branch, env)? {
                        break Ok(Some(val));
                    }
                }
            }
        },
        Stmt::For {
            initializer,
            condition,
            increment,
            loop_branch,
        } => {
            let new_env = env.push_scope();

            if let Some(initializer) = initializer {
                evaluate_statement(initializer, &new_env)?;
            }
            loop {
                if let Some(condition) = condition {
                    let cond_val = evaluate_expression(condition, &new_env)?;
                    match cond_val {
                        EvalValue::Bool(false) | EvalValue::Nil => return Ok(None),
                        _ => {}
                    }
                }
                if let Some(val) = evaluate_statement(loop_branch, &new_env)? {
                    return Ok(Some(val));
                }
                if let Some(increment) = increment {
                    evaluate_expression(increment, &new_env)?;
                }
            }
        }
        Stmt::Fun { name, params, body } => {
            env.set(
                name,
                EvalValue::Function {
                    name: name.clone(),
                    params: params.clone(),
                    body: body.clone(),
                    closure: env.clone(),
                },
            );
            Ok(None)
        }
        Stmt::Class { name, methods } => {
            env.set(
                name,
                EvalValue::Class {
                    name: name.clone(),
                    methods: methods.clone(),
                },
            );
            Ok(None)
        }
    }
}

/// # Errors
///
/// Will return `Err` if the expression cannot be evaluated.
#[allow(clippy::too_many_lines)]
pub fn evaluate_expression(expr: &Expr, env: &Environment) -> Result<EvalValue, LoxError> {
    match expr {
        Expr::Number(value) => Ok(EvalValue::Number(*value)),
        Expr::String(value) => Ok(EvalValue::String(value.clone())),
        Expr::Bool(value) => Ok(EvalValue::Bool(*value)),
        Expr::Nil => Ok(EvalValue::Nil),
        Expr::Identifier { name, depth } => env.get(name, *depth),
        Expr::This { depth } => env.get("this", *depth),
        Expr::Group(inner) => evaluate_expression(inner, env),
        Expr::Unary { operator, right } => {
            let evaluated_right = evaluate_expression(right, env)?;
            match (operator.as_str(), evaluated_right) {
                ("-", EvalValue::Number(value)) => Ok(EvalValue::Number(-value)),
                ("!", EvalValue::Bool(value)) => Ok(EvalValue::Bool(!value)),
                ("!", EvalValue::Nil) => Ok(EvalValue::Bool(true)),
                ("!", _) => Ok(EvalValue::Bool(false)),
                _ => Err(LoxError::RuntimeError(anyhow::anyhow!(
                    "Unsupported unary operation"
                ))),
            }
        }
        Expr::Binary {
            operator,
            left,
            right,
        } => {
            match operator.as_str() {
                "or" => match evaluate_expression(left, env)? {
                    EvalValue::Bool(false) | EvalValue::Nil => {
                        return evaluate_expression(right, env);
                    }
                    eval_left => return Ok(eval_left),
                },
                "and" => match evaluate_expression(left, env)? {
                    EvalValue::Bool(false) => return Ok(EvalValue::Bool(false)),
                    EvalValue::Nil => return Ok(EvalValue::Nil),
                    _ => return evaluate_expression(right, env),
                },
                _ => {}
            }

            // must ensure that evaluate left expression before right expression, to avoid side effects
            let evaluated_left = evaluate_expression(left, env)?;
            let evaluated_right = evaluate_expression(right, env)?;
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
                    "Unsupported binary operation"
                ))),
            }
        }
        Expr::Assign { target, value } => match &**target {
            Expr::Identifier { name, depth } => {
                let evaluated_right = evaluate_expression(value, env)?;
                env.assign(name, evaluated_right.clone(), *depth)?;
                Ok(evaluated_right)
            }
            Expr::Property { object, property } => match evaluate_expression(object, env)? {
                EvalValue::ClassInstance { properties, .. } => {
                    let evaluated_right = evaluate_expression(value, env)?;
                    properties
                        .borrow_mut()
                        .insert(property.clone(), evaluated_right.clone());
                    Ok(evaluated_right)
                }
                _ => Err(LoxError::RuntimeError(anyhow::anyhow!(
                    "Attempted to assign property '{}' on a non-object value",
                    property
                ))),
            },
            _ => Err(LoxError::RuntimeError(anyhow::anyhow!(
                "Invalid assignment target"
            ))),
        },
        Expr::FunctionCall { callee, arguments } => {
            let function = evaluate_expression(callee, env)?;
            match function {
                EvalValue::Function {
                    name,
                    params,
                    body,
                    closure,
                } => {
                    if arguments.len() != params.len() {
                        return Err(LoxError::RuntimeError(anyhow::anyhow!(
                            "Function '{}' expects {} arguments, but got {}",
                            name,
                            params.len(),
                            arguments.len()
                        )));
                    }
                    let new_env = closure.push_scope();
                    for (param, arg) in params.iter().zip(arguments.iter()) {
                        let arg_value = evaluate_expression(arg, env)?;
                        new_env.set(param, arg_value);
                    }
                    for stmt in body {
                        if let Some(val) = evaluate_statement(&stmt, &new_env)? {
                            return Ok(val);
                        }
                    }
                    if name == "init" && new_env.get("this", 0).is_ok() {
                        return new_env.get("this", 0);
                    }
                    Ok(EvalValue::Nil)
                }
                EvalValue::NativeFunction { func, .. } => func(
                    &arguments
                        .iter()
                        .map(|arg| evaluate_expression(arg, env))
                        .collect::<Result<Vec<_>, _>>()?,
                ),
                EvalValue::Class { name, methods } => {
                    let properties = Rc::new(RefCell::new(HashMap::new()));
                    let new_env = env.push_scope();
                    new_env.set(
                        "this",
                        EvalValue::ClassInstance {
                            name: name.clone(),
                            properties: properties.clone(),
                        },
                    );
                    for method in methods {
                        if let Stmt::Fun {
                            name: method_name,
                            params,
                            body,
                        } = method
                        {
                            let method_value = EvalValue::Function {
                                name: method_name.clone(),
                                params: params.clone(),
                                body: body.clone(),
                                closure: new_env.clone(),
                            };
                            properties
                                .borrow_mut()
                                .insert(method_name.clone(), method_value);
                        }
                    }
                    let class_instance = EvalValue::ClassInstance {
                        name,
                        properties: properties.clone(),
                    };

                    let init_method = properties.borrow().get("init").cloned();
                    if let Some(EvalValue::Function {
                        name,
                        params,
                        body,
                        closure,
                    }) = init_method
                    {
                        if arguments.len() != params.len() {
                            return Err(LoxError::RuntimeError(anyhow::anyhow!(
                                "Function '{}' expects {} arguments, but got {}",
                                name,
                                params.len(),
                                arguments.len()
                            )));
                        }
                        let new_env = closure.push_scope();
                        for (param, arg) in params.iter().zip(arguments.iter()) {
                            let arg_value = evaluate_expression(arg, env)?;
                            new_env.set(param, arg_value);
                        }
                        for stmt in body {
                            if evaluate_statement(&stmt, &new_env)?.is_some() {
                                break;
                            }
                        }
                    }
                    Ok(class_instance)
                }
                _ => Err(LoxError::RuntimeError(anyhow::anyhow!(
                    "Attempted to call a non-function value"
                ))),
            }
        }
        Expr::Property { object, property } => {
            let object_value = evaluate_expression(object, env)?;
            match object_value {
                EvalValue::ClassInstance { properties, .. } => {
                    properties.borrow().get(property).map_or_else(
                        || {
                            Err(LoxError::RuntimeError(anyhow::anyhow!(
                                "Property '{}' not found on object",
                                property
                            )))
                        },
                        |value| Ok(value.clone()),
                    )
                }
                _ => Err(LoxError::RuntimeError(anyhow::anyhow!(
                    "Attempted to access property '{}' on a non-object value",
                    property
                ))),
            }
        }
    }
}
