// AI 07: Tensors and Matrix Multiplication
// A matrix is a flat Vec stored row after row, plus its shape.
// (m x k) · (k x n) = (m x n): each entry is a row-column dot product.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f32>, // row-major: (r, c) lives at r * cols + c
}

#[derive(Debug, PartialEq)]
pub struct ShapeError(pub String);

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "shape error: {}", self.0)
    }
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f32>) -> Result<Matrix, ShapeError> {
        if data.len() != rows * cols {
            return Err(ShapeError(format!(
                "{rows}x{cols} needs {} values, got {}",
                rows * cols,
                data.len()
            )));
        }
        Ok(Matrix { rows, cols, data })
    }

    pub fn zeros(rows: usize, cols: usize) -> Matrix {
        Matrix {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    pub fn identity(n: usize) -> Matrix {
        let mut m = Matrix::zeros(n, n);
        for i in 0..n {
            m.set(i, i, 1.0);
        }
        m
    }

    pub fn from_rows(rows: &[&[f32]]) -> Result<Matrix, ShapeError> {
        let cols = rows.first().map_or(0, |r| r.len());
        if rows.iter().any(|r| r.len() != cols) {
            return Err(ShapeError("rows have different lengths".into()));
        }
        Matrix::new(rows.len(), cols, rows.concat())
    }

    pub fn shape(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    pub fn get(&self, r: usize, c: usize) -> f32 {
        self.data[r * self.cols + c]
    }

    pub fn set(&mut self, r: usize, c: usize, value: f32) {
        self.data[r * self.cols + c] = value;
    }

    pub fn row(&self, r: usize) -> &[f32] {
        &self.data[r * self.cols..(r + 1) * self.cols]
    }

    pub fn transpose(&self) -> Matrix {
        let mut t = Matrix::zeros(self.cols, self.rows);
        for r in 0..self.rows {
            for c in 0..self.cols {
                t.set(c, r, self.get(r, c));
            }
        }
        t
    }

    /// Exercise: (m x k) · (k x n) = (m x n).
    pub fn matmul(&self, other: &Matrix) -> Result<Matrix, ShapeError> {
        if self.cols != other.rows {
            return Err(ShapeError(format!(
                "cannot multiply {}x{} by {}x{}: inner sizes {} and {} differ",
                self.rows, self.cols, other.rows, other.cols, self.cols, other.rows
            )));
        }
        let mut out = Matrix::zeros(self.rows, other.cols);
        for i in 0..self.rows {
            for j in 0..other.cols {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    sum += self.get(i, k) * other.get(k, j);
                }
                out.set(i, j, sum);
            }
        }
        Ok(out)
    }

    /// Add `bias` (one value per column) to every row.
    pub fn add_row(&self, bias: &[f32]) -> Result<Matrix, ShapeError> {
        if bias.len() != self.cols {
            return Err(ShapeError(format!(
                "bias has {} values for {} columns",
                bias.len(),
                self.cols
            )));
        }
        let mut out = self.clone();
        for r in 0..self.rows {
            for (c, b) in bias.iter().enumerate() {
                out.set(r, c, self.get(r, c) + b);
            }
        }
        Ok(out)
    }

    pub fn map(&self, f: impl Fn(f32) -> f32) -> Matrix {
        Matrix {
            rows: self.rows,
            cols: self.cols,
            data: self.data.iter().map(|&x| f(x)).collect(),
        }
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for r in 0..self.rows {
            let cells: Vec<String> = self.row(r).iter().map(|x| format!("{x:6.2}")).collect();
            writeln!(f, "[{}]", cells.join(" "))?;
        }
        Ok(())
    }
}

/// One dense layer: relu(inputs · weights + bias).
pub fn dense_relu(inputs: &Matrix, weights: &Matrix, bias: &[f32]) -> Result<Matrix, ShapeError> {
    Ok(inputs.matmul(weights)?.add_row(bias)?.map(|x| x.max(0.0)))
}

fn main() -> Result<(), ShapeError> {
    let x = Matrix::from_rows(&[&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]])?;
    let w = Matrix::from_rows(&[&[1.0, 0.0], &[2.0, 1.0], &[3.0, 0.0]])?;
    println!("X {:?} =\n{x}", x.shape());
    println!("W {:?} =\n{w}", w.shape());
    println!("X·W {:?} =\n{}", x.matmul(&w)?.shape(), x.matmul(&w)?);
    println!("transpose of X =\n{}", x.transpose());

    let layer = dense_relu(&x, &w, &[-20.0, 0.5])?;
    println!("relu(X·W + [-20, 0.5]) =\n{layer}");

    match x.matmul(&x) {
        Ok(_) => println!("unexpected"),
        Err(e) => println!("X·X -> {e}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn x() -> Matrix {
        Matrix::from_rows(&[&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]]).unwrap()
    }

    #[test]
    fn construction_checks_sizes() {
        assert!(Matrix::new(2, 2, vec![1.0; 3]).is_err());
        assert!(Matrix::from_rows(&[&[1.0], &[1.0, 2.0]]).is_err());
        assert_eq!(x().get(1, 2), 6.0);
        assert_eq!(x().row(0), &[1.0, 2.0, 3.0]);
    }

    #[test]
    fn multiplies() {
        let w = Matrix::from_rows(&[&[1.0, 0.0], &[2.0, 1.0], &[3.0, 0.0]]).unwrap();
        let p = x().matmul(&w).unwrap();
        assert_eq!(p.shape(), (2, 2));
        assert_eq!(p.data, vec![14.0, 2.0, 32.0, 5.0]);
    }

    #[test]
    fn identity_changes_nothing() {
        assert_eq!(x().matmul(&Matrix::identity(3)).unwrap(), x());
        assert_eq!(Matrix::identity(2).matmul(&x()).unwrap(), x());
    }

    #[test]
    fn shape_mismatch_is_an_error() {
        let err = x().matmul(&x()).unwrap_err();
        assert!(err.to_string().contains("inner sizes 3 and 2 differ"));
        assert!(x().add_row(&[1.0]).is_err());
    }

    #[test]
    fn transpose_twice_is_the_original() {
        assert_eq!(x().transpose().shape(), (3, 2));
        assert_eq!(x().transpose().get(2, 1), 6.0);
        assert_eq!(x().transpose().transpose(), x());
    }

    #[test]
    fn transpose_reverses_a_product() {
        // (A·B)ᵀ = Bᵀ·Aᵀ
        let b = Matrix::from_rows(&[&[1.0, 2.0], &[0.0, 1.0], &[5.0, -1.0]]).unwrap();
        let left = x().matmul(&b).unwrap().transpose();
        let right = b.transpose().matmul(&x().transpose()).unwrap();
        assert_eq!(left, right);
    }

    #[test]
    fn dense_layer() {
        let w = Matrix::from_rows(&[&[1.0, 0.0], &[2.0, 1.0], &[3.0, 0.0]]).unwrap();
        let out = dense_relu(&x(), &w, &[-20.0, 0.5]).unwrap();
        assert_eq!(out.data, vec![0.0, 2.5, 12.0, 5.5]);
    }
}
