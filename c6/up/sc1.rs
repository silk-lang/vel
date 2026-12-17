trait T { const N: u32; }
struct X;
impl T for X { const N: u32 = 5; }
static S: [u8; X::N as usize] = [0; 5];
fn f(x: [u8; X::N as usize]) -> usize { x.len() }
struct W { a: [u8; <X as T>::N as usize] }
fn main() { println!("{} {} {}", S.len(), f([0; 5]), W { a: [0; 5] }.a.len()); }
