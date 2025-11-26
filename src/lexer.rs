use std::array;

#[derive(Debug, PartialEq)]
pub struct Token<'src> {
    pub kind: TokenKind<'src>,
    pub start: usize,
    pub end: usize,
}

impl<'src> Token<'src> {
    pub fn function(start: usize, end: usize, arguments: Vec<&'src [u8]>) -> Self {
        Self {
            kind: TokenKind::Function { arguments },
            start,
            end,
        }
    }
    pub fn number(num: f64, start: usize, end: usize) -> Self {
        Self {
            kind: TokenKind::Number(num),
            start,
            end,
        }
    }

    pub fn string_literal(start: usize, end: usize) -> Self {
        Self {
            kind: TokenKind::StringLiteral,
            start,
            end,
        }
    }

    pub fn invalid(start: usize, end: usize) -> Self {
        Self {
            kind: TokenKind::Invalid,
            start,
            end,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum TokenKind<'src> {
    // Punctuators
    LeftParen,
    RightParen,
    Comma,
    SemiColon,
    Star,
    Equal,

    StringLiteral,
    Number(f64),
    Identifier,
    Function { arguments: Vec<&'src [u8]> },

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
    InvalidChar,
}

impl<'src> TokenKind<'src> {
    pub fn to_token(self, start: usize, end: usize) -> Token<'src> {
        Token {
            kind: self,
            start,
            end,
        }
    }
    pub fn operator_to_token(self, start: usize) -> Token<'src> {
        Token {
            kind: self,
            start,
            end: start + 1,
        }
    }
}

pub struct Lexer;

impl Lexer {
    #[must_use]
    pub fn run(src: &[u8]) -> Vec<Token<'_>> {
        let mut tokens = Vec::with_capacity(15);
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
            } else if ch.is_ascii_alphabetic() {
                // keyword?
                // else: identifier
                // let token = Token::Identifier(src[i]);

                let start = i;
                let mut end = start;
                while end < src_len && (src[end].is_ascii_alphanumeric() || src[end] == b'_') {
                    end += 1;
                }

                if end < src_len && src[end] == b'(' {
                    // function call

                    let mut closing_paren_index = end + 1;
                    let mut arg_start = end + 1;
                    let mut has_args = false;
                    let mut args: Vec<&[u8]> = Vec::new();
                    for (index, c) in src[end + 1..].iter().enumerate() {
                        if c.is_ascii_whitespace() {
                            continue;
                        }
                        if c.is_ascii_alphanumeric() {
                            has_args = true;
                        }
                        if *c == b',' {
                            args.push(&src[arg_start..index]);
                            arg_start = index + 1;
                        }

                        if *c == b')' {
                            if has_args {
                                args.push(&src[arg_start..index]);
                            }
                            closing_paren_index = index;
                            break;
                        }
                    }

                    Token::function(start, closing_paren_index, args)
                } else {
                    let (token, token_end) = Self::parse_identifier(src, start, end);
                    i = token_end;
                    token
                }
            } else if ch.is_ascii_digit() {
                // numbers => integer or decimal
                let start = i;
                let mut index = start;
                let mut first_decimal_found = false;
                let mut invalid = false;
                while index < src_len {
                    if !src[index].is_ascii_digit() {
                        break;
                    }
                    if src[index] == b'.' {
                        if first_decimal_found {
                            invalid = true;
                        } else {
                            first_decimal_found = true;
                        }
                    }
                    index += 1;
                }
                i = index;
                if invalid {
                    Token::invalid(start, index)
                } else {
                    let num: f64 = str::from_utf8(&src[start..index]).unwrap().parse().unwrap();
                    Token::number(num, start, index)
                }
            } else {
                match ch {
                    b'(' => {
                        //parenthesis
                        i += 1;
                        TokenKind::LeftParen.operator_to_token(i - 1)
                    }
                    b')' => {
                        //parenthesis
                        i += 1;
                        TokenKind::RightParen.operator_to_token(i - 1)
                    }
                    b',' => {
                        i += 1;
                        TokenKind::Comma.operator_to_token(i - 1)
                    }
                    b'*' => {
                        i += 1;
                        TokenKind::Star.operator_to_token(i - 1)
                    }
                    b'=' => {
                        i += 1;
                        TokenKind::Equal.operator_to_token(i - 1)
                    }
                    b'\'' => {
                        //start of string literal
                        // 'a b c'
                        // ''

                        let start = i + 1;
                        let mut index = start;
                        while index < src_len && src[index] != b'\'' {
                            index += 1;
                        }
                        // handle reaching eof before ending "'"
                        // also handle strings with "\'"
                        i = index + 1;

                        Token::string_literal(start, index)
                    }
                    b';' => {
                        //better be the end of statement
                        i += 1;
                        TokenKind::SemiColon.operator_to_token(i - 1)
                    }
                    _ => {
                        // println!("running: \n\ti:{},\n\tch:{}", i, src[i]);
                        i += 1;
                        Token {
                            kind: TokenKind::InvalidChar,
                            start: i - 1,
                            end: i,
                        }
                    }
                }
            };

