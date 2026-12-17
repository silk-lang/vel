use std::borrow::Borrow;
trait Cc<I: ?Sized> { type Out; fn cc(&self) -> Self::Out; }
impl<T: Clone, V: Borrow<[T]>> Cc<T> for [V] { type Out = Vec<T>; fn cc(&self) -> Vec<T> { Vec::new() } }
impl<S: Borrow<str>> Cc<str> for [S] { type Out = String; fn cc(&self) -> String { String::from("s") } }
fn go<T, I: ?Sized>(x: &[T]) -> <[T] as Cc<I>>::Out where [T]: Cc<I> { x.cc() }
fn main() {
    let a = ["a", "b"];
    let s1: String = <[&str] as Cc<str>>::cc(&a);
    let s2 = go(&a);
    let s3: String = go(&a);
    println!("{} {} {}", s1, s2, s3);
}
