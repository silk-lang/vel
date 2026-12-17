trait T { const N: u32 = 5; }
struct X;
impl T for X {}
static S: [u8; X::N as usize] = [0; 5];
fn main() { println!("{}", S.len()); }
