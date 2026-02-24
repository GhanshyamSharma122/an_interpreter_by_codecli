mod lexer;
mod parser;
mod ast;
mod interpreter;
mod environment;
mod object;
mod error;

use std::io::{self, Write};
use std::fs;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 {
        // File mode
        let filename = &args[1];
        match fs::read_to_string(filename) {
            Ok(content) => {
                match run(&content) {
                    Ok(result) => {
                        if !result.is_empty() {
                            println!("{}", result);
                        }
                    },
                    Err(e) => eprintln!("Error: {}", e),
                }
            },
            Err(e) => eprintln!("Failed to read file '{}': {}", filename, e),
        }
    } else {
        // REPL mode
        println!("Simple Interpreter v0.1");
        println!("Type 'exit' to quit, 'help' for commands\n");
        
        loop {
            print!(">> ");
            io::stdout().flush().unwrap();
            
            let mut input = String::new();
            io::stdin().read_line(&mut input).expect("Failed to read line");
            
            let input = input.trim();
            
            if input == "exit" {
                break;
            }
            
            if input == "help" {
                print_help();
                continue;
            }
            
            if !input.is_empty() {
                match run(input) {
                    Ok(result) => {
                        if !result.is_empty() {
                            println!("{}", result);
                        }
                    },
                    Err(e) => eprintln!("Error: {}", e),
                }
            }
        }
    }
}

fn run(source: &str) -> Result<String, String> {
    let tokens = lexer::tokenize(source).map_err(|e| e.to_string())?;
    let parser = parser::Parser::new(tokens);
    let statements = parser.parse().map_err(|e| e.to_string())?;
    let mut interpreter = interpreter::Interpreter::new();
    
    let mut results = Vec::new();
    for statement in statements {
        match interpreter.execute(&statement) {
            Ok(Some(value)) => results.push(value.to_string()),
            Ok(None) => {},
            Err(e) => return Err(e.to_string()),
        }
    }
    
    Ok(results.join("\n"))
}

fn print_help() {
    println!("Available commands:");
    println!("  exit         - Exit the interpreter");
    println!("  help         - Show this help message");
    println!("  <expression> - Evaluate an expression");
    println!("");
    println!("Supported syntax:");
    println!("  Variables:   let x = 10;");
    println!("  Functions:   fn add(a, b) {{ return a + b; }}");
    println!("  Loops:       for (let i = 0; i < 10; i = i + 1) {{ print(i); }}");
    println!("               while (condition) {{ statement; }}");
    println!("  Conditionals: if (x > 5) {{ print(\"big\"); }} else {{ print(\"small\"); }}");
    println!("  Exceptions:  try {{ risky(); }} catch(e) {{ print(e); }}");
    println!("  Strings:     let msg = \"Hello\" + \"World\";  // Concatenation");
    println!("               let repeated = \"Hi\" * 3;       // Repetition");
    println!("  Input/Output: let name = input(\"What is your name? \");");
    println!("                print(\"Hello, \" + name);");
    println!("  Built-ins:   print(expression); input([prompt]); clock();");
    println!("");
    println!("Examples:");
    println!("  print(\"Hello, World!\");");
    println!("  let name = input(\"What is your name? \");");
    println!("  print(\"Hello, \" + name);");
    println!("  let greeting = \"Hi \" + name + \"! You are \" + age + \" years old.\";");
    println!("  for (let i = 1; i <= 3; i = i + 1) {{ print(i); }}");
    println!("  let currentTime = clock();");
}