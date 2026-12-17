struct G(&'static str);
impl Drop for G { fn drop(&mut self) { println!("drop {}", self.0); } }
fn inner() { let _g = G("inner"); let v: Vec<u8> = Vec::new(); let _ = v[std::hint::black_box(1)]; }
fn main() { let _a = G("main"); inner(); }
