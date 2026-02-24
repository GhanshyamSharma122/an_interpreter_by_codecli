#[derive(Debug, Clone, PartialEq)]
pub enum LiteralValue {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
}

impl std::fmt::Display for LiteralValue {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            LiteralValue::Number(n) => write!(f, "{}", n),
            LiteralValue::String(s) => write!(f, "\"{}\"", s),
            LiteralValue::Boolean(b) => write!(f, "{}", b),
            LiteralValue::Nil => write!(f, "nil"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Binary(Box<Expr>, super::lexer::TokenType, Box<Expr>),
    Unary(super::lexer::TokenType, Box<Expr>),
    Literal(LiteralValue),
    Grouping(Box<Expr>),
    Variable(String),
    Assignment(String, Box<Expr>),
    Logical(Box<Expr>, super::lexer::TokenType, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expression(Expr),
    Print(Expr),
    Let(String, Expr),
    Block(Vec<Stmt>),
    If(Expr, Box<Stmt>, Option<Box<Stmt>>),
    While(Expr, Box<Stmt>),
    Function(String, Vec<String>, Vec<Stmt>),
    Return(Option<Expr>),
    Class(String, Vec<Stmt>),
    Try(Box<Stmt>, String, Box<Stmt>),
    For(Option<Box<Stmt>>, Expr, Option<Expr>, Box<Stmt>), // initializer, condition, increment, body
}