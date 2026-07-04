use anyhow::Error;

pub enum LoxError {
    ParseError(Error),
    RuntimeError(Error),
}

pub fn handle_error(error: LoxError) {
    match error {
        LoxError::ParseError(e) => {
            eprintln!("Parse Error: {e}");
            std::process::exit(65);
        }
        LoxError::RuntimeError(e) => {
            eprintln!("Runtime Error: {e}");
            std::process::exit(70);
        }
    }
}
