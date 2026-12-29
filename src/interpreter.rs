use crate::environment::Environment;
use crate::error::LoxError;
use crate::parser::{BinaryOp, Node, NodeKind, Statement, StmtKind, UnaryOp, Value};

pub struct Interpreter {
    environment: Environment,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            environment: Environment::new(),
        }
    }

    fn is_truthy(value: Value) -> bool {
        match value {
            Value::Nil => false,
            Value::Bool(false) => false,
            _ => true,
        }
    }

    pub fn execute(&mut self, stmt: &Statement) -> Result<(), LoxError> {
        match &stmt.kind {
            StmtKind::Print(n) => Ok(println!("{:?}", self.evaluate(n)?)),
            StmtKind::Expression(n) => {
                self.evaluate(n)?;
                Ok(())
            }
            StmtKind::Var {
                keyword,
                expression,
            } => {
                let value: Value = match expression {
                    Some(initializer) => self.evaluate(initializer)?,
                    None => Value::Nil,
                };
                self.environment.define(keyword.lexeme.clone(), value);
                Ok(())
            }
        }
    }

    pub fn evaluate(&mut self, ast: &Node) -> Result<Value, LoxError> {
        match &ast.kind {
            NodeKind::Literal(v) => Ok(v.clone()),
            NodeKind::Variable(v) => self.environment.get(v),
            NodeKind::Unary { op, node } => {
                // {!-123}
                let right = self.evaluate(node)?;
                match op {
                    UnaryOp::Neg => match right {
                        Value::Number(n) => Ok(Value::Number(-n)),
                        _ => Err(LoxError::runtime(
                            ast.line,
                            "Lo que esta queriendo negar no es un num",
                        )),
                    },
                    UnaryOp::Not => Ok(Value::Bool(!Self::is_truthy(right))),
                }
            }
            NodeKind::Grouping(n) => self.evaluate(n),
            NodeKind::Binary { left, op, right } => {
                let l = self.evaluate(left)?;
                let r = self.evaluate(right)?;
                match (op, l, r) {
                    (BinaryOp::Add, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                    (BinaryOp::Add, Value::String(a), Value::String(b)) => {
                        Ok(Value::String(a + &b))
                    }
                    (BinaryOp::Sub, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a - b)),
                    (BinaryOp::Div, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a / b)),
                    (BinaryOp::Mul, Value::Number(a), Value::Number(b)) => Ok(Value::Number(a * b)),
                    (BinaryOp::Gt, Value::Number(a), Value::Number(b)) => Ok(Value::Bool(a > b)),
                    (BinaryOp::Ge, Value::Number(a), Value::Number(b)) => Ok(Value::Bool(a >= b)),
                    (BinaryOp::Lt, Value::Number(a), Value::Number(b)) => Ok(Value::Bool(a < b)),
                    (BinaryOp::Le, Value::Number(a), Value::Number(b)) => Ok(Value::Bool(a <= b)),
                    (BinaryOp::Eq, a, b) => Ok(Value::Bool(a == b)),
                    (BinaryOp::Ne, a, b) => Ok(Value::Bool(!(a == b))),
                    _ => Err(LoxError::Runtime {
                        line: ast.line,
                        message: "Runtime Error: error de tipos".to_string(),
                    }),
                }
            }
        }
    }

    pub fn interpret(&mut self, statements: &Vec<Statement>) -> Result<(), LoxError> {
        for s in statements {
            self.execute(&s)?;
        }
        Ok(())
    }
}
