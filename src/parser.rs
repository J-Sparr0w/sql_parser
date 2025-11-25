#[derive(Debug)]
pub enum Token<'src> {
    // Punctuators
    LeftParen,
    RightParen,
    Comma,
    SemiColon,
    Star,
    Equal,

    StringLiteral(&'src [char]),
    Number(&'src [char]),
    Identifier(&'src [char]),

    //Keywords
    Select,
    Insert,
    Update,
    Delete,
    Create,
    Alter, // alter table; there are also alter materialized view etc.
    MergeInto,
    Drop,
    Rename,

    Dual,

    From,
    Where,
    OrderBy,
    GroupBy,
    Having,
    Distinct,

    As,
    In,
    Between,
    And,
    Or,

    Join,
    InnerJoin,
    LeftJoin,
    RightJoin,
    FullJoin,
    CrossJoin,

    Count,
    Sum,
    Avg,
    Min,
    Max,

    Invalid,
}

pub struct Lexer;

impl Lexer {
    #[must_use] 
    pub fn run(src: &[char]) -> Vec<Token> {
        let mut tokens = Vec::with_capacity(10);
        let src_len = src.len();

        let mut i = 0;
        while i < src_len {
            let prev_i = i; //for debugging
            let ch = src[i];

            // println!("running: \n\ti:{},\n\tch:{}", i, src[i]);
            let token = if ch.is_ascii_whitespace() {
                //skip whitespace
                i += 1;
                continue;
            } else if ch.is_alphabetic() {
                // keyword?
                // else: identifier
                // let token = Token::Identifier(src[i]);

                let start = i;
                let mut end = start;
                while end < src_len && (src[end].is_alphanumeric() || src[end] == '_') {
                    end += 1;
                }
                let token = Self::parse_identifier(src, start, end);
                i += end - start;
                token
            } else if ch.is_ascii_digit() {
                // numbers => integer or decimal
                let start = i;
                let mut index = start;
                while index < src_len && src[index].is_ascii_digit() && src[index] == '.' {
                    index += 1;
                }
                i += index - start;
                Token::Number(&src[start..index])
            } else {
                match ch {
                    '(' => {
                        //parenthesis
                        i += 1;
                        Token::LeftParen
                    }
                    ',' => {
                        i += 1;
                        Token::Comma
                    }
                    '*' => {
                        i += 1;
                        Token::Star
                    }
                    '=' => {
                        i += 1;
                        Token::Equal
                    }
                    '\'' => {
                        //start of string literal
                        // 'a b c'
                        // ''
                        // 'a b c

                        let start = i + 1;
                        let mut index = start;
                        while index < src_len && src[index] != '\'' {
                            index += 1;
                        }
                        // handle reaching eof before ending "'"
                        // also handle strings with "\'"
                        i = index + 1;

                        Token::StringLiteral(&src[start + 1..index])
                    }
                    ';' => {
                        //better be the end of statement
                        i += 1;
                        Token::SemiColon
                    }
                    _ => {
                        println!("running: \n\ti:{},\n\tch:{}", i, src[i]);
                        i += 1;
                        Token::Invalid
                    }
                }
            };

            tokens.push(token);
            debug_assert!(i > prev_i);
        }

        tokens
    }

    #[must_use] 
    pub fn parse_identifier(src: &[char], start: usize, end: usize) -> Token<'_> {
        let ident: String = src[start..end]
            .iter()
            .map(char::to_ascii_lowercase)
            .collect();

        match ident.as_str() {
            "select" => Token::Select,
            "insert" => Token::Insert,
            "update" => Token::Update,
            "delete" => Token::Delete,
            "create" => Token::Create,
            "alter" => Token::Alter,
            "drop" => Token::Drop,
            "rename" => Token::Rename,
            "dual" => Token::Dual,
            "from" => Token::From,
            "where" => Token::Where,
            "having" => Token::Having,
            "distinct" => Token::Distinct,
            "as" => Token::As,
            "in" => Token::In,
            "between" => Token::Between,
            "and" => Token::And,
            "or" => Token::Or,
            "join" => Token::Join,
            "innerJoin" => Token::InnerJoin,
            "leftJoin" => Token::LeftJoin,
            "rightJoin" => Token::RightJoin,
            // "fullJoin" => Token::FullJoin,
            // "crossJoin" => Token::CrossJoin,
            "count" => Token::Count,
            "sum" => Token::Sum,
            "avg" => Token::Avg,
            "min" => Token::Min,
            "max" => Token::Max,
            "merge" => {
                if Self::peek_and_match_next_token(src, end, "into") {
                    Token::MergeInto
                } else {
                    Token::Identifier(&src[start..end])
                }
            }
            "group" => {
                if Self::peek_and_match_next_token(src, end, "by") {
                    Token::GroupBy
                } else {
                    Token::Identifier(&src[start..end])
                }
            }
            _ => Token::Identifier(&src[start..end]),
        }
    }

    #[must_use] 
    pub fn peek_and_match_next_token(src: &[char], start: usize, check_str: &str) -> bool {
        let Some(mut next_token_start) = src[start..].iter().position(|c| !c.is_ascii_whitespace())
        else {
            return false;
        };
        next_token_start += start;

        let Some(mut next_token_end) = src[next_token_start..]
            .iter()
            .position(|c| !c.is_ascii_alphanumeric())
        else {
            return false;
        };

        next_token_end += next_token_start;

        let next_ident: &[char] = &src[next_token_start..next_token_end];

        if check_str.len() != next_ident.len() {
            return false;
        }

        for (x, y) in next_ident.iter().zip(check_str.chars()) {
            if x.to_ascii_lowercase() != y {
                return false;
            }
        }

        true
    }
}

pub fn parse(src: &str) {
    let chars: Vec<char> = src.chars().collect();
    // lex the code
    let tokens = Lexer::run(&chars);
    println!("{tokens:?}");
}
