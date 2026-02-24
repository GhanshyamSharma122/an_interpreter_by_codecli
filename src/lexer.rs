#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Single-character tokens
    LeftParen, RightParen, LeftBrace, RightBrace,
    Comma, Dot, Minus, Plus, Semicolon, Slash, Star,
    
    // One or two character tokens
    Bang, BangEqual,
    Equal, EqualEqual,
    Greater, GreaterEqual,
    Less, LessEqual,
    
    // Literals
    Identifier, String, Number,
    
    // Keywords
    And, Class, Else, False, Fn, For, If, Nil, Or,
    Print, Return, Super, This, True, Let, While, Try, Catch,
    
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub line: usize,
}

impl Token {
    pub fn new(token_type: TokenType, lexeme: String, line: usize) -> Self {
        Token { token_type, lexeme, line }
    }
}

#[derive(Debug)]
pub struct LexerError {
    pub message: String,
    pub line: usize,
}

impl std::fmt::Display for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "[line {}] Error: {}", self.line, self.message)
    }
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, LexerError> {
    let mut tokens = Vec::new();
    let chars = source.chars().collect::<Vec<char>>();
    let mut current = 0;
    let mut line = 1;
    
    while current < chars.len() {
        let start = current;
        let c = chars[current];
        
        match c {
            '(' => tokens.push(Token::new(TokenType::LeftParen, "(".to_string(), line)),
            ')' => tokens.push(Token::new(TokenType::RightParen, ")".to_string(), line)),
            '{' => tokens.push(Token::new(TokenType::LeftBrace, "{".to_string(), line)),
            '}' => tokens.push(Token::new(TokenType::RightBrace, "}".to_string(), line)),
            ';' => tokens.push(Token::new(TokenType::Semicolon, ";".to_string(), line)),
            ',' => tokens.push(Token::new(TokenType::Comma, ",".to_string(), line)),
            '.' => tokens.push(Token::new(TokenType::Dot, ".".to_string(), line)),
            '-' => tokens.push(Token::new(TokenType::Minus, "-".to_string(), line)),
            '+' => tokens.push(Token::new(TokenType::Plus, "+".to_string(), line)),
            '*' => tokens.push(Token::new(TokenType::Star, "*".to_string(), line)),
            '!' => {
                let next_char = if current + 1 < chars.len() { chars[current + 1] } else { '\0' };
                if next_char == '=' {
                    tokens.push(Token::new(TokenType::BangEqual, "!=".to_string(), line));
                    current += 1;
                } else {
                    tokens.push(Token::new(TokenType::Bang, "!".to_string(), line));
                }
            },
            '=' => {
                let next_char = if current + 1 < chars.len() { chars[current + 1] } else { '\0' };
                if next_char == '=' {
                    tokens.push(Token::new(TokenType::EqualEqual, "==".to_string(), line));
                    current += 1;
                } else {
                    tokens.push(Token::new(TokenType::Equal, "=".to_string(), line));
                }
            },
            '<' => {
                let next_char = if current + 1 < chars.len() { chars[current + 1] } else { '\0' };
                if next_char == '=' {
                    tokens.push(Token::new(TokenType::LessEqual, "<=".to_string(), line));
                    current += 1;
                } else {
                    tokens.push(Token::new(TokenType::Less, "<".to_string(), line));
                }
            },
            '>' => {
                let next_char = if current + 1 < chars.len() { chars[current + 1] } else { '\0' };
                if next_char == '=' {
                    tokens.push(Token::new(TokenType::GreaterEqual, ">=".to_string(), line));
                    current += 1;
                } else {
                    tokens.push(Token::new(TokenType::Greater, ">".to_string(), line));
                }
            },
            '/' => {
                let next_char = if current + 1 < chars.len() { chars[current + 1] } else { '\0' };
                if next_char == '/' {
                    // Comment goes until the end of the line
                    while current + 1 < chars.len() && chars[current + 1] != '\n' {
                        current += 1;
                    }
                } else {
                    tokens.push(Token::new(TokenType::Slash, "/".to_string(), line));
                }
            },
            ' ' | '\r' | '\t' => {},
            '\n' => line += 1,
            '"' => {
                // String literal
                while current + 1 < chars.len() && chars[current + 1] != '"' {
                    if chars[current + 1] == '\n' {
                        line += 1;
                    }
                    current += 1;
                }
                
                if current + 1 >= chars.len() {
                    return Err(LexerError {
                        message: "Unterminated string.".to_string(),
                        line,
                    });
                }
                
                // Consume the closing "
                current += 1;
                
                let value = chars[start+1..current].iter().collect::<String>();
                tokens.push(Token::new(TokenType::String, value, line));
            },
            _ => {
                if is_digit(c) {
                    // Number
                    while current + 1 < chars.len() && is_digit(chars[current + 1]) {
                        current += 1;
                    }
                    
                    // Look for fractional part
                    if current + 1 < chars.len() && 
                       chars[current + 1] == '.' && 
                       current + 2 < chars.len() && 
                       is_digit(chars[current + 2]) {
                        // Consume the "."
                        current += 2;
                        
                        while current < chars.len() && is_digit(chars[current]) {
                            current += 1;
                        }
                    }
                    
                    let value = chars[start..=current].iter().collect::<String>();
                    tokens.push(Token::new(TokenType::Number, value, line));
                } else if is_alpha(c) {
                    // Identifier or keyword
                    while current + 1 < chars.len() && is_alphanumeric(chars[current + 1]) {
                        current += 1;
                    }
                    
                    let text = chars[start..=current].iter().collect::<String>();
                    let token_type = identifier_type(&text);
                    tokens.push(Token::new(token_type, text, line));
                } else {
                    return Err(LexerError {
                        message: format!("Unexpected character '{}'.", c),
                        line,
                    });
                }
            }
        }
        
        current += 1;
    }
    
    tokens.push(Token::new(TokenType::Eof, "".to_string(), line));
    Ok(tokens)
}

fn is_digit(c: char) -> bool {
    c >= '0' && c <= '9'
}

fn is_alpha(c: char) -> bool {
    (c >= 'a' && c <= 'z') || 
    (c >= 'A' && c <= 'Z') || 
    c == '_'
}

fn is_alphanumeric(c: char) -> bool {
    is_alpha(c) || is_digit(c)
}

fn identifier_type(identifier: &str) -> TokenType {
    match identifier {
        "and" => TokenType::And,
        "class" => TokenType::Class,
        "else" => TokenType::Else,
        "false" => TokenType::False,
        "fn" => TokenType::Fn,
        "for" => TokenType::For,
        "if" => TokenType::If,
        "nil" => TokenType::Nil,
        "or" => TokenType::Or,
        "print" => TokenType::Print,
        "return" => TokenType::Return,
        "super" => TokenType::Super,
        "this" => TokenType::This,
        "true" => TokenType::True,
        "let" => TokenType::Let,
        "while" => TokenType::While,
        "try" => TokenType::Try,
        "catch" => TokenType::Catch,
        _ => TokenType::Identifier,
    }
}