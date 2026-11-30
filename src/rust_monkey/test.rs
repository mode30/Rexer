
    #[cfg(test)]
    mod tests {
        use crate::rust_monkey::{token_type,token,token::TokenType,lexer::Lexer,token_type::Token};

        // use super::*;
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

            let tests: [Token; 0b1001001] = [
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
