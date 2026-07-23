// src/evaluator.rs

use std::collections::HashMap;
use std::io::{self, Write};
use crate::ast::{Statement, Expression, Type};
use crate::tensor::{Value, Tensor};
use crate::gui;
use crate::web;

#[derive(Clone)]
pub struct FunctionDef {
    pub params: Vec<(Type, String)>,
    pub body: Vec<Statement>,
}

pub struct Evaluator {
    pub env: HashMap<String, Value>,
    pub functions: HashMap<String, FunctionDef>,
    
    pub gui_texts: Vec<String>,
    pub gui_buttons: Vec<(String, String)>,

    pub web_title: String,
    pub web_texts: Vec<String>,
    pub web_buttons: Vec<(String, String)>,
}

impl Evaluator {
    pub fn new() -> Self {
        Evaluator {
            env: HashMap::new(),
            functions: HashMap::new(),
            gui_texts: Vec::new(),
            gui_buttons: Vec::new(),
            web_title: "Axiom Web App".into(),
            web_texts: Vec::new(),
            web_buttons: Vec::new(),
        }
    }

    pub fn eval_statement(&mut self, stmt: Statement) -> Result<Option<Value>, String> {
        match stmt {
            Statement::WebTitle(expr) => {
                let val = self.eval_expression(expr)?;
                self.web_title = val.to_string_display();
                Ok(None)
            }
            Statement::WebText(expr) => {
                let val = self.eval_expression(expr)?;
                self.web_texts.push(val.to_string_display());
                Ok(None)
            }
            Statement::WebButton { label, callback } => {
                let val = self.eval_expression(label)?;
                self.web_buttons.push((val.to_string_display(), callback));
                Ok(None)
            }
            Statement::WebServe(port_expr) => {
                let port_val = self.eval_expression(port_expr)?;
                let port = match port_val {
                    Value::Int(p) => p as u16,
                    Value::Float(p) => p as u16,
                    _ => 8080,
                };
                web::start_web_server(port, self.web_title.clone(), self.web_texts.clone(), self.web_buttons.clone());
                Ok(None)
            }

            Statement::GuiText(expr) => {
                let val = self.eval_expression(expr)?;
                self.gui_texts.push(val.to_string_display());
                Ok(None)
            }
            Statement::GuiButton { label, callback } => {
                let label_val = self.eval_expression(label)?;
                self.gui_buttons.push((label_val.to_string_display(), callback));
                Ok(None)
            }
            Statement::GuiWindow { title, width, height } => {
                let title_val = self.eval_expression(title)?;
                let w_val = self.eval_expression(width)?;
                let h_val = self.eval_expression(height)?;

                let title_str = title_val.to_string_display();
                let w = match w_val { Value::Int(i) => i as f32, Value::Float(f) => f as f32, _ => 400.0 };
                let h = match h_val { Value::Int(i) => i as f32, Value::Float(f) => f as f32, _ => 300.0 };

                gui::run_gui(title_str, w, h, self.gui_texts.clone(), self.gui_buttons.clone());
                Ok(None)
            }

            Statement::FunctionDecl { name, params, body, .. } => {
                self.functions.insert(name, FunctionDef { params, body });
                Ok(None)
            }
            Statement::Return(expr) => {
                let val = self.eval_expression(expr)?;
                Ok(Some(val))
            }
            Statement::Let { var_type, name, value } => {
                let val_result = self.eval_expression(value)?;
                
                match (&var_type, &val_result) {
                    (Type::Int, Value::Int(_)) => {},
                    (Type::Float, Value::Float(_)) => {},
                    (Type::Float, Value::Int(i)) => {
                        self.env.insert(name, Value::Float(*i as f64));
                        return Ok(None);
                    },
                    (Type::Str, Value::Str(_)) => {},
                    (Type::Bool, Value::Bool(_)) => {},
                    _ => {
                        self.env.insert(name.clone(), val_result.clone());
                        return Ok(None);
                    }
                }

                self.env.insert(name, val_result);
                Ok(None)
            }
            Statement::Print(expr) => {
                let val = self.eval_expression(expr)?;
                println!("{}", val.to_string_display());
                Ok(None)
            }
            Statement::If { condition, then_branch, else_branch } => {
                let cond_val = self.eval_expression(condition)?;
                if cond_val.is_truthy() {
                    for s in then_branch {
                        if let Some(ret) = self.eval_statement(s)? {
                            return Ok(Some(ret));
                        }
                    }
                } else if let Some(else_stmts) = else_branch {
                    for s in else_stmts {
                        if let Some(ret) = self.eval_statement(s)? {
                            return Ok(Some(ret));
                        }
                    }
                }
                Ok(None)
            }
            Statement::While { condition, body } => {
                loop {
                    let cond_val = self.eval_expression(condition.clone())?;
                    if !cond_val.is_truthy() { break; }

                    for s in &body {
                        if let Some(ret) = self.eval_statement(s.clone())? {
                            return Ok(Some(ret));
                        }
                    }
                }
                Ok(None)
            }
        }
    }

