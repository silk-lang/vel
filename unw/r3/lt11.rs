fn f<'a>(x: &'a &'static str) -> impl Sized + 'static { *x }
fn g<'a>(x: &'a Vec<&'static str>) -> impl Sized + 'static { x[0] }
fn h<'a>(x: &'a (u8, &'static [u8])) -> impl Iterator<Item = &'static u8> + 'static { x.1.iter() }
struct S<'b> { s: &'b str }
fn k<'a>(x: &'a S<'static>) -> impl Sized + 'static { x.s }
fn main() { let s = "a"; let v = vec!["b"]; let t = (1u8, &b"xy"[..]); let ss = S { s: "c" }; let _ = (f(&s), g(&v), h(&t).count(), k(&ss)); }
