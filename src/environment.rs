use crate::evaluate::EvalValue;
use std::collections::HashMap;

pub struct Environment {
    pub variables: HashMap<String, EvalValue>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }
}
