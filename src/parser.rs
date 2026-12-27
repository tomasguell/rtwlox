use crate::error::LoxError;
use crate::token::{Token, TokenType};
use std::string::ParseError;

#[derive(Debug)]
pub enum StmtKind {
    Expression(Node),
    Print(Node),
}

#[derive(Debug)]
pub struct Statement {
    pub kind: StmtKind,
    pub line: usize,
}

#[derive(Debug)]
pub enum NodeKind {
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
#[derive(Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub line: usize,
}

impl Node {
    pub fn literal(value: Value, line: usize) -> Self {
        Node {
            kind: NodeKind::Literal(value),
            line,
        }
    }

    pub fn binary(left: Node, op: BinaryOp, right: Node, line: usize) -> Self {
        Node {
            kind: NodeKind::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            },
            line,
        }
    }

    pub fn unary(op: UnaryOp, node: Node, line: usize) -> Self {
        Node {
            kind: NodeKind::Unary {
                op,
                node: Box::new(node),
            },
            line,
        }
    }

    pub fn grouping(inner: Node, line: usize) -> Self {
        Node {
            kind: NodeKind::Grouping(Box::new(inner)),
            line,
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}
#[derive(Debug)]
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
#[derive(Debug)]
pub enum UnaryOp {
    Neg,
    Not,
}

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            position: 0,
        }
    }

    fn is_at_end(&self) -> bool {
        self.tokens[self.position].token_type == TokenType::EOF
    }

    fn advance(&mut self) -> &Token {
        let consumed = self.position;
        if !self.is_at_end() {
            self.position += 1;
        }
        &self.tokens[consumed]
    }

    fn peek(&self) -> &TokenType {
        &self.tokens[self.position].token_type
    }

    fn peek_token(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn check(&self, token: &TokenType) -> bool {
        self.peek() == token
    }

    //match() en el libro
    fn advance_if(&mut self, types: &[TokenType]) -> Option<Token> {
        for t in types {
            if self.check(t) {
                let token_consumed = self.advance();
                return Some(token_consumed.clone());
            }
        }
        None
    }

    fn consume(&mut self, types: &[TokenType], message: &str) -> Result<&TokenType, LoxError> {
        for t in types {
            if self.check(t) {
                return Ok(&self.advance().token_type);
            }
        }
        Err(LoxError::parse(self.peek_token(), message.to_string()))
    }
    pub fn expression(&mut self) -> Result<Node, LoxError> {
        let mut expr = self.equality()?;
        Ok(expr)
    }
    pub fn equality(&mut self) -> Result<Node, LoxError> {
        let mut expr = self.comparison()?;
        while let Some(t) = self.advance_if(&[TokenType::BANG_EQUAL, TokenType::EQUAL_EQUAL]) {
            let op = match t.token_type {
                TokenType::BANG_EQUAL => BinaryOp::Ne,
                _ => BinaryOp::Eq,
            };
            let right = self.comparison()?;
            let line = t.line;
            expr = Node::binary(expr, op, right, line);
        }
        Ok(expr)
    }

    pub fn comparison(&mut self) -> Result<Node, LoxError> {
        let mut expr = self.term()?;

        while let Some(t) = self.advance_if(&[
            TokenType::GREATER,
            TokenType::GREATER_EQUAL,
            TokenType::LESS,
            TokenType::LESS_EQUAL,
        ]) {
            let op = match t.token_type {
                TokenType::GREATER => BinaryOp::Gt,
                TokenType::GREATER_EQUAL => BinaryOp::Ge,
                TokenType::LESS => BinaryOp::Lt,
                TokenType::LESS_EQUAL => BinaryOp::Le,
                _ => unreachable!("Solo podemos entrar bajo estos 4 token types"),
            };
            let right = self.term()?;
            let line = t.line;
            expr = Node::binary(expr, op, right, line);
        }
        Ok(expr)
    }
    pub fn term(&mut self) -> Result<Node, LoxError> {
        let mut expr = self.factor()?;
        while let Some(t) = self.advance_if(&[TokenType::MINUS, TokenType::PLUS]) {
            let op = match t.token_type {
                TokenType::MINUS => BinaryOp::Sub,
                TokenType::PLUS => BinaryOp::Add,
                _ => unreachable!("Solo podemos entrar bajo estos 2 token types"),
            };
            let right = self.factor()?;
            let line = t.line;
            expr = Node::binary(expr, op, right, line);
        }
        Ok(expr)
    }
    pub fn factor(&mut self) -> Result<Node, LoxError> {
        let mut expr = self.unary()?;
        while let Some(t) = self.advance_if(&[TokenType::SLASH, TokenType::STAR]) {
            let op = match t.token_type {
                TokenType::SLASH => BinaryOp::Div,
                TokenType::STAR => BinaryOp::Mul,
                _ => unreachable!("Solo podemos entrar bajo estos 2 token types"),
            };
            let right = self.unary()?;
            let line = t.line;
            expr = Node::binary(expr, op, right, line);
        }
        Ok(expr)
    }

    pub fn unary(&mut self) -> Result<Node, LoxError> {
        let token = self.peek_token().clone();
        let op = match token.token_type {
            TokenType::BANG => UnaryOp::Not,
            TokenType::MINUS => UnaryOp::Neg,
            _ => return self.primary(),
        };
        self.advance();
        let right = self.unary()?;
        let line = token.line;
        Ok(Node::unary(op, right, line))
    }

    pub fn primary(&mut self) -> Result<Node, LoxError> {
        let token = self.advance().clone();
        match &token.token_type {
            TokenType::FALSE => Ok(Node::literal(Value::Bool(false), token.line)),
            TokenType::TRUE => Ok(Node::literal(Value::Bool(true), token.line)),
            TokenType::NIL => Ok(Node::literal(Value::Nil, token.line)),
            TokenType::NUMBER(n) => Ok(Node::literal(Value::Number(*n), token.line)),
            TokenType::STRING(s) => Ok(Node::literal(Value::String(s.clone()), token.line)),
            TokenType::LEFT_PAREN => {
                let expr = self.expression()?;
                self.consume(
                    &[TokenType::RIGHT_PAREN],
                    "Se esperaba ')' después de la expresión.",
                )?;
                Ok(Node::grouping(expr, token.line))
            }
            _ => Err(LoxError::parse(
                self.peek_token(),
                "Se esperaba una expresion",
            )),
        }
    }

    pub fn print_statement(&mut self) -> Result<Statement, LoxError> {
        let expr = self.expression()?;
        self.consume(
            &[TokenType::SEMICOLON],
            "Se esperaba un ';' despues de el Print Statement",
        )?;
        Ok(Statement {
            kind: StmtKind::Print(expr),
            line: 0,
        })
    }
    pub fn expression_statement(&mut self) -> Result<Statement, LoxError> {
        let expr = self.expression()?;
        self.consume(
            &[TokenType::SEMICOLON],
            "Se esperaba un ';' despues de el Print Statement",
        )?;
        Ok(Statement {
            kind: StmtKind::Expression(expr),
            line: 0,
        })
    }
    pub fn statement(&mut self) -> Result<Statement, LoxError> {
        if self.advance_if(&[TokenType::PRINT]).is_some() {
            self.print_statement()
        } else {
            self.expression_statement()
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Statement>, LoxError> {
        let mut statements: Vec<Statement> = Vec::new();
        while !self.is_at_end() {
            statements.push(self.statement()?);
        }
        Ok(statements)
    }
}
