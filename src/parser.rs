use crate::error::LoxError;
use crate::token::TokenType;
use std::string::ParseError;

pub enum Node {
    Literal(Value),
    Binary {
        left: Box<Node>,
        op: BinaryOp,
        right: Box<Node>,
    },
    Unary {
        op: UnaryOp,
        node: Box<Node>,
    },
    Grouping(Box<Node>),
}

pub enum Value {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}

pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Ne,
}

pub enum UnaryOp {
    Neg,
    Not,
}

pub struct Parser {
    tokens: Vec<TokenType>,
    position: usize,
}

impl Parser {
    fn is_at_end(&self) -> bool {
        self.tokens[self.position] == TokenType::EOF
    }

    fn advance(&mut self) -> &TokenType {
        if !self.is_at_end() {
            // is_at_end() chequea si el token actual es EOF
            self.position += 1;
        }

        &self.tokens[self.position - 1]
    }

    fn peek(&self) -> &TokenType {
        &self.tokens[self.position]
    }

    fn check(&self, token: &TokenType) -> bool {
        self.tokens.get(self.position) == Some(token)
    }

    fn advance_if(&mut self, types: &[TokenType]) -> Option<TokenType> {
        for t in types {
            if self.check(t) {
                self.advance();
                return Some(t.clone());
            }
        }
        None
    }

    fn consume(&mut self, types: &[TokenType]) -> Result<&TokenType, message: &str> {
        for t in types {
            if self.check(t) {
                self.advance();
                return Ok(t);
            }
        }
       Err(LoxError::new(0, message.to_string()))    }
    pub fn expression(&mut self) -> Node {
        let mut expr = self.equality();
        expr
    }
    pub fn equality(&mut self) -> Node {
        let mut expr = self.comparison();
        while let Some(t) = self.advance_if(&[TokenType::BANG_EQUAL, TokenType::EQUAL_EQUAL]) {
            let op = match t {
                TokenType::BANG_EQUAL => BinaryOp::Ne,
                _ => BinaryOp::Eq,
            };
            let right = self.comparison();
            expr = Node::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        expr
    }

    pub fn comparison(&mut self) -> Node {
        let mut expr = self.term();

        while let Some(t) = self.advance_if(&[
            TokenType::GREATER,
            TokenType::GREATER_EQUAL,
            TokenType::LESS,
            TokenType::LESS_EQUAL,
        ]) {
            let op = match t {
                TokenType::GREATER => BinaryOp::Gt,
                TokenType::GREATER_EQUAL => BinaryOp::Ge,
                TokenType::LESS => BinaryOp::Lt,
                TokenType::LESS_EQUAL => BinaryOp::Le,
                _ => unreachable!("Solo podemos entrar bajo estos 4 token types"),
            };
            let right = self.term();
            expr = Node::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        expr
    }
    pub fn term(&mut self) -> Node {
        let mut expr = self.factor();
        while let Some(t) = self.advance_if(&[TokenType::MINUS, TokenType::PLUS]) {
            let op = match t {
                TokenType::MINUS => BinaryOp::Sub,
                TokenType::PLUS => BinaryOp::Add,
                _ => unreachable!("Solo podemos entrar bajo estos 2 token types"),
            };
            let right = self.factor();
            expr = Node::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        expr
    }
    pub fn factor(&mut self) -> Node {
        let mut expr = self.unary();
        while let Some(t) = self.advance_if(&[TokenType::SLASH, TokenType::STAR]) {
            let op = match t {
                TokenType::SLASH => BinaryOp::Div,
                TokenType::STAR => BinaryOp::Mul,
                _ => unreachable!("Solo podemos entrar bajo estos 2 token types"),
            };
            let right = self.unary();
            expr = Node::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        expr
    }

    pub fn unary(&mut self) -> Node {
        let op = match self.peek() {
            TokenType::BANG => UnaryOp::Not,
            TokenType::MINUS => UnaryOp::Neg,
            _ => return self.primary(),
        };
        self.advance();
        let right = self.unary();
        Node::Unary {
            op,
            node: Box::new(right),
        }
    }

    pub fn primary(&mut self) -> Node {
        let token = self.advance();
        match  token{
            TokenType::FALSE => Node::Literal(Value::Bool(false)),
            TokenType::TRUE => Node::Literal(Value::Bool(true)),
            TokenType::NIL => Node::Literal(Value::Nil),
            TokenType::NUMBER(n) => Node::Literal(Value::Number(n)),
            TokenType::STRING(s) => Node::Literal(Value::String(s)),
            TokenType::LEFT_PAREN => {

                let expr = self.expression();
            }
        }
    }
}
