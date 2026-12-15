/// Reversible UTF-8 byte tokenizer. This is a baseline, not BPE.
pub struct ByteTokenizer;
impl ByteTokenizer {
    pub fn encode(&self,text:&str)->Vec<u32>{text.as_bytes().iter().map(|b|*b as u32).collect()}
    pub fn decode(&self,ids:&[u32])->String {
        let bytes:Vec<u8>=ids.iter().filter_map(|x|if *x<=255{Some(*x as u8)}else{None}).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}
