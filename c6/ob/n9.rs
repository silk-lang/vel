fn h<'a,'b>(out: &mut &'a str, s: &'b str) { let t = &s[1..]; *out = t; }
fn main() {}
