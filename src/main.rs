fn main() {
    println!("Hello, world!");
}
mod token_type {
    use crate::token;

    #[derive(Debug, Default)]
    pub struct Token {
        type_: token::TokenType,
        literal: String,
    }
}

mod token {

    #[derive(Debug, Default, PartialEq, Eq, Hash)]
    pub enum TokenType {
        Illegal,
        #[default]
        Eof,
        Ident,
        Int,
        Assign,
        Plus,

        Comma,
        Semicolon,
        Lparen,
        Rparen,
        Lbrace,
        Rbrace,

        Function,
        Let,
    }
}

mod testing_ {
    pub type T = u8;
}
mod lexer {

    use crate::token::{self, TokenType};
    // use crate::token_type;
    //
    struct Lexer {
        input: String,
        position: usize,
        read_position: usize,
        ch: u8,
    }
    // struct Lexer {
    //     input: String,
    //     position: u32,
    //     read_position: u32,
    //     ch: u8,
    // }

    fn test_next_token() {
        struct Test {
            expected_type: token::TokenType,
            expecte_literal: String,
        }
        let input = "=+(){},;";
        let test = [
            Test {
                expected_type: TokenType::Assign,
                expecte_literal: "=".to_owned(),
            },
            Test {
                expected_type: TokenType::Plus,
                expecte_literal: "+".to_owned(),
            },
            Test {
                expected_type: TokenType::Lparen,
                expecte_literal: "(".to_owned(),
            },
            Test {
                expected_type: TokenType::Rparen,
                expecte_literal: ")".to_owned(),
            },
            Test {
                expected_type: TokenType::Lbrace,
                expecte_literal: "{".to_owned(),
            },
            Test {
                expected_type: TokenType::Rbrace,
                expecte_literal: "}".to_owned(),
            },
            Test {
                expected_type: TokenType::Comma,
                expecte_literal: ",".to_owned(),
            },
            Test {
                expected_type: TokenType::Semicolon,
                expecte_literal: ";".to_owned(),
            },
            Test {
                expected_type: TokenType::Eof,
                expecte_literal: "".to_owned(),
            },
        ];
        let l = Lexer::new(input.to_string());
        for (i, tt) in test.iter().enumerate() {
            let tok = l.next_token();
            if tok.type_ != tt.expected_type {
                panic!(
                    "tests:{}-tokentype wrong. expeced:{},got {}",
                    i, tt.expected_type, tok.type_
                )
            }
            if tok.literal != tt.expecte_literal {
                panic!(
                    "tests:{}-literal wrong. expeced:{},got {}",
                    i, tt.expecte_literal, tok.literal
                )
            }
        }
    }

    impl Lexer {
        fn new(input: String) -> Self {
            Self {
                input,
                position: 0,
                read_position: 0,
                ch: 0,
            }
        }

        // fn nextToken(&self) {}
        pub fn next_token(&self) -> token::TokenType {
            todo!()
        }
        fn read_char(&mut self) {
            if self.read_position >= self.input.len() {
                self.ch = 0
            } else {
                self.ch = self.input.as_bytes()[self.read_position]
            }
            self.position = self.read_position;
            self.read_position += 1;
        }
    }
}
