use crate::error::LoxError;
use crate::evaluate;
use crate::parsing;
use crate::printing;
use crate::scanning::{Token, TokenType};

use anyhow::Result;

pub fn run(tokens: &[Token]) -> Result<(), LoxError> {
    let mut offset = 0;
    while offset < tokens.len() {
        let token = &tokens[offset];
        match token.kind {
            TokenType::Print => {
                offset = run_print_statement(tokens, offset + 1)?;
            }
            TokenType::Eof => {
                break;
            }
            _ => {
                let end = find_next_semicolon(tokens, offset)?;
                let expr = parsing::parse_expression(&tokens[offset..end])?;
                evaluate::evaluate_expression(expr)?;
                offset = end + 1;
            }
        }
    }
    Ok(())
}

fn run_print_statement(tokens: &[Token], start: usize) -> Result<usize, LoxError> {
    let end = find_next_semicolon(tokens, start)?;

    let expr = parsing::parse_expression(&tokens[start..end])?;
    let eval_value = evaluate::evaluate_expression(expr)?;

    printing::print_evaluate_results(eval_value);

    Ok(end + 1)
}

fn find_next_semicolon(tokens: &[Token], start: usize) -> Result<usize, LoxError> {
    let mut end = start;
    while end < tokens.len() && tokens[end].kind != TokenType::Semicolon {
        end += 1;
    }
    if end >= tokens.len() {
        Err(LoxError::RuntimeError(anyhow::anyhow!(
            "Expected ';', but reached end of tokens"
        )))
    } else {
        Ok(end)
    }
}
