trait T { fn g(&self) -> i32 { 4 } }
impl T for u8 {}
fn f(a: &[i32], s: &str, t: &dyn T, b: Box<[u8]>, p: *const str) -> i32 { a.len() as i32 + s.len() as i32 + t.g() + b.len() as i32 + p.is_null() as i32 }
fn main() { println!("{}", f(&[1, 2], "abc", &1u8, vec![1].into_boxed_slice(), "x")); }
