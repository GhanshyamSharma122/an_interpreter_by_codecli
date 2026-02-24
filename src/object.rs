use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
    Function(FunctionObject),
    Class(ClassObject),
    Instance(InstanceObject),
    Array(ArrayObject),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionObject {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<crate::ast::Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassObject {
    pub name: String,
    pub methods: Vec<FunctionObject>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InstanceObject {
    pub class_name: String,
    pub fields: std::collections::HashMap<String, Object>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrayObject {
    pub elements: Vec<Object>,
}

impl Object {
    pub fn is_truthy(&self) -> bool {
        match self {
            Object::Nil => false,
            Object::Boolean(false) => false,
            Object::Array(arr) => !arr.elements.is_empty(),
            _ => true,
        }
    }

    pub fn is_number(&self) -> bool {
        matches!(self, Object::Number(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Object::String(_))
    }

    pub fn as_number(&self) -> Result<f64, String> {
        match self {
            Object::Number(n) => Ok(*n),
            _ => Err("Expected a number".to_string()),
        }
    }

    pub fn as_string(&self) -> Result<String, String> {
        match self {
            Object::String(s) => Ok(s.clone()),
            _ => Err("Expected a string".to_string()),
        }
    }

    pub fn as_bool(&self) -> Result<bool, String> {
        match self {
            Object::Boolean(b) => Ok(*b),
            _ => Err("Expected a boolean".to_string()),
        }
    }
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Object::Number(n) => write!(f, "{}", n),
            Object::String(s) => write!(f, "\"{}\"", s),
            Object::Boolean(b) => write!(f, "{}", b),
            Object::Nil => write!(f, "nil"),
            Object::Function(func) => write!(f, "<fn {}>", func.name),
            Object::Class(class) => write!(f, "<class {}>", class.name),
            Object::Instance(instance) => write!(f, "<{} instance>", instance.class_name),
            Object::Array(array) => {
                let elements: Vec<String> = array.elements.iter().map(|e| e.to_string()).collect();
                write!(f, "[{}]", elements.join(", "))
            },
        }
    }
}

impl std::ops::Add for Object {
    type Output = Result<Object, String>;

    fn add(self, rhs: Object) -> Self::Output {
        match (&self, &rhs) {
            (Object::Number(a), Object::Number(b)) => Ok(Object::Number(a + b)),
            (Object::String(a), Object::String(b)) => Ok(Object::String(format!("{}{}", a, b))),
            // Mixed type concatenation
            (Object::String(a), Object::Number(b)) => Ok(Object::String(format!("{}{}", a, b))),
            (Object::Number(a), Object::String(b)) => Ok(Object::String(format!("{}{}", a, b))),
            (Object::String(a), Object::Boolean(b)) => Ok(Object::String(format!("{}{}", a, b))),
            (Object::Boolean(a), Object::String(b)) => Ok(Object::String(format!("{}{}", a, b))),
            (Object::String(a), Object::Nil) => Ok(Object::String(format!("{}{}", a, "nil"))),
            (Object::Nil, Object::String(b)) => Ok(Object::String(format!("{}{}", "nil", b))),
            // Array concatenation
            (Object::Array(a), Object::Array(b)) => {
                let mut elements = a.elements.clone();
                elements.extend(b.elements.clone());
                Ok(Object::Array(ArrayObject { elements }))
            },
            _ => Err("Unsupported operands for +".to_string()),
        }
    }
}

impl std::ops::Sub for Object {
    type Output = Result<Object, String>;

    fn sub(self, rhs: Object) -> Self::Output {
        match (&self, &rhs) {
            (Object::Number(a), Object::Number(b)) => Ok(Object::Number(a - b)),
            _ => Err("Unsupported operands for -".to_string()),
        }
    }
}

impl std::ops::Mul for Object {
    type Output = Result<Object, String>;

    fn mul(self, rhs: Object) -> Self::Output {
        match (&self, &rhs) {
            (Object::Number(a), Object::Number(b)) => Ok(Object::Number(a * b)),
            // String repetition
            (Object::String(a), Object::Number(b)) => {
                let count = b.max(0.0) as usize;
                Ok(Object::String(a.repeat(count)))
            },
            (Object::Number(a), Object::String(b)) => {
                let count = a.max(0.0) as usize;
                Ok(Object::String(b.repeat(count)))
            },
            _ => Err("Unsupported operands for *".to_string()),
        }
    }
}

impl std::ops::Div for Object {
    type Output = Result<Object, String>;

    fn div(self, rhs: Object) -> Self::Output {
        match (&self, &rhs) {
            (Object::Number(a), Object::Number(b)) => {
                if *b == 0.0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(Object::Number(a / b))
                }
            }
            _ => Err("Unsupported operands for /".to_string()),
        }
    }
}

impl std::cmp::PartialOrd for Object {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match (self, other) {
            (Object::Number(a), Object::Number(b)) => a.partial_cmp(b),
            (Object::String(a), Object::String(b)) => a.partial_cmp(b),
            _ => None,
        }
    }
}

impl std::cmp::Eq for Object {}