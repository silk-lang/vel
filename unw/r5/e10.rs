fn mk<'a>() -> &'a usize { let v = 1usize; &v }
fn main() { let _ = mk(); }
