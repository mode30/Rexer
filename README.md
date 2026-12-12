# Rexer

**Rexer(Rust Lexer)** is a lexer made for the Monkey programming language, written in Rust as opposed to in golang. Monkey is the language from Thorsten Ball's *Writing an Interpreter in Go*. I built Rexer to learn how Rust's memory model differs from Go's, by porting the same code and seeing where Rust pushed back or forced me to handle certain cases.

Rexer is the first stage of a full interpreter. The parser and evaluator continue in **[Simian](https://github.com/mode30/R-simian)**, which starts from this lexer's history.

## What it does

- Turns Monkey source into tokens: keywords, identifiers, integers, operators and delimiters
- Handles two-character operators (`==`, `!=`)
- Includes a REPL that prints the tokens for each line you type
- Has table-driven tests

```rust
use rust_monkey::rust_monkey::lexer::Lexer;

let mut lexer = Lexer::new("let five = 5;".to_string());
let tok = lexer.next_token();
// Token { type_: Let, literal: "let" }
```

## Running

```sh
cargo run     # start the REPL 
cargo test    # run the tests
```

Example REPL session:

```text
>> let x = 5;
Token { type_: Let, literal: "let" }
Token { type_: Ident, literal: "x" }
Token { type_: Assign, literal: "=" }
Token { type_: Int, literal: "5" }
Token { type_: Semicolon, literal: ";" }
```

## What I learned about Rust's memory model

- **Who owns the text.** In Go, a token's literal is just a `string`. In Rust I had to choose between an owned `String`, which copies, and a borrowed `&str`, which needs lifetimes. I chose to use String as ownership was easier to reason about and move on, leaving optimization for later stages
- **Bytes vs characters.** In the Go's `byte` was replaced by u8. I considered that a byte to be specific a u8 had a range of 0 to 255 as max, i aslo wanted to aviod using Rust Bytes type as this required the use of lifetime represented by <'a> and it has a way of contaminating the code base ,making me not reason about the problem space and more of Rust as a language,
- **Scope**Rust strings are guaranteed UTF-8. I found byte literals (`b'='`) partway through, but the appeal of using the literal ascii value was educative for me and it also helped me in translating the code better to a zig version which helped me make comparison to c.
-   **1**Focus on ascii and not UTF-8
-   **2**using asii to represent bytes rather than rust byte format(b'=')
- **Testing.** `#[test]` and `assert_eq!` made table-driven tests easy and also helped me appreciate testing more and has taken me down the road of using TDD even more.

## Related

- **[Simian](https://github.com/mode30/R-simian-rust-simian-)**: the full Monkey interpreter in Rust (parser and evaluator), built on this lexer
- **[monty_monkey](https://github.com/mode30/monty_monkey)**: Monkey implementation in Python(this would be focused on learning how an interpreter works in respect to building mine for a future project)
