// src/parser.rs

use crate::lexer::Token;
use crate::ast::{Statement, Expression};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, position: 0 }
    }

    fn current_token(&self) -> Token {
        self.tokens.get(self.position).cloned().unwrap_or(Token::EOF)
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    pub fn parse_program(&mut self) -> Result<Vec<Statement>, String> {
        let mut statements = Vec::new();
        while self.current_token() != Token::EOF {
            statements.push(self.parse_statement()?);
        }
        Ok(statements)
    }

    pub fn parse_statement(&mut self) -> Result<Statement, String> {
        match self.current_token() {
            // WEB ENGINE STATEMENTS
            Token::WebTitle => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let expr = self.parse_expression()?;
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Statement::WebTitle(expr))
            }
            Token::WebText => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let expr = self.parse_expression()?;
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Statement::WebText(expr))
            }
            Token::WebButton => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let label = self.parse_expression()?;
                if self.current_token() != Token::Comma { return Err("Ekspektasi ','".into()); }
                self.advance();
                let callback = match self.current_token() {
                    Token::Ident(name) => name,
                    _ => return Err("Ekspektasi nama callback".into()),
                };
                self.advance();
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Statement::WebButton { label, callback })
            }
            Token::WebServe => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let port = self.parse_expression()?;
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Statement::WebServe(port))
            }

            // GUI STATEMENTS
            Token::GuiWindow => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let title = self.parse_expression()?;
                if self.current_token() != Token::Comma { return Err("Ekspektasi ','".into()); }
                self.advance();
                let width = self.parse_expression()?;
                if self.current_token() != Token::Comma { return Err("Ekspektasi ','".into()); }
                self.advance();
                let height = self.parse_expression()?;
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Statement::GuiWindow { title, width, height })
            }
            Token::GuiText => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let expr = self.parse_expression()?;
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Statement::GuiText(expr))
            }
            Token::GuiButton => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let label = self.parse_expression()?;
                if self.current_token() != Token::Comma { return Err("Ekspektasi ','".into()); }
                self.advance();
                let callback = match self.current_token() {
                    Token::Ident(name) => name,
                    _ => return Err("Ekspektasi nama callback".into()),
                };
                self.advance();
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Statement::GuiButton { label, callback })
            }

            // DEKLARASI FUNGSI
            Token::Fn => {
                self.advance();
                let return_type = match self.current_token() {
                    Token::TypeKeyword(t) => t,
                    _ => return Err("Ekspektasi Tipe Data return".into()),
                };
                self.advance();
                let name = match self.current_token() {
                    Token::Ident(n) => n,
                    _ => return Err("Ekspektasi nama fungsi".into()),
                };
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();

                let mut params = Vec::new();
                while self.current_token() != Token::RParen && self.current_token() != Token::EOF {
                    let param_type = match self.current_token() {
                        Token::TypeKeyword(t) => t,
                        _ => return Err("Ekspektasi Tipe Data parameter".into()),
                    };
                    self.advance();
                    let param_name = match self.current_token() {
                        Token::Ident(n) => n,
                        _ => return Err("Ekspektasi nama parameter".into()),
                    };
                    self.advance();
                    params.push((param_type, param_name));
                    if self.current_token() == Token::Comma { self.advance(); }
                }
                if self.current_token() == Token::RParen { self.advance(); }

                let body = self.parse_block()?;
                Ok(Statement::FunctionDecl { return_type, name, params, body })
            }

            Token::Return => {
                self.advance();
                let expr = self.parse_expression()?;
                Ok(Statement::Return(expr))
            }

            // DEKLARASI VARIABEL
            Token::TypeKeyword(var_type) => {
                self.advance();
                let var_name = match self.current_token() {
                    Token::Ident(name) => name,
                    _ => return Err("Ekspektasi nama variabel".into()),
                };
                self.advance();

                if self.current_token() != Token::Assign { return Err(format!("Ekspektasi '=' setelah nama variabel '{}'", var_name)); }
                self.advance();

                let expr = self.parse_expression()?;
                Ok(Statement::Let { var_type, name: var_name, value: expr })
            }

            Token::Print => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let expr = self.parse_expression()?;
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Statement::Print(expr))
            }

            Token::If => {
                self.advance();
                let condition = self.parse_expression()?;
                let then_branch = self.parse_block()?;
                let else_branch = if self.current_token() == Token::Else {
                    self.advance();
                    Some(self.parse_block()?)
                } else { None };

                Ok(Statement::If { condition, then_branch, else_branch })
            }

            Token::While => {
                self.advance();
                let condition = self.parse_expression()?;
                let body = self.parse_block()?;
                Ok(Statement::While { condition, body })
            }

            _ => Err(format!("Statement tidak dikenali pada token: {:?}", self.current_token())),
        }
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>, String> {
        if self.current_token() != Token::LBrace { return Err("Ekspektasi '{'".into()); }
        self.advance();

        let mut statements = Vec::new();
        while self.current_token() != Token::RBrace && self.current_token() != Token::EOF {
            statements.push(self.parse_statement()?);
        }

        if self.current_token() != Token::RBrace { return Err("Ekspektasi '}'".into()); }
        self.advance();

        Ok(statements)
    }

    // LEVEL 1: PENJUMLAHAN (+), PENGURANGAN (-), PERBANDINGAN
    pub fn parse_expression(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_term()?;

        loop {
            match self.current_token() {
                Token::Plus => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = Expression::Add(Box::new(left), Box::new(right));
                }
                Token::Minus => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = Expression::Sub(Box::new(left), Box::new(right));
                }
                Token::Equals => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = Expression::Equals(Box::new(left), Box::new(right));
                }
                Token::LessThan => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = Expression::LessThan(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    // LEVEL 2: PERKALIAN (*) & PEMBAGIAN (/) -> PRIORITAS TINGGI
    fn parse_term(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_primary()?;

        loop {
            match self.current_token() {
                Token::Star => {
                    self.advance();
                    let right = self.parse_primary()?;
                    left = Expression::Mul(Box::new(left), Box::new(right));
                }
                Token::Slash => {
                    self.advance();
                    let right = self.parse_primary()?;
                    left = Expression::Div(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    // LEVEL 3: ANGKA, VARIABEL, FUNGSI, ATAU EKSPRESI DALAM KURUNG (...)
    fn parse_primary(&mut self) -> Result<Expression, String> {
        match self.current_token() {
            Token::LParen => {
                self.advance(); // Skip '('
                let expr = self.parse_expression()?; // Rekursi baca ekspresi di dalam kurung
                if self.current_token() != Token::RParen {
                    return Err("Ekspektasi ')' setelah ekspresi dalam kurung".into());
                }
                self.advance(); // Skip ')'
                Ok(expr)
            }
            Token::Input => {
                self.advance();
                if self.current_token() != Token::LParen { return Err("Ekspektasi '('".into()); }
                self.advance();
                let prompt = self.parse_expression()?;
                if self.current_token() != Token::RParen { return Err("Ekspektasi ')'".into()); }
                self.advance();
                Ok(Expression::Input(Box::new(prompt)))
            }
            Token::StringLiteral(val) => {
                self.advance();
                Ok(Expression::StringLiteral(val))
            }
            Token::Ident(name) => {
                self.advance();
                if self.current_token() == Token::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    while self.current_token() != Token::RParen && self.current_token() != Token::EOF {
                        args.push(self.parse_expression()?);
                        if self.current_token() == Token::Comma { self.advance(); }
                    }
                    if self.current_token() == Token::RParen { self.advance(); }
                    Ok(Expression::FunctionCall { name, args })
                } else {
                    Ok(Expression::Variable(name))
                }
            }
            Token::Number(val) => {
                self.advance();
                Ok(Expression::Number(val))
            }
            _ => Err(format!("Sintaks tidak valid pada token: {:?}", self.current_token())),
        }
    }
}