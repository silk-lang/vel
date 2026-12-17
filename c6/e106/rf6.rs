struct B(u8);
impl B { fn b(&self, k: &u8) -> Option<&u8> { let v = vec![k]; v.into_iter().next() } fn c(&self, k: &u8) -> &u8 { let t = (k, 1); t.0 } }
fn main() {}
