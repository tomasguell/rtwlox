use std::fmt;

pub struct LoxError {
    line: usize,
    message: String,
}

impl fmt::Display for LoxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[linea {}], Error: {} ", self.line, self.message)
    }
}

impl LoxError {
    pub fn new(line: usize, message: String) -> Self {
        LoxError { line, message }
    }
}