    pub fn eval_expression(&mut self, expr: Expression) -> Result<Value, String> {
        match expr {
            Expression::Number(val) => {
                if val.fract() == 0.0 {
                    Ok(Value::Int(val as i64))
                } else {
                    Ok(Value::Float(val as f64))
                }
            }
            Expression::StringLiteral(s) => Ok(Value::Str(s)),
            Expression::Variable(name) => {
                if let Some(val) = self.env.get(&name) {
                    Ok(val.clone())
                } else {
                    Err(format!("❌ Name Error: Variabel '{}' belum dideklarasikan!", name))
                }
            }
            Expression::Input(prompt_expr) => {
                let prompt_val = self.eval_expression(*prompt_expr)?;
                print!("{}", prompt_val.to_string_display());
                let _ = io::stdout().flush();

                let mut input_text = String::new();
                if io::stdin().read_line(&mut input_text).is_ok() {
                    Ok(Value::Str(input_text.trim().to_string()))
                } else {
                    Err("❌ Input Error: Gagal membaca input dari terminal".into())
                }
            }
            Expression::FunctionCall { name, args } => {
                // --- Built-in AI Tensor Functions ---
                if name == "tensor_zeros" {
                    if args.len() != 2 {
                        return Err("❌ Tensor Error: tensor_zeros(rows, cols) butuh 2 argumen!".into());
                    }
                    let r_val = self.eval_expression(args[0].clone())?;
                    let c_val = self.eval_expression(args[1].clone())?;

                    let r = match r_val { Value::Int(i) => i as usize, _ => return Err("❌ Jumlah baris harus bertipe Int!".into()) };
                    let c = match c_val { Value::Int(i) => i as usize, _ => return Err("❌ Jumlah kolom harus bertipe Int!".into()) };

                    return Ok(Value::Tensor(Tensor::zeros(vec![r, c])));
                }

                if name == "matmul" {
                    if args.len() != 2 {
                        return Err("❌ Tensor Error: matmul(a, b) butuh 2 argumen Tensor!".into());
                    }
                    let a_val = self.eval_expression(args[0].clone())?;
                    let b_val = self.eval_expression(args[1].clone())?;

                    match (a_val, b_val) {
                        (Value::Tensor(t1), Value::Tensor(t2)) => {
                            let res = t1.matmul(&t2)?;
                            return Ok(Value::Tensor(res));
                        },
                        _ => return Err("❌ Matmul Error: Kedua argumen harus bertipe Tensor!".into()),
                    }
                }

                // --- User Defined Functions ---
                let func = self.functions.get(&name).cloned().ok_or_else(|| format!("❌ Function Error: Fungsi '{}' tidak ditemukan!", name))?;

                if func.params.len() != args.len() {
                    return Err(format!("❌ Function Error: Fungsi '{}' butuh {} argumen, tapi diberi {}", name, func.params.len(), args.len()));
                }

                let mut eval_args = Vec::new();
                for arg in args {
                    eval_args.push(self.eval_expression(arg)?);
                }

                let mut local_evaluator = Evaluator::new();
                local_evaluator.functions = self.functions.clone();

                for (i, (_, param_name)) in func.params.iter().enumerate() {
                    local_evaluator.env.insert(param_name.clone(), eval_args[i].clone());
                }

                for stmt in func.body {
                    if let Some(return_val) = local_evaluator.eval_statement(stmt)? {
                        return Ok(return_val);
                    }
                }

                Ok(Value::Int(0))
            }

            Expression::Mul(l, r) => {
                let left = self.eval_expression(*l)?;
                let right = self.eval_expression(*r)?;
                match (left, right) {
                    (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
                    (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
                    (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 * b)),
                    (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a * b as f64)),
                    _ => Err("❌ Math Error: Operasi '*' hanya berlaku untuk Int dan Float!".into()),
                }
            }

            Expression::Div(l, r) => {
                let left = self.eval_expression(*l)?;
                let right = self.eval_expression(*r)?;
                match (left, right) {
                    (Value::Int(a), Value::Int(b)) => {
                        if b == 0 { return Err("❌ Math Error: Pembagian dengan Angka Nol (Divide by zero)".into()); }
                        if a % b == 0 {
                            Ok(Value::Int(a / b))
                        } else {
                            Ok(Value::Float(a as f64 / b as f64))
                        }
                    }
                    (Value::Float(a), Value::Float(b)) => {
                        if b == 0.0 { return Err("❌ Math Error: Pembagian dengan Angka Nol (Divide by zero)".into()); }
                        Ok(Value::Float(a / b))
                    }
                    (Value::Int(a), Value::Float(b)) => {
                        if b == 0.0 { return Err("❌ Math Error: Pembagian dengan Angka Nol (Divide by zero)".into()); }
                        Ok(Value::Float(a as f64 / b))
                    }
                    (Value::Float(a), Value::Int(b)) => {
                        if b == 0 { return Err("❌ Math Error: Pembagian dengan Angka Nol (Divide by zero)".into()); }
                        Ok(Value::Float(a / b as f64))
                    }
                    _ => Err("❌ Math Error: Operasi '/' hanya berlaku untuk Int dan Float!".into()),
                }
            }

            Expression::Add(l, r) => {
                let left = self.eval_expression(*l)?;
                let right = self.eval_expression(*r)?;
                match (left, right) {
                    (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                    (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
                    (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 + b)),
                    (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a + b as f64)),
                    (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
                    (Value::Str(a), b) => Ok(Value::Str(format!("{}{}", a, b.to_string_display()))),
                    (a, Value::Str(b)) => Ok(Value::Str(format!("{}{}", a.to_string_display(), b))),
                    _ => Err("❌ Math Error: Operasi '+' tidak valid untuk tipe data ini!".into()),
                }
            }

            Expression::Sub(l, r) => {
                let left = self.eval_expression(*l)?;
                let right = self.eval_expression(*r)?;
                match (left, right) {
                    (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
                    (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
                    (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 - b)),
                    (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a - b as f64)),
                    _ => Err("❌ Math Error: Operasi '-' hanya berlaku untuk Int dan Float!".into()),
                }
            }

            Expression::Equals(left, right) => {
                let left_val = self.eval_expression(*left)?;
                let right_val = self.eval_expression(*right)?;
                let is_eq = match (left_val, right_val) {
                    (Value::Int(l), Value::Int(r)) => l == r,
                    (Value::Float(l), Value::Float(r)) => l == r,
                    (Value::Str(l), Value::Str(r)) => l == r,
                    _ => false,
                };
                Ok(Value::Bool(is_eq))
            }
            Expression::LessThan(left, right) => {
                let left_val = self.eval_expression(*left)?;
                let right_val = self.eval_expression(*right)?;
                let is_lt = match (left_val, right_val) {
                    (Value::Int(l), Value::Int(r)) => l < r,
                    (Value::Float(l), Value::Float(r)) => l < r,
                    (Value::Int(l), Value::Float(r)) => (l as f64) < r,
                    (Value::Float(l), Value::Int(r)) => l < (r as f64),
                    _ => false,
                };
                Ok(Value::Bool(is_lt))
            }
        }
    }
}