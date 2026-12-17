trait T { fn f<A>(self) -> u8 where Self: Sized + Iterator<Item = (A, A)> { 0 } }
impl<I: Iterator> T for I {}
fn main() { let _ = vec![1u16].into_iter().f::<u8>(); }
