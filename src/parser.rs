use crate::ast::{Expression, Function, Program, Statement};
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,                                                                                                                                           }
    }

    // Current token retun
    fn current(&self) -> &Token {
        &self.tokens[self.position]
    }

    // Current token
    fn advance(&mut self) -> &Token {
        let token = &self.tokens[self.position];
        self.position += 1;
        token
    }

    // Expected token
    fn expect(&mut self, expected: TokenKind) -> Result<(), String> {
        if self.current().kind == expected {
            self.advance();
            Ok(())
        } else {
            Err(format!("Expected {:?}", expected))
        }
    }

    // Photon Program
    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut functions = Vec::new();

        while self.current().kind != TokenKind::EOF {
            let function = self.parse_function()?;
            functions.push(function);
        }

        Ok(Program { functions })
    }

    // Function parse
    fn parse_function(&mut self) -> Result<Function, String> {
        self.expect(TokenKind::Func)?;

        let name = match &self.current().kind {
            TokenKind::Main => {
                self.advance();
                "main".to_string()
            }
            _ => return Err("Expected function name".to_string()),
        };

        self.expect(TokenKind::LeftParen)?;
        self.expect(TokenKind::RightParen)?;
        self.expect(TokenKind::LeftBrace)?;

        let mut body = Vec::new();

        while self.current().kind != TokenKind::RightBrace {
            if self.current().kind == TokenKind::EOF {
                return Err("Expected closing brace".to_string());
            }

            let statement = self.parse_statement()?;
            body.push(statement);
        }

        self.expect(TokenKind::RightBrace)?;

        Ok(Function {
            name,
            body,
        })
    }

    // Statement parse
    fn parse_statement(&mut self) -> Result<Statement, String> {
        match &self.current().kind {
            TokenKind::Var => {
                self.advance();

                let name = match &self.current().kind {
                    TokenKind::Identifier(value) => {
                        let name = value.clone();
                        self.advance();
                        name
                    }
                    _ => return Err("Expected variable name".to_string()),
                };

                self.expect(TokenKind::Equal)?;

                let value = self.parse_expression()?;

                self.expect(TokenKind::Semicolon)?;

                Ok(Statement::VariableDeclaration {
                    name,
                    value,
                })
            }

            TokenKind::Pultin => {
                self.advance();

                self.expect(TokenKind::LeftParen)?;

                let expression = self.parse_expression()?;

                self.expect(TokenKind::RightParen)?;
                self.expect(TokenKind::Semicolon)?;

                Ok(Statement::Print(expression))
            }

            _ => Err("Unexpected statement".to_string()),
        }
    }

    // Expression parse
    fn parse_expression(&mut self) -> Result<Expression, String> {
        match &self.current().kind {
            TokenKind::String(value) => {
                let value = value.clone();
                self.advance();
                Ok(Expression::String(value))
            }

            TokenKind::Integer(value) => {
                let value = *value;
                    self.advance();
                    Ok(Expression::Integer(value))
            }

            TokenKind::Float(value) => {
                let value = *value;
                self.advance();
                Ok(Expression::Float(value))
            }

            TokenKind::Boolean(value) => {
                let value = *value;
                self.advance();
                Ok(Expression::Boolean(value))
            }

            _ => Err("Expected expression".to_string()),
        }
    }
}
