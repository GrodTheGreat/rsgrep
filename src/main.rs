#[derive(Debug, PartialEq)]
pub enum TokenType {
    Eof,
    Character,
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
}

impl Token {
    pub fn eof() -> Self {
        Token {
            token_type: TokenType::Eof,
            lexeme: String::new(),
        }
    }
    pub fn character(lexeme: &str) -> Self {
        Token {
            token_type: TokenType::Character,
            lexeme: lexeme.to_string(),
        }
    }
}

pub trait Lexer {
    fn scan(&self) -> Vec<Token>;
}

pub struct BasicGrammarLexer {
    pattern: String,
}

impl BasicGrammarLexer {
    pub fn new(pattern: &str) -> Self {
        BasicGrammarLexer {
            pattern: pattern.to_string(),
        }
    }
}

impl Lexer for BasicGrammarLexer {
    fn scan(&self) -> Vec<Token> {
        let mut tokens: Vec<Token> = self
            .pattern
            .chars()
            .map(|c| Token::character(&c.to_string()))
            .collect();
        tokens.push(Token::eof());
        tokens
    }
}

pub struct ExtendedGrammarLexer {
    pattern: String,
}

impl ExtendedGrammarLexer {
    pub fn new(pattern: &str) -> Self {
        ExtendedGrammarLexer {
            pattern: pattern.to_string(),
        }
    }
}

impl Lexer for ExtendedGrammarLexer {
    fn scan(&self) -> Vec<Token> {
        let mut tokens: Vec<Token> = self
            .pattern
            .chars()
            .map(|c| Token::character(&c.to_string()))
            .collect();
        tokens.push(Token::eof());
        tokens
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eof_token() {
        assert_eq!(
            Token::eof(),
            Token {
                token_type: TokenType::Eof,
                lexeme: String::new()
            }
        )
    }

    #[test]
    fn character_token() {
        assert_eq!(
            Token::character("a"),
            Token {
                token_type: TokenType::Character,
                lexeme: "a".to_string()
            }
        )
    }

    #[test]
    fn basic_lexer_scans_empty_pattern() {
        let lexer = BasicGrammarLexer::new("");
        assert_eq!(lexer.scan(), vec![Token::eof()]);
    }

    #[test]
    fn basic_lexer_scans_literal_characters() {
        let lexer = BasicGrammarLexer::new("abc");
        assert_eq!(
            lexer.scan(),
            vec![
                Token::character("a"),
                Token::character("b"),
                Token::character("c"),
                Token::eof(),
            ]
        );
    }

    #[test]
    fn extended_lexer_scans_empty_pattern() {
        let lexer = ExtendedGrammarLexer::new("");
        assert_eq!(lexer.scan(), vec![Token::eof()]);
    }

    #[test]
    fn extended_lexer_scans_literal_characters() {
        let lexer = ExtendedGrammarLexer::new("abc");
        assert_eq!(
            lexer.scan(),
            vec![
                Token::character("a"),
                Token::character("b"),
                Token::character("c"),
                Token::eof(),
            ]
        );
    }
}
