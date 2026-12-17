trait T { const N: u32 = 5; }
struct X;
impl T for X {}
fn f(x: [u8; X::N as usize]) -> usize { x.len() }
fn main() { println!("{}", f([0; 5])); }
