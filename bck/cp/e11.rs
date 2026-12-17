trait T { const C: u8; }
struct A; impl T for A { const C: u8 = 4; }
impl A { fn f(x: u8) -> u8 { match x { <Self as T>::C => 1, _ => 2 } } }
fn g<X: T>(v: u8) -> u8 { match v { <A as T>::C => 1, _ => 2 } }
fn main() { println!("{} {} {}", A::f(4), A::f(3), g::<A>(4)); }
