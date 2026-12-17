fn h<'a,'b>(out: &mut &'a str, s: &'b str) { if s.len() > 3 { *out = s; } }
fn main() {}
