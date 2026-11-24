use crate::error::LoxError;
use crate::token::{Token, TokenType};
use std::iter::Peekable;
use std::str::CharIndices;

pub struct Scanner<'a> {
    src: &'a str,
    chars: Peekable<CharIndices<'a>>,
    line: usize,
    start: usize,
    tokens: Vec<Token>,
    errors: Vec<LoxError>,
}

impl<'a> Scanner<'a> {
    pub fn new(src: &'a str) -> Self {
        Scanner {
            src,
            chars: src.char_indices().peekable(),
            line: 1,
            start: 0,
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }
    //    token_type: TokenType,
    //    lexeme: String,
    //    line: usize,

    pub fn current_pos(&mut self) -> usize {
        match self.chars.peek() {
            Some(&(pos, _)) => pos,
            None => self.src.len(),
        }
    }

    pub fn add_token(&mut self, token_type: TokenType) {
        let lexeme = self.src[self.start..self.current_pos()].to_string();
        self.tokens.push(Token {
            token_type,
            lexeme,
            line: self.line,
        });
    }

    fn match_next(&mut self, expected_char: char) -> bool {
        if let Some((_, c)) = self.chars.next_if(|&(_, c)| c == expected_char) {
            true
        } else {
            false
        }
    }

    pub fn scan_tokens(mut self) -> Result<Vec<Token>, Vec<LoxError>> {
        while let Some((start, c)) = self.chars.next() {
            self.start = start;
            match c {
                //casos single char
                '(' => self.add_token(TokenType::LEFT_PAREN),
                ')' => self.add_token(TokenType::RIGHT_PAREN),
                '{' => self.add_token(TokenType::LEFT_BRACE),
                '}' => self.add_token(TokenType::RIGHT_BRACE),
                ',' => self.add_token(TokenType::COMMA),
                '.' => self.add_token(TokenType::DOT),
                '-' => self.add_token(TokenType::MINUS),
                '+' => self.add_token(TokenType::PLUS),
                ';' => self.add_token(TokenType::SEMICOLON),
                '*' => self.add_token(TokenType::STAR),

                // casos peek condicionales
                //
                '!' => {
                    let token_type = if self.match_next('=') {
                        TokenType::BANG_EQUAL
                    } else {
                        TokenType::BANG
                    };
                    self.add_token(token_type);
                }
                '\n' => self.line += 1,
                c if c.is_whitespace() => continue,
                _ => self.errors.push(LoxError::new(
                    self.line,
                    format!("Este caracter `{}` no forma parte de el lenguaje Lox ", c),
                )),
            }
        }

        self.tokens.push(Token {
            token_type: TokenType::EOF,
            lexeme: String::new(),
            line: self.line,
        });
        if !self.errors.is_empty() {
            Err(self.errors)
        } else {
            Ok(self.tokens)
        }
    }
}
