use crate::Token;
use crate::token::TokenType;
use std::fmt;
pub enum LoxError {
    Scan {
        line: usize,
        message: String,
    },
    Parse {
        line: usize,
        message: String,
        location: Location,
    },
    Runtime {
        line: usize,
        message: String,
    },
}

pub enum Location {
    At(String),
    End,
}

impl fmt::Display for LoxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoxError::Scan { line, message } => {
                write!(f, "[linea {}], Error: {} ", line, message)
            }
            LoxError::Parse {
                line,
                message,
                location,
            } => match location {
                Location::End => write!(f, "[linea {}], Error al final: {} ", line, message),
                Location::At(s) => write!(f, "[linea {}], Error en:'{}': {} ", line, s, message),
            },

            LoxError::Runtime { line, message } => {
                write!(f, "[linea {}], Error de Runtime: {} ", line, message)
            }
        }
    }
}

impl LoxError {
    pub fn scan(line: usize, message: impl Into<String>) -> Self {
        LoxError::Scan {
            line,
            message: message.into(),
        }
    }
    pub fn runtime(line: usize, message: impl Into<String>) -> Self {
        LoxError::Runtime {
            line,
            message: message.into(),
        }
    }

    pub fn parse(token: &Token, message: impl Into<String>) -> Self {
        let location: Location = if token.token_type == TokenType::EOF {
            Location::End
        } else {
            Location::At(token.lexeme.clone())
        };
        LoxError::Parse {
            line: token.line,
            message: message.into(),
            location,
        }
    }
}
