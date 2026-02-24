use crate::lexer::{Token, TokenType};
use crate::ast::{Expr, Stmt, LiteralValue};
use crate::error::ParseError;

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, current: 0 }
    }

    pub fn parse(&self) -> Result<Vec<Stmt>, ParseError> {
        let mut parser = Parser { tokens: self.tokens.clone(), current: self.current };
        let mut statements = Vec::new();
        
        while !parser.is_at_end() {
            if let Some(stmt) = parser.declaration()? {
                statements.push(stmt);
            }
        }
        
        Ok(statements)
    }

    fn declaration(&mut self) -> Result<Option<Stmt>, ParseError> {
        if self.matches(&[TokenType::Let]) {
            return self.var_declaration().map(Some);
        }
        
        if self.matches(&[TokenType::Fn]) {
            return self.function("function").map(Some);
        }
        
        if self.matches(&[TokenType::Class]) {
            return self.class_declaration().map(Some);
        }
        
        self.statement().map(Some)
    }

    fn var_declaration(&mut self) -> Result<Stmt, ParseError> {
        let name = self.consume(TokenType::Identifier, "Expect variable name.")?;
        let name = name.lexeme.clone();
        
        let initializer = if self.matches(&[TokenType::Equal]) {
            self.expression()?
        } else {
            Expr::Literal(LiteralValue::Nil)
        };
        
        self.consume(TokenType::Semicolon, "Expect ';' after variable declaration.")?;
        Ok(Stmt::Let(name, initializer))
    }

    fn function(&mut self, kind: &str) -> Result<Stmt, ParseError> {
        let name = self.consume(TokenType::Identifier, &format!("Expect {} name.", kind))?;
        let name = name.lexeme.clone();
        
        self.consume(TokenType::LeftParen, &format!("Expect '(' after {} name.", kind))?;
        
        let mut parameters = Vec::new();
        if !self.check(TokenType::RightParen) {
            loop {
                if parameters.len() >= 255 {
                    return Err(ParseError::new(self.peek().line, "Can't have more than 255 parameters."));
                }
                
                let param = self.consume(TokenType::Identifier, "Expect parameter name.")?;
                parameters.push(param.lexeme.clone());
                
                if !self.matches(&[TokenType::Comma]) {
                    break;
                }
            }
        }
        
        self.consume(TokenType::RightParen, "Expect ')' after parameters.")?;
        self.consume(TokenType::LeftBrace, &format!("Expect '{{' before {} body.", kind))?;
        
        let body = self.block()?;
        Ok(Stmt::Function(name, parameters, body))
    }

    fn class_declaration(&mut self) -> Result<Stmt, ParseError> {
        let name = self.consume(TokenType::Identifier, "Expect class name.")?;
        let name = name.lexeme.clone();
        
        self.consume(TokenType::LeftBrace, "Expect '{' before class body.")?;
        
        let mut methods = Vec::new();
        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            methods.push(self.function("method")?);
        }
        
        self.consume(TokenType::RightBrace, "Expect '}' after class body.")?;
        Ok(Stmt::Class(name, methods))
    }

    fn statement(&mut self) -> Result<Stmt, ParseError> {
        if self.matches(&[TokenType::Print]) {
            return self.print_statement();
        }
        
        if self.matches(&[TokenType::LeftBrace]) {
            return Ok(Stmt::Block(self.block()?));
        }
        
        if self.matches(&[TokenType::If]) {
            return self.if_statement();
        }
        
        if self.matches(&[TokenType::While]) {
            return self.while_statement();
        }
        
        if self.matches(&[TokenType::For]) {
            return self.for_statement();
        }
        
        if self.matches(&[TokenType::Return]) {
            return self.return_statement();
        }
        
        if self.matches(&[TokenType::Try]) {
            return self.try_statement();
        }
        
        self.expression_statement()
    }

    fn print_statement(&mut self) -> Result<Stmt, ParseError> {
        let value = self.expression()?;
        self.consume(TokenType::Semicolon, "Expect ';' after value.")?;
        Ok(Stmt::Print(value))
    }

    fn expression_statement(&mut self) -> Result<Stmt, ParseError> {
        let expr = self.expression()?;
        self.consume(TokenType::Semicolon, "Expect ';' after expression.")?;
        Ok(Stmt::Expression(expr))
    }

    fn if_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'if'.")?;
        let condition = self.expression()?;
        self.consume(TokenType::RightParen, "Expect ')' after if condition.")?;
        
        let then_branch = Box::new(self.statement()?);
        let elif_branch = if self.matches(&[TokenType::Else]) {
            Some(Box::new(self.statement()?))
        } else {
            None
        };
        
        Ok(Stmt::If(condition, then_branch, elif_branch))
    }

    fn while_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'while'.")?;
        let condition = self.expression()?;
        self.consume(TokenType::RightParen, "Expect ')' after while condition.")?;
        let body = Box::new(self.statement()?);
        
        Ok(Stmt::While(condition, body))
    }

    fn for_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'for'.")?;
        
        // Initializer
        let initializer = if self.matches(&[TokenType::Semicolon]) {
            None
        } else if self.matches(&[TokenType::Let]) {
            Some(Box::new(self.var_declaration()?))
        } else {
            Some(Box::new(self.expression_statement()?))
        };
        
        // Condition
        let condition = if !self.check(TokenType::Semicolon) {
            self.expression()?
        } else {
            Expr::Literal(LiteralValue::Boolean(true))
        };
        self.consume(TokenType::Semicolon, "Expect ';' after loop condition.")?;
        
        // Increment
        let increment = if !self.check(TokenType::RightParen) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume(TokenType::RightParen, "Expect ')' after for clauses.")?;
        
        let body = self.statement()?;
        
        Ok(Stmt::For(initializer, condition, increment, Box::new(body)))
    }

    fn return_statement(&mut self) -> Result<Stmt, ParseError> {
        let _keyword = self.previous().clone();
        let value = if !self.check(TokenType::Semicolon) {
            Some(self.expression()?)
        } else {
            None
        };
        
        self.consume(TokenType::Semicolon, "Expect ';' after return value.")?;
        Ok(Stmt::Return(value))
    }

    fn try_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LeftBrace, "Expect '{' after 'try'.")?;
        let try_block = Box::new(Stmt::Block(self.block()?));
        
        self.consume(TokenType::Catch, "Expect 'catch' after try block.")?;
        self.consume(TokenType::LeftParen, "Expect '(' after 'catch'.")?;
        let exception_var = self.consume(TokenType::Identifier, "Expect exception variable name.")?;
        let exception_var = exception_var.lexeme.clone();
        self.consume(TokenType::RightParen, "Expect ')' after exception variable.")?;
        
        self.consume(TokenType::LeftBrace, "Expect '{' after catch clause.")?;
        let catch_block = Box::new(Stmt::Block(self.block()?));
        
        Ok(Stmt::Try(try_block, exception_var, catch_block))
    }

    fn block(&mut self) -> Result<Vec<Stmt>, ParseError> {
        let mut statements = Vec::new();
        
        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            if let Some(declaration) = self.declaration()? {
                statements.push(declaration);
            }
        }
        
        self.consume(TokenType::RightBrace, "Expect '}' after block.")?;
        Ok(statements)
    }

    fn expression(&mut self) -> Result<Expr, ParseError> {
        self.assignment()
    }

    fn assignment(&mut self) -> Result<Expr, ParseError> {
        let expr = self.or()?;
        
        if self.matches(&[TokenType::Equal]) {
            let equals = self.previous().clone();
            let value = self.assignment()?;
            
            if let Expr::Variable(name) = expr {
                return Ok(Expr::Assignment(name, Box::new(value)));
            }
            
            return Err(ParseError::new(equals.line, "Invalid assignment target."));
        }
        
        Ok(expr)
    }

    fn or(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.and()?;
        
        while self.matches(&[TokenType::Or]) {
            let operator = self.previous().clone();
            let right = self.and()?;
            expr = Expr::Logical(Box::new(expr), operator.token_type, Box::new(right));
        }
        
        Ok(expr)
    }

    fn and(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.equality()?;
        
        while self.matches(&[TokenType::And]) {
            let operator = self.previous().clone();
            let right = self.equality()?;
            expr = Expr::Logical(Box::new(expr), operator.token_type, Box::new(right));
        }
        
        Ok(expr)
    }

    fn equality(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.comparison()?;
        
        while self.matches(&[TokenType::BangEqual, TokenType::EqualEqual]) {
            let operator = self.previous().clone();
            let right = self.comparison()?;
            expr = Expr::Binary(Box::new(expr), operator.token_type, Box::new(right));
        }
        
        Ok(expr)
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.term()?;
        
        while self.matches(&[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual]) {
            let operator = self.previous().clone();
            let right = self.term()?;
            expr = Expr::Binary(Box::new(expr), operator.token_type, Box::new(right));
        }
        
        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.factor()?;
        
        while self.matches(&[TokenType::Minus, TokenType::Plus]) {
            let operator = self.previous().clone();
            let right = self.factor()?;
            expr = Expr::Binary(Box::new(expr), operator.token_type, Box::new(right));
        }
        
        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.unary()?;
        
        while self.matches(&[TokenType::Slash, TokenType::Star]) {
            let operator = self.previous().clone();
            let right = self.unary()?;
            expr = Expr::Binary(Box::new(expr), operator.token_type, Box::new(right));
        }
        
        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if self.matches(&[TokenType::Bang, TokenType::Minus]) {
            let operator = self.previous().clone();
            let right = self.unary()?;
            return Ok(Expr::Unary(operator.token_type, Box::new(right)));
        }
        
        self.call()
    }

    fn call(&mut self) -> Result<Expr, ParseError> {
        let expr = self.primary()?;
        
        if self.matches(&[TokenType::LeftParen]) {
            return self.finish_call(expr);
        }
        
        Ok(expr)
    }

    fn finish_call(&mut self, callee: Expr) -> Result<Expr, ParseError> {
        let mut arguments = Vec::new();
        if !self.check(TokenType::RightParen) {
            loop {
                if arguments.len() >= 255 {
                    return Err(ParseError::new(self.peek().line, "Can't have more than 255 arguments."));
                }
                arguments.push(self.expression()?);
                
                if !self.matches(&[TokenType::Comma]) {
                    break;
                }
            }
        }
        
        self.consume(TokenType::RightParen, "Expect ')' after arguments.")?;
        Ok(Expr::Call(Box::new(callee), arguments))
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        if self.matches(&[TokenType::False]) {
            return Ok(Expr::Literal(LiteralValue::Boolean(false)));
        }
        
        if self.matches(&[TokenType::True]) {
            return Ok(Expr::Literal(LiteralValue::Boolean(true)));
        }
        
        if self.matches(&[TokenType::Nil]) {
            return Ok(Expr::Literal(LiteralValue::Nil));
        }
        
        if self.matches(&[TokenType::Number]) {
            let value = self.previous().lexeme.parse().unwrap_or(0.0);
            return Ok(Expr::Literal(LiteralValue::Number(value)));
        }
        
        if self.matches(&[TokenType::String]) {
            let value = self.previous().lexeme.clone();
            return Ok(Expr::Literal(LiteralValue::String(value)));
        }
        
        if self.matches(&[TokenType::Identifier]) {
            let name = self.previous().lexeme.clone();
            return Ok(Expr::Variable(name));
        }
        
        if self.matches(&[TokenType::LeftParen]) {
            let expr = self.expression()?;
            self.consume(TokenType::RightParen, "Expect ')' after expression.")?;
            return Ok(Expr::Grouping(Box::new(expr)));
        }
        
        Err(ParseError::new(self.peek().line, "Expect expression."))
    }

    fn matches(&mut self, types: &[TokenType]) -> bool {
        for token_type in types {
            if self.check(token_type.clone()) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<Token, ParseError> {
        if self.check(token_type) {
            return Ok(self.advance().clone());
        }
        
        Err(ParseError::new(self.peek().line, message))
    }

    fn check(&self, token_type: TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }
        self.peek().token_type == token_type
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn is_at_end(&self) -> bool {
        self.peek().token_type == TokenType::Eof
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }
}