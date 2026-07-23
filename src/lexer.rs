// src/lexer.rs

use crate::ast::Type;

#[allow(dead_code)]
#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    TypeKeyword(Type),

    Print,
    Input,
    Fn,
    Return,
    If,
    Else,
    While,

    // GUI Keywords
    GuiWindow,
    GuiText,
    GuiButton,

    // Web Keywords
    WebTitle,
    WebText,
    WebButton,
    WebServe,

    Ident(String),
    Number(f32),
    StringLiteral(String),

    Assign, Equals, LessThan, Plus, Minus, Star, Slash,
    LParen, RParen, LBracket, RBracket, LBrace, RBrace, Comma,
    
    EOF,
}

pub struct Lexer {
    input: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            position: 0,
        }
    }

    fn peek(&self) -> char {
        if self.position + 1 < self.input.len() {
            self.input[self.position + 1]
        } else {
            '\0'
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        while self.position < self.input.len() {
            let ch = self.input[self.position];

            match ch {
                ' ' | '\t' | '\r' | '\n' => { self.position += 1; }
                '"' => {
                    let str_val = self.read_string();
                    tokens.push(Token::StringLiteral(str_val));
                }
                '=' => {
                    if self.peek() == '=' {
                        tokens.push(Token::Equals);
                        self.position += 2;
                    } else {
                        tokens.push(Token::Assign);
                        self.position += 1;
                    }
                }
                '<' => { tokens.push(Token::LessThan); self.position += 1; }
                '+' => { tokens.push(Token::Plus); self.position += 1; }
                '-' => { tokens.push(Token::Minus); self.position += 1; }
                '*' => { tokens.push(Token::Star); self.position += 1; }
                '/' => {
                    // 💡 JIKA ADA KOMENTAR '//', ABAIKAN SAMPAI BARIS BARU!
                    if self.peek() == '/' {
                        while self.position < self.input.len() && self.input[self.position] != '\n' {
                            self.position += 1;
                        }
                    } else {
                        tokens.push(Token::Slash);
                        self.position += 1;
                    }
                }
                '(' => { tokens.push(Token::LParen); self.position += 1; }
                ')' => { tokens.push(Token::RParen); self.position += 1; }
                '[' => { tokens.push(Token::LBracket); self.position += 1; }
                ']' => { tokens.push(Token::RBracket); self.position += 1; }
                '{' => { tokens.push(Token::LBrace); self.position += 1; }
                '}' => { tokens.push(Token::RBrace); self.position += 1; }
                ',' => { tokens.push(Token::Comma); self.position += 1; }

                'a'..='z' | 'A'..='Z' | '_' => {
                    let ident = self.read_identifier();
                    match ident.as_str() {
                        "Int" => tokens.push(Token::TypeKeyword(Type::Int)),
                        "Float" => tokens.push(Token::TypeKeyword(Type::Float)),
                        "Str" => tokens.push(Token::TypeKeyword(Type::Str)),
                        "Bool" => tokens.push(Token::TypeKeyword(Type::Bool)),
                        "Void" => tokens.push(Token::TypeKeyword(Type::Void)),
                        "print" => tokens.push(Token::Print),
                        "input" => tokens.push(Token::Input),
                        "fn" => tokens.push(Token::Fn),
                        "return" => tokens.push(Token::Return),
                        "if" => tokens.push(Token::If),
                        "else" => tokens.push(Token::Else),
                        "while" => tokens.push(Token::While),
                        
                        "gui_window" => tokens.push(Token::GuiWindow),
                        "gui_text" => tokens.push(Token::GuiText),
                        "gui_button" => tokens.push(Token::GuiButton),

                        "web_title" => tokens.push(Token::WebTitle),
                        "web_text" => tokens.push(Token::WebText),
                        "web_button" => tokens.push(Token::WebButton),
                        "web_serve" => tokens.push(Token::WebServe),
                        
                        _ => tokens.push(Token::Ident(ident)),
                    }
                }

                '0'..='9' => {
                    let num = self.read_number();
                    tokens.push(Token::Number(num));
                }

                _ => { self.position += 1; }
            }
        }

        tokens.push(Token::EOF);
        tokens
    }

    fn read_string(&mut self) -> String {
        self.position += 1;
        let start = self.position;
        while self.position < self.input.len() && self.input[self.position] != '"' {
            self.position += 1;
        }
        let str_val = self.input[start..self.position].iter().collect();
        if self.position < self.input.len() { self.position += 1; }
        str_val
    }

    fn read_identifier(&mut self) -> String {
        let start = self.position;
        while self.position < self.input.len() && (self.input[self.position].is_alphanumeric() || self.input[self.position] == '_') {
            self.position += 1;
        }
        self.input[start..self.position].iter().collect()
    }

    fn read_number(&mut self) -> f32 {
        let start = self.position;
        while self.position < self.input.len() && (self.input[self.position].is_numeric() || self.input[self.position] == '.') {
            self.position += 1;
        }
        let num_str: String = self.input[start..self.position].iter().collect();
        num_str.parse::<f32>().unwrap_or(0.0)
    }
}