mod struct_pattern;

#[derive(Debug, PartialEq)]
enum Token {
    Number(i64),
    Plus,
}

fn lex(input: &str) -> Result<Vec<Token>, String> {
    if input == "" {
        return Ok(vec![]);
    }

    if input == "+" {
        return Ok(vec![Token::Plus]);
    }

    let n = input.trim().parse().expect("数字以外は対応していません");

    Ok(vec![Token::Number(n)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session0_is_empty() {}

    #[test]
    fn session1_empty_token() {
        assert_eq!(lex(""), Ok(vec![]));
    }

    #[test]
    fn session2_number_token() {
        assert_eq!(lex("1"), Ok(vec![Token::Number(1)]));
    }

    #[test]
    fn session3_number_token_multiple_digits() {
        assert_eq!(lex("42"), Ok(vec![Token::Number(42)]));
    }

    #[test]
    fn session4_plus_token() {
        assert_eq!(lex("+"), Ok(vec![Token::Plus]));
    }
}

pub fn sovle() -> Result<(), String> {
    let _ = lex("");
    Ok(())
}
