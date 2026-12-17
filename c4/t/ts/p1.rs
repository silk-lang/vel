use std::fmt::Write as _;
use std::io::Write;
mod a {
    pub trait Tr { fn m(&self) -> i32 { 1 } }
    pub trait Sup: Tr { fn s(&self) -> i32 { 2 } }
    impl Tr for i32 {}
    impl Sup for i32 {}
    pub fn mkb() -> Box<dyn Sup> { Box::new(5i32) }
    pub struct S;
    impl S { pub fn go(&self) -> i32 { 7i32.m() } }
}
mod b {
    pub use super::a::Tr;
}
use b::*;
fn p<T: a::Sup>(t: T) -> i32 { t.m() + t.s() }
fn r(x: &dyn a::Sup) -> i32 { x.m() + x.s() }
struct Q;
impl a::Tr for Q { fn m(&self) -> i32 { 9i32.m() + 1 } }
fn main() {
    let mut s = String::new();
    write!(s, "{}", 1).unwrap();
    let mut v: Vec<u8> = Vec::new();
    v.write_all(b"x").unwrap();
    println!("{} {} {} {} {}", s, v.len(), p(1), r(&1), a::mkb().m());
    println!("{} {}", 3i32.m(), a::S.go());
    {
        use a::Sup as _;
        println!("{}", 4i32.s());
    }
    fn inner() -> i32 { use a::Sup; 5i32.s() }
    println!("{} {}", inner(), Q.m());
    let it = vec![1, 2, 3].into_iter().map(|x| x * 2);
    println!("{:?}", it.collect::<Vec<_>>());
    println!("{}", <i32 as a::Sup>::s(&1));
}
