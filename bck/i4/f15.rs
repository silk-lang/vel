struct D;
impl Drop for D { fn drop(&mut self) {} }
fn f() -> &'static Option<D> { &Some(D) }
fn main() { println!("{}", f().is_none()); }
