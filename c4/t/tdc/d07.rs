trait T { const F: bool = true; const C: char = 'z'; const NEG: i64 = -7; const FL: f64 = 1.5; }
struct X;
impl T for X {}
fn main() { println!("{} {} {} {}", X::F, X::C, X::NEG, X::FL); }
