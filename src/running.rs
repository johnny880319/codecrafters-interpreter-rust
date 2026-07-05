use crate::error::LoxError;
use crate::evaluate;
use crate::parsing;
use crate::printing;
use crate::scanning::{Token, TokenType};

use anyhow::Result;

pub fn run_program(tokens: &[Token]) -> Result<(), LoxError> {
    let mut l = 0;
    while l < tokens.len() && tokens[l].kind != TokenType::Eof {
        let r = find_next_semicolon(tokens, l) + 1;
        run_declaration(&tokens[l..r])?;
        l = r;
    }
    Ok(())
}

fn run_declaration(tokens: &[Token]) -> Result<(), LoxError> {
    run_statement(tokens)
}

fn run_statement(tokens: &[Token]) -> Result<(), LoxError> {
    match tokens[0].kind {
        TokenType::Print => run_print_stmt(tokens)?,
        _ => run_expr_stmt(tokens)?,
    }
    Ok(())
}

fn run_print_stmt(tokens: &[Token]) -> Result<(), LoxError> {
    let n = tokens.len();
    let expr = parsing::parse_expression(&tokens[1..n - 1])?;
    let eval_value = evaluate::evaluate_expression(expr)?;
    printing::print_evaluate_results(eval_value);
    Ok(())
}

fn run_expr_stmt(tokens: &[Token]) -> Result<(), LoxError> {
    let n = tokens.len();
    let expr = parsing::parse_expression(&tokens[..n - 1])?;
    _ = evaluate::evaluate_expression(expr)?;
    Ok(())
}

fn find_next_semicolon(tokens: &[Token], start: usize) -> usize {
    let mut end = start;
    while end < tokens.len() && tokens[end].kind != TokenType::Semicolon {
        end += 1;
    }
    end
}
