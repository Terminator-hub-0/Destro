use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct Tensor { pub rows: usize, pub cols: usize, pub data: Vec<f32> }

#[derive(Debug, Clone, PartialEq)]
pub enum TensorError { ShapeMismatch, InvalidDataLength, EmptyTensor }

impl fmt::Display for TensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:?}", self) }
}
impl std::error::Error for TensorError {}

impl Tensor {
    pub fn new(rows: usize, cols: usize, data: Vec<f32>) -> Result<Self, TensorError> {
        if rows == 0 || cols == 0 { return Err(TensorError::EmptyTensor); }
        if rows.checked_mul(cols) != Some(data.len()) { return Err(TensorError::InvalidDataLength); }
        Ok(Self { rows, cols, data })
    }
    pub fn zeros(rows: usize, cols: usize) -> Result<Self, TensorError> {
        let len = rows.checked_mul(cols).ok_or(TensorError::InvalidDataLength)?;
        Self::new(rows, cols, vec![0.0; len])
    }
    pub fn get(&self, r: usize, c: usize) -> f32 { self.data[r*self.cols+c] }
    pub fn set(&mut self, r: usize, c: usize, v: f32) { self.data[r*self.cols+c]=v; }
    pub fn add(&self, b: &Self) -> Result<Self, TensorError> {
        if self.rows!=b.rows || self.cols!=b.cols { return Err(TensorError::ShapeMismatch); }
        Self::new(self.rows,self.cols,self.data.iter().zip(&b.data).map(|(x,y)|x+y).collect())
    }
    pub fn matmul(&self, b: &Self) -> Result<Self, TensorError> {
        if self.cols!=b.rows { return Err(TensorError::ShapeMismatch); }
        let mut out=Self::zeros(self.rows,b.cols)?;
        for i in 0..self.rows { for k in 0..self.cols {
            let a=self.get(i,k);
            for j in 0..b.cols { let idx=i*b.cols+j; out.data[idx]+=a*b.get(k,j); }
        }}
        Ok(out)
    }
    pub fn transpose(&self) -> Result<Self, TensorError> {
        let mut out=Self::zeros(self.cols,self.rows)?;
        for r in 0..self.rows { for c in 0..self.cols { out.set(c,r,self.get(r,c)); }}
        Ok(out)
    }
    pub fn l2_norm(&self) -> f32 { self.data.iter().map(|x|x*x).sum::<f32>().sqrt() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn matmul_works() {
        let a=Tensor::new(2,2,vec![1.,2.,3.,4.]).unwrap();
        let b=Tensor::new(2,2,vec![2.,0.,1.,2.]).unwrap();
        assert_eq!(a.matmul(&b).unwrap().data,vec![4.,4.,10.,8.]);
    }
}
