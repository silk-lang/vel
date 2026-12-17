fn mk<'a>(v: &'a mut Vec<u8>) -> impl FnMut() + 'a { move || { v.push(1); } }
fn bad(v: &mut Vec<u8>) -> impl Fn() -> usize + '_ { let c = || v.len(); v.push(1); c }
fn main() { let mut v = vec![]; mk(&mut v)(); }
