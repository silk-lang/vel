struct S { v: Vec<u8> }
fn mk(s: &S) -> impl Fn() -> usize + '_ { || s.v.len() }
fn mk2(b: &Box<Vec<u8>>) -> impl Fn() -> usize + '_ { || b.len() }
fn mk3(v: &[u8; 3]) -> impl Fn() -> u8 + '_ { || v[1] }
fn mk4(v: &&[u8]) -> impl Fn() -> u8 + '_ { || v[0] }
fn main() { let s = S { v: vec![1] }; mk(&s)(); let b = Box::new(vec![1]); mk2(&b)(); mk3(&[1,2,3])(); let x: &[u8] = &[1]; mk4(&x)(); }
