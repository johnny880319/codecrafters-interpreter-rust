use crate::error::LoxError;
use crate::expression;
use crate::expression::Expr;
use crate::scanning::{Token, TokenType};

use anyhow::Result;

#[derive(PartialEq, Clone, Debug)]
pub enum Stmt {
    Var {
        name: String,
        initializer: Expr,
    },
    Expr(Expr),
    Print(Expr),
    Return(Expr),
    Block(Vec<Self>),
    If {
        condition: Expr,
        then_branch: Box<Self>,
        else_branch: Option<Box<Self>>,
    },
    While {
        condition: Expr,
        loop_branch: Box<Self>,
    },
    For {
        initializer: Option<Box<Self>>,
        condition: Option<Expr>,
        increment: Option<Expr>,
        loop_branch: Box<Self>,
    },
    Fun {
        name: String,
        params: Vec<String>,
        body: Vec<Self>,
    },
    Class {
        parent: Option<String>,
        name: String,
        methods: Vec<Self>,
    },
}

/// # Errors
///
/// Will return `Err` if the tokens do not form a valid program.
pub fn parse_program(tokens: &[Token]) -> Result<Vec<Stmt>, LoxError> {
    let (stmts, end) = parse_declarations(tokens, 0)?;
    if end > tokens.len() || tokens[end - 1].kind != TokenType::Eof {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected end of input after program"
        )));
    }
    Ok(stmts)
}

fn parse_declaration(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start >= tokens.len() {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected a declaration but found end of input"
        )));
    }

    match tokens[start].kind {
        TokenType::Class => parse_class_decl(tokens, start),
        TokenType::Fun => parse_fun_decl(tokens, start),
        TokenType::Var => parse_var_decl(tokens, start),
        _ => parse_statement(tokens, start),
    }
}

fn parse_class_decl(tokens: &[Token], mut start: usize) -> Result<(Stmt, usize), LoxError> {
    if start + 3 >= tokens.len()
        || tokens[start].kind != TokenType::Class
        || tokens[start + 1].kind != TokenType::Identifier
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid class declaration"
        )));
    }
    let name = tokens[start + 1].lexeme.clone();
    start += 2;

    let parent = if tokens[start].kind == TokenType::Less
        && tokens[start + 1].kind == TokenType::Identifier
    {
        let parent_name = tokens[start + 1].lexeme.clone();
        start += 2; // Skip the '<' and the parent identifier
        Some(parent_name)
    } else {
        None
    };

    if start >= tokens.len() || tokens[start].kind != TokenType::LeftBrace {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Class declaration must be followed by a left brace"
        )));
    }
    start += 1; // Skip the left brace

    let mut methods = Vec::new();
    while start < tokens.len() && tokens[start].kind != TokenType::RightBrace {
        let (method, end) = parse_function(tokens, start)?;
        methods.push(method);
        start = end;
    }
    if start >= tokens.len() || tokens[start].kind != TokenType::RightBrace {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Class declaration must be enclosed in braces"
        )));
    }
    Ok((
        Stmt::Class {
            name,
            parent,
            methods,
        },
        start + 1,
    ))
}

fn parse_fun_decl(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start + 1 >= tokens.len()
        || tokens[start].kind != TokenType::Fun
        || tokens[start + 1].kind != TokenType::Identifier
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid function declaration"
        )));
    }

    parse_function(tokens, start + 1)
}

fn parse_function(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start + 3 >= tokens.len()
        || tokens[start].kind != TokenType::Identifier
        || tokens[start + 1].kind != TokenType::LeftParen
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid function declaration"
        )));
    }

    let name = tokens[start].lexeme.clone();
    let (params, params_end) = parse_parameters(tokens, start + 2)?;
    if tokens[params_end].kind != TokenType::RightParen {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Function declaration must have parameters enclosed in parentheses"
        )));
    }
    let (body, body_end) = parse_block(tokens, params_end + 1)?;
    Ok((Stmt::Fun { name, params, body }, body_end))
}

