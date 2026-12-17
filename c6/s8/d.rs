trait T { const D: u32 = 1 / 0; }
struct X;
impl T for X {}
const M: u32 = X::D;
fn main() { println!("{}", M); }
