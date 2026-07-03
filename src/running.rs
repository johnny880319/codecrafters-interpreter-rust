use crate::evaluate;
use crate::parsing;
use crate::printing;
use crate::scanning::{Token, TokenType};

use anyhow::Result;

pub fn run(tokens: &[Token]) -> Result<()> {
    let mut offset = 0;
    while offset < tokens.len() {
        let token = &tokens[offset];
        offset += 1;
        match token.kind {
            TokenType::Print => {
                offset = run_print_statement(tokens, offset)?;
            }
            TokenType::Eof => {
                break;
            }
            _ => {
                return Err(anyhow::anyhow!("Unexpected token: {}", token.kind.as_str()));
            }
        }
    }
    Ok(())
}

fn run_print_statement(tokens: &[Token], start: usize) -> Result<usize> {
    let mut end = start;
    while end < tokens.len() && tokens[end].kind != TokenType::Semicolon {
        end += 1;
    }
    if end >= tokens.len() {
        return Err(anyhow::anyhow!(
            "Expected ';' at the end of print statement"
        ));
    }

    let expr = parsing::parse_expression(&tokens[start..end])?;
    let eval_value = evaluate::evaluate_expression(expr)?;

    printing::print_evaluate_results(eval_value);

    Ok(end + 1)
}
