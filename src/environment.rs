use crate::error::LoxError;
use crate::parser::Value;
use crate::token::Token;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
#[derive(Clone)]
pub struct Environment {
    values: HashMap<String, Value>,
    enclosing: Option<Rc<RefCell<Environment>>>,
}

impl Environment {
    pub fn new(enclosing: Option<Rc<RefCell<Environment>>>) -> Self {
        Environment {
            values: HashMap::new(),
            enclosing,
        }
    }

    pub fn define(&mut self, name: String, value: Value) {
        self.values.insert(name, value);
    }

    pub fn assign(&mut self, name: &Token, value: Value) -> Result<(), LoxError> {
        if self.values.contains_key(&name.lexeme) {
            self.values.insert(name.lexeme.clone(), value);
            return Ok(());
        } else {
            if let Some(enc) = &self.enclosing {
                enc.borrow_mut().assign(name, value)
            } else {
                return Err(LoxError::runtime(
                    name.line,
                    format!("La variable '{}' no esta definida", name.lexeme),
                ));
            }
        }
    }

    pub fn get(&self, name: &Token) -> Result<Value, LoxError> {
        match self.values.get(&name.lexeme) {
            Some(v) => Ok(v.clone()),
            None => {
                if let Some(enc) = &self.enclosing {
                    enc.borrow().get(name)
                } else {
                    Err(LoxError::runtime(
                        name.line,
                        format!("Variable '{}' no definida", name.lexeme),
                    ))
                }
            }
        }
    }
}
