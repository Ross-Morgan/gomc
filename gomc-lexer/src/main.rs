use gomc_lexer::parse_string;

fn main() {
    // Single quotes
    let string_1 = r#"'Hello World'"#.to_string();
    let string_2 = r#"''Hello World''"#.to_string();
    let string_3 = r#"'''''''''Hello World'''''''''"#.to_string();

    let parsed_1 = parse_string(&mut string_1.chars().peekable());
    let parsed_2 = parse_string(&mut string_2.chars().peekable());
    let parsed_3 = parse_string(&mut string_3.chars().peekable());

    println!("{parsed_1:?}");
    println!("{parsed_2:?}");
    println!("{parsed_3:?}");
}
