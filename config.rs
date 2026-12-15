#[derive(Clone,Debug)]
pub struct ModelConfig {pub vocab_size:usize,pub context_length:usize,pub layers:usize,pub hidden_size:usize,pub attention_heads:usize,pub kv_heads:usize}
impl Default for ModelConfig {
    fn default()->Self{Self{vocab_size:256,context_length:1024,layers:6,hidden_size:384,attention_heads:6,kv_heads:6}}
}
impl ModelConfig {
    pub fn validate(&self)->Result<(),String>{
        if self.vocab_size<2{return Err("vocab_size must be at least 2".into());}
        if self.context_length==0||self.layers==0||self.hidden_size==0{return Err("context, layers and hidden size must be positive".into());}
        if self.attention_heads==0||self.hidden_size%self.attention_heads!=0{return Err("hidden_size must be divisible by attention_heads".into());}
        if self.kv_heads==0||self.attention_heads%self.kv_heads!=0{return Err("attention_heads must be divisible by kv_heads".into());}
        Ok(())
    }
}
