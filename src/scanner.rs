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

    pub fn peek_one(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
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

    fn match_identifier(&mut self, ident: &str) -> TokenType {
        match ident {
            "and" => TokenType::AND,
            "class" => TokenType::CLASS,
            "else" => TokenType::ELSE,
            "false" => TokenType::FALSE,
            "for" => TokenType::FOR,
            "fun" => TokenType::FUN,
            "if" => TokenType::IF,
            "nil" => TokenType::NIL,
            "or" => TokenType::OR,
            "print" => TokenType::PRINT,
            "return" => TokenType::RETURN,
            "super" => TokenType::SUPER,
            "this" => TokenType::THIS,
            "true" => TokenType::TRUE,
            "var" => TokenType::VAR,
            "while" => TokenType::WHILE,
            _ => TokenType::IDENTIFIER,
        }
    }

    pub fn scan_tokens(mut self) -> Result<Vec<Token>, Vec<LoxError>> {
        while let Some((start, c)) = self.chars.next() {
            self.start = start;
            let token_type = match c {
                //casos single char
                '(' => TokenType::LEFT_PAREN,
                ')' => TokenType::RIGHT_PAREN,
                '{' => TokenType::LEFT_BRACE,
                '}' => TokenType::RIGHT_BRACE,
                ',' => TokenType::COMMA,
                '.' => TokenType::DOT,
                '-' => TokenType::MINUS,
                '+' => TokenType::PLUS,
                ';' => TokenType::SEMICOLON,
                '*' => TokenType::STAR,

                // casos peek condicionales
                //
                '!' => {
                    if self.match_next('=') {
                        TokenType::BANG_EQUAL
                    } else {
                        TokenType::BANG
                    }
                }

                '=' => {
                    if self.match_next('=') {
                        TokenType::EQUAL_EQUAL
                    } else {
                        TokenType::EQUAL
                    }
                }

                '<' => {
                    if self.match_next('=') {
                        TokenType::LESS_EQUAL
                    } else {
                        TokenType::LESS
                    }
                }
                '>' => {
                    if self.match_next('=') {
                        TokenType::GREATER_EQUAL
                    } else {
                        TokenType::GREATER
                    }
                }

                // comentarios
                '/' => {
                    if self.match_next('/') {
                        while self.peek_one().unwrap() != '\n' {
                            self.chars.next();
                        }
                        continue;
                    } else {
                        TokenType::SLASH
                    }
                }

                // numeros
                '0'..='9' => {
                    while let Some(digit) = self.peek_one() {
                        if digit.is_ascii_digit() || digit == '.' {
                            //println!("{num_string}");
                            self.chars.next();
                        } else {
                            break;
                        }
                    }
                    let num: f64 = self.src[self.start..self.current_pos()].parse().unwrap();
                    TokenType::NUMBER(num)
                }

                //identificadores
                'a'..='z' | 'A'..='Z' | '_' => {
                    while let Some(c) = self.peek_one() {
                        if c.is_ascii_alphanumeric() || c == '_' {
                            self.chars.next();
                        } else {
                            break;
                        }
                    }
                    let position = self.current_pos();
                    self.match_identifier(&self.src[self.start..position])
                }

                // strings
                //
                '"' => {
                    let mut esta_terminado = false;
                    while let Some(c) = self.peek_one() {
                        self.chars.next();
                        if c == '"' {
                            esta_terminado = true;
                            break;
                        }
                        if c == '\n' {
                            self.line += 1;
                        }
                    }
                    if esta_terminado {
                        let position = self.current_pos();
                        TokenType::STRING((&self.src[self.start + 1..position - 1]).to_string())
                    } else {
                        self.errors
                            .push(LoxError::scan(self.line, format!("String sin terminar ")));
                        continue;
                    }
                }

                '\n' => {
                    self.line += 1;
                    continue;
                }
                c if c.is_whitespace() => continue,
                _ => {
                    self.errors.push(LoxError::scan(
                        self.line,
                        format!("Este caracter `{}` no forma parte de el lenguaje Lox ", c),
                    ));
                    continue;
                }
            };
            self.add_token(token_type);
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
