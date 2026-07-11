use crate::error::LoxError;
use crate::evaluate::EvalValue;
use crate::statement::Stmt;
use anyhow::Result;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

pub struct Environment {
    scopes: Vec<HashMap<String, EvalValue>>,
}

impl Environment {
    pub fn new() -> Self {
        let mut scope = HashMap::new();
        scope.insert(
            "clock".to_string(),
            EvalValue::Function {
                name: "clock".to_string(),
                params: vec![],
                body: Box::new(Stmt::Block(vec![])),
            },
        );
        Self {
            scopes: vec![scope],
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn get(&self, name: &str) -> Result<EvalValue, LoxError> {
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(name) {
                return Ok(value.clone());
            }
        }
        Err(LoxError::RuntimeError(anyhow::anyhow!(
            "Undefined variable '{}'",
            name
        )))
    }

    pub fn set(&mut self, name: &str, value: EvalValue) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), value);
        }
    }

    pub fn assign(&mut self, name: &str, value: EvalValue) -> Result<(), LoxError> {
        for scope in self.scopes.iter_mut().rev() {
            if let Entry::Occupied(mut e) = scope.entry(name.to_string()) {
                e.insert(value);
                return Ok(());
            }
        }
        Err(LoxError::RuntimeError(anyhow::anyhow!(
            "Undefined variable '{}'",
            name
        )))
    }
}
