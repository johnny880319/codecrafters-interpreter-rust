use crate::error::LoxError;
use crate::evaluate::EvalValue;
use anyhow::Result;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::rc::Rc;

#[derive(Clone)]
pub struct Environment(Rc<EnvironmentInner>);

struct EnvironmentInner {
    vars: RefCell<HashMap<String, EvalValue>>,
    parent: Option<Environment>,
}

impl Environment {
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

    pub fn push_scope(&self) -> Self {
        let scope = HashMap::new();
        Self(Rc::new(EnvironmentInner {
            vars: RefCell::new(scope),
            parent: Some(self.clone()),
        }))
    }

    pub fn get(&self, name: &str) -> Result<EvalValue, LoxError> {
        if let Some(value) = self.0.vars.borrow().get(name) {
            return Ok(value.clone());
        }
        self.0
            .parent
            .as_ref()
            .ok_or_else(|| {
                LoxError::RuntimeError(anyhow::anyhow!("Undefined variable '{}'", name))
            })?
            .get(name)
    }

    pub fn set(&self, name: &str, value: EvalValue) {
        self.0.vars.borrow_mut().insert(name.to_string(), value);
    }

    pub fn assign(&self, name: &str, value: EvalValue) -> Result<(), LoxError> {
        if let Entry::Occupied(mut e) = self.0.vars.borrow_mut().entry(name.to_string()) {
            e.insert(value);
            return Ok(());
        }
        if let Some(parent) = &self.0.parent {
            return parent.assign(name, value);
        }
        Err(LoxError::RuntimeError(anyhow::anyhow!(
            "Undefined variable '{}'",
            name
        )))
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
