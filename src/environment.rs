use crate::parser::Value;
use std::collections::HashMap;

pub struct Environment {
    values: HashMap<String, Value>,
}
