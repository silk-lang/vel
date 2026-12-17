struct D(u8);
impl Drop for D { fn drop(&mut self) {} }
const C: D = D(1);
fn f() -> &'static D { &C }
fn main() { println!("{}", f().0); }
