trait Tr { fn f(&self) -> u8; }
impl Tr for i64 { fn f(&self) -> u8 { 1 } }
fn main() { let x = 5; let _: i32 = x; println!("{}", x.f()); }
