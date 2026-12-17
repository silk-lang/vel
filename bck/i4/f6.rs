struct D(i32);
impl Drop for D { fn drop(&mut self) {} }
fn f() -> &'static D { &D(1) }
fn main() { println!("{}", f().0); }
