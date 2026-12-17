fn h<'a,'b>(x: &'b &'a str, out: &mut &'b str, s: &'a str) { let _ = x; *out = s; }
fn main() {}
