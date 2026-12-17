mod a {
    #[derive(Debug, Clone, Copy)] pub struct T(i32);
    #[derive(Debug)] pub struct P(pub i32, pub(crate) u8);
    #[derive(Debug)] pub struct U;
    pub mod b { #[derive(Debug)] pub struct Q(pub(super) i32); pub fn mk() -> Q { Q(1) } }
    pub fn mk() -> T { T(5) }
    pub fn q() -> b::Q { b::Q(2) }
    impl T { pub fn get(self) -> i32 { let T(x) = self; x } }
}
use a::T;
fn show(t: T) -> String { format!("{:?}", t) }
fn main() {
    let t: T = a::mk(); println!("{} {}", show(t), t.get());
    let p = a::P(1, 2); let a::P(x, _) = p; println!("{} {:?}", x, a::P(3, 4));
    println!("{:?} {:?} {:?}", a::U, a::q(), a::b::mk());
    let v: Vec<a::T> = vec![a::mk()]; println!("{:?}", v);
}
