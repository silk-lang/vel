use std::fmt::Debug;
use std::ops::Add;
trait Shape { const SIDES: u32; fn area(&self) -> f64; fn describe_s(&self) -> String where Self: Debug { format!("{:?} sides={} area={:.2}", self, Self::SIDES, self.area()) } }
#[derive(Debug)] struct Sq(f64);
#[derive(Debug)] struct Tri(f64, f64);
impl Shape for Sq { const SIDES: u32 = 4; fn area(&self) -> f64 { self.0 * self.0 } }
impl Shape for Tri { const SIDES: u32 = 3; fn area(&self) -> f64 { self.0 * self.1 / 2.0 } }
fn total<T: Shape>(xs: &[T]) -> f64 { xs.iter().map(Shape::area).sum() }
fn sides<T: Shape>() -> u32 { T::SIDES }
fn sum_all<T: Add<Output = T> + Copy + Default>(xs: &[T]) -> T { xs.iter().fold(T::default(), |a, &b| a + b) }
fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T { let mut m = xs[0]; for &x in xs { if x > m { m = x; } } m }
trait Container { type Item; fn get(&self, i: usize) -> Option<&Self::Item>; fn first(&self) -> Option<&Self::Item> { self.get(0) } }
struct Stack<T> { v: Vec<T> }
impl<T> Container for Stack<T> { type Item = T; fn get(&self, i: usize) -> Option<&T> { self.v.get(i) } }
fn show_first<C: Container>(c: &C) -> String where C::Item: Debug { format!("{:?}", c.first()) }
trait Describe { fn describe(&self) -> String; }
impl<T: Debug> Describe for T { fn describe(&self) -> String { format!("<{:?}>", self) } }
fn mk_adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(x) }
fn pair<A: Clone, B>(a: A, b: B) -> (A, A, B) { (a.clone(), a, b) }
fn main() {
    println!("{}", Sq(2.0).describe_s());
    println!("{}", Tri(3.0, 4.0).describe_s());
    println!("{} {}", total(&[Sq(1.0), Sq(2.0)]), sides::<Tri>() + sides::<Sq>());
    println!("{} {} {}", sum_all(&[1, 2, 3]), sum_all(&[0.5, 0.25]), largest(&['x', 'b', 'z']));
    let s = Stack { v: vec!["a", "b"] };
    println!("{} {}", show_first(&s), show_first(&Stack::<u8> { v: vec![] }));
    println!("{} {}", 5.describe(), "s".describe());
    println!("{}", apply(mk_adder(10), 5));
    println!("{:?}", pair(String::from("p"), 3u8));
    println!("{}", <Sq as Shape>::SIDES * Tri::SIDES);
}
