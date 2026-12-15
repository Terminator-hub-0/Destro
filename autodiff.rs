// Scalar reverse-mode autodiff foundation; not yet tensor-level autograd.
#[derive(Clone, Debug)]
pub struct Value { pub data: f32, pub grad: f32, op: Op, parents: Vec<usize> }
#[derive(Clone, Debug)]
enum Op { Leaf, Add, Mul, Tanh }
#[derive(Default, Debug)]
pub struct Tape { pub nodes: Vec<Value> }

impl Tape {
    fn push(&mut self,data:f32,op:Op,parents:Vec<usize>)->usize {
        let id=self.nodes.len();
        self.nodes.push(Value{data,grad:0.0,op,parents}); id
    }
    pub fn variable(&mut self,x:f32)->usize { self.push(x,Op::Leaf,vec![]) }
    pub fn add(&mut self,a:usize,b:usize)->usize { self.push(self.nodes[a].data+self.nodes[b].data,Op::Add,vec![a,b]) }
    pub fn mul(&mut self,a:usize,b:usize)->usize { self.push(self.nodes[a].data*self.nodes[b].data,Op::Mul,vec![a,b]) }
    pub fn tanh(&mut self,a:usize)->usize { self.push(self.nodes[a].data.tanh(),Op::Tanh,vec![a]) }
    pub fn backward(&mut self,out:usize) {
        for n in &mut self.nodes { n.grad=0.0; }
        self.nodes[out].grad=1.0;
        for i in (0..=out).rev() {
            let g=self.nodes[i].grad; let p=self.nodes[i].parents.clone();
            match self.nodes[i].op {
                Op::Leaf=>{},
                Op::Add=>{self.nodes[p[0]].grad+=g;self.nodes[p[1]].grad+=g;},
                Op::Mul=>{let a=self.nodes[p[0]].data;let b=self.nodes[p[1]].data;self.nodes[p[0]].grad+=b*g;self.nodes[p[1]].grad+=a*g;},
                Op::Tanh=>{let y=self.nodes[i].data;self.nodes[p[0]].grad+=(1.0-y*y)*g;}
            }
        }
    }
    pub fn value(&self,id:usize)->f32 { self.nodes[id].data }
    pub fn grad(&self,id:usize)->f32 { self.nodes[id].grad }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn product_gradient() {
        let mut t=Tape::default();let x=t.variable(3.);let y=t.variable(2.);
        let z=t.mul(x,y);t.backward(z);assert_eq!(t.grad(x),2.);assert_eq!(t.grad(y),3.);
    }
}
