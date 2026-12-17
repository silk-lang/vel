trait T { const N: u32 = 5; }
trait U: T { const M: u32 = 6; }
struct X;
impl T for X { const N: u32 = 50; }
impl U for X {}
fn g<V: U>() -> u32 { V::N + V::M }
fn main() { println!("{} {}", g::<X>(), X::M); }