fn parse_parameters(tokens: &[Token], start: usize) -> Result<(Vec<String>, usize), LoxError> {
    if tokens[start].kind == TokenType::RightParen {
        return Ok((Vec::new(), start));
    }

    let mut params = Vec::new();
    let mut end = start;
    while end < tokens.len() {
        match tokens[end].kind {
            TokenType::Identifier => {
                params.push(tokens[end].lexeme.clone());
                end += 1;
                if end < tokens.len() && tokens[end].kind == TokenType::Comma {
                    end += 1; // Skip the comma
                } else {
                    break; // No more parameters
                }
            }
            _ => {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Invalid function parameter"
                )));
            }
        }
    }
    Ok((params, end))
}

fn parse_var_decl(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start + 2 >= tokens.len()
        || tokens[start].kind != TokenType::Var
        || tokens[start + 1].kind != TokenType::Identifier
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid variable declaration"
        )));
    }

    let name = tokens[start + 1].lexeme.clone();
    let end =
        find_leftmost_operator(tokens, start + 2, &[TokenType::Semicolon]).ok_or_else(|| {
            LoxError::CompileError(anyhow::anyhow!(
                "Variable declaration must end with a semicolon"
            ))
        })?;

    let initializer = if tokens[start + 2].kind == TokenType::Equal {
        expression::parse_expression(&tokens[start + 3..end])?
    } else if end == start + 2 {
        Expr::Nil
    } else {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid variable declaration"
        )));
    };

    Ok((Stmt::Var { name, initializer }, end + 1))
}

fn parse_statement(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start >= tokens.len() {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected a statement but found end of input"
        )));
    }

    match tokens[start].kind {
        TokenType::Print => parse_print_stmt(tokens, start),
        TokenType::If => parse_if_stmt(tokens, start),
        TokenType::While => parse_while_stmt(tokens, start),
        TokenType::For => parse_for_stmt(tokens, start),
        TokenType::Return => parse_return_stmt(tokens, start),
        TokenType::LeftBrace => {
            let (stmts, end) = parse_block(tokens, start)?;
            Ok((Stmt::Block(stmts), end))
        }
        _ => parse_expr_stmt(tokens, start),
    }
}

fn parse_block(tokens: &[Token], start: usize) -> Result<(Vec<Stmt>, usize), LoxError> {
    if start >= tokens.len() || tokens[start].kind != TokenType::LeftBrace {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected left brace at the start of a block"
        )));
    }

    let (stmts, end) = parse_declarations(tokens, start + 1)?;

    if end > tokens.len() || tokens[end - 1].kind != TokenType::RightBrace {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected right brace at the end of a block"
        )));
    }

    Ok((stmts, end))
}

fn parse_print_stmt(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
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

    let expr = expression::parse_expression(&tokens[start + 1..end])?;
    Ok((Stmt::Print(expr), end + 1))
}

fn parse_expr_stmt(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    let end = find_leftmost_operator(tokens, start, &[TokenType::Semicolon]).ok_or_else(|| {
        LoxError::CompileError(anyhow::anyhow!(
            "Expression statement must end with a semicolon"
        ))
    })?;

    let expr = expression::parse_expression(&tokens[start..end])?;
    Ok((Stmt::Expr(expr), end + 1))
}

fn parse_if_stmt(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start + 4 >= tokens.len()
        || tokens[start].kind != TokenType::If
        || tokens[start + 1].kind != TokenType::LeftParen
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid if statement syntax"
        )));
    }

    let condition_start = start + 2;
    let condition_end = find_leftmost_operator(tokens, start + 1, &[TokenType::RightParen])
        .ok_or_else(|| {
            LoxError::CompileError(anyhow::anyhow!(
                "If statement condition must be enclosed in parentheses"
            ))
        })?;

    let condition = expression::parse_expression(&tokens[condition_start..condition_end])?;
    let (then_branch, mut end) = parse_statement(tokens, condition_end + 1)?;

    let mut else_branch = None;
    if end < tokens.len() && tokens[end].kind == TokenType::Else {
        let (else_stmt, else_end) = parse_statement(tokens, end + 1)?;
        (else_branch, end) = (Some(Box::new(else_stmt)), else_end);
    }

    Ok((
        Stmt::If {
            condition,
            then_branch: Box::new(then_branch),
            else_branch,
        },
        end,
    ))
}

