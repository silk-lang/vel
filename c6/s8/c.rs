struct X;
impl X { const D: u32 = 1 / 0; }
const M: u32 = X::D;
fn main() { println!("{}", M); }
