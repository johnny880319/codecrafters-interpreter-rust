use crate::environment::Environment;
use crate::error::LoxError;
use crate::evaluate;
use crate::evaluate::EvalValue;
use crate::parsing;
use crate::printing;
use crate::scanning::{Token, TokenType};

use anyhow::Result;

pub fn run_program(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    let mut l = 0;
    while l < tokens.len() && tokens[l].kind != TokenType::Eof {
        let r = find_next_semicolon(tokens, l) + 1;
        run_declaration(&tokens[l..r], env)?;
        l = r;
    }
    Ok(())
}

fn run_declaration(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    match tokens[0].kind {
        TokenType::Var => run_var_decl(tokens, env),
        _ => run_statement(tokens, env),
    }
}

fn run_var_decl(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    let n = tokens.len();
    let identifier = tokens[1].lexeme.clone();

    let eval_value = if n > 3 && tokens[2].kind == TokenType::Equal {
        let expr = parsing::parse_expression(&tokens[3..n - 1])?;
        evaluate::evaluate_expression(expr, env)?
    } else {
        EvalValue::Nil
    };

    env.variables.insert(identifier, eval_value);
    Ok(())
}

fn run_statement(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    match tokens[0].kind {
        TokenType::Print => run_print_stmt(tokens, env)?,
        _ => run_expr_stmt(tokens, env)?,
    }
    Ok(())
}

fn run_print_stmt(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    let n = tokens.len();
    let expr = parsing::parse_expression(&tokens[1..n - 1])?;
    let eval_value = evaluate::evaluate_expression(expr, env)?;
    printing::print_evaluate_results(eval_value);
    Ok(())
}

fn run_expr_stmt(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    let n = tokens.len();
    let expr = parsing::parse_expression(&tokens[..n - 1])?;
    _ = evaluate::evaluate_expression(expr, env)?;
    Ok(())
}

fn find_next_semicolon(tokens: &[Token], start: usize) -> usize {
    let mut end = start;
    while end < tokens.len() && tokens[end].kind != TokenType::Semicolon {
        end += 1;
    }
    end
}
