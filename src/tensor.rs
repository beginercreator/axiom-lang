// src/tensor.rs

#[derive(Debug, Clone, PartialEq)]
pub struct Tensor {
    pub data: Vec<f64>,
    pub shape: Vec<usize>, // Contoh: [2, 3] = 2 baris, 3 kolom
}

impl Tensor {
    // 1. Buat Tensor Baru dengan Data & Shape
    pub fn new(data: Vec<f64>, shape: Vec<usize>) -> Self {
        let total_elements: usize = shape.iter().product();
        assert_eq!(
            data.len(),
            total_elements,
            "❌ Tensor Error: Ukuran data ({}) tidak sesuai dengan shape {:?}",
            data.len(),
            shape
        );
        Tensor { data, shape }
    }

    // 2. Buat Tensor Berisi Angka 0 (Zeros)
    pub fn zeros(shape: Vec<usize>) -> Self {
        let total_elements: usize = shape.iter().product();
        Tensor {
            data: vec![0.0; total_elements],
            shape,
        }
    }

    // 3. Perkalian Matriks (Matmul / Matrix Multiplication)
    pub fn matmul(&self, rhs: &Tensor) -> Result<Tensor, String> {
        if self.shape.len() != 2 || rhs.shape.len() != 2 {
            return Err("❌ Tensor Error: Saat ini Matmul baru mendukung Tensor 2D (Matrix)!".into());
        }

        let (r1, c1) = (self.shape[0], self.shape[1]);
        let (r2, c2) = (rhs.shape[0], rhs.shape[1]);

        if c1 != r2 {
            return Err(format!(
                "❌ Tensor Error: Dimensi Matmul tidak cocok! [{}x{}] dikali [{}x{}]. Kolom matriks A harus sama dengan Baris matriks B!",
                r1, c1, r2, c2
            ));
        }

        let mut result_data = vec![0.0; r1 * c2];

        for i in 0..r1 {
            for j in 0..c2 {
                let mut sum = 0.0;
                for k in 0..c1 {
                    sum += self.data[i * c1 + k] * rhs.data[k * c2 + j];
                }
                result_data[i * c2 + j] = sum;
            }
        }

        Ok(Tensor::new(result_data, vec![r1, c2]))
    }
}

// Representasi Nilai Runtime Evaluator Axiom
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Tensor(Tensor),
}

impl Value {
    pub fn to_string_display(&self) -> String {
        match self {
            Value::Int(i) => i.to_string(),
            Value::Float(f) => format!("{:.6}", f),
            Value::Str(s) => s.clone(),
            Value::Bool(b) => b.to_string(),
            Value::Tensor(t) => {
                format!("Tensor(shape={:?}, data={:?})", t.shape, t.data)
            }
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Float(f) => *f != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::Tensor(t) => !t.data.is_empty(),
        }
    }
}