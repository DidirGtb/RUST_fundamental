# Calculator CLI

A command-line calculator written in Rust as a learning project.

## Description

An interactive calculator that performs basic arithmetic operations with a loop to perform multiple calculations.

## Features

- [x] Ask user for first number
- [x] Ask for operation (+, -, *, /)
- [x] Ask for second number
- [x] Display result in format: `result of 10+5= 15`
- [x] Loop to perform multiple calculations (Yes/No prompt)
- [x] Division by zero protection
- [x] Support for decimal numbers (f64)
- [x] Clean code with `while` + `break` pattern
- [x] Proper use of `.trim()` for input handling
- [x] Robust error handling (when user enters "abc" instead of a number)
- [x] Use `match` instead of `.expect()` for graceful error messages

## Usage

```bash
cargo run
```

## Example

```
=== Enter your first number ====
10
=== Select your calculated * + - / ===
+
=== Enter your second number ====
5
result of 10+5= 15
Do you whant make calcule ? Yes/No
No
```

## Requirements

- Rust (edition 2024)
- Cargo

## Concepts Learned

- `std::io` for user input
- `String::new()` and `read_line()`
- `.trim()` to remove whitespace and newlines
- `.parse()` to convert String to numbers
- Functions with return values
- `while` and `break` control flow
- `if/else` conditionals
- `match` for pattern matching and error handling

## License

MIT
