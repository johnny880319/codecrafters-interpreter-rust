use crate::environment::Environment;
use crate::error::LoxError;
use crate::evaluate;
use crate::evaluate::EvalValue;
use crate::parsing;
use crate::printing;
use crate::scanning::{Token, TokenType};

use anyhow::Result;

pub fn run_program(tokens: &[Token], env: &mut Environment) -> Result<(), LoxError> {
    let end = run_declarations(tokens, 0, env)?;
    if end >= tokens.len() || tokens[end].kind != TokenType::Eof {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected end of input after program"
        )));
    }
    Ok(())
}

fn run_declarations(
    tokens: &[Token],
    mut start: usize,
    env: &mut Environment,
) -> Result<usize, LoxError> {
    let end_tokens = [TokenType::RightBrace, TokenType::Eof];
    while start < tokens.len() && !end_tokens.contains(&tokens[start].kind) {
        start = run_declaration(tokens, start, env)?;
    }
    Ok(start)
}

fn run_declaration(
    tokens: &[Token],
    start: usize,
    env: &mut Environment,
) -> Result<usize, LoxError> {
    if start >= tokens.len() {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected a declaration but found end of input"
        )));
    }

    match tokens[start].kind {
        TokenType::Var => run_var_decl(tokens, start, env),
        _ => run_statement(tokens, start, env),
    }
}

fn run_var_decl(tokens: &[Token], start: usize, env: &mut Environment) -> Result<usize, LoxError> {
    if start + 2 >= tokens.len()
        || tokens[start].kind != TokenType::Var
        || tokens[start + 1].kind != TokenType::Identifier
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid variable declaration"
        )));
    }

    let identifier = tokens[start + 1].lexeme.clone();
    let end =
        find_leftmost_operator(tokens, start + 2, &[TokenType::Semicolon]).ok_or_else(|| {
            LoxError::CompileError(anyhow::anyhow!(
                "Variable declaration must end with a semicolon"
            ))
        })?;

    let eval_value = if tokens[start + 2].kind == TokenType::Equal {
        let expr = parsing::parse_expression(&tokens[start + 3..end])?;
        evaluate::evaluate_expression(expr, env)?
    } else if end == start + 2 {
        EvalValue::Nil
    } else {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid variable declaration"
        )));
    };

    env.set(&identifier, eval_value);
    Ok(end + 1)
}

fn run_statement(tokens: &[Token], start: usize, env: &mut Environment) -> Result<usize, LoxError> {
    if start >= tokens.len() {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected a statement but found end of input"
        )));
    }

    match tokens[start].kind {
        TokenType::Print => run_print_stmt(tokens, start, env),
        TokenType::LeftBrace => run_block(tokens, start, env),
        _ => run_expr_stmt(tokens, start, env),
    }
}

fn run_block(tokens: &[Token], start: usize, env: &mut Environment) -> Result<usize, LoxError> {
    if start >= tokens.len() || tokens[start].kind != TokenType::LeftBrace {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected left brace at the start of a block"
        )));
    }
    let end = find_leftmost_operator(tokens, start, &[TokenType::RightBrace]).ok_or_else(|| {
        LoxError::CompileError(anyhow::anyhow!("Block must end with a right brace"))
    })?;

    // must pop the scope after running the block, even if an error occurs
    env.push_scope();
    let run_end = run_declarations(tokens, start + 1, env);
    env.pop_scope();

    match run_end {
        Ok(run_end) => {
            if run_end != end {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Expected right brace at the end of a block"
                )));
            }
            Ok(end + 1)
        }
        Err(e) => Err(e),
    }
}

fn run_print_stmt(
    tokens: &[Token],
    start: usize,
    env: &mut Environment,
) -> Result<usize, LoxError> {
    if start >= tokens.len() || tokens[start].kind != TokenType::Print {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected 'print' keyword"
        )));
    }

    let end =
        find_leftmost_operator(tokens, start + 1, &[TokenType::Semicolon]).ok_or_else(|| {
            LoxError::CompileError(anyhow::anyhow!(
                "Expression statement must end with a semicolon"
            ))
        })?;

    let expr = parsing::parse_expression(&tokens[start + 1..end])?;
    let eval_value = evaluate::evaluate_expression(expr, env)?;
    printing::print_evaluate_results(eval_value);
    Ok(end + 1)
}

fn run_expr_stmt(tokens: &[Token], start: usize, env: &mut Environment) -> Result<usize, LoxError> {
    let end = find_leftmost_operator(tokens, start, &[TokenType::Semicolon]).ok_or_else(|| {
        LoxError::CompileError(anyhow::anyhow!(
            "Expression statement must end with a semicolon"
        ))
    })?;

    let expr = parsing::parse_expression(&tokens[start..end])?;
    _ = evaluate::evaluate_expression(expr, env)?;
    Ok(end + 1)
}

fn find_leftmost_operator(
    tokens: &[Token],
    start: usize,
    operators: &[TokenType],
) -> Option<usize> {
    let mut end = start;
    let mut block_depth = 0;

    while end < tokens.len() {
        match tokens[end].kind {
            TokenType::LeftBrace | TokenType::LeftParen => block_depth += 1,
            TokenType::RightBrace | TokenType::RightParen => block_depth -= 1,
            _ => {}
        }
        if block_depth == 0 && operators.contains(&tokens[end].kind) {
            return Some(end);
        }
        end += 1;
    }
    None
}
