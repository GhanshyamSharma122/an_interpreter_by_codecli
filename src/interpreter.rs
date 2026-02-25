use crate::ast::{Expr, Stmt, LiteralValue};
use crate::environment::Environment;
use crate::object::{Object, FunctionObject, ClassObject};
use crate::error::RuntimeError;
use crate::lexer::TokenType;
use std::io::{self, Write};
use std::rc::Rc;
use std::cell::RefCell;

pub struct Interpreter {
    pub environment: Rc<RefCell<Environment>>,
}

impl Interpreter {
    pub fn new() -> Self {
        let env = Environment::new_rc();
        
        // Define built-in functions
        env.borrow_mut().define(
            "clock".to_string(), 
            Object::Function(FunctionObject {
                name: "clock".to_string(),
                params: vec![],
                body: vec![],
            })
        );
        
        // Define input function
        env.borrow_mut().define(
            "input".to_string(),
            Object::Function(FunctionObject {
                name: "input".to_string(),
                params: vec!["prompt".to_string()],
                body: vec![],
            })
        );
        
        // Define print function
        env.borrow_mut().define(
            "print".to_string(),
            Object::Function(FunctionObject {
                name: "print".to_string(),
                params: vec!["value".to_string()],
                body: vec![],
            })
        );
        
        Interpreter {
            environment: env,
        }
    }

    pub fn execute(&mut self, stmt: &Stmt) -> Result<Option<Object>, RuntimeError> {
        match stmt {
            Stmt::Expression(expr) => {
                self.evaluate(expr)?;
                Ok(None)
            },
            Stmt::Print(expr) => {
                let value = self.evaluate(expr)?;
                println!("{}", value);
                Ok(None)
            },
            Stmt::Let(name, expr) => {
                let value = self.evaluate(expr)?;
                self.environment.borrow_mut().define(name.clone(), value);
                Ok(None)
            },
            Stmt::Block(statements) => {
                let block_env = Environment::new_with_parent_rc(self.environment.clone());
                self.execute_block(statements, block_env)
            },
            Stmt::If(condition, then_branch, else_branch) => {
                let result = self.evaluate(condition)?;
                if result.is_truthy() {
                    self.execute(then_branch)
                } else if let Some(else_stmt) = else_branch {
                    self.execute(else_stmt)
                } else {
                    Ok(None)
                }
            },
            Stmt::While(condition, body) => {
                while self.evaluate(condition)?.is_truthy() {
                    if let Some(value) = self.execute(body)? {
                        return Ok(Some(value));
                    }
                }
                Ok(None)
            },
            Stmt::Function(name, params, body) => {
                let function = Object::Function(FunctionObject {
                    name: name.clone(),
                    params: params.clone(),
                    body: body.clone(),
                });
                self.environment.borrow_mut().define(name.clone(), function);
                Ok(None)
            },
            Stmt::Return(value) => {
                let return_value = if let Some(expr) = value {
                    self.evaluate(expr)?
                } else {
                    Object::Nil
                };
                Ok(Some(return_value))
            },
            Stmt::Class(name, methods) => {
                let mut class_methods = Vec::new();
                for method in methods {
                    if let Stmt::Function(method_name, params, body) = method {
                        class_methods.push(FunctionObject {
                            name: method_name.clone(),
                            params: params.clone(),
                            body: body.clone(),
                        });
                    }
                }
                
                let class = Object::Class(ClassObject {
                    name: name.clone(),
                    methods: class_methods,
                });
                self.environment.borrow_mut().define(name.clone(), class);
                Ok(None)
            },
            Stmt::Try(try_block, _exception_var, _catch_block) => {
                self.execute(try_block)
            },
            Stmt::For(initializer, condition, increment, body) => {
                let for_env = Environment::new_with_parent_rc(self.environment.clone());
                let previous = self.environment.clone();
                self.environment = for_env;
                
                let result = (|| {
                    if let Some(init_stmt) = initializer {
                        self.execute(init_stmt)?;
                    }
                    
                    while self.evaluate(condition)?.is_truthy() {
                        if let Some(value) = self.execute(body)? {
                            return Ok(Some(value));
                        }
                        
                        if let Some(inc_expr) = increment {
                            self.evaluate(inc_expr)?;
                        }
                    }
                    Ok(None)
                })();
                
                self.environment = previous;
                result
            },
        }
    }

