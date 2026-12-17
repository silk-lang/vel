async fn f(x: &u8) -> u8 { *x }
fn g(x: &u8) -> impl std::future::Future<Output = u8> + '_ { async move { *x } }
struct S { v: Vec<u8> }
impl S { fn it(&self) -> impl Iterator<Item = u8> + '_ { self.v.iter().copied() } }
trait T { fn f(&self) -> impl Fn() -> usize; }
impl T for Vec<u8> { fn f(&self) -> impl Fn() -> usize { || self.len() } }
fn main() { let x = 1u8; let _ = f(&x); let _ = g(&x); S { v: vec![] }.it().count(); vec![1u8].f()(); }
