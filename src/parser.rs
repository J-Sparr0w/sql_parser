use crate::lexer::{Lexer, Token};

pub struct Parser<'src> {
    tokens: Vec<Token<'src>>,
}

pub enum Source {
    Table(String),
    Subquery(String),
    Join {
        left_table: String,
        right_table: String,
        on: String,
    },
}

pub enum Operator {
    Equal,
    NotEqual,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
    And,
    Or,
    In,
}

pub struct Condition {
    left: String,
    operator: Operator,
    right: String,
}

pub struct Where {
    conditions: Vec<Condition>,
}

pub enum SelectItem {
    All,
    Column(Column),
    Function { name: String, args: Vec<String> },
}

pub struct Column {
    name: String,
    alias: Option<String>,
}

pub enum OrderKind {
    Asc,
    Desc,
}

pub struct OrderBy {
    column: Column,
    kind: OrderKind,
}

pub struct Integer(usize);

pub enum Query {
    Select {
        columns: Vec<SelectItem>,
        from: Source,
        where_clause: Option<Where>,
        group_by: Option<Vec<Column>>,
        order_by: Option<OrderBy>,
        limit: Option<Integer>,
        offset: Option<String>,
    },
}

impl<'src> Parser<'src> {
    pub fn new(tokens: Vec<Token<'src>>) -> Self {
        Self { tokens }
    }
    pub fn parse(&self) {
        let first = self.tokens.first();
        match first {
            Some(token) => match token {
                Token::Select => {
                    // SELECT
                    //   column_1,
                    //   column_2,
                    //   inbuilt_function(column_3),
                    //   ...
                    // FROM
                }
                Token::Insert => {}
                Token::Update => {}
                Token::Delete => {}
                Token::Create => {}
                Token::Alter => {}
                Token::MergeInto => {}
                Token::Drop => {}
                Token::Rename => {}
                _ => {
                    println!(
                        "Expected one of Select, Insert, Update, Delete, Create, Alter .. instead got {token:?}"
                    )
                }
            },
            None => panic!("Nothing To Parse Here!"),
        }
    }
}
pub fn parse(src: &str) {
    let chars: Vec<char> = src.chars().collect();
    // lex the code
    let tokens = Lexer::run(&chars);
    println!("{tokens:?}");
    let parser = Parser::new(tokens);
    parser.parse();
}
