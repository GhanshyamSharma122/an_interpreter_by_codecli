# Simple Interpreter Documentation

## Overview
Simple Interpreter is a lightweight programming language interpreter written in Rust. It supports variables, control flow, functions, and basic object-oriented programming features.

## Running the Interpreter

### Interactive Mode (REPL)
To run the interpreter in interactive mode:
```bash
cargo run
```

### File Mode
To run a script file:
```bash
cargo run -- path/to/your/script.si
```

## Language Features

### Variables
Variables are declared using the `let` keyword:
```javascript
let x = 10;
let name = "Hello World";
let isComplete = true;
```

### Data Types
- **Numbers**: Floating-point values (e.g., `42`, `3.14`)
- **Strings**: Text enclosed in double quotes (e.g., `"hello"`)
- **Booleans**: `true` or `false`
- **Nil**: Represents absence of value

### Arithmetic Operations
Basic arithmetic operations are supported:
```javascript
let sum = 10 + 5;      // Addition
let diff = 10 - 5;     // Subtraction
let prod = 10 * 5;     // Multiplication
let quot = 10 / 5;     // Division
let neg = -10;         // Negation
```

### String Operations
Enhanced string operations with automatic type conversion:
```javascript
// String concatenation
let greeting = "Hello, " + "World!";  // "Hello, World!"

// Mixed type concatenation
let name = "John";
let age = 25;
let message = "Name: " + name + ", Age: " + age;  // "Name: John, Age: 25"

// String repetition
let dash = "-";
let line = dash * 10;  // "----------"

// Boolean to string
let isActive = true;
let status = "Active: " + isActive;  // "Active: true"
```

### Comparison Operations
```javascript
let isEqual = 10 == 5;     // Equality
let isNotEqual = 10 != 5;  // Inequality
let isGreater = 10 > 5;    // Greater than
let isLess = 10 < 5;       // Less than
let isGE = 10 >= 5;        // Greater than or equal
let isLE = 10 <= 5;        // Less than or equal
```

### Logical Operations
```javascript
let andResult = true and false;  // Logical AND
let orResult = true or false;    // Logical OR
let notResult = !true;           // Logical NOT
```

### Control Flow

#### If Statements
```javascript
if (x > 10) {
    print("Greater than 10");
} else {
    print("Less than or equal to 10");
}
```

#### While Loops
```javascript
let i = 0;
while (i < 5) {
    print(i);
    i = i + 1;
}
```

#### For Loops (C-style)
```javascript
for (let i = 0; i < 10; i = i + 1) {
    print(i);
}
```

### Functions
Functions are defined using the `fn` keyword:
```javascript
fn greet(name) {
    return "Hello, " + name;
}

// Calling a function
let message = greet("World");
print(message);
```

### Classes
Basic class support is available:
```javascript
class Calculator {
    fn add(a, b) {
        return a + b;
    }
    
    fn multiply(a, b) {
        return a * b;
    }
}

// Creating an instance
let calc = Calculator();
let result = calc.add(5, 3);
```

### Exception Handling
Basic try/catch blocks:
```javascript
try {
    // risky code
    riskyFunction();
} catch(error) {
    print("An error occurred: " + error);
}
```

### Input/Output Functions

#### Input Function
Get user input from the console:
```javascript
// Get input with a prompt
let name = input("What is your name? ");

// Get input without a prompt
let age = input();

// Using input in expressions
let favoriteColor = input("Enter your favorite color: ");
print("Your favorite color is " + favoriteColor);
```

#### Print Function
Print values to the console (both as statement and function):
```javascript
// As statement (original syntax)
print("Hello World!");

// As function call (new syntax)
print("The answer is: " + 42);

// Print multiple values
print("Name: " + name + ", Age: " + age);
```

### Built-in Functions
- `print(expression)`: Prints the value to console
- `input([prompt])`: Gets user input with optional prompt, returns string
- `clock()`: Returns the current time in seconds

### Comments
Single-line comments using `//`:
```javascript
// This is a comment
let x = 10; // This is also a comment
```

## Examples

### Hello World with User Input
```javascript
print("Hello, World!");
let userName = input("What is your name? ");
print("Nice to meet you, " + userName + "!");
```

### Interactive Counter
```javascript
let countTo = input("How high should I count? ");
let maxCount = 10; // In a more advanced version, you'd parse the string to number

for (let i = 1; i <= 5; i = i + 1) {
    print("Count: " + i);
}

print("Thanks for using the counter!");
```

### String Manipulation Demo
```javascript
print("=== String Operations Demo ===");

// Basic concatenation
let firstName = "Alice";
let lastName = "Smith";
let fullName = firstName + " " + lastName;
print("Full name: " + fullName);

// Mixed type concatenation
let score = 95;
let result = "Your score is " + score + " out of 100";
print(result);

// String repetition
let star = "*";
let divider = star * 20;
print(divider);
print("REPORT CARD");
print(divider);

// User interaction with strings
let subject = input("Enter subject name: ");
let grade = input("Enter your grade: ");
let report = subject + ": " + grade;
print("Report: " + report);
```

### Simple Q&A Program
```javascript
print("Welcome to the Q&A Program!");

let name = input("What is your name? ");
print("Hello, " + name + "!");

let age = input("How old are you? ");
print("Interesting! You are " + age + " years old.");

let hobby = input("What is your favorite hobby? ");
print("Cool! I like " + hobby + " too!");

print("Thanks for chatting, " + name + "!");
```

### Fibonacci Sequence
```javascript
fn fibonacci(n) {
    if (n <= 1) {
        return n;
    }
    return fibonacci(n - 1) + fibonacci(n - 2);
}

let count = input("How many Fibonacci numbers do you want to see? ");
print("Here are the first few Fibonacci numbers:");

for (let i = 0; i < 10; i = i + 1) {
    print(fibonacci(i));
}
```

### Simple Calculator Class
```javascript
class Calculator {
    fn add(a, b) {
        return a + b;
    }
    
    fn subtract(a, b) {
        return a - b;
    }
    
    fn multiply(a, b) {
        return a * b;
    }
    
    fn divide(a, b) {
        if (b == 0) {
            print("Error: Division by zero");
            return 0;
        }
        return a / b;
    }
}

let calc = Calculator();
print("Simple Calculator");
let num1 = input("Enter first number: ");
let num2 = input("Enter second number: ");

print("Addition: " + calc.add(num1, num2));
print("Multiplication: " + calc.multiply(num1, num2));
```

## Limitations
- No range syntax support (e.g., `0..10`)
- Limited standard library
- No file I/O capabilities within the language itself
- Basic error reporting
- No optimization of expressions or statements
- String-to-number conversion must be done manually in scripts

## Future Improvements
- Array and collection support
- Module/import system
- More built-in functions (parseInt, parseFloat, etc.)
- Better error messages with line/column information
- Performance optimizations
- Type conversion functions (parseInt, toString, etc.)
- Regular expression support
- File I/O operations
