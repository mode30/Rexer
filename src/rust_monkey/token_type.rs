
    use crate::rust_monkey::token;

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
