trait T { const N: u32 = 5; }
struct X;
impl T for X {}
const K: u32 = X::N;
fn main() {
    let a = [0u8; X::N as usize];
    println!("{} {}", K, a.len());
    println!("{}", X::N);
}
