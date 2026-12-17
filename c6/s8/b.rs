trait T { const D: u32 = 1 / 0; }
struct X;
impl T for X {}
fn main() { println!("{}", X::D); }
