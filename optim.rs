#[derive(Clone,Debug)]
pub struct Parameter { pub values:Vec<f32>,pub grads:Vec<f32>,m:Vec<f32>,v:Vec<f32> }
impl Parameter {
    pub fn new(values:Vec<f32>)->Self { let n=values.len();Self{values,grads:vec![0.;n],m:vec![0.;n],v:vec![0.;n]} }
    pub fn zero_grad(&mut self){self.grads.fill(0.);}
}
#[derive(Clone,Debug)]
pub struct AdamW { pub lr:f32,pub beta1:f32,pub beta2:f32,pub eps:f32,pub weight_decay:f32,step:u64 }
impl AdamW {
    pub fn new(lr:f32,weight_decay:f32)->Self { Self{lr,beta1:0.9,beta2:0.999,eps:1e-8,weight_decay,step:0} }
    pub fn clip_global_norm(ps:&mut[Parameter],max:f32)->f32 {
        let norm=ps.iter().flat_map(|p|p.grads.iter()).map(|g|g*g).sum::<f32>().sqrt();
        if norm>max && norm>0. {let s=max/(norm+1e-12);for p in ps {for g in &mut p.grads {*g*=s;}}}
        norm
    }
    pub fn step(&mut self,ps:&mut[Parameter]) {
        self.step+=1;let c1=1.-self.beta1.powf(self.step as f32);let c2=1.-self.beta2.powf(self.step as f32);
        for p in ps {for i in 0..p.values.len() {
            let g=p.grads[i];p.m[i]=self.beta1*p.m[i]+(1.-self.beta1)*g;p.v[i]=self.beta2*p.v[i]+(1.-self.beta2)*g*g;
            let mh=p.m[i]/c1;let vh=p.v[i]/c2;
            p.values[i]-=self.lr*(mh/(vh.sqrt()+self.eps)+self.weight_decay*p.values[i]);
        }}
    }
}
#[derive(Clone,Debug)]
pub struct WarmupCosine {pub peak_lr:f32,pub min_lr:f32,pub warmup_steps:u64,pub total_steps:u64}
impl WarmupCosine {
    pub fn value(&self,step:u64)->f32 {
        if self.warmup_steps>0 && step<self.warmup_steps {return self.peak_lr*(step as f32+1.)/self.warmup_steps as f32;}
        let d=self.total_steps.saturating_sub(self.warmup_steps).max(1);
        let p=(step.saturating_sub(self.warmup_steps) as f32/d as f32).clamp(0.,1.);
        self.min_lr+0.5*(self.peak_lr-self.min_lr)*(1.+(std::f32::consts::PI*p).cos())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn optimizer_changes_weight(){let mut p=vec![Parameter::new(vec![1.])];p[0].grads[0]=0.5;AdamW::new(0.1,0.).step(&mut p);assert!(p[0].values[0]<1.);}
}
