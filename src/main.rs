use codecrafters_interpreter::{
    environment, error, evaluate, expression, printing, resolve, scanning, statement,
};

use std::env;
use std::fs;

use environment::Environment;
use resolve::{ClassType, FunctionType};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <command> <filename>", args[0]);
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    let file_contents = fs::read_to_string(filename).unwrap_or_else(|e| {
        eprintln!("Failed to read file: {e}");
        String::new()
    });

    match command.as_str() {
        "tokenize" => {
            let (tokens, errors) = scanning::scan_tokens(&file_contents).unwrap_or_else(|e| {
                eprintln!("Failed to scan tokens: {e}");
                (Vec::new(), Vec::new())
            });

            printing::print_scan_results(&tokens, &errors);
            if !errors.is_empty() {
                std::process::exit(65);
            }
        }
        "parse" => {
            let (tokens, _) = scanning::scan_tokens(&file_contents).unwrap_or_else(|e| {
                eprintln!("Failed to scan tokens: {e}");
                (Vec::new(), Vec::new())
            });
            let expr = expression::parse_expression(&tokens).unwrap_or_else(|e| {
                error::handle_error(e);
            });
            printing::print_parse_results(expr);
        }
        "evaluate" => {
            let (tokens, _) = scanning::scan_tokens(&file_contents).unwrap_or_else(|e| {
                eprintln!("Failed to scan tokens: {e}");
                (Vec::new(), Vec::new())
            });
            let expr = expression::parse_expression(&tokens).unwrap_or_else(|e| {
                error::handle_error(e);
            });

            let eval_value = evaluate::evaluate_expression(&expr, &Environment::new())
                .unwrap_or_else(|e| {
                    error::handle_error(e);
                });
            printing::print_evaluate_results(eval_value);
        }
        "run" => {
            let (tokens, _) = scanning::scan_tokens(&file_contents).unwrap_or_else(|e| {
                eprintln!("Failed to scan tokens: {e}");
                (Vec::new(), Vec::new())
            });
            let mut stmts = statement::parse_program(&tokens).unwrap_or_else(|e| {
                error::handle_error(e);
            });

            let resolver = &mut resolve::Resolver::new();
            for stmt in &mut stmts {
                resolve::resolve_statement(stmt, resolver, FunctionType::None, ClassType::None)
                    .unwrap_or_else(|e| {
                        error::handle_error(e);
                    });
            }

            let env = &mut Environment::new();
            for stmt in stmts {
                evaluate::evaluate_statement(&stmt, env).unwrap_or_else(|e| {
                    error::handle_error(e);
                });
            }
        }
        _ => {
            eprintln!("Unknown command: {command}");
        }
    }
}
