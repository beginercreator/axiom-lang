// src/ast.rs

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Float,
    Str,
    Bool,
    Void,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Number(f32),
    StringLiteral(String),
    Variable(String),
    Input(Box<Expression>),
    
    Add(Box<Expression>, Box<Expression>),
    Sub(Box<Expression>, Box<Expression>),
    Mul(Box<Expression>, Box<Expression>),
    Div(Box<Expression>, Box<Expression>),
    Equals(Box<Expression>, Box<Expression>),
    LessThan(Box<Expression>, Box<Expression>),

    FunctionCall {
        name: String,
        args: Vec<Expression>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Let {
        var_type: Type,
        name: String,
        value: Expression,
    },
    Print(Expression),
    If {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_branch: Option<Vec<Statement>>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    FunctionDecl {
        return_type: Type,
        name: String,
        params: Vec<(Type, String)>,
        body: Vec<Statement>,
    },
    Return(Expression),

    // GUI STATEMENTS
    GuiWindow { title: Expression, width: Expression, height: Expression },
    GuiText(Expression),
    GuiButton { label: Expression, callback: String },

    // WEB STATEMENTS
    WebTitle(Expression),
    WebText(Expression),
    WebButton { label: Expression, callback: String },
    WebServe(Expression),
}