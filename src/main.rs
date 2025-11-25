use sql_parser::parser;

fn main() {
    let src = r"SELECT *
        FROM table_name
        where column_a = 'abc'
        GROUP BY something
        ";
    parser::parse(src);
    // println!("Hello, world! \n\t27: {:?}", src.chars().nth(27));
}
