struct S;
impl S { fn mk<const M: usize>() -> [u8; M] { [7; M] } }
fn main() { println!("{:?}", S::mk::<2>()); }
