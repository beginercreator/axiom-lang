// src/lexer.rs

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    IntType,
    FloatType,
    StrType,
    BoolType,
    VoidType,
    TensorType,
    Fn,
    Return,
    If,
    Else,
    While,
    Print,
    Input,
    Ident(String),
    Number(f64),
    StringLiteral(String),
    Assign,
    Plus,
    Minus,
    Star,
    Slash,
    EqualsEquals,
    LessThan,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,

    // GUI Tokens
    GuiWindow,
    GuiText,
    GuiButton,

    // Web Tokens
    WebTitle,
    WebText,
    WebButton,
    WebServe,

    EOF,
}

pub struct Lexer<'a> {
    input: &'a str,
    chars: std::str::Chars<'a>,
    current_char: Option<char>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer {
            input,
            chars: input.chars(),
            current_char: None,
        };
        lexer.advance();
        lexer
    }

    fn advance(&mut self) {
        self.current_char = self.chars.next();
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.advance();
                continue;
            }

            if ch == '/' {
                self.advance();
                if let Some('/') = self.current_char {
                    // Ignore single line comment
                    while let Some(c) = self.current_char {
                        if c == '\n' { break; }
                        self.advance();
                    }
                    continue;
                } else {
                    tokens.push(Token::Slash);
                    continue;
                }
            }

            if ch.is_alphabetic() || ch == '_' {
                let mut ident = String::new();
                while let Some(c) = self.current_char {
                    if c.is_alphanumeric() || c == '_' {
                        ident.push(c);
                        self.advance();
                    } else {
                        break;
                    }
                }

                let token = match ident.as_str() {
                    "Int" => Token::IntType,
                    "Float" => Token::FloatType,
                    "Str" => Token::StrType,
                    "Bool" => Token::BoolType,
                    "Void" => Token::VoidType,
                    "Tensor" => Token::TensorType,
                    "fn" => Token::Fn,
                    "return" => Token::Return,
                    "if" => Token::If,
                    "else" => Token::Else,
                    "while" => Token::While,
                    "print" => Token::Print,
                    "input" => Token::Input,
                    "gui_window" => Token::GuiWindow,
                    "gui_text" => Token::GuiText,
                    "gui_button" => Token::GuiButton,
                    "web_title" => Token::WebTitle,
                    "web_text" => Token::WebText,
                    "web_button" => Token::WebButton,
                    "web_serve" => Token::WebServe,
                    _ => Token::Ident(ident),
                };
                tokens.push(token);
                continue;
            }

            if ch.is_numeric() {
                let mut num_str = String::new();
                while let Some(c) = self.current_char {
                    if c.is_numeric() || c == '.' {
                        num_str.push(c);
                        self.advance();
                    } else {
                        break;
                    }
                }
                if let Ok(val) = num_str.parse::<f64>() {
                    tokens.push(Token::Number(val));
                }
                continue;
            }

            if ch == '"' {
                self.advance();
                let mut str_val = String::new();
                while let Some(c) = self.current_char {
                    if c == '"' {
                        self.advance();
                        break;
                    }
                    str_val.push(c);
                    self.advance();
                }
                tokens.push(Token::StringLiteral(str_val));
                continue;
            }

            match ch {
                '=' => {
                    self.advance();
                    if let Some('=') = self.current_char {
                        self.advance();
                        tokens.push(Token::EqualsEquals);
                    } else {
                        tokens.push(Token::Assign);
                    }
                }
                '<' => {
                    self.advance();
                    tokens.push(Token::LessThan);
                }
                '+' => { tokens.push(Token::Plus); self.advance(); }
                '-' => { tokens.push(Token::Minus); self.advance(); }
                '*' => { tokens.push(Token::Star); self.advance(); }
                '(' => { tokens.push(Token::LParen); self.advance(); }
                ')' => { tokens.push(Token::RParen); self.advance(); }
                '{' => { tokens.push(Token::LBrace); self.advance(); }
                '}' => { tokens.push(Token::RBrace); self.advance(); }
                ',' => { tokens.push(Token::Comma); self.advance(); }
                _ => { self.advance(); }
            }
        }

        tokens.push(Token::EOF);
        tokens
    }
}