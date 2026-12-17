fn mk<'a>(v: &'a Vec<u8>) -> impl Fn() -> usize + 'static { move || v.len() }
fn main() { let v = vec![1]; let _ = mk(&v); }