            tokens.push(token);
            debug_assert!(i > prev_i);
        }

        tokens
    }

    #[must_use]
    pub fn parse_identifier(src: &[u8], start: usize, end: usize) -> (Token<'_>, usize) {
        let ident: Vec<u8> = src[start..end]
            .iter()
            .map(|ch| ch.to_ascii_lowercase())
            .collect();
        let mut end = end;

        let token_kind = match ident.as_slice() {
            b"select" => TokenKind::Select,
            b"insert" => TokenKind::Insert,
            b"update" => TokenKind::Update,
            b"delete" => TokenKind::Delete,
            b"create" => TokenKind::Create,
            b"alter" => TokenKind::Alter,
            b"drop" => TokenKind::Drop,
            b"rename" => TokenKind::Rename,
            b"dual" => TokenKind::Dual,
            b"from" => TokenKind::From,
            b"where" => TokenKind::Where,
            b"having" => TokenKind::Having,
            b"distinct" => TokenKind::Distinct,
            b"as" => TokenKind::As,
            b"in" => TokenKind::In,
            b"between" => TokenKind::Between,
            b"and" => TokenKind::And,
            b"or" => TokenKind::Or,
            b"join" => TokenKind::Join,
            b"innerJoin" => TokenKind::InnerJoin,
            b"leftJoin" => TokenKind::LeftJoin,
            b"rightJoin" => TokenKind::RightJoin,
            // "fullJoin" => TokenKind::FullJoin,
            // "crossJoin" => TokenKind::CrossJoin,
            b"count" => TokenKind::Count,
            b"sum" => TokenKind::Sum,
            b"avg" => TokenKind::Avg,
            b"min" => TokenKind::Min,
            b"max" => TokenKind::Max,
            b"merge" => {
                if let Some(token_end) = Self::peek_and_match_next_token(src, end, "into") {
                    end = token_end;
                    TokenKind::MergeInto
                } else {
                    TokenKind::Identifier // (&src[start..end])
                }
            }
            b"group" => {
                if let Some(token_end) = Self::peek_and_match_next_token(src, end, "by") {
                    end = token_end;
                    TokenKind::GroupBy
                } else {
                    TokenKind::Identifier //(&src[start..end])
                }
            }
            b"order" => {
                if let Some(token_end) = Self::peek_and_match_next_token(src, end, "by") {
                    end = token_end;
                    TokenKind::OrderBy
                } else {
                    TokenKind::Identifier //(&src[start..end])
                }
            }
            _ => TokenKind::Identifier, //(&src[start..end]),
        };
        let token = Token {
            kind: token_kind,
            start,
            end,
        };
        (token, end)
    }

    #[must_use]
    pub fn peek_and_match_next_token(src: &[u8], start: usize, check_str: &str) -> Option<usize> {
        let mut next_token_start = src[start..].iter().position(|c| !c.is_ascii_whitespace())?;
        next_token_start += start;

        let mut next_token_end = src[next_token_start..]
            .iter()
            .position(|c| !c.is_ascii_alphanumeric())?;

        next_token_end += next_token_start;

        let next_ident = &src[next_token_start..next_token_end];

        if !next_ident.eq_ignore_ascii_case(check_str.as_bytes()) {
            return None;
        }

        Some(next_token_end)
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn test_single_line() {
//         let input = "SELECT * FROM users WHERE id = 1";
//         let tokens = Lexer::run(input.as_bytes());
//         assert_eq!(
//             &tokens,
//             &[
//                 Token::Select,
//                 Token::Star,
//                 Token::From,
//                 Token::Identifier("users"),
//                 Token::Where,
//                 Token::Identifier("id"),
//                 Token::Equal,
//                 Token::Number(&['1']),
//             ]
//         );
//     }

//     #[test]
//     fn test_multi_line() {
//         let input = "SELECT * FROM users WHERE id = 1\nAND name = 'John'";
//         let tokens = Lexer::run(input.as_bytes());
//         assert_eq!(
//             &tokens,
//             &[
//                 Token::Select,
//                 Token::Star,
//                 Token::From,
//                 Token::Identifier(&str_to_vec("users")),
//                 Token::Where,
//                 Token::Identifier(&str_to_vec("id")),
//                 Token::Equal,
//                 Token::Number(&['1']),
//                 Token::And,
//                 Token::Identifier(&str_to_vec("name")),
//                 Token::Equal,
//                 Token::StringLiteral(&['J', 'o', 'h', 'n']),
//             ]
//         );
//     }
// }
