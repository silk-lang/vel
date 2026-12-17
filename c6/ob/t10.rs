fn h<'a, 'b>(out: &mut &'a str, s: &'b str) { let t: &'b str = s; *out = t; }
fn main() {}