fn parse_while_stmt(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start + 4 >= tokens.len()
        || tokens[start].kind != TokenType::While
        || tokens[start + 1].kind != TokenType::LeftParen
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid while statement syntax"
        )));
    }

    let condition_start = start + 2;
    let condition_end = find_leftmost_operator(tokens, start + 1, &[TokenType::RightParen])
        .ok_or_else(|| {
            LoxError::CompileError(anyhow::anyhow!(
                "While statement condition must be enclosed in parentheses"
            ))
        })?;

    let condition = expression::parse_expression(&tokens[condition_start..condition_end])?;
    let (loop_branch, end) = parse_statement(tokens, condition_end + 1)?;

    Ok((
        Stmt::While {
            condition,
            loop_branch: Box::new(loop_branch),
        },
        end,
    ))
}

fn parse_for_stmt(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start + 4 >= tokens.len()
        || tokens[start].kind != TokenType::For
        || tokens[start + 1].kind != TokenType::LeftParen
    {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Invalid for statement syntax"
        )));
    }
    let mut offset = start + 2;

    let initializer = match tokens[offset].kind {
        TokenType::Semicolon => {
            offset += 1;
            None
        }
        TokenType::Var => {
            let (stmt, end) = parse_var_decl(tokens, offset)?;
            offset = end;
            Some(stmt)
        }
        _ => {
            let (stmt, end) = parse_expr_stmt(tokens, offset)?;
            offset = end;
            Some(stmt)
        }
    };

    let condition = if tokens[offset].kind == TokenType::Semicolon {
        offset += 1;
        None
    } else {
        let end =
            find_leftmost_operator(tokens, offset, &[TokenType::Semicolon]).ok_or_else(|| {
                LoxError::CompileError(anyhow::anyhow!(
                    "For statement condition must end with a semicolon"
                ))
            })?;
        let expr = expression::parse_expression(&tokens[offset..end])?;
        offset = end + 1;
        Some(expr)
    };

    let increment = if tokens[offset].kind == TokenType::RightParen {
        offset += 1;
        None
    } else {
        // Find the right parenthesis from the left parenthesis, not from the current offset.
        let end = find_leftmost_operator(tokens, start + 1, &[TokenType::RightParen]).ok_or_else(
            || {
                LoxError::CompileError(anyhow::anyhow!(
                    "For statement increment must end with a right parenthesis"
                ))
            },
        )?;
        let expr = expression::parse_expression(&tokens[offset..end])?;
        offset = end + 1;
        Some(expr)
    };

    let (loop_branch, end) = parse_statement(tokens, offset)?;

    Ok((
        Stmt::For {
            initializer: initializer.map(Box::new),
            condition,
            increment,
            loop_branch: Box::new(loop_branch),
        },
        end,
    ))
}

fn parse_return_stmt(tokens: &[Token], start: usize) -> Result<(Stmt, usize), LoxError> {
    if start >= tokens.len() || tokens[start].kind != TokenType::Return {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Expected 'return' keyword"
        )));
    }

    let end =
        find_leftmost_operator(tokens, start + 1, &[TokenType::Semicolon]).ok_or_else(|| {
            LoxError::CompileError(anyhow::anyhow!(
                "Return statement must end with a semicolon"
            ))
        })?;

    let expr = if end == start + 1 {
        Expr::Nil
    } else {
        expression::parse_expression(&tokens[start + 1..end])?
    };

    Ok((Stmt::Return(expr), end + 1))
}

fn parse_declarations(tokens: &[Token], mut start: usize) -> Result<(Vec<Stmt>, usize), LoxError> {
    let end_tokens = [TokenType::RightBrace, TokenType::Eof];
    let mut stmts = Vec::new();
    while start < tokens.len() && !end_tokens.contains(&tokens[start].kind) {
        let (stmt, end) = parse_declaration(tokens, start)?;
        stmts.push(stmt);
        start = end;
    }
    Ok((stmts, start + 1))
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
