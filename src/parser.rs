// src/parser.rs

use crate::ast::{Statement, Expression, Type};
use crate::lexer::Token;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn current_token(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::EOF)
    }

    fn advance(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if std::mem::discriminant(self.current_token()) == std::mem::discriminant(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(format!("❌ Syntax Error: Mengharapkan token {:?}, tapi menemukan {:?}", expected, self.current_token()))
        }
    }

    pub fn parse_program(&mut self) -> Result<Vec<Statement>, String> {
        let mut statements = Vec::new();
        while *self.current_token() != Token::EOF {
            statements.push(self.parse_statement()?);
        }
        Ok(statements)
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        let t = match self.current_token() {
            Token::IntType => Type::Int,
            Token::FloatType => Type::Float,
            Token::StrType => Type::Str,
            Token::BoolType => Type::Bool,
            Token::VoidType => Type::Void,
            Token::TensorType => Type::Tensor,
            other => return Err(format!("❌ Syntax Error: '{:?}' bukan tipe data yang valid!", other)),
        };
        self.advance();
        Ok(t)
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        match self.current_token().clone() {
            Token::IntType | Token::FloatType | Token::StrType | Token::BoolType | Token::TensorType => {
                let var_type = self.parse_type()?;
                let name = match self.current_token().clone() {
                    Token::Ident(n) => n,
                    _ => return Err("❌ Syntax Error: Mengharapkan nama variabel setelah tipe data!".into()),
                };
                self.advance();
                self.expect(Token::Assign)?;
                let value = self.parse_expression(0)?;
                Ok(Statement::Let { var_type, name, value })
            }
            Token::Fn => {
                self.advance();
                let return_type = self.parse_type()?;
                let name = match self.current_token().clone() {
                    Token::Ident(n) => n,
                    _ => return Err("❌ Syntax Error: Mengharapkan nama fungsi!".into()),
                };
                self.advance();
                self.expect(Token::LParen)?;

                let mut params = Vec::new();
                if *self.current_token() != Token::RParen {
                    loop {
                        let p_type = self.parse_type()?;
                        let p_name = match self.current_token().clone() {
                            Token::Ident(n) => n,
                            _ => return Err("❌ Syntax Error: Mengharapkan nama parameter!".into()),
                        };
                        self.advance();
                        params.push((p_type, p_name));

                        if *self.current_token() == Token::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(Token::RParen)?;
                self.expect(Token::LBrace)?;

                let mut body = Vec::new();
                while *self.current_token() != Token::RBrace && *self.current_token() != Token::EOF {
                    body.push(self.parse_statement()?);
                }
                self.expect(Token::RBrace)?;

                Ok(Statement::FunctionDecl { return_type, name, params, body })
            }
            Token::Return => {
                self.advance();
                let expr = self.parse_expression(0)?;
                Ok(Statement::Return(expr))
            }
            Token::Print => {
                self.advance();
                self.expect(Token::LParen)?;
                let expr = self.parse_expression(0)?;
                self.expect(Token::RParen)?;
                Ok(Statement::Print(expr))
            }
            Token::If => {
                self.advance();
                let condition = self.parse_expression(0)?;
                self.expect(Token::LBrace)?;
                let mut then_branch = Vec::new();
                while *self.current_token() != Token::RBrace && *self.current_token() != Token::EOF {
                    then_branch.push(self.parse_statement()?);
                }
                self.expect(Token::RBrace)?;

                let mut else_branch = None;
                if *self.current_token() == Token::Else {
                    self.advance();
                    self.expect(Token::LBrace)?;
                    let mut else_stmts = Vec::new();
                    while *self.current_token() != Token::RBrace && *self.current_token() != Token::EOF {
                        else_stmts.push(self.parse_statement()?);
                    }
                    self.expect(Token::RBrace)?;
                    else_branch = Some(else_stmts);
                }

                Ok(Statement::If { condition, then_branch, else_branch })
            }
            Token::While => {
                self.advance();
                let condition = self.parse_expression(0)?;
                self.expect(Token::LBrace)?;
                let mut body = Vec::new();
                while *self.current_token() != Token::RBrace && *self.current_token() != Token::EOF {
                    body.push(self.parse_statement()?);
                }
                self.expect(Token::RBrace)?;
                Ok(Statement::While { condition, body })
            }
            Token::GuiWindow => {
                self.advance();
                self.expect(Token::LParen)?;
                let title = self.parse_expression(0)?;
                self.expect(Token::Comma)?;
                let width = self.parse_expression(0)?;
                self.expect(Token::Comma)?;
                let height = self.parse_expression(0)?;
                self.expect(Token::RParen)?;
                Ok(Statement::GuiWindow { title, width, height })
            }
            Token::GuiText => {
                self.advance();
                self.expect(Token::LParen)?;
                let expr = self.parse_expression(0)?;
                self.expect(Token::RParen)?;
                Ok(Statement::GuiText(expr))
            }
            Token::GuiButton => {
                self.advance();
                self.expect(Token::LParen)?;
                let label = self.parse_expression(0)?;
                self.expect(Token::Comma)?;
                let callback = match self.current_token().clone() {
                    Token::Ident(name) => name,
                    _ => return Err("❌ Syntax Error: Mengharapkan nama callback fungsi pada gui_button!".into()),
                };
                self.advance();
                self.expect(Token::RParen)?;
                Ok(Statement::GuiButton { label, callback })
            }
            Token::WebTitle => {
                self.advance();
                self.expect(Token::LParen)?;
                let expr = self.parse_expression(0)?;
                self.expect(Token::RParen)?;
                Ok(Statement::WebTitle(expr))
            }
            Token::WebText => {
                self.advance();
                self.expect(Token::LParen)?;
                let expr = self.parse_expression(0)?;
                self.expect(Token::RParen)?;
                Ok(Statement::WebText(expr))
            }
            Token::WebButton => {
                self.advance();
                self.expect(Token::LParen)?;
                let label = self.parse_expression(0)?;
                self.expect(Token::Comma)?;
                let callback = match self.current_token().clone() {
                    Token::Ident(name) => name,
                    _ => return Err("❌ Syntax Error: Mengharapkan nama callback fungsi pada web_button!".into()),
                };
                self.advance();
                self.expect(Token::RParen)?;
                Ok(Statement::WebButton { label, callback })
            }
            Token::WebServe => {
                self.advance();
                self.expect(Token::LParen)?;
                let port = self.parse_expression(0)?;
                self.expect(Token::RParen)?;
                Ok(Statement::WebServe(port))
            }
            other => Err(format!("❌ Syntax Error: Statement tidak dikenali pada token: {:?}", other)),
        }
    }

    fn parse_expression(&mut self, precedence: u8) -> Result<Expression, String> {
        let mut left = self.parse_primary()?;

        while let Some(op_precedence) = self.get_precedence(self.current_token()) {
            if precedence >= op_precedence {
                break;
            }

            let op_token = self.current_token().clone();
            self.advance();

            let right = self.parse_expression(op_precedence)?;

            left = match op_token {
                Token::Plus => Expression::Add(Box::new(left), Box::new(right)),
                Token::Minus => Expression::Sub(Box::new(left), Box::new(right)),
                Token::Star => Expression::Mul(Box::new(left), Box::new(right)),
                Token::Slash => Expression::Div(Box::new(left), Box::new(right)),
                Token::EqualsEquals => Expression::Equals(Box::new(left), Box::new(right)),
                Token::LessThan => Expression::LessThan(Box::new(left), Box::new(right)),
                _ => unreachable!(),
            };
        }

        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<Expression, String> {
        match self.current_token().clone() {
            Token::Number(val) => {
                self.advance();
                Ok(Expression::Number(val))
            }
            Token::StringLiteral(s) => {
                self.advance();
                Ok(Expression::StringLiteral(s))
            }
            Token::Input => {
                self.advance();
                self.expect(Token::LParen)?;
                let prompt = self.parse_expression(0)?;
                self.expect(Token::RParen)?;
                Ok(Expression::Input(Box::new(prompt)))
            }
            Token::Ident(name) => {
                self.advance();
                if *self.current_token() == Token::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    if *self.current_token() != Token::RParen {
                        loop {
                            args.push(self.parse_expression(0)?);
                            if *self.current_token() == Token::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(Token::RParen)?;
                    Ok(Expression::FunctionCall { name, args })
                } else {
                    Ok(Expression::Variable(name))
                }
            }
            Token::LParen => {
                self.advance();
                let expr = self.parse_expression(0)?;
                self.expect(Token::RParen)?;
                Ok(expr)
            }
            other => Err(format!("❌ Syntax Error: Ekspresi tidak valid pada token: {:?}", other)),
        }
    }

    fn get_precedence(&self, token: &Token) -> Option<u8> {
        match token {
            Token::EqualsEquals | Token::LessThan => Some(1),
            Token::Plus | Token::Minus => Some(2),
            Token::Star | Token::Slash => Some(3),
            _ => None,
        }
    }
}