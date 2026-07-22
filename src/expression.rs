use crate::error::LoxError;
use crate::scanning::{Token, TokenType};
use anyhow::Result;

#[derive(PartialEq, Clone, Debug)]
pub enum Expr {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
    Group(Box<Self>),
    Identifier {
        name: String,
        depth: usize,
    },
    This {
        depth: usize,
    },
    Super {
        depth: usize,
        method: String,
    },
    Unary {
        operator: String,
        right: Box<Self>,
    },
    Assign {
        target: Box<Self>,
        value: Box<Self>,
    },
    Binary {
        operator: String,
        left: Box<Self>,
        right: Box<Self>,
    },
    FunctionCall {
        callee: Box<Self>,
        arguments: Vec<Self>,
    },
    Property {
        object: Box<Self>,
        property: String,
    },
}

/// # Errors
///
/// Will return `Err` if the tokens do not form a valid expression.
pub fn parse_expression(tokens: &[Token]) -> Result<Expr, LoxError> {
    if tokens.is_empty() {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "No tokens to parse"
        )));
    }
    if tokens[tokens.len() - 1].kind == TokenType::Eof {
        return parse_assignment(&tokens[..tokens.len() - 1]);
    }
    parse_assignment(tokens)
}

fn parse_assignment(tokens: &[Token]) -> Result<Expr, LoxError> {
    let mut offset = 0;
    let mut parentheses_depth = 0;
    while offset < tokens.len() {
        match tokens[offset].kind {
            TokenType::LeftParen => parentheses_depth += 1,
            TokenType::RightParen => parentheses_depth -= 1,
            TokenType::Equal if parentheses_depth == 0 => break,
            _ => {}
        }
        offset += 1;
    }
    if offset == tokens.len() {
        return parse_logic_or(tokens);
    }

    Ok(Expr::Assign {
        target: Box::new(parse_call(&tokens[..offset])?),
        value: Box::new(parse_assignment(&tokens[offset + 1..])?),
    })
}

fn parse_logic_or(tokens: &[Token]) -> Result<Expr, LoxError> {
    handle_binary(tokens, &[TokenType::Or], parse_logic_and)
}

fn parse_logic_and(tokens: &[Token]) -> Result<Expr, LoxError> {
    handle_binary(tokens, &[TokenType::And], parse_equality)
}

fn parse_equality(tokens: &[Token]) -> Result<Expr, LoxError> {
    handle_binary(
        tokens,
        &[TokenType::BangEqual, TokenType::EqualEqual],
        parse_comparison,
    )
}

fn parse_comparison(tokens: &[Token]) -> Result<Expr, LoxError> {
    handle_binary(
        tokens,
        &[
            TokenType::Less,
            TokenType::LessEqual,
            TokenType::Greater,
            TokenType::GreaterEqual,
        ],
        parse_term,
    )
}

fn parse_term(tokens: &[Token]) -> Result<Expr, LoxError> {
    handle_binary(tokens, &[TokenType::Plus, TokenType::Minus], parse_factor)
}

fn parse_factor(tokens: &[Token]) -> Result<Expr, LoxError> {
    handle_binary(tokens, &[TokenType::Star, TokenType::Slash], parse_unary)
}

fn parse_unary(tokens: &[Token]) -> Result<Expr, LoxError> {
    if tokens.is_empty() {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "No tokens to parse"
        )));
    }

    match tokens[0].kind {
        TokenType::Bang | TokenType::Minus => {
            let child_node = parse_unary(&tokens[1..])?;
            Ok(Expr::Unary {
                operator: tokens[0].lexeme.clone(),
                right: Box::new(child_node),
            })
        }
        _ => parse_call(tokens),
    }
}

fn parse_call(tokens: &[Token]) -> Result<Expr, LoxError> {
    if tokens.is_empty() {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "No tokens to parse"
        )));
    }

    let (mut callee, mut l) = match tokens[0].kind {
        TokenType::LeftParen => {
            let mut parentheses_depth = 0;
            let mut r = 0;
            while r < tokens.len() {
                match tokens[r].kind {
                    TokenType::LeftParen => parentheses_depth += 1,
                    TokenType::RightParen => parentheses_depth -= 1,
                    _ => {}
                }
                r += 1;
                if parentheses_depth == 0 {
                    break;
                }
            }
            (parse_primary(&tokens[..r])?, r)
        }
        TokenType::Super => {
            if tokens.len() < 3 || tokens[1].kind != TokenType::Dot {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Expected '.<method>' after 'super'"
                )));
            }
            (parse_primary(&tokens[..3])?, 3)
        }
        _ => (parse_primary(&tokens[0..1])?, 1),
    };

    let mut r = l;
    let mut parentheses_depth = 0;
    while r < tokens.len() {
        match tokens[r].kind {
            TokenType::LeftParen => parentheses_depth += 1,
            TokenType::RightParen => parentheses_depth -= 1,
            _ => {}
        }
        if parentheses_depth != 0 {
            r += 1;
            continue;
        }
        match tokens[r].kind {
            TokenType::RightParen => {
                let args = parse_arguments(&tokens[l + 1..r])?;
                callee = Expr::FunctionCall {
                    callee: Box::new(callee),
                    arguments: args,
                };
                r += 1;
                l = r;
            }
            TokenType::Dot
                if r + 1 < tokens.len() && tokens[r + 1].kind == TokenType::Identifier =>
            {
                callee = Expr::Property {
                    object: Box::new(callee),
                    property: tokens[r + 1].lexeme.clone(),
                };
                r += 2;
                l = r;
            }
            _ => {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Unexpected call tokens: {:?}",
                    &tokens
                )));
            }
        }
    }
    if parentheses_depth != 0 {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "Mismatched parentheses in function call"
        )));
    }
    Ok(callee)
}

