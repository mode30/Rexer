fn main() {
    println!("Hello, world!");
}
mod token_type {
    use crate::token;

    #[derive(Debug, Default)]
    pub struct Token {
        pub type_: token::TokenType,
        pub literal: String,
    }
}

mod token {
    use std::fmt::Display;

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

    impl Display for TokenType {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let s = match self {
                TokenType::Illegal => "Illegal",
                TokenType::Eof => "Eof",
                TokenType::Ident => "Ident",
                TokenType::Int => "Int",
                TokenType::Assign => "Assign",
                TokenType::Plus => "Plus",
                TokenType::Comma => "Comma",
                TokenType::Semicolon => "Semicolon",
                TokenType::Lparen => "Lparen",
                TokenType::Rparen => "Rparen",
                TokenType::Rbrace => "Rbrace",
                TokenType::Lbrace => "Lbrace",
                TokenType::Function => "Function",
                TokenType::Let => "Let",
            };
            write!(f, "{}", s)
        }
    }
}

mod testing_ {
    pub type T = u8;
}
mod lexer {

    use crate::{
        token::{self, TokenType},
        // token_type::{self, Token},
        token_type::Token,
    };
    // use crate::token_type;
    //
    #[derive(Debug)]
    struct Lexer {
        input: String,
        position: usize,
        read_position: usize,
        // ch: u8,
        ch: u8,
    }

    impl Lexer {
        fn new(input: String) -> Self {
            let mut l = Self {
                input,
                position: 0,
                read_position: 0,
                ch: 0,
            };
            l.read_char();
            l
        }
        fn new_token(token: token::TokenType, ch: u8) -> Token {
            Token {
                type_: token,
                literal: (ch as char).to_string(),
            }
        }

        pub fn next_token(&mut self) -> Token {
            //ascci representation in this order
            //{'=',';','(',')',','}
            let result = match self.ch {
                61 => Self::new_token(token::TokenType::Assign, self.ch),
                59 => Self::new_token(token::TokenType::Semicolon, self.ch),
                40 => Self::new_token(token::TokenType::Lparen, self.ch),
                41 => Self::new_token(token::TokenType::Rparen, self.ch),
                44 => Self::new_token(token::TokenType::Comma, self.ch),
                43 => Self::new_token(token::TokenType::Plus, self.ch),
                123 => Self::new_token(token::TokenType::Lbrace, self.ch),
                125 => Self::new_token(token::TokenType::Rbrace, self.ch),
                0 => {
                    let token_struct: Token = Token {
                        type_: TokenType::Eof,
                        literal: "".to_string(),
                    };
                    token_struct
                }
                _ => todo!(),
            };
            self.read_char();
            result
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

    #[cfg(test)]
    mod tests{
        use super::*;
        #[test]

    fn test_next_token() {
        #[derive(Debug)]
        struct Test {
            expected_type: token::TokenType,
            expecte_literal: String,
        }
        let input = "=+(){},;";
        // let input = "let five=5;
        // let ten =10;
        //
        // let add =fn(x,y){
        // x+y
        // };
        // let result=add(five,ten);
        //     ";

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
        let mut l = Lexer::new(input.to_string());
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
    }

}
