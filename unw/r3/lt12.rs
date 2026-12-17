fn f<'a>(x: &'a &'static str) -> &'static str { *x }
fn g<'a>(x: &'a Vec<&'static str>) -> &'static str { x[0] }
fn h<'a>(x: &'a (u8, &'static [u8])) -> &'static [u8] { x.1 }
struct S<'b> { s: &'b str }
fn k<'a>(x: &'a S<'static>) -> &'static str { x.s }
fn m(x: &'static [u8]) -> &'static u8 { &x[0] }
fn n<'a>(_x: &'a u8) -> &'static str { "lit" }
fn p<'a>(x: &'a u8) -> Option<&'static u8> { if *x > 0 { Some(&7) } else { None } }
fn main() { let s = "a"; let v = vec!["b"]; let t = (1u8, &b"xy"[..]); let ss = S { s: "c" }; println!("{:?}", (f(&s), g(&v), h(&t), k(&ss), m(b"z"), n(&1), p(&2))); }
