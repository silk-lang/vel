use std::borrow::Borrow;
struct B(String, Vec<u8>);
impl Borrow<str> for B { fn borrow(&self) -> &str { &self.0 } }
impl Borrow<[u8]> for B { fn borrow(&self) -> &[u8] { &self.1 } }
fn main() {
    let a = [B("x".into(), vec![1])];
    let s = a.concat();
    let _ = s;
}
