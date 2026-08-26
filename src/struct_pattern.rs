#[derive(Debug, PartialEq, Eq)]
struct Token {
    kind: u8,
    value: u64,
}

fn lex_struct(s: &str) -> Vec<Token> {
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session0_is_empty() {}

    #[test]
    fn session1_empty_token() {
        assert_eq!(lex_struct(""), vec![]);
    }

    // #[test]
    // fn session2_number_token() {
    //     assert_eq!(lex_struct("1"), Ok(vec![Token { kind: 1, value: 2 }]));
    // }

    // #[test]
    // fn session3_number_token_multiple_digits() {
    //     assert_eq!(lex_struct("42"), Ok(vec![Token::Number(42)]));
    // }

    // #[test]
    // fn session4_plus_token() {
    //     assert_eq!(lex_struct("+"), Ok(vec![Token::Plus]));
    // }
}
