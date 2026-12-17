fn mk<'a>(v: &'a &'a Vec<u8>) -> impl Fn() -> usize + 'a { || v.len() }
fn main() { let v = vec![1u8]; let r = &v; mk(&r)(); }
