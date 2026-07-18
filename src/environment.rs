use crate::error::LoxError;
use crate::evaluate::EvalValue;
use anyhow::Result;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Environment(Rc<EnvironmentInner>);

#[derive(Debug)]
struct EnvironmentInner {
    vars: RefCell<HashMap<String, EvalValue>>,
    parent: Option<Environment>,
}

impl Environment {
    #[must_use]
    pub fn new() -> Self {
        let mut scope = HashMap::new();
        scope.insert(
            "clock".to_string(),
            EvalValue::NativeFunction {
                name: "clock".to_string(),
                func: buildin_clock,
            },
        );
        Self(Rc::new(EnvironmentInner {
            vars: RefCell::new(scope),
            parent: None,
        }))
    }

    #[must_use]
    pub fn push_scope(&self) -> Self {
        let scope = HashMap::new();
        Self(Rc::new(EnvironmentInner {
            vars: RefCell::new(scope),
            parent: Some(self.clone()),
        }))
    }

    /// # Errors
    ///
    /// Will return `Err` if the variable is not defined in the current scope or any parent scope.
    pub fn get(&self, name: &str, depth: usize) -> Result<EvalValue, LoxError> {
        if depth > 0 {
            return self
                .0
                .parent
                .as_ref()
                .ok_or_else(|| {
                    LoxError::RuntimeError(anyhow::anyhow!("Undefined variable '{}'", name))
                })?
                .get(name, depth - 1);
        }
        if let Some(value) = self.0.vars.borrow().get(name) {
            return Ok(value.clone());
        }
        return self
            .0
            .parent
            .as_ref()
            .ok_or_else(|| {
                LoxError::RuntimeError(anyhow::anyhow!("Undefined variable '{}'", name))
            })?
            .get(name, 0);
    }

    pub fn set(&self, name: &str, value: EvalValue) {
        self.0.vars.borrow_mut().insert(name.to_string(), value);
    }

    /// # Errors
    ///
    /// Will return `Err` if the variable is not defined in the current scope or any parent scope.
    pub fn assign(&self, name: &str, value: EvalValue, depth: usize) -> Result<(), LoxError> {
        if depth > 0 {
            return self
                .0
                .parent
                .as_ref()
                .ok_or_else(|| {
                    LoxError::RuntimeError(anyhow::anyhow!("Undefined variable '{}'", name))
                })?
                .assign(name, value, depth - 1);
        }
        if let Entry::Occupied(mut e) = self.0.vars.borrow_mut().entry(name.to_string()) {
            e.insert(value);
            return Ok(());
        }
        return self
            .0
            .parent
            .as_ref()
            .ok_or_else(|| {
                LoxError::RuntimeError(anyhow::anyhow!("Undefined variable '{}'", name))
            })?
            .assign(name, value, depth - 1);
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

fn buildin_clock(args: &[EvalValue]) -> Result<EvalValue, LoxError> {
    if !args.is_empty() {
        return Err(LoxError::RuntimeError(anyhow::anyhow!(
            "clock() takes no arguments"
        )));
    }
    let now = std::time::SystemTime::now();
    let duration_since_epoch = now.duration_since(std::time::UNIX_EPOCH).unwrap();
    let seconds = duration_since_epoch.as_secs_f64();
    Ok(EvalValue::Number(seconds))
}
