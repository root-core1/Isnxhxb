use photon::lexer::Lexer;
use photon::token::TokenKind;

#[test] 
fn test_func_token() {
    let source = "func main() {}";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Func);
    assert_eq!(tokens[1].kind, TokenKind::Main);
    assert_eq!(tokens[2].kind, TokenKind::LeftParen);
    assert_eq!(tokens[3].kind, TokenKind::RightParen);
    assert_eq!(tokens[4].kind, TokenKind::LeftBrace);
    assert_eq!(tokens[5].kind, TokenKind::RightBrace);
}

#[test]
fn test_string_token() {
    let source = r#"pultin("Hello world!")"#;
    
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(
        tokens[2].kind,
        TokenKind::String("Hello world!".to_string())
    );
}

#[test] 

fn test_pultin_token() {
    let source = "pultin";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Pultin);
}

#[test]
fn test_semicolon_token() {
    let source = ";";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Semicolon);
}

#[test]
fn test_brace_tokens() {
    let source = "{}";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::LeftBrace);
    assert_eq!(tokens[1].kind, TokenKind::RightBrace);
}

#[test]
fn teat_integer_code() {
    let source = "123";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Integer(123));
}

#[test]
fn test_float_token() { 
    let source = "20.7";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Float(20.7));
} 

#[test] 
fn test_boolean_token() {
    let source = "true false";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Boolean(true));
    assert_eq!(tokens[1].kind, TokenKind::Boolean(false));
}

#[test]
fn test_equal_token() {
    let source = "=";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Equal);
}

#[test]
fn test_line_tracking() {
    let mut lexer = Lexer::new("func\nmain");
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens[1].line, 2);
    assert_eq!(tokens[1].column, 1);
}

#[test]
fn test_invalid_character() {
    let mut lexer = Lexer::new("@");

    let result = lexer.tokenize();

    assert!(result.is_err());
}

#[test]
fn test_unterminated_string() {
    let mut lexer = Lexer::new(r#""Hello Photon"#);

    let result = lexer.tokenize();

    assert!(result.is_err());
}