fn parse_primary(tokens: &[Token]) -> Result<Expr, LoxError> {
    if tokens.is_empty() {
        return Err(LoxError::CompileError(anyhow::anyhow!(
            "No tokens to parse"
        )));
    }

    let n = tokens.len();

    match tokens[0].kind {
        TokenType::LeftParen if tokens[n - 1].kind == TokenType::RightParen => {
            Ok(Expr::Group(Box::new(parse_expression(&tokens[1..n - 1])?)))
        }
        TokenType::Super => {
            if tokens.len() != 3 || tokens[1].kind != TokenType::Dot {
                return Err(LoxError::CompileError(anyhow::anyhow!(
                    "Expected '.<method>' after 'super'"
                )));
            }
            let property = parse_primary(&tokens[2..])?;
            if let Expr::Identifier { name, .. } = property {
                Ok(Expr::Super {
                    depth: 0,
                    method: name,
                })
            } else {
                Err(LoxError::CompileError(anyhow::anyhow!(
                    "Expected identifier after 'super.'"
                )))
            }
        }
        _ if n != 1 => Err(LoxError::CompileError(anyhow::anyhow!(
            "Unexpected primary tokens: {:?}",
            tokens
        ))),
        TokenType::Number => {
            let value = tokens[0].literal.as_ref().ok_or_else(|| {
                LoxError::CompileError(anyhow::anyhow!("Expected literal for number token"))
            })?;
            let value = value
                .parse::<f64>()
                .map_err(|_| LoxError::CompileError(anyhow::anyhow!("Invalid number: {value}")))?;
            Ok(Expr::Number(value))
        }
        TokenType::String => {
            let value = tokens[0].literal.as_ref().ok_or_else(|| {
                LoxError::CompileError(anyhow::anyhow!("Expected literal for string token"))
            })?;
            Ok(Expr::String(value.clone()))
        }
        TokenType::Identifier => {
            let name = tokens[0].lexeme.clone();
            Ok(Expr::Identifier { name, depth: 0 })
        }
        TokenType::True => Ok(Expr::Bool(true)),
        TokenType::False => Ok(Expr::Bool(false)),
        TokenType::Nil => Ok(Expr::Nil),
        TokenType::This => Ok(Expr::This { depth: 0 }),
        _ => Err(LoxError::CompileError(anyhow::anyhow!(
            "Unexpected primary tokens: {:?}",
            tokens
        ))),
    }
}

fn parse_arguments(tokens: &[Token]) -> Result<Vec<Expr>, LoxError> {
    let mut args = Vec::new();
    let mut l = 0;
    let mut parentheses_depth = 0;

    for (r, token) in tokens.iter().enumerate() {
        match token.kind {
            TokenType::LeftParen => parentheses_depth += 1,
            TokenType::RightParen => parentheses_depth -= 1,
            TokenType::Comma if parentheses_depth == 0 => {
                args.push(parse_expression(&tokens[l..r])?);
                l = r + 1;
            }
            _ => {}
        }
    }
    if l < tokens.len() {
        args.push(parse_expression(&tokens[l..])?);
    }
    Ok(args)
}

fn handle_binary(
    tokens: &[Token],
    operators: &[TokenType],
    next_parser: fn(&[Token]) -> Result<Expr, LoxError>,
) -> Result<Expr, LoxError> {
    let mut left_expr = None;
    let mut operator = None;

    let mut l = 0;
    let mut parentheses_depth = 0;

    for (r, token) in tokens.iter().enumerate() {
        match token.kind {
            TokenType::LeftParen => parentheses_depth += 1,
            TokenType::RightParen => parentheses_depth -= 1,
            _ if parentheses_depth != 0 || r == 0 || !is_expression(&tokens[r - 1]) => {}
            ref k if operators.contains(k) => {
                let right_expr = next_parser(&tokens[l..r])?;
                left_expr = Some(get_left_expr(operator, left_expr, right_expr));
                operator = Some(tokens[r].lexeme.clone());
                l = r + 1;
            }
            _ => {}
        }
    }

    let right_expr = next_parser(&tokens[l..tokens.len()])?;
    Ok(get_left_expr(operator, left_expr, right_expr))
}

fn get_left_expr(operator: Option<String>, left_expr: Option<Expr>, right_expr: Expr) -> Expr {
    match left_expr {
        Some(left) => Expr::Binary {
            operator: operator.unwrap(),
            left: Box::new(left),
            right: Box::new(right_expr),
        },
        None => right_expr,
    }
}

const fn is_expression(token: &Token) -> bool {
    matches!(
        token.kind,
        TokenType::Number
            | TokenType::String
            | TokenType::True
            | TokenType::False
            | TokenType::Nil
            | TokenType::RightParen
            | TokenType::Identifier
    )
}
