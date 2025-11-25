#[derive(Debug, PartialEq, Eq)]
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
    Function(&'src [char]),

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

    Invalid(&'src [char]),
    InvalidChar(&'src char),
}

pub struct Lexer;

impl Lexer {
    #[must_use]
    pub fn run(src: &[char]) -> Vec<Token<'_>> {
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

                if end < src_len && src[end] == '(' {
                    // function call
                    let closing_paren_index =
                        src[end..].iter().position(|c| *c == ')').expect(&format!(
                            "Expected closing `)` for {}",
                            slice_to_str(&src[start..end])
                        ));
                    Token::Function(&src[start..closing_paren_index])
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
                    if src[index] == '.' {
                        if !first_decimal_found {
                            first_decimal_found = true;
                        } else {
                            invalid = true;
                        }
                    }
                    index += 1;
                }
                i = index;
                if invalid {
                    Token::Invalid(&src[start..index])
                } else {
                    Token::Number(&src[start..index])
                }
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

                        Token::StringLiteral(&src[start..index])
                    }
                    ';' => {
                        //better be the end of statement
                        i += 1;
                        Token::SemiColon
                    }
                    _ => {
                        println!("running: \n\ti:{},\n\tch:{}", i, src[i]);
                        i += 1;
                        Token::InvalidChar(&src[i])
                    }
                }
            };

            tokens.push(token);
            debug_assert!(i > prev_i);
        }

        tokens
    }

    #[must_use]
    pub fn parse_identifier(src: &[char], start: usize, end: usize) -> (Token<'_>, usize) {
        let ident: String = src[start..end]
            .iter()
            .map(char::to_ascii_lowercase)
            .collect();

        let mut end = end;

        let token = match ident.as_str() {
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
                if let Some(token_end) = Self::peek_and_match_next_token(src, end, "by") {
                    end = token_end;
                    Token::MergeInto
                } else {
                    Token::Identifier(&src[start..end])
                }
            }
            "group" => {
                if let Some(token_end) = Self::peek_and_match_next_token(src, end, "by") {
                    end = token_end;
                    Token::GroupBy
                } else {
                    Token::Identifier(&src[start..end])
                }
            }
            _ => Token::Identifier(&src[start..end]),
        };
        (token, end)
    }

    #[must_use]
    pub fn peek_and_match_next_token(src: &[char], start: usize, check_str: &str) -> Option<usize> {
        let mut next_token_start = src[start..].iter().position(|c| !c.is_ascii_whitespace())?;
        next_token_start += start;

        let mut next_token_end = src[next_token_start..]
            .iter()
            .position(|c| !c.is_ascii_alphanumeric())?;

        next_token_end += next_token_start;

        let next_ident: &[char] = &src[next_token_start..next_token_end];

        if check_str.len() != next_ident.len() {
            return None;
        }

        for (x, y) in next_ident.iter().zip(check_str.chars()) {
            if x.to_ascii_lowercase() != y {
                return None;
            }
        }

        Some(next_token_end)
    }
}

pub fn str_to_vec(input: &str) -> Vec<char> {
    input.chars().collect()
}

pub fn slice_to_str(input: &[char]) -> String {
    input.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_line() {
        let input = "SELECT * FROM users WHERE id = 1";
        let chars: Vec<char> = input.chars().collect();
        let tokens = Lexer::run(&chars);
        assert_eq!(
            &tokens,
            &[
                Token::Select,
                Token::Star,
                Token::From,
                Token::Identifier(&str_to_vec("users")),
                Token::Where,
                Token::Identifier(&str_to_vec("id")),
                Token::Equal,
                Token::Number(&['1']),
            ]
        );
    }

    #[test]
    fn test_multi_line() {
        let input = "SELECT * FROM users WHERE id = 1\nAND name = 'John'";
        let chars: Vec<char> = input.chars().collect();
        let tokens = Lexer::run(&chars);
        assert_eq!(
            &tokens,
            &[
                Token::Select,
                Token::Star,
                Token::From,
                Token::Identifier(&str_to_vec("users")),
                Token::Where,
                Token::Identifier(&str_to_vec("id")),
                Token::Equal,
                Token::Number(&['1']),
                Token::And,
                Token::Identifier(&str_to_vec("name")),
                Token::Equal,
                Token::StringLiteral(&['J', 'o', 'h', 'n']),
            ]
        );
    }
}
