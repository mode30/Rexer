// use crate::lexer as other_lexer;
use std::io::{self, BufRead, Write};
fn main() {
    println!("Hello! This is the Monkey programming language!");
    println!("Feel free to type in commands");
    start(io::stdin().lock(), io::stdout()).expect("program failed to run");
}
mod token_type {
    use crate::token;

    #[derive(Debug, Default)]
    pub struct Token {
        pub type_: token::TokenType,
        pub literal: String,
    }
    impl Token {
        pub fn new_token_constructor(type_: token::TokenType, literal: String) -> Self {
            Self { type_, literal }
        }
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
        Minus,
        Bang,
        Asterix,
        Slash,

        Lt,
        Gt,

        Eq,
        NotEq,

        Comma,
        Semicolon,
        Lparen,
        Rparen,
        Lbrace,
        Rbrace,

        Function,
        Let,
        True,
        False,
        If,
        Else,
        Return,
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
                TokenType::Minus => "Minus",
                TokenType::Bang => "Bang",
                TokenType::Asterix => "Asterix",
                TokenType::Slash => "Slash",
                TokenType::Lt => "Less-than",
                TokenType::Gt => "Greater-than",
                TokenType::True => "True",
                TokenType::False => "False",
                TokenType::If => "If",
                TokenType::Else => "Else",
                TokenType::Return => "Return",
                TokenType::Eq => "==",
                TokenType::NotEq => "!=",
            };
            write!(f, "{}", s)
        }
    }
}

mod lexer {

    use crate::{
        token::{self, TokenType},
        token_type::Token,
    };
    // use crate::token_type;
    //
    #[derive(Debug)]
    pub struct Lexer {
        input: String,
        position: usize,
        read_position: usize,
        // ch: u8,
        ch: u8,
    }

