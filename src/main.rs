// use monkey_lang::rust_monkey::{lexer::Lexer,token::TokenType,token_type::Token};
use rust_monkey::rust_monkey::{lexer::Lexer, token};
use std::io::{self, BufRead, Write};
fn main() {
    println!("Hello! This is the Monkey programming language!");
    println!("Feel free to type in commands");
    start(io::stdin().lock(), io::stdout()).expect("program failed to run");
}

const PROMPT: &str = ">> ";

fn start<R: BufRead, W: Write>(input: R, mut out: W) -> io::Result<()> {
    let mut lines = input.lines();
    loop {
        write!(out, "{PROMPT}")?;
        out.flush()?; // write! doesn't end the line, so the prompt only shows after a flush

        let Some(line) = lines.next() else {
            return Ok(()); // Ctrl-D (end of input), so exit
        };
        let line = line?;

        let mut l = Lexer::new(line);
        loop {
            let tok = l.next_token();
            if tok.type_ == token::TokenType::Eof {
                break;
            }
            writeln!(out, "{:?}", tok)?;
        }
    }
}
