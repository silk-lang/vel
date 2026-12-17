use std::fmt::Debug;
trait Tr<X> { type A; fn f(&self) -> u8 { 1 } }
impl Tr<u16> for u8 { type A = i64; }
struct S<'a, T: Debug> { a: &'a T }
fn g<T: Iterator<Item = u8>>(t: T) -> usize { t.count() }
fn h(x: &dyn Debug) -> String { format!("{:?}", x) }
fn k<'a>(x: &'a u8) -> impl Fn(u8) -> u8 + 'a { move |y| *x + y }
fn main() {
    let s = S { a: &3 };
    let v: <u8 as Tr<u16>>::A = 5;
    println!("{:?} {} {} {} {}", s.a, v, g([1u8, 2].into_iter()), h(&1), k(&2)(3));
    println!("{}", <u8 as Tr<u16>>::f(&0));
}
