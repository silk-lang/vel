trait T { const A: u32 = 3; const B: u32 = Self::A * 2; const N: u32 = 5; }
struct X;
impl T for X {}
const M: u32 = X::N + 1;
const K: u32 = <X as T>::B + 1;
static S: [u8; X::N as usize] = [0; 5];
fn main() { println!("{} {} {}", M, K, S.len()); }
