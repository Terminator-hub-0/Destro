/// Single-head causal scaled dot-product attention for one sequence.
/// This primitive is not a complete multi-head Transformer implementation.
pub fn causal_attention(q:&[Vec<f32>],k:&[Vec<f32>],v:&[Vec<f32>])->Result<Vec<Vec<f32>>,String>{
    let n=q.len();if n==0||k.len()!=n||v.len()!=n{return Err("sequence lengths must be equal and nonzero".into());}
    let d=q[0].len();if d==0||q.iter().chain(k).chain(v).any(|r|r.len()!=d){return Err("inconsistent head dimensions".into());}
    let scale=(d as f32).sqrt();let mut out=vec![vec![0.;d];n];
    for i in 0..n {
        let mut scores=vec![f32::NEG_INFINITY;n];
        for j in 0..=i {scores[j]=q[i].iter().zip(&k[j]).map(|(a,b)|a*b).sum::<f32>()/scale;}
        let max=scores[..=i].iter().copied().fold(f32::NEG_INFINITY,f32::max);
        let mut w:Vec<f32>=scores[..=i].iter().map(|s|(*s-max).exp()).collect();
        let sum=w.iter().sum::<f32>();for x in &mut w{*x/=sum;}
        for j in 0..=i{for c in 0..d{out[i][c]+=w[j]*v[j][c];}}
    }Ok(out)
}
