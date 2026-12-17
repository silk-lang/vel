fn h<'a,'b>(out: &mut &'b str, s: &'a str) { let x: &'a str = s; *out = x; }
fn main() {}
