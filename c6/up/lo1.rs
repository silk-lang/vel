#![deny(unused_variables)]
fn g<T: Default>() -> T { let x = 1; T::default() }
async fn h(v: Vec<u8>) -> usize { let y = [1, 2]; v.len() + y[3] }
trait T { const D: u32; }
struct X; impl T for X { const D: u32 = 1 / 0; }
fn main() { let _ = g::<u8>(); let _ = h(vec![]); let z = X::D; }
