trait T { fn f(self) -> u8 where Self: Sized + Iterator<Item = u8> { 0 } }
impl<I: Iterator> T for I {}
fn main() { let _ = vec![1u16].into_iter().f(); }
