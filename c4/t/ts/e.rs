mod a {
    pub trait Tr { fn m(&self) -> i32 { 1 } }
    pub trait Sup: Tr { fn s(&self) -> i32 { 2 } }
    impl Tr for i32 {}
    impl Sup for i32 {}
    pub fn mk() -> impl Tr { 5i32 }
    pub fn mkb() -> Box<dyn Sup> { Box::new(5i32) }
    pub trait It { type Item; fn get(&self) -> Self::Item; }
    pub struct W;
    impl It for W { type Item = i32; fn get(&self) -> i32 { 3 } }
}
fn p<T: a::Sup>(t: T) -> i32 { t.m() + t.s() }
fn q<I: a::It>(i: I) -> I::Item where I::Item: a::Tr { let x = i.get(); let _ = x.m(); x }
fn r(x: &dyn a::Sup) -> i32 { x.m() + x.s() }
fn s1() -> i32 { a::mk().m() }
fn main() {
    println!("{} {} {}", p(1), r(&1), s1());
    let _ = q(a::W);
    println!("{}", a::mkb().m());
}
