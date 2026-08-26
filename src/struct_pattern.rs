#[derive(Debug, PartialEq, Eq)]
struct Token {
    kind: u8,
    value: u64,
}

fn lex_struct(s: &str) -> Vec<Token> {
    if s.is_empty() {
        return vec![];
    }

    if s == "+" {
        return vec![Token { kind: 2, value: 0 }];
    }

    let value: u64 = s.trim().parse().expect("数字以外は受け付けません");
    vec![Token { kind: 1, value }]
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

    #[test]
    fn session2_number_token() {
        assert_eq!(lex_struct("2"), vec![Token { kind: 1, value: 2 }]);
    }

    #[test]
    fn session3_number_token_multiple_digits() {
        assert_eq!(lex_struct("42"), vec![Token { kind: 1, value: 42 }]);
    }

    #[test]
    fn session4_plus_token() {
        assert_eq!(lex_struct("+"), vec![Token { kind: 2, value: 0 }]);
    }
}