    pub fn execute_block(&mut self, statements: &[Stmt], environment: Rc<RefCell<Environment>>) -> Result<Option<Object>, RuntimeError> {
        let previous = self.environment.clone();
        self.environment = environment;
        
        let mut block_result = Ok(None);
        for statement in statements {
            match self.execute(statement) {
                Ok(Some(value)) => {
                    block_result = Ok(Some(value));
                    break;
                },
                Ok(None) => {},
                Err(e) => {
                    block_result = Err(e);
                    break;
                }
            }
        }
        
        self.environment = previous;
        block_result
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Object, RuntimeError> {
        match expr {
            Expr::Literal(value) => {
                match value {
                    LiteralValue::Number(n) => Ok(Object::Number(*n)),
                    LiteralValue::String(s) => Ok(Object::String(s.clone())),
                    LiteralValue::Boolean(b) => Ok(Object::Boolean(*b)),
                    LiteralValue::Nil => Ok(Object::Nil),
                }
            },
            Expr::Grouping(inner) => self.evaluate(inner),
            Expr::Unary(operator, right) => {
                let right = self.evaluate(right)?;
                match operator {
                    TokenType::Minus => {
                        if let Object::Number(n) = right {
                            Ok(Object::Number(-n))
                        } else {
                            Err(RuntimeError::new("Operand must be a number."))
                        }
                    },
                    TokenType::Bang => Ok(Object::Boolean(!right.is_truthy())),
                    _ => Err(RuntimeError::new("Unknown unary operator.")),
                }
            },
            Expr::Binary(left, operator, right) => {
                let left_val = self.evaluate(left)?;
                let right_val = self.evaluate(right)?;
                
                match operator {
                    TokenType::Plus => {
                        match (&left_val, &right_val) {
                            (Object::Number(a), Object::Number(b)) => Ok(Object::Number(a + b)),
                            (Object::String(a), Object::String(b)) => Ok(Object::String(format!("{}{}", a, b))),
                            (Object::String(a), Object::Number(b)) => Ok(Object::String(format!("{}{}", a, b))),
                            (Object::Number(a), Object::String(b)) => Ok(Object::String(format!("{}{}", a, b))),
                            (Object::String(a), Object::Boolean(b)) => Ok(Object::String(format!("{}{}", a, b))),
                            (Object::Boolean(a), Object::String(b)) => Ok(Object::String(format!("{}{}", a, b))),
                            (Object::String(a), Object::Nil) => Ok(Object::String(format!("{}{}", a, "nil"))),
                            (Object::Nil, Object::String(b)) => Ok(Object::String(format!("{}{}", "nil", b))),
                            _ => Err(RuntimeError::new("Unsupported operands for +")),
                        }
                    },
                    TokenType::Minus => {
                        match (&left_val, &right_val) {
                            (Object::Number(a), Object::Number(b)) => Ok(Object::Number(a - b)),
                            _ => Err(RuntimeError::new("Unsupported operands for -")),
                        }
                    },
                    TokenType::Star => {
                        match (&left_val, &right_val) {
                            (Object::Number(a), Object::Number(b)) => Ok(Object::Number(a * b)),
                            (Object::String(a), Object::Number(b)) => {
                                let count = b.max(0.0) as usize;
                                Ok(Object::String(a.repeat(count)))
                            },
                            (Object::Number(a), Object::String(b)) => {
                                let count = a.max(0.0) as usize;
                                Ok(Object::String(b.repeat(count)))
                            },
                            _ => Err(RuntimeError::new("Unsupported operands for *")),
                        }
                    },
                    TokenType::Slash => {
                        match (&left_val, &right_val) {
                            (Object::Number(a), Object::Number(b)) => {
                                if *b == 0.0 {
                                    Err(RuntimeError::new("Division by zero"))
                                } else {
                                    Ok(Object::Number(a / b))
                                }
                            },
                            _ => Err(RuntimeError::new("Unsupported operands for /")),
                        }
                    },
                    TokenType::Greater => {
                        match (left_val.partial_cmp(&right_val), &left_val, &right_val) {
                            (Some(std::cmp::Ordering::Greater), _, _) => Ok(Object::Boolean(true)),
                            (_, _, _) => Ok(Object::Boolean(false)),
                        }
                    },
                    TokenType::GreaterEqual => {
                        match (left_val.partial_cmp(&right_val), &left_val, &right_val) {
                            (Some(std::cmp::Ordering::Greater) | Some(std::cmp::Ordering::Equal), _, _) => Ok(Object::Boolean(true)),
                            (_, _, _) => Ok(Object::Boolean(false)),
                        }
                    },
                    TokenType::Less => {
                        match (left_val.partial_cmp(&right_val), &left_val, &right_val) {
                            (Some(std::cmp::Ordering::Less), _, _) => Ok(Object::Boolean(true)),
                            (_, _, _) => Ok(Object::Boolean(false)),
                        }
                    },
                    TokenType::LessEqual => {
                        match (left_val.partial_cmp(&right_val), &left_val, &right_val) {
                            (Some(std::cmp::Ordering::Less) | Some(std::cmp::Ordering::Equal), _, _) => Ok(Object::Boolean(true)),
                            (_, _, _) => Ok(Object::Boolean(false)),
                        }
                    },
                    TokenType::EqualEqual => Ok(Object::Boolean(left_val == right_val)),
                    TokenType::BangEqual => Ok(Object::Boolean(left_val != right_val)),
                    _ => Err(RuntimeError::new("Unknown binary operator.")),
                }
            },
            Expr::Variable(name) => {
                self.environment.borrow().get(name)
                    .map_err(|e| RuntimeError::new(&e))
            },
            Expr::Assignment(name, value) => {
                let val = self.evaluate(value)?;
                self.environment.borrow_mut().assign(name, val.clone())
                    .map_err(|e| RuntimeError::new(&e))?;
                Ok(val)
            },
            Expr::Logical(left, operator, right) => {
                let left_val = self.evaluate(left)?;
                
                match operator {
                    TokenType::Or => {
                        if left_val.is_truthy() {
                            return Ok(left_val);
                        }
                    },
                    TokenType::And => {
                        if !left_val.is_truthy() {
                            return Ok(left_val);
                        }
                    },
                    _ => return Err(RuntimeError::new("Unknown logical operator.")),
                }
                
                self.evaluate(right)
            },
            Expr::Call(callee, arguments) => {
                let callee_obj = self.evaluate(callee)?;
                
                let mut args = Vec::new();
                for arg in arguments {
                    args.push(self.evaluate(arg)?);
                }
                
                match callee_obj {
                    Object::Function(function) => {
                        self.call_function(&function, &args)
                    },
                    _ => Err(RuntimeError::new("Can only call functions and classes.")),
                }
            },
        }
    }

    fn call_function(&mut self, function: &FunctionObject, arguments: &[Object]) -> Result<Object, RuntimeError> {
        match function.name.as_str() {
            "input" => {
                let prompt = if !arguments.is_empty() {
                    match &arguments[0] {
                        Object::String(s) => s.clone(),
                        _ => arguments[0].to_string(),
                    }
                } else {
                    String::new()
                };
                
                if !prompt.is_empty() {
                    print!("{}", prompt);
                    io::stdout().flush().map_err(|_| RuntimeError::new("Failed to flush stdout"))?;
                }
                
                let mut input = String::new();
                io::stdin()
                    .read_line(&mut input)
                    .map_err(|_| RuntimeError::new("Failed to read input"))?;
                
                let input = input.trim_end().to_string();
                Ok(Object::String(input))
            },
            "print" => {
                if !arguments.is_empty() {
                    println!("{}", arguments[0]);
                }
                Ok(Object::Nil)
            },
            "clock" => {
                let time = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|_| RuntimeError::new("Failed to get system time"))?
                    .as_secs_f64();
                Ok(Object::Number(time))
            },
            _ => {
                if arguments.len() != function.params.len() {
                    return Err(RuntimeError::new(
                        &format!("Expected {} arguments but got {}.", function.params.len(), arguments.len())
                    ));
                }
                
                // User-defined functions get a new environment whose parent is the global environment
                // For a more complete Lox-like implementation, this should be the environment where the function was defined (closure).
                // But looking at the current code, it seems the intention was a simple global parent.
                // We'll find the root environment.
                let mut root = self.environment.clone();
                loop {
                    let parent = root.borrow().parent.clone();
                    if let Some(p) = parent {
                        root = p;
                    } else {
                        break;
                    }
                }
                
                let env = Environment::new_with_parent_rc(root);
                
                for (i, param) in function.params.iter().enumerate() {
                    env.borrow_mut().define(param.clone(), arguments[i].clone());
                }
                
                match self.execute_block(&function.body, env) {
                    Ok(Some(value)) => Ok(value),
                    Ok(None) => Ok(Object::Nil),
                    Err(e) => Err(e),
                }
            }
        }
    }
}
