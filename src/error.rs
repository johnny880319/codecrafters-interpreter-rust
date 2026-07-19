use anyhow::Error;

#[derive(Debug)]
pub enum LoxError {
    CompileError(Error),
    RuntimeError(Error),
}

pub fn handle_error(error: LoxError) -> ! {
    match error {
        LoxError::CompileError(e) => {
            eprintln!("Parse Error: {e}");
            std::process::exit(65);
        }
        LoxError::RuntimeError(e) => {
            eprintln!("Runtime Error: {e}");
            std::process::exit(70);
        }
    }
}
