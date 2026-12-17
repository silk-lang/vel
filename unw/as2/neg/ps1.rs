use std::pin::Pin;
struct R(Option<u8>);
impl R { fn get(mut self: Pin<&mut Self>) -> Option<u8> { self.0.take() } }
fn main() { let mut r = R(Some(5)); let m = &mut r; let _ = m.get(); }
