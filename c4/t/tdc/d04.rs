trait T { const S: &'static str = "dflt"; const ARR: [u8; 3] = [1, 2, 3]; }
struct X;
impl T for X {}
fn main() { println!("{} {:?}", X::S, X::ARR); }
