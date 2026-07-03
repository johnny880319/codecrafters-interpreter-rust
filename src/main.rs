mod evaluate;
mod parsing;
mod printing;
mod running;
mod scanning;

use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} tokenize <filename>", args[0]);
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
            let expr = parsing::parse_expression(&tokens).unwrap_or_else(|e| {
                eprintln!("Failed to build AST: {e}");
                std::process::exit(65);
            });
            printing::print_parse_results(expr);
        }
        "evaluate" => {
            let (tokens, _) = scanning::scan_tokens(&file_contents).unwrap_or_else(|e| {
                eprintln!("Failed to scan tokens: {e}");
                (Vec::new(), Vec::new())
            });
            let expr = parsing::parse_expression(&tokens).unwrap_or_else(|e| {
                eprintln!("Failed to build AST: {e}");
                std::process::exit(65);
            });
            let eval_value = evaluate::evaluate_expression(expr).unwrap_or_else(|e| {
                eprintln!("Failed to evaluate expression: {e}");
                std::process::exit(70);
            });
            printing::print_evaluate_results(eval_value);
        }
        "run" => {
            let (tokens, _) = scanning::scan_tokens(&file_contents).unwrap_or_else(|e| {
                eprintln!("Failed to scan tokens: {e}");
                (Vec::new(), Vec::new())
            });
            running::run(&tokens).unwrap_or_else(|e| {
                eprintln!("Failed to run program: {e}");
                std::process::exit(65);
            });
        }
        _ => {
            eprintln!("Unknown command: {command}");
        }
    }
}
