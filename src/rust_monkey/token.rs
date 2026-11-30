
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
