use std::fmt::Display;
use std::error::Error;
struct W { b: Box<dyn Fn() -> u8>, d: Option<Box<dyn Display>> }
struct L<'a> { b: Box<dyn Fn() -> usize + 'a> }
enum E { A(Box<dyn Display>), B }
fn mk(x: &u8) -> Box<dyn Fn() -> u8> { let v = *x; Box::new(move || v) }
fn mk2(s: &'static str) -> Box<dyn Display> { Box::new(s) }
fn mk3<'a>(s: &'a String) -> Box<dyn Display + 'a> { Box::new(s) }
fn mk4(s: &String) -> Box<dyn Display + '_> { Box::new(s) }
fn mk5<T: Display + 'static>(x: T) -> Box<dyn Display> { Box::new(x) }
fn main() {
    let w = W { b: Box::new(|| 3), d: Some(Box::new(5)) };
    let s = String::from("hi");
    let l = L { b: Box::new(|| s.len()) };
    let e = E::A(Box::new("x")); let e2 = E::B;
    let st: &'static str = "st";
    let c = move || -> Box<dyn Display> { Box::new(st) };
    let c2 = || -> Box<dyn Display> { Box::new(st) };
    let b: Box<dyn Fn() -> usize> = Box::new(|| s.len());
    println!("{} {} {} {} {}", (w.b)(), w.d.unwrap(), (l.b)(), mk(&4)(), mk2("a"));
    println!("{} {} {}", mk3(&s), mk4(&s), mk5(7));
    if let E::A(d) = e { println!("{}", d); } if let E::B = e2 { println!("b"); }
    println!("{} {} {}", c(), c2(), b());
}
