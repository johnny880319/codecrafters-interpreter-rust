use crate::environment::Environment;
use crate::error::LoxError;
use crate::evaluate;
use crate::evaluate::EvalValue;
use crate::parsing;
use crate::printing;
use crate::scanning::{Token, TokenType};

use anyhow::Result;

pub fn run_program(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    let n = tokens.len();
    if n == 0 || tokens[n - 1].kind != TokenType::Eof {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Program must end with an EOF token"
        )));
    }
    run_declarations(&tokens[..n - 1], env)
}

fn run_declarations(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    let mut l = 0;
    while l < tokens.len() {
        let r = find_declaration_end(tokens, l);
        if r > tokens.len() {
            return Err(LoxError::CompileError(anyhow::anyhow!(
                "Declaration does not end with a semicolon or right brace"
            )));
        }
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

    env.set(&identifier, eval_value);
    Ok(())
}

fn run_statement(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    match tokens[0].kind {
        TokenType::Print => run_print_stmt(tokens, env)?,
        TokenType::LeftBrace => run_block(tokens, env)?,
        _ => run_expr_stmt(tokens, env)?,
    }
    Ok(())
}

fn run_block(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    let n = tokens.len();
    if n < 2
        || tokens[0].kind != TokenType::LeftBrace
        || tokens[n - 1].kind != TokenType::RightBrace
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Block must start with '{{' and end with '}}'"
        )));
    }

    // must pop the scope after running the block, even if an error occurs
    env.push_scope();
    let err = run_declarations(&tokens[1..tokens.len() - 1], env);
    env.pop_scope();
    err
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

fn find_declaration_end(tokens: &[Token], start: usize) -> usize {
    let mut end = start;
    let mut brace_depth = 0;

    while end < tokens.len() {
        match tokens[end].kind {
            TokenType::LeftBrace => brace_depth += 1,
            TokenType::RightBrace if brace_depth == 1 => break,
            TokenType::RightBrace => brace_depth -= 1,
            TokenType::Semicolon if brace_depth == 0 => break,
            _ => {}
        }
        end += 1;
    }
    end + 1
}