    impl Lexer {
        pub fn new(input: String) -> Self {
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

        fn lookup_ident(&mut self, ident: &str) -> token::TokenType {
            match ident {
                "fn" => TokenType::Function,
                "let" => TokenType::Let,
                "true" => TokenType::True,
                "false" => TokenType::False,
                "if" => TokenType::If,
                "else" => TokenType::Else,
                "return" => TokenType::Return,
                _ => TokenType::Ident,
            }
        }
        fn read_identifier(&mut self) -> String {
            let position = self.position;
            while Lexer::is_letter(self.ch) {
                self.read_char();
            }

            let result: Vec<_> = self.input.as_bytes()[position..self.position].to_vec();
            let string = String::from_utf8(result).unwrap();
            string
        }
        fn is_letter(ch: u8) -> bool {
            let result = (ch as char).is_alphabetic() || ch == b'_';
            result
        }
        pub fn next_token(&mut self) -> Token {
            //ascci representation in this order
            //{'=',';','(',')',','}
            self.skip_white_space();
            // let result = match self.ch {
            let result = match self.ch {
                b'=' => {
                    if self.peek_char() == b'=' {
                        let ch_ = self.ch;
                        self.read_char();
                        let first = String::from(ch_ as char);
                        let second = String::from(self.ch as char);
                        let type_literal = format!("{}{}", first, second);
                        Token {
                            type_: TokenType::Eq,
                            literal: type_literal,
                        }
                    } else {
                        Self::new_token(token::TokenType::Assign, self.ch)
                    }
                }
                59 => Self::new_token(token::TokenType::Semicolon, self.ch),
                40 => Self::new_token(token::TokenType::Lparen, self.ch),
                41 => Self::new_token(token::TokenType::Rparen, self.ch),
                44 => Self::new_token(token::TokenType::Comma, self.ch),
                43 => Self::new_token(token::TokenType::Plus, self.ch),
                123 => Self::new_token(token::TokenType::Lbrace, self.ch),
                125 => Self::new_token(token::TokenType::Rbrace, self.ch),
                b'-' => Self::new_token(token::TokenType::Minus, self.ch),
                b'*' => Self::new_token(token::TokenType::Asterix, self.ch),
                b'/' => Self::new_token(token::TokenType::Slash, self.ch),
                b'<' => Self::new_token(token::TokenType::Lt, self.ch),
                b'>' => Self::new_token(token::TokenType::Gt, self.ch),
                b'!' => {
                    if self.peek_char() == b'=' {
                        let ch = self.ch;
                        self.read_char();
                        let first = String::from(ch as char);
                        let second = String::from(self.ch as char);
                        let literal_string = format!("{}{}", first, second);
                        Token {
                            type_: TokenType::NotEq,
                            literal: literal_string,
                        }
                    } else {
                        Self::new_token(TokenType::Bang, self.ch)
                    }
                }
                0 => {
                    let token_struct: Token = Token {
                        type_: TokenType::Eof,
                        literal: "".to_string(),
                    };
                    return token_struct;
                }
                _ => {
                    if Lexer::is_letter(self.ch) {
                        let literal = self.read_identifier();
                        let type_ = self.lookup_ident(&literal);
                        return Token {
                            type_: type_,
                            literal: literal,
                        };
                    } else if self.ch.is_ascii_digit() {
                        let type_ = TokenType::Int;
                        let literal = self.read_number();
                        return Token {
                            type_: type_,
                            literal: literal,
                        };
                    } else {
                        let result = Self::new_token(token::TokenType::Illegal, self.ch);
                        result
                    }
                }
            };
            self.read_char();
            result
        }

        fn peek_char(&mut self) -> u8 {
            if self.read_position >= self.input.len() {
                return 0;
            } else {
                self.input.as_bytes()[self.read_position]
            }
        }

        fn skip_white_space(&mut self) {
            while self.ch as char == ' '
                || self.ch as char == '\t'
                || self.ch as char == '\n'
                || self.ch as char == '\r'
            {
                self.read_char();
            }
        }
        // fn is_digit(&self)->bool{
        //
        //     return b'0'<= ch && <='9'
        // }
        fn read_number(&mut self) -> String {
            let postion = self.position;
            while self.ch.is_ascii_digit() {
                self.read_char();
            }
            // while self.is_digit(){
            //     self.read_char();
            // }
            let result = self.input.as_bytes()[postion..self.position].to_vec();
            let new_string_returned = String::from_utf8(result).unwrap();
            new_string_returned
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
    mod tests {
        use crate::token_type;

        use super::*;
        #[test]

        fn test_next_token_1() {
            #[derive(Debug)]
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

        #[test]
        fn test_next_token_2() {
            let input = "let five=5;
        let ten =10;

        let add =fn(x,y){
        x+y
        };
        let result=add(five,ten);

        !-/*5;
        5 < 10 > 5;
if (5 < 10) {
return true;
} else {
return false;
}

10 == 10;
10 != 9;




            ";
            let tests_1 =
                token_type::Token::new_token_constructor(token::TokenType::Let, "let".to_string());
            let tests_2 = token_type::Token::new_token_constructor(
                token::TokenType::Ident,
                "five".to_string(),
            );
            let test_3 =
                token_type::Token::new_token_constructor(token::TokenType::Assign, "=".to_string());
            let test_4 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "5".to_string());
            let test_5 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );
            let test_6 =
                token_type::Token::new_token_constructor(token::TokenType::Let, "let".to_string());
            let test_7 = token_type::Token::new_token_constructor(
                token::TokenType::Ident,
                "ten".to_string(),
            );
            let test_8 =
                token_type::Token::new_token_constructor(token::TokenType::Assign, "=".to_string());
            let test_9 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "10".to_string());
            let test_10 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );
            let test_11 =
                token_type::Token::new_token_constructor(token::TokenType::Let, "let".to_string());
            let test_12 = token_type::Token::new_token_constructor(
                token::TokenType::Ident,
                "add".to_string(),
            );
            let test_13 =
                token_type::Token::new_token_constructor(token::TokenType::Assign, "=".to_string());
            let test_14 = token_type::Token::new_token_constructor(
                token::TokenType::Function,
                "fn".to_string(),
            );
            let test_15 =
                token_type::Token::new_token_constructor(token::TokenType::Lparen, "(".to_string());
            let test_16 =
                token_type::Token::new_token_constructor(token::TokenType::Ident, "x".to_string());
            let test_17 =
                token_type::Token::new_token_constructor(token::TokenType::Comma, ",".to_string());
            let test_18 =
                token_type::Token::new_token_constructor(token::TokenType::Ident, "y".to_string());
            let test_19 =
                token_type::Token::new_token_constructor(token::TokenType::Rparen, ")".to_string());
            let test_20 =
                token_type::Token::new_token_constructor(token::TokenType::Lbrace, "{".to_string());
            let test_21 =
                token_type::Token::new_token_constructor(token::TokenType::Ident, "x".to_string());
            let test_22 =
                token_type::Token::new_token_constructor(token::TokenType::Plus, "+".to_string());
            let test_23 =
                token_type::Token::new_token_constructor(token::TokenType::Ident, "y".to_string());
            let test_24 =
                token_type::Token::new_token_constructor(token::TokenType::Rbrace, "}".to_string());
            let test_25 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );
            let test_26 =
                token_type::Token::new_token_constructor(token::TokenType::Let, "let".to_string());
            let test_27 = token_type::Token::new_token_constructor(
                token::TokenType::Ident,
                "result".to_string(),
            );
            let test_28 =
                token_type::Token::new_token_constructor(token::TokenType::Assign, "=".to_string());
            let test_29 = token_type::Token::new_token_constructor(
                token::TokenType::Ident,
                "add".to_string(),
            );
            let test_30 =
                token_type::Token::new_token_constructor(token::TokenType::Lparen, "(".to_string());
            let test_31 = token_type::Token::new_token_constructor(
                token::TokenType::Ident,
                "five".to_string(),
            );
            let test_32 =
                token_type::Token::new_token_constructor(token::TokenType::Comma, ",".to_string());
            let test_33 = token_type::Token::new_token_constructor(
                token::TokenType::Ident,
                "ten".to_string(),
            );
            let test_34 =
                token_type::Token::new_token_constructor(token::TokenType::Rparen, ")".to_string());
            let test_35 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );

            let test_36 =
                token_type::Token::new_token_constructor(token::TokenType::Bang, "!".to_string());
            let test_37 =
                token_type::Token::new_token_constructor(token::TokenType::Minus, "-".to_string());
            let test_38 =
                token_type::Token::new_token_constructor(token::TokenType::Slash, "/".to_string());
            let test_39 = token_type::Token::new_token_constructor(
                token::TokenType::Asterix,
                "*".to_string(),
            );
            let test_40 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "5".to_string());
            let test_41 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );
            let test_42 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "5".to_string());
            let test_43 =
                token_type::Token::new_token_constructor(token::TokenType::Lt, "<".to_string());
            let test_44 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "10".to_string());
            let test_45 =
                token_type::Token::new_token_constructor(token::TokenType::Gt, ">".to_string());
            let test_46 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "5".to_string());
            let test_47 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );

            let test_48 =
                token_type::Token::new_token_constructor(token::TokenType::If, "if".to_string());
            let test_49 =
                token_type::Token::new_token_constructor(token::TokenType::Lparen, "(".to_string());
            let test_50 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "5".to_string());
            let test_51 =
                token_type::Token::new_token_constructor(token::TokenType::Lt, "<".to_string());
            let test_52 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "10".to_string());
            let test_53 =
                token_type::Token::new_token_constructor(token::TokenType::Rparen, ")".to_string());
            let test_54 =
                token_type::Token::new_token_constructor(token::TokenType::Lbrace, "{".to_string());
            let test_55 = token_type::Token::new_token_constructor(
                token::TokenType::Return,
                "return".to_string(),
            );
            let test_56 = token_type::Token::new_token_constructor(
                token::TokenType::True,
                "true".to_string(),
            );
            let test_57 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );
            let test_58 =
                token_type::Token::new_token_constructor(token::TokenType::Rbrace, "}".to_string());
            let test_59 = token_type::Token::new_token_constructor(
                token::TokenType::Else,
                "else".to_string(),
            );
            let test_60 =
                token_type::Token::new_token_constructor(token::TokenType::Lbrace, "{".to_string());
            let test_61 = token_type::Token::new_token_constructor(
                token::TokenType::Return,
                "return".to_string(),
            );
            let test_62 = token_type::Token::new_token_constructor(
                token::TokenType::False,
                "false".to_string(),
            );
            let test_63 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );

            let test_64 =
                token_type::Token::new_token_constructor(token::TokenType::Rbrace, "}".to_string());

            let test_65 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "10".to_string());
            let test_66 =
                token_type::Token::new_token_constructor(token::TokenType::Eq, "==".to_string());
            let test_67 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "10".to_string());
            let test_68 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );

            let test_69 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "10".to_string());
            let test_70 =
                token_type::Token::new_token_constructor(token::TokenType::NotEq, "!=".to_string());
            // let test_72 =
            //     token_type::Token::new_token_constructor(token::TokenType::Assign, "=".to_string());
            let test_71 =
                token_type::Token::new_token_constructor(token::TokenType::Int, "9".to_string());
            let test_72 = token_type::Token::new_token_constructor(
                token::TokenType::Semicolon,
                ";".to_string(),
            );

            let test_73 =
                token_type::Token::new_token_constructor(token::TokenType::Eof, "".to_string());

            let tests: [Token; 73] = [
                tests_1, tests_2, test_3, test_4, test_5, test_6, test_7, test_8, test_9, test_10,
                test_11, test_12, test_13, test_14, test_15, test_16, test_17, test_18, test_19,
                test_20, test_21, test_22, test_23, test_24, test_25, test_26, test_27, test_28,
                test_29, test_30, test_31, test_32, test_33, test_34, test_35, test_36, test_37,
                test_38, test_39, test_40, test_41, test_42, test_43, test_44, test_45, test_46,
                test_47, test_48, test_49, test_50, test_51, test_52, test_53, test_54, test_55,
                test_56, test_57, test_58, test_59, test_60, test_61, test_62, test_63, test_64,
                test_65, test_66, test_67, test_68, test_69, test_70, test_71, test_72, test_73,
            ];
            let mut l = Lexer::new(input.to_string());
            for (i, tt) in tests.iter().enumerate() {
                let tok = l.next_token();
                if tok.type_ != tt.type_ {
                    panic!(
                        "tests:{}-tokentype wrong. expeced:{},got {}",
                        i, tt.type_, tok.type_
                    )
                }
                if tok.literal != tt.literal {
                    panic!(
                        "tests:{}-tokentype wrong. expeced:{},got {}",
                        i, tt.literal, tok.literal
                    )
                }
            }
        }
    }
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

        let mut l = lexer::Lexer::new(line);
        loop {
            let tok = l.next_token();
            if tok.type_ == token::TokenType::Eof {
                break;
            }
            writeln!(out, "{:?}", tok)?;
        }
    }
}
